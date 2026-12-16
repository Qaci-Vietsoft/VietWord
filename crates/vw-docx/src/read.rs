//! Parsing `word/document.xml` and the parts it refers to: numbering, relationships, media,
//! headers and footers, footnotes and comments.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};
use std::sync::Arc;

use vw_doc::{
    Align, BlockId, Document, Image, ListKind, NumberPlace, ParaProps, Revision, RevisionKind, Run,
    TextFormat, VertAlign, sniff_image,
};

use crate::{DocxError, Loaded};

fn bad(e: &dyn std::fmt::Display) -> DocxError {
    DocxError::BadXml(e.to_string())
}

fn attr(e: &BytesStart<'_>, name: &str) -> Result<Option<String>, DocxError> {
    match e.try_get_attribute(name).map_err(|e| bad(&e))? {
        Some(a) => Ok(Some(
            a.normalized_value(XmlVersion::Implicit1_0)
                .map_err(|e| bad(&e))?
                .into_owned(),
        )),
        None => Ok(None),
    }
}

fn val(e: &BytesStart<'_>) -> Result<Option<String>, DocxError> {
    attr(e, "w:val")
}

fn num_attr(e: &BytesStart<'_>, name: &str) -> Result<Option<i64>, DocxError> {
    Ok(attr(e, name)?.and_then(|v| v.parse().ok()))
}

/// numId → list kind, from the format of level 0 of the abstract numbering it points to.
pub(crate) fn numbering(xml: &str) -> Result<HashMap<u32, ListKind>, DocxError> {
    let mut reader = Reader::from_str(xml);
    let mut abstract_kind: HashMap<u32, ListKind> = HashMap::new();
    let mut num_abstract: Vec<(u32, u32)> = Vec::new();
    let mut current_abstract: Option<u32> = None;
    let mut level0 = false;
    let mut current_num: Option<u32> = None;
    loop {
        let event = reader.read_event().map_err(|e| bad(&e))?;
        let (e, start) = match &event {
            Event::Start(e) => (e, true),
            Event::Empty(e) => (e, false),
            Event::End(e) => {
                match e.name().as_ref() {
                    "w:abstractNum" => current_abstract = None,
                    "w:lvl" => level0 = false,
                    "w:num" => current_num = None,
                    _ => {}
                }
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        match e.name().as_ref() {
            "w:abstractNum" if start => {
                current_abstract =
                    num_attr(e, "w:abstractNumId")?.and_then(|n| u32::try_from(n).ok());
            }
            "w:lvl" if start => level0 = attr(e, "w:ilvl")?.as_deref() == Some("0"),
            "w:numFmt" if level0 => {
                if let Some(a) = current_abstract {
                    let kind = if val(e)?.as_deref() == Some("bullet") {
                        ListKind::Bullet
                    } else {
                        ListKind::Number
                    };
                    abstract_kind.insert(a, kind);
                }
            }
            "w:num" if start => {
                current_num = num_attr(e, "w:numId")?.and_then(|n| u32::try_from(n).ok());
            }
            "w:abstractNumId" => {
                if let (Some(n), Some(a)) =
                    (current_num, val(e)?.and_then(|v| v.parse::<u32>().ok()))
                {
                    num_abstract.push((n, a));
                }
            }
            _ => {}
        }
    }
    Ok(num_abstract
        .into_iter()
        .filter_map(|(n, a)| abstract_kind.get(&a).map(|k| (n, *k)))
        .collect())
}

/// Whether a toggle such as `<w:b/>` or `<w:b w:val="0"/>` is on.
fn on(e: &BytesStart<'_>) -> Result<bool, DocxError> {
    Ok(!matches!(
        val(e)?.as_deref(),
        Some("0" | "false" | "off" | "none")
    ))
}

fn hex(s: &str) -> Option<[u8; 3]> {
    if s.len() != 6 {
        return None;
    }
    let b = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    Some([b(0)?, b(2)?, b(4)?])
}

fn run_property(name: &str, e: &BytesStart<'_>, f: &mut TextFormat) -> Result<(), DocxError> {
    match name {
        "w:b" => f.bold = Some(on(e)?),
        "w:i" => f.italic = Some(on(e)?),
        "w:strike" => f.strike = Some(on(e)?),
        "w:vanish" => f.hidden = on(e)?,
        "w:u" => f.underline = Some(on(e)?),
        "w:sz" => f.size_pt = num_attr(e, "w:val")?.map(|hp| hp as f32 / 2.0),
        "w:rFonts" => {
            f.font = match attr(e, "w:ascii")? {
                Some(font) => Some(font),
                None => attr(e, "w:hAnsi")?,
            }
        }
        "w:color" => f.color = val(e)?.as_deref().and_then(hex),
        "w:highlight" => {
            f.highlight = val(e)?
                .as_deref()
                .and_then(|n| crate::write::HIGHLIGHTS.iter().find(|(name, _)| *name == n))
                .map(|(_, rgb)| *rgb);
        }
        "w:shd" => {
            if f.highlight.is_none() {
                f.highlight = attr(e, "w:fill")?.as_deref().and_then(hex);
            }
        }
        "w:vertAlign" => {
            f.vert = match val(e)?.as_deref() {
                Some("superscript") => Some(VertAlign::Super),
                Some("subscript") => Some(VertAlign::Sub),
                _ => None,
            }
        }
        _ => {}
    }
    Ok(())
}

/// Text from a text, CDATA or character reference event.
fn decoded(event: &Event<'_>) -> Result<Option<String>, DocxError> {
    Ok(match event {
        Event::Text(t) => Some(t.xml_content(XmlVersion::Implicit1_0).into_owned()),
        Event::CData(t) => Some(t.xml_content(XmlVersion::Implicit1_0).into_owned()),
        Event::GeneralRef(r) => {
            let c = if r.is_char_ref() {
                r.resolve_char_ref().map_err(|e| bad(&e))?
            } else {
                match &**r {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => None,
                }
            };
            let c = c.ok_or_else(|| DocxError::BadXml("tham chiếu ký tự lạ".into()))?;
            Some(c.to_string())
        }
        _ => None,
    })
}

/// One relationship of the main part.
pub(crate) struct Rel {
    pub id: String,
    /// The last segment of the type, such as `image` or `hyperlink`.
    pub kind: String,
    pub target: String,
}

pub(crate) fn rels(xml: &str) -> Result<Vec<Rel>, DocxError> {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    loop {
        match reader.read_event().map_err(|e| bad(&e))? {
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "Relationship" => {
                if let (Some(id), Some(kind), Some(target)) =
                    (attr(&e, "Id")?, attr(&e, "Type")?, attr(&e, "Target")?)
                {
                    let kind = kind.rsplit('/').next().unwrap_or_default().to_owned();
                    out.push(Rel { id, kind, target });
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}

/// Footnotes (`w:footnote`) or comments (`w:comment`) by id: author and text, one line a
/// paragraph. Separators have no text and are left out.
pub(crate) fn annotations(
    xml: &str,
    tag: &str,
) -> Result<HashMap<i64, (String, String)>, DocxError> {
    let mut reader = Reader::from_str(xml);
    let mut out = HashMap::new();
    let mut current: Option<(i64, String, Vec<String>)> = None;
    let mut in_text = false;
    loop {
        let event = reader.read_event().map_err(|e| bad(&e))?;
        match &event {
            Event::Start(e) if e.name().as_ref() == tag => {
                if let Some(id) = num_attr(e, "w:id")? {
                    current = Some((id, attr(e, "w:author")?.unwrap_or_default(), Vec::new()));
                }
            }
            Event::Start(e) if e.name().as_ref() == "w:p" => {
                if let Some((_, _, lines)) = current.as_mut() {
                    lines.push(String::new());
                }
            }
            Event::Start(e) if e.name().as_ref() == "w:t" => in_text = true,
            Event::End(e) if e.name().as_ref() == "w:t" => in_text = false,
            Event::End(e) if e.name().as_ref() == tag => {
                if let Some((id, author, lines)) = current.take() {
                    let text = lines.join("\n").trim().to_owned();
                    out.insert(id, (author, text));
                }
            }
            Event::Eof => break,
            _ if in_text => {
                if let (Some(s), Some((_, _, lines))) = (decoded(&event)?, current.as_mut())
                    && let Some(line) = lines.last_mut()
                {
                    line.push_str(&s);
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// What a header or footer part holds: its text and where its page number is.
#[derive(Debug, Default)]
pub(crate) struct HeaderInfo {
    pub text: String,
    pub number: Option<Align>,
}

pub(crate) fn header(xml: &str) -> Result<HeaderInfo, DocxError> {
    let mut reader = Reader::from_str(xml);
    let mut info = HeaderInfo::default();
    let mut lines: Vec<String> = Vec::new();
    let (mut line, mut jc, mut numbered) = (String::new(), Align::Left, false);
    let (mut in_text, mut in_instr, mut in_result) = (false, false, false);
    let mut instr = String::new();
    loop {
        let event = reader.read_event().map_err(|e| bad(&e))?;
        match &event {
            Event::Start(e) | Event::Empty(e) => match e.name().as_ref() {
                "w:p" => {
                    (line, jc, numbered) = (String::new(), Align::Left, false);
                }
                "w:jc" => jc = align_of(val(e)?.as_deref()),
                "w:t" => in_text = matches!(event, Event::Start(_)),
                "w:instrText" => in_instr = matches!(event, Event::Start(_)),
                "w:fldSimple" => {
                    if is_page(&attr(e, "w:instr")?.unwrap_or_default()) {
                        numbered = true;
                        in_result = matches!(event, Event::Start(_));
                    }
                }
                "w:fldChar" => match attr(e, "w:fldCharType")?.as_deref() {
                    Some("begin") => instr.clear(),
                    Some("separate") => {
                        if is_page(&instr) {
                            numbered = true;
                            in_result = true;
                        }
                    }
                    Some("end") => in_result = false,
                    _ => {}
                },
                _ => {}
            },
            Event::End(e) => match e.name().as_ref() {
                "w:t" => in_text = false,
                "w:instrText" => in_instr = false,
                "w:fldSimple" => in_result = false,
                "w:p" => {
                    if numbered {
                        info.number = Some(jc);
                    } else if !line.trim().is_empty() {
                        lines.push(line.trim().to_owned());
                    }
                }
                _ => {}
            },
            Event::Eof => break,
            _ => {
                if let Some(s) = decoded(&event)? {
                    if in_instr {
                        instr.push_str(&s);
                    } else if in_text && !in_result {
                        line.push_str(&s);
                    }
                }
            }
        }
    }
    info.text = lines.join("\n");
    Ok(info)
}

fn is_page(instr: &str) -> bool {
    matches!(first_word(instr).as_str(), "PAGE")
}

fn first_word(instr: &str) -> String {
    instr
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase()
}

fn align_of(v: Option<&str>) -> Align {
    match v {
        Some("center") => Align::Center,
        Some("right" | "end") => Align::Right,
        Some("both" | "distribute") => Align::Justify,
        _ => Align::Left,
    }
}

/// A link address the app may open: a web page or an e-mail address.
fn safe_link(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    ["http://", "https://", "mailto:"]
        .iter()
        .any(|p| lower.starts_with(p) && s.len() > p.len())
        && !s.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// The value of a custom document property, from `docProps/custom.xml`.
pub(crate) fn custom_property(xml: &str, wanted: &str) -> Result<Option<String>, DocxError> {
    let mut reader = Reader::from_str(xml);
    let mut inside = false;
    let mut value = String::new();
    loop {
        let event = reader.read_event().map_err(|e| bad(&e))?;
        match &event {
            Event::Start(e) if e.name().as_ref() == "property" => {
                inside = attr(e, "name")?.as_deref() == Some(wanted);
            }
            Event::End(e) if inside && e.name().as_ref() == "property" => return Ok(Some(value)),
            Event::Eof => return Ok(None),
            _ if inside => {
                if let Some(s) = decoded(&event)? {
                    value.push_str(&s);
                }
            }
            _ => {}
        }
    }
}

/// Everything the main part refers to, read from the other parts first.
#[derive(Default)]
pub(crate) struct Parts {
    pub lists: HashMap<u32, ListKind>,
    /// Link addresses by relationship id.
    pub links: HashMap<String, String>,
    /// Image bytes by relationship id.
    pub media: HashMap<String, Vec<u8>>,
    pub notes: HashMap<i64, String>,
    /// Author and text, by comment id.
    pub comments: HashMap<i64, (String, String)>,
    /// Header and footer parts by relationship id.
    pub headers: HashMap<String, HeaderInfo>,
}

/// A paragraph being read. Positions are byte offsets into its text so far.
#[derive(Default)]
struct Pending {
    /// The `w14:paraId` in the file; 0 when it was there but not a hex number.
    id: Option<u32>,
    style: Option<String>,
    props: ParaProps,
    num_id: Option<u32>,
    level: u8,
    indent_twips: Option<i64>,
    runs: Vec<(String, TextFormat)>,
    len: usize,
    /// (deleted, start, end, author)
    revisions: Vec<(bool, usize, usize, String)>,
    comment_starts: Vec<(i64, usize)>,
    comment_ends: Vec<(i64, usize)>,
    comment_refs: Vec<(i64, usize)>,
    notes: Vec<(i64, usize)>,
    bookmarks: Vec<String>,
    /// The bookmark the page number of a table of contents entry points at.
    toc_target: Option<String>,
    /// A caption number: where its field started and its sequence name.
    caption: Option<(usize, String)>,
    image_rel: Option<String>,
    extent: Option<(i64, i64)>,
    /// The author of a tracked new paragraph.
    created: Option<String>,
    /// The style and properties from before a tracked change, and its author.
    old: Option<(String, Box<Pending>)>,
    /// Tracked formats: start, end, author, the format before.
    formats: Vec<(usize, usize, String, TextFormat)>,
}

/// An open change mark (`w:rPrChange` and the like). It holds the properties from before the
/// change, which must not be taken for the current ones.
enum Old {
    Run(String, TextFormat),
    Para(String, Box<Pending>),
    /// A section, table, row or cell: not kept.
    Other,
}

/// An open field (`w:fldChar` or `w:fldSimple`).
struct Field {
    instr: String,
    result: bool,
    start: usize,
}

impl Field {
    /// Whether the field's result is computed (a page or a number) rather than text.
    fn computed(&self) -> bool {
        matches!(
            first_word(&self.instr).as_str(),
            "PAGEREF" | "SEQ" | "PAGE" | "NUMPAGES"
        )
    }

    fn link(&self) -> Option<String> {
        if first_word(&self.instr) != "HYPERLINK" {
            return None;
        }
        let url = self.instr.split('"').nth(1)?;
        safe_link(url).then(|| url.to_owned())
    }
}

/// A table being read: rows of cells of paragraphs.
#[derive(Default)]
struct TableBuild {
    rows: Vec<Vec<Vec<Pending>>>,
}

/// The final section's properties.
#[derive(Default)]
struct Sect {
    size: Option<(i64, i64, bool)>,
    margins: [Option<i64>; 4],
    title_page: bool,
    header: Option<String>,
    footer: Option<String>,
}

/// Where in the XML the reader is.
#[derive(Default)]
struct At {
    para: Option<Pending>,
    in_ppr: bool,
    run: Option<TextFormat>,
    in_rpr: bool,
    in_text: bool,
    in_instr: bool,
    link: Option<String>,
    /// An open `w:ins` or `w:del`: (deleted, start, author).
    revision: Option<(bool, usize, String)>,
    fields: Vec<Field>,
    page_break_next: bool,
    /// Bookmarks and comment starts met between paragraphs, for the next one.
    early_bookmarks: Vec<String>,
    early_comments: Vec<i64>,
    tables: Vec<TableBuild>,
    depth: usize,
    sect: Option<Sect>,
    last_sect: Sect,
    /// The change mark being read, by its element name.
    old: Option<(String, Old)>,
    /// Where the open run started, and its format before a tracked change.
    run_start: usize,
    run_old: Option<(String, TextFormat)>,
}

impl At {
    fn hidden(&self) -> bool {
        self.fields.iter().any(|f| f.result && f.computed())
    }

    fn current_link(&self) -> Option<String> {
        self.link.clone().or_else(|| {
            self.fields
                .iter()
                .rev()
                .filter(|f| f.result)
                .find_map(Field::link)
        })
    }

    fn push_text(&mut self, s: &str) {
        if self.hidden() {
            return;
        }
        if let (Some(p), Some(f)) = (self.para.as_mut(), self.run.as_ref()) {
            p.runs.push((s.to_owned(), f.clone()));
            p.len += s.len();
        }
    }

    fn pos(&self) -> usize {
        self.para.as_ref().map_or(0, |p| p.len)
    }
}

/// What the document collects while placing paragraphs, to tie up at the end.
#[derive(Default)]
struct Placing {
    remapped: Vec<BlockId>,
    bookmarks: HashMap<String, BlockId>,
    toc: Vec<(BlockId, String)>,
    comment_starts: HashMap<i64, (BlockId, usize)>,
    comment_ends: HashMap<i64, (BlockId, usize)>,
    comment_refs: HashMap<i64, (BlockId, usize)>,
    notes: Vec<(BlockId, usize, i64)>,
}

pub(crate) fn document(xml: &str, parts: &Parts) -> Result<Loaded, DocxError> {
    let mut reader = Reader::from_str(xml);
    let mut doc = Document::with_seed(seed());
    let mut placing = Placing::default();
    let mut at = At::default();
    loop {
        let event = reader.read_event().map_err(|e| bad(&e))?;
        match &event {
            Event::Start(e) => element(&mut at, e, true, &mut doc, &mut placing, parts)?,
            Event::Empty(e) => element(&mut at, e, false, &mut doc, &mut placing, parts)?,
            Event::End(e) => end(&mut at, e.name().as_ref(), &mut doc, &mut placing, parts),
            Event::Eof => break,
            _ => {
                if (at.in_text || at.in_instr)
                    && let Some(s) = decoded(&event)?
                {
                    if at.in_instr {
                        if let Some(f) = at.fields.last_mut() {
                            f.instr.push_str(&s);
                        }
                    } else {
                        at.push_text(&s);
                    }
                }
            }
        }
    }
    if at.para.is_some() {
        return Err(DocxError::BadXml("đoạn văn chưa đóng".into()));
    }
    tie_up(&mut doc, &placing, parts);
    apply_section(&mut doc, &at.last_sect, parts);
    Ok(Loaded {
        doc,
        remapped: placing.remapped,
    })
}

fn element(
    at: &mut At,
    e: &BytesStart<'_>,
    start: bool,
    doc: &mut Document,
    placing: &mut Placing,
    parts: &Parts,
) -> Result<(), DocxError> {
    let name = e.name();
    let name = name.as_ref();
    match &mut at.old {
        Some((_, Old::Run(_, format))) => return run_property(name, e, format),
        Some((_, Old::Para(_, p))) => return para_property(name, e, p),
        Some((_, Old::Other)) => return Ok(()),
        None => {}
    }
    match name {
        "w:pPrChange" | "w:rPrChange" | "w:sectPrChange" | "w:tblPrChange" | "w:trPrChange"
        | "w:tcPrChange" => {
            if start {
                let author = attr(e, "w:author")?.unwrap_or_default();
                let old = match (name, &at.run) {
                    ("w:pPrChange", _) => Old::Para(author, Box::default()),
                    ("w:rPrChange", Some(run)) => {
                        let link = run.link.clone();
                        Old::Run(
                            author,
                            TextFormat {
                                link,
                                ..TextFormat::default()
                            },
                        )
                    }
                    _ => Old::Other,
                };
                at.old = Some((name.to_owned(), old));
            }
            return Ok(());
        }
        "w:ins" if at.in_ppr && at.in_rpr => {
            let author = attr(e, "w:author")?.unwrap_or_default();
            if let Some(p) = at.para.as_mut() {
                p.created = Some(author);
            }
        }
        "w:p" => {
            let mut p = Pending {
                id: attr(e, "w14:paraId")?.map(|h| u32::from_str_radix(&h, 16).unwrap_or(0)),
                ..Pending::default()
            };
            p.props.page_break_before = std::mem::take(&mut at.page_break_next);
            p.bookmarks = std::mem::take(&mut at.early_bookmarks);
            p.comment_starts = at.early_comments.drain(..).map(|c| (c, 0)).collect();
            if start {
                at.para = Some(p);
            } else {
                finish(at, doc, placing, p, parts);
            }
            return Ok(());
        }
        "w:tbl" if start => {
            at.depth += 1;
            if at.depth == 1 {
                at.tables.push(TableBuild::default());
            }
        }
        "w:tr" if start && at.depth == 1 => {
            if let Some(t) = at.tables.last_mut() {
                t.rows.push(Vec::new());
            }
        }
        "w:tc" if start && at.depth == 1 => {
            if let Some(row) = at.tables.last_mut().and_then(|t| t.rows.last_mut()) {
                row.push(Vec::new());
            }
        }
        "w:sectPr" if start && at.para.is_none() => at.sect = Some(Sect::default()),
        "w:pPr" if start => at.in_ppr = true,
        "w:r" if start => {
            at.run_start = at.pos();
            at.run = Some(TextFormat {
                link: at.current_link(),
                ..TextFormat::default()
            });
        }
        "w:rPr" if start => at.in_rpr = true,
        "w:t" | "w:delText" if start => at.in_text = true,
        "w:instrText" if start => at.in_instr = true,
        "w:tab" if at.run.is_some() && !at.in_rpr => at.push_text("\t"),
        "w:br" if at.run.is_some() => match attr(e, "w:type")?.as_deref() {
            Some("page") => at.page_break_next = true,
            Some("column") => {}
            _ => at.push_text("\n"),
        },
        "w:hyperlink" if start => {
            at.link = attr(e, "r:id")?
                .and_then(|id| parts.links.get(&id))
                .filter(|u| safe_link(u))
                .cloned();
        }
        "w:ins" | "w:del" if start && at.para.is_some() && !at.in_ppr && !at.in_rpr => {
            let author = attr(e, "w:author")?.unwrap_or_default();
            at.revision = Some((name == "w:del", at.pos(), author));
        }
        "w:fldChar" => match attr(e, "w:fldCharType")?.as_deref() {
            Some("begin") => at.fields.push(Field {
                instr: String::new(),
                result: false,
                start: at.pos(),
            }),
            Some("separate") => separate(at),
            Some("end") => end_field(at),
            _ => {}
        },
        "w:fldSimple" if start => {
            at.fields.push(Field {
                instr: attr(e, "w:instr")?.unwrap_or_default(),
                result: false,
                start: at.pos(),
            });
            separate(at);
        }
        "w:bookmarkStart" => {
            if let Some(n) = attr(e, "w:name")? {
                match at.para.as_mut() {
                    Some(p) => p.bookmarks.push(n),
                    None => at.early_bookmarks.push(n),
                }
            }
        }
        "w:commentRangeStart"
        | "w:commentRangeEnd"
        | "w:commentReference"
        | "w:footnoteReference" => {
            if let Some(id) = num_attr(e, "w:id")? {
                let pos = at.pos();
                match (at.para.as_mut(), name) {
                    (Some(p), "w:commentRangeStart") => p.comment_starts.push((id, pos)),
                    (Some(p), "w:commentRangeEnd") => p.comment_ends.push((id, pos)),
                    (Some(p), "w:commentReference") => p.comment_refs.push((id, pos)),
                    (Some(p), _) => p.notes.push((id, pos)),
                    (None, "w:commentRangeStart") => at.early_comments.push(id),
                    (None, _) => {}
                }
            }
        }
        "wp:extent" => {
            if let (Some(p), Some(cx), Some(cy)) =
                (at.para.as_mut(), num_attr(e, "cx")?, num_attr(e, "cy")?)
            {
                p.extent.get_or_insert((cx, cy));
            }
        }
        "a:blip" => {
            if let (Some(p), Some(id)) = (at.para.as_mut(), attr(e, "r:embed")?) {
                p.image_rel.get_or_insert(id);
            }
        }
        _ => {}
    }
    if let Some(s) = at.sect.as_mut() {
        section_property(name, e, s)?;
        return Ok(());
    }
    if at.in_rpr {
        if let Some(f) = at.run.as_mut() {
            run_property(name, e, f)?;
        }
        return Ok(());
    }
    if let (true, Some(p)) = (at.in_ppr, at.para.as_mut()) {
        para_property(name, e, p)?;
    }
    Ok(())
}

fn separate(at: &mut At) {
    let pos = at.pos();
    let Some(f) = at.fields.last_mut() else {
        return;
    };
    f.result = true;
    let word = first_word(&f.instr);
    let arg = f.instr.split_whitespace().nth(1).map(str::to_owned);
    let start = f.start;
    if let Some(p) = at.para.as_mut() {
        match (word.as_str(), arg) {
            ("PAGEREF", Some(b)) => p.toc_target = Some(b),
            ("SEQ", Some(name)) if start <= pos => p.caption = Some((start, name)),
            _ => {}
        }
    }
}

fn end_field(at: &mut At) {
    at.fields.pop();
}

fn end(at: &mut At, name: &str, doc: &mut Document, placing: &mut Placing, parts: &Parts) {
    if let Some((open, _)) = &at.old {
        if open == name {
            match at.old.take() {
                Some((_, Old::Run(author, format))) => at.run_old = Some((author, format)),
                Some((_, Old::Para(author, old))) => {
                    if let Some(p) = at.para.as_mut() {
                        p.old = Some((author, old));
                    }
                }
                _ => {}
            }
        }
        return;
    }
    match name {
        "w:p" => {
            if let Some(p) = at.para.take() {
                finish(at, doc, placing, p, parts);
            }
        }
        "w:pPr" => at.in_ppr = false,
        "w:r" => {
            at.run = None;
            let (start, end) = (at.run_start, at.pos());
            if let (Some((author, old)), Some(p)) = (at.run_old.take(), at.para.as_mut())
                && start < end
            {
                p.formats.push((start, end, author, old));
            }
        }
        "w:rPr" => at.in_rpr = false,
        "w:t" | "w:delText" => at.in_text = false,
        "w:instrText" => at.in_instr = false,
        "w:hyperlink" => at.link = None,
        "w:fldSimple" => end_field(at),
        "w:ins" | "w:del" => {
            let pos = at.pos();
            if let (Some((deleted, start, author)), Some(p)) =
                (at.revision.take(), at.para.as_mut())
                && start < pos
            {
                p.revisions.push((deleted, start, pos, author));
            }
        }
        "w:tbl" => {
            if at.depth == 1
                && let Some(t) = at.tables.pop()
            {
                place_table(doc, placing, t, parts);
            }
            at.depth = at.depth.saturating_sub(1);
        }
        "w:sectPr" => {
            if let Some(s) = at.sect.take() {
                at.last_sect = s;
            }
        }
        _ => {}
    }
}

fn section_property(name: &str, e: &BytesStart<'_>, s: &mut Sect) -> Result<(), DocxError> {
    match name {
        "w:pgSz" => {
            if let (Some(w), Some(h)) = (num_attr(e, "w:w")?, num_attr(e, "w:h")?) {
                let landscape = attr(e, "w:orient")?.as_deref() == Some("landscape");
                s.size = Some((w, h, landscape));
            }
        }
        "w:pgMar" => {
            for (k, n) in ["w:top", "w:bottom", "w:left", "w:right"]
                .iter()
                .enumerate()
            {
                s.margins[k] = num_attr(e, n)?.map(i64::abs);
            }
        }
        "w:titlePg" => s.title_page = on(e)?,
        "w:headerReference" | "w:footerReference"
            if attr(e, "w:type")?.as_deref().unwrap_or("default") == "default" =>
        {
            let id = attr(e, "r:id")?;
            if name == "w:headerReference" {
                s.header = id;
            } else {
                s.footer = id;
            }
        }
        _ => {}
    }
    Ok(())
}

fn apply_section(doc: &mut Document, s: &Sect, parts: &Parts) {
    let mut settings = doc.settings().clone();
    let mm = |t: i64| t as f32 * 25.4 / 1440.0;
    if let Some((w, h, landscape)) = s.size.filter(|(w, h, _)| *w > 0 && *h > 0) {
        let (w, h) = (mm(w), mm(h));
        (settings.page.width_mm, settings.page.height_mm) = if landscape == (w > h) || w == h {
            (w, h)
        } else {
            (h, w)
        };
    }
    let page = &mut settings.page;
    for (slot, v) in [
        &mut page.top_mm,
        &mut page.bottom_mm,
        &mut page.left_mm,
        &mut page.right_mm,
    ]
    .into_iter()
    .zip(s.margins)
    {
        if let Some(v) = v {
            *slot = (mm(v) * 10.0).round() / 10.0;
        }
    }
    let header = s.header.as_ref().and_then(|id| parts.headers.get(id));
    let footer = s.footer.as_ref().and_then(|id| parts.headers.get(id));
    settings.header = header.map(|h| h.text.clone()).unwrap_or_default();
    settings.footer = footer.map(|h| h.text.clone()).unwrap_or_default();
    let number = |h: Option<&HeaderInfo>| h.and_then(|h| h.number);
    (settings.numbers, settings.number_align) = match (number(header), number(footer)) {
        (Some(a), _) => (NumberPlace::Header, a),
        (None, Some(a)) => (NumberPlace::Footer, a),
        (None, None) => (NumberPlace::None, settings.number_align),
    };
    settings.number_first_page = settings.numbers != NumberPlace::None && !s.title_page;
    doc.set_settings(settings);
}

fn para_property(name: &str, e: &BytesStart<'_>, p: &mut Pending) -> Result<(), DocxError> {
    match name {
        "w:pStyle" => p.style = val(e)?,
        "w:jc" => p.props.align = align_of(val(e)?.as_deref()),
        "w:pageBreakBefore" => p.props.page_break_before = on(e)?,
        "w:spacing" => {
            let rule = attr(e, "w:lineRule")?;
            let line = num_attr(e, "w:line")?;
            if let (None | Some("auto"), Some(line)) = (rule.as_deref(), line) {
                p.props.line_spacing = Some((line as f32 / 240.0 * 100.0).round() / 100.0);
            }
            let pt = |t: i64| Some((t.max(0) as f32 / 20.0 * 10.0).round() / 10.0);
            if let Some(b) = num_attr(e, "w:before")? {
                p.props.space_before = pt(b);
            }
            if let Some(a) = num_attr(e, "w:after")? {
                p.props.space_after = pt(a);
            }
        }
        "w:ind" => {
            p.indent_twips = match num_attr(e, "w:left")? {
                Some(v) => Some(v),
                None => num_attr(e, "w:start")?,
            }
        }
        "w:ilvl" => {
            p.level = num_attr(e, "w:val")?
                .and_then(|v| u8::try_from(v).ok())
                .unwrap_or(0)
                .min(8);
        }
        "w:numId" => p.num_id = num_attr(e, "w:val")?.and_then(|v| u32::try_from(v).ok()),
        _ => {}
    }
    Ok(())
}

/// A finished paragraph goes into the open table's last cell, or the body.
fn finish(at: &mut At, doc: &mut Document, placing: &mut Placing, p: Pending, parts: &Parts) {
    if let Some(cell) = at
        .tables
        .last_mut()
        .and_then(|t| t.rows.last_mut())
        .and_then(|r| r.last_mut())
    {
        cell.push(p);
        return;
    }
    let style = p.style.clone();
    let id = match p.id {
        Some(raw) => {
            let placed = doc.push_paragraph_with_id("", style.as_deref(), raw);
            if placed.remapped {
                placing.remapped.push(placed.id);
            }
            placed.id
        }
        None => doc.push_paragraph("", style.as_deref()),
    };
    fill(doc, placing, id, p, parts);
}

fn place_table(doc: &mut Document, placing: &mut Placing, t: TableBuild, parts: &Parts) {
    let ids: Vec<Vec<Vec<Option<u32>>>> = t
        .rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell| cell.iter().map(|p| Some(p.id.unwrap_or(0))).collect())
                .collect()
        })
        .collect();
    let (_, placed) = doc.push_table_with_ids(&ids);
    let pending = t.rows.into_iter().flatten().flatten();
    for (spot, p) in placed.into_iter().zip(pending) {
        if spot.remapped && p.id.is_some() {
            placing.remapped.push(spot.id);
        }
        let _ = doc.set_style(spot.id, p.style.as_deref());
        fill(doc, placing, spot.id, p, parts);
    }
}

/// The list and indent a paragraph's numbering and left indent stand for.
fn list_and_indent(p: &Pending, parts: &Parts) -> (Option<ListKind>, u8) {
    match p.num_id.filter(|n| *n != 0) {
        Some(n) => {
            let kind = parts.lists.get(&n).copied().unwrap_or(ListKind::Bullet);
            (Some(kind), p.level)
        }
        None => {
            let levels = p.indent_twips.unwrap_or(0).max(0) as f32 / 720.0;
            (None, (levels.round() as u8).min(8))
        }
    }
}

/// Gives a placed paragraph its text, properties, image and marks.
fn fill(doc: &mut Document, placing: &mut Placing, id: BlockId, mut p: Pending, parts: &Parts) {
    let text: String = p.runs.iter().map(|(t, _)| t.as_str()).collect();
    // A caption's label and number are not text: "Hình 1. Sơ đồ" keeps "Sơ đồ".
    let mut cut = 0;
    if let Some((start, name)) = &p.caption {
        let label = text.get(..*start).unwrap_or_default().trim();
        let label = if label.is_empty() {
            name.replace('_', " ")
        } else {
            label.to_owned()
        };
        let rest = text.get(*start..).unwrap_or_default();
        let sep = rest.len()
            - rest
                .trim_start_matches(|c: char| c.is_whitespace() || ".:-–—".contains(c))
                .len();
        cut = start + sep;
        p.props.caption = Some(label);
    }
    // A table of contents entry ends with a tab before its page number.
    let mut keep = text.len();
    if p.toc_target.is_some() {
        keep = cut.max(text.trim_end_matches(['\t', ' ']).len());
    }
    let mut at = 0;
    for (t, format) in p.runs.drain(..) {
        let (s, e) = (at, at + t.len());
        at = e;
        let (a, b) = (s.max(cut), e.min(keep));
        if a < b {
            let _ = doc.append_run(id, &t[a - s..b - s], format);
        } else if t.is_empty() {
            let _ = doc.append_run(id, "", format);
        }
    }
    let len = keep.saturating_sub(cut);
    let shift = |x: usize| x.saturating_sub(cut).min(len);
    (p.props.list, p.props.indent) = list_and_indent(&p, parts);
    let mark = |doc: &mut Document, author: String, kind: RevisionKind| {
        let agent_session = None;
        let revision = Revision {
            kind,
            author,
            agent_session,
        };
        let _ = doc.add_revision(id, revision);
    };
    if let Some(author) = p.created.take() {
        mark(doc, author, RevisionKind::Created);
    }
    if let Some((author, mut old)) = p.old.take() {
        (old.props.list, old.props.indent) = list_and_indent(&old, parts);
        old.props.caption = p.props.caption.clone();
        if old.style != p.style {
            let kind = RevisionKind::Style { old: old.style };
            mark(doc, author.clone(), kind);
        }
        if old.props != p.props {
            mark(doc, author, RevisionKind::Props { old: old.props });
        }
    }
    let _ = doc.set_props(id, p.props);
    if let Some(bytes) = p.image_rel.as_ref().and_then(|r| parts.media.get(r))
        && let Some((kind, w, h)) = sniff_image(bytes)
    {
        let (wpt, hpt) = match p.extent.filter(|(cx, cy)| *cx > 0 && *cy > 0) {
            Some((cx, cy)) => (cx as f32 / 12_700.0, cy as f32 / 12_700.0),
            None => (w as f32 * 0.75, h as f32 * 0.75),
        };
        let _ = doc.set_image(
            id,
            Some(Image {
                data: Arc::from(bytes.as_slice()),
                kind,
                width_pt: wpt,
                height_pt: hpt,
            }),
        );
    }
    // A format changed over several runs is one change.
    let mut formats: Vec<(usize, usize, String, Vec<Run>)> = Vec::new();
    for (s, e, author, format) in p.formats {
        let (start, end) = (shift(s), shift(e));
        let run = Run {
            len: end.saturating_sub(start),
            format,
        };
        match formats.last_mut() {
            _ if run.len == 0 => {}
            Some(last) if last.1 == start && last.2 == author => {
                last.1 = end;
                last.3.push(run);
            }
            _ => formats.push((start, end, author, vec![run])),
        }
    }
    for (start, end, author, old) in formats {
        mark(doc, author, RevisionKind::Format { start, end, old });
    }
    // A change cut into runs (by format, a comment, a link) is one change again.
    let mut revisions: Vec<(bool, usize, usize, String)> = Vec::new();
    for r in p.revisions {
        match revisions.last_mut() {
            Some(last) if last.0 == r.0 && last.2 == r.1 && last.3 == r.3 => last.2 = r.2,
            _ => revisions.push(r),
        }
    }
    for (deleted, s, e, author) in revisions {
        let (start, end) = (shift(s), shift(e));
        if start < end {
            let kind = if deleted {
                RevisionKind::Delete { start, end }
            } else {
                RevisionKind::Insert { start, end }
            };
            mark(doc, author, kind);
        }
    }
    for (c, x) in p.comment_starts {
        placing.comment_starts.insert(c, (id, shift(x)));
    }
    for (c, x) in p.comment_ends {
        placing.comment_ends.insert(c, (id, shift(x)));
    }
    for (c, x) in p.comment_refs {
        placing.comment_refs.insert(c, (id, shift(x)));
    }
    for (n, x) in p.notes {
        placing.notes.push((id, shift(x), n));
    }
    for b in p.bookmarks {
        placing.bookmarks.entry(b).or_insert(id);
    }
    if let Some(t) = p.toc_target {
        placing.toc.push((id, t));
    }
}

/// Links entries to their headings, and places comments and footnotes.
fn tie_up(doc: &mut Document, placing: &Placing, parts: &Parts) {
    for (entry, bookmark) in &placing.toc {
        if let Some(&heading) = placing.bookmarks.get(bookmark)
            && let Ok(p) = doc.paragraph(*entry)
        {
            let mut props = p.props().clone();
            props.toc = Some(heading);
            let _ = doc.set_props(*entry, props);
        }
    }
    let mut ids: Vec<&i64> = parts.comments.keys().collect();
    ids.sort_unstable();
    for c in ids {
        let (author, text) = &parts.comments[c];
        let Some(&(para, start)) = placing
            .comment_starts
            .get(c)
            .or_else(|| placing.comment_refs.get(c))
        else {
            continue;
        };
        let end = match placing.comment_ends.get(c) {
            Some(&(p, e)) if p == para && e >= start => e,
            Some(_) => doc.paragraph(para).map_or(start, |p| p.text().len()),
            None => start,
        };
        let _ = doc.add_comment(para, start, end, author, text);
    }
    for &(para, at, n) in &placing.notes {
        if let Some(text) = parts.notes.get(&n) {
            let _ = doc.add_note(para, at, text);
        }
    }
}

/// Seed for new ids: different on each open, so two copies of one file rarely clash.
fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64)
}
