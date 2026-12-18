//! Parsing `word/document.xml` and the parts it refers to: numbering, relationships, media,
//! headers and footers, footnotes and comments.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};
use std::sync::Arc;

use vw_doc::{
    Align, Base, BlockId, BorderLine, BorderPages, Document, FromTop, Image, ListKind, NumberPlace,
    PageBorder, ParaProps, Revision, RevisionKind, Run, TextFormat, VertAlign, Watermark, Wrap,
    sniff_image,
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

/// A VML colour: `#rrggbb`, `#rgb` or one of the sixteen named colours, maybe followed by a
/// palette index Word adds.
fn vml_color(s: &str) -> Option<[u8; 3]> {
    let s = s.split_whitespace().next()?.to_ascii_lowercase();
    if let Some(h) = s.strip_prefix('#') {
        return match h.len() {
            6 => hex(h),
            3 => {
                let d = |i: usize| u8::from_str_radix(h.get(i..=i)?, 16).ok().map(|v| v * 17);
                Some([d(0)?, d(1)?, d(2)?])
            }
            _ => None,
        };
    }
    Some(match s.as_str() {
        "black" => [0, 0, 0],
        "silver" => [0xC0, 0xC0, 0xC0],
        "gray" | "grey" => [0x80, 0x80, 0x80],
        "white" => [0xFF, 0xFF, 0xFF],
        "maroon" => [0x80, 0, 0],
        "red" => [0xFF, 0, 0],
        "purple" => [0x80, 0, 0x80],
        "fuchsia" => [0xFF, 0, 0xFF],
        "green" => [0, 0x80, 0],
        "lime" => [0, 0xFF, 0],
        "olive" => [0x80, 0x80, 0],
        "yellow" => [0xFF, 0xFF, 0],
        "navy" => [0, 0, 0x80],
        "blue" => [0, 0, 0xFF],
        "teal" => [0, 0x80, 0x80],
        "aqua" => [0, 0xFF, 0xFF],
        _ => return None,
    })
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
    pub watermark: Option<Watermark>,
}

pub(crate) fn header(xml: &str) -> Result<HeaderInfo, DocxError> {
    let mut reader = Reader::from_str(xml);
    let mut info = HeaderInfo::default();
    let mut lines: Vec<String> = Vec::new();
    let (mut line, mut jc, mut numbered) = (String::new(), Align::Left, false);
    let (mut in_text, mut in_instr, mut in_result) = (false, false, false);
    let mut instr = String::new();
    // A VML shape being read: whether it is turned, and its fill.
    let mut shape: Option<(bool, [u8; 3])> = None;
    loop {
        let event = reader.read_event().map_err(|e| bad(&e))?;
        match &event {
            Event::Start(e) | Event::Empty(e) => match e.name().as_ref() {
                "w:p" => {
                    (line, jc, numbered) = (String::new(), Align::Left, false);
                }
                "v:shape" => {
                    let style = attr(e, "style")?.unwrap_or_default();
                    let turned = style.split(';').any(|d| {
                        d.split_once(':').is_some_and(|(k, v)| {
                            k.trim() == "rotation"
                                && v.trim()
                                    .parse::<f32>()
                                    .is_ok_and(|r| r.rem_euclid(180.0) != 0.0)
                        })
                    });
                    let fill = attr(e, "fillcolor")?
                        .as_deref()
                        .and_then(vml_color)
                        .unwrap_or([0xC0, 0xC0, 0xC0]);
                    shape = Some((turned, fill));
                }
                // A text watermark is a text path with its words; the shape type's has none.
                "v:textpath" => {
                    if let (Some((diagonal, color)), Some(text)) = (shape, attr(e, "string")?)
                        && !text.trim().is_empty()
                        && info.watermark.is_none()
                    {
                        info.watermark = Some(Watermark {
                            text: text.trim().to_owned(),
                            diagonal,
                            color,
                        });
                    }
                }
                "w:jc" => jc = align_of(val(e)?.as_deref()),
                // Word's older page numbers sit in a frame aligned on the margin.
                "w:framePr" => {
                    if let Some(x) = attr(e, "w:xAlign")? {
                        jc = align_of(Some(&x));
                    }
                }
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
                "v:shape" => shape = None,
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
    /// Body font and size, from the style part.
    pub base: Base,
    /// Style ids the file uses for built-in styles, by the id VietWord knows them by.
    pub style_ids: HashMap<String, String>,
}

impl Parts {
    /// The id VietWord knows a style by: a file made by Word in another language may name
    /// "heading 1" something else than `Heading1`.
    fn style(&self, id: Option<String>) -> Option<String> {
        let id = id?;
        Some(self.style_ids.get(&id).cloned().unwrap_or(id))
    }
}

/// The id VietWord gives a built-in style, from the name Word stores for it.
fn builtin_id(name: &str) -> Option<String> {
    let name = name.trim().to_lowercase();
    let n = |prefix: &str| {
        name.strip_prefix(prefix)
            .and_then(|n| n.trim().parse::<u8>().ok())
            .filter(|n| (1..=9).contains(n))
    };
    if let Some(n) = n("heading") {
        return Some(format!("Heading{n}"));
    }
    if let Some(n) = n("toc") {
        return Some(format!("TOC{n}"));
    }
    Some(
        match name.as_str() {
            "normal" => "Normal",
            "title" => "Title",
            "subtitle" => "Subtitle",
            "caption" => "Caption",
            "list paragraph" => "ListParagraph",
            "footnote text" => "FootnoteText",
            _ => return None,
        }
        .to_owned(),
    )
}

/// The first typeface of `tag` (`a:minorFont`, `a:majorFont`) in a theme part.
fn theme_font(theme: &str, tag: &str) -> Option<String> {
    let block = theme.split(&format!("<{tag}>")).nth(1)?;
    let latin = block.split("<a:latin").nth(1)?;
    let face = latin.split("typeface=\"").nth(1)?.split('"').next()?;
    (!face.is_empty()).then(|| face.to_owned())
}

/// The body font and size the style part sets (document defaults, then the default paragraph
/// style), and the ids it gives built-in styles.
pub(crate) fn styles(
    xml: &str,
    theme: Option<&str>,
) -> Result<(Base, HashMap<String, String>), DocxError> {
    let mut reader = Reader::from_str(xml);
    let mut base = Base::default();
    let mut ids = HashMap::new();
    // Where the reader is: in the defaults, in the default paragraph style, or in another.
    let (mut in_defaults, mut in_default_style) = (false, false);
    let mut style_id: Option<String> = None;
    // In the first heading's style, whose colour is the headings' colour.
    let mut in_heading = false;
    let font_of = |e: &BytesStart<'_>| -> Result<Option<String>, DocxError> {
        if let Some(f) = attr(e, "w:ascii")?.or(attr(e, "w:hAnsi")?) {
            return Ok(Some(f));
        }
        let themed = attr(e, "w:asciiTheme")?.or(attr(e, "w:hAnsiTheme")?);
        Ok(match (themed.as_deref(), theme) {
            (Some(t), Some(theme)) if t.starts_with("major") => theme_font(theme, "a:majorFont"),
            (Some(_), Some(theme)) => theme_font(theme, "a:minorFont"),
            _ => None,
        })
    };
    loop {
        let event = reader.read_event().map_err(|e| bad(&e))?;
        match &event {
            Event::Start(e) | Event::Empty(e) => match e.name().as_ref() {
                "w:docDefaults" => in_defaults = true,
                "w:style" => {
                    let paragraph = attr(e, "w:type")?.as_deref() == Some("paragraph");
                    in_default_style = paragraph && attr(e, "w:default")?.as_deref() == Some("1");
                    style_id = attr(e, "w:styleId")?;
                    in_heading = paragraph && style_id.as_deref() == Some("Heading1");
                }
                "w:name" => {
                    if let (Some(id), Some(name)) = (style_id.as_ref(), val(e)?)
                        && let Some(known) = builtin_id(&name)
                    {
                        in_heading |= known == "Heading1";
                        if known != *id {
                            ids.insert(id.clone(), known);
                        }
                    }
                }
                "w:color" if in_heading => {
                    base.heading_color = val(e)?.as_deref().and_then(hex);
                }
                "w:rFonts" if in_heading => {
                    base.heading_font = font_of(e)?;
                }
                "w:rFonts" if in_defaults || in_default_style => {
                    if let Some(f) = font_of(e)? {
                        base.font = Some(f);
                    }
                }
                "w:sz" if in_defaults || in_default_style => {
                    if let Some(hp) = num_attr(e, "w:val")?.filter(|hp| *hp > 0) {
                        base.size_pt = Some(hp as f32 / 2.0);
                    }
                }
                _ => {}
            },
            Event::End(e) => match e.name().as_ref() {
                "w:docDefaults" => in_defaults = false,
                "w:style" => {
                    in_default_style = false;
                    in_heading = false;
                    style_id = None;
                }
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    Ok((base, ids))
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
    /// How the paragraph's picture is cropped, turned, described and placed.
    look: Option<Drawing>,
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

    /// The column a `MERGEFIELD` stands for: `MERGEFIELD HoTen` or `MERGEFIELD "Họ tên"`,
    /// switches after it left out.
    fn merge(&self) -> Option<String> {
        if first_word(&self.instr) != "MERGEFIELD" {
            return None;
        }
        let rest = self.instr.trim_start();
        let rest = rest.get("MERGEFIELD".len()..)?.trim_start();
        let name = match rest.strip_prefix('"') {
            Some(quoted) => quoted.split('"').next()?,
            None => rest.split_whitespace().next()?,
        };
        (!name.trim().is_empty()).then(|| name.trim().to_owned())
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
    rows: Vec<Vec<CellBuild>>,
}

/// A cell being read: its paragraphs, the grid columns it spans, and whether it carries on the
/// merged cell above it.
struct CellBuild {
    paras: Vec<Pending>,
    span: u16,
    down: bool,
}

/// The final section's properties.
#[derive(Default)]
struct Sect {
    size: Option<(i64, i64, bool)>,
    margins: [Option<i64>; 4],
    title_page: bool,
    header: Option<String>,
    footer: Option<String>,
    border: Option<PageBorder>,
    /// From `w:pgBorders`: the pages the border is on, and whether its space counts from the
    /// edge of the paper (otherwise from the text, which VietWord does not keep).
    border_pages: BorderPages,
    border_from_page: bool,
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
    /// The page colour (`w:background`).
    background: Option<[u8; 3]>,
    /// The change mark being read, by its element name.
    old: Option<(String, Old)>,
    /// Where the open run started, and its format before a tracked change.
    run_start: usize,
    run_old: Option<(String, TextFormat)>,
    /// The paragraphs and runs a text box interrupted: its paragraphs are read as paragraphs
    /// of their own, before the one it sits in.
    boxes: Vec<(Option<Pending>, Option<TextFormat>, usize)>,
    /// The drawing being read (`wp:inline` or `wp:anchor`).
    drawing: Option<Drawing>,
    /// Inside `wp:posOffset` of the horizontal (0) or vertical (1) position.
    pos_axis: Option<usize>,
    in_pos_offset: bool,
}

/// What a drawing says about its picture.
#[derive(Debug, Clone, Default)]
struct Drawing {
    blip: Option<String>,
    extent: Option<(i64, i64)>,
    behind: bool,
    wrap: Wrap,
    /// Offsets in EMU, and what they are measured from.
    offset: [i64; 2],
    from: [String; 2],
    crop: [f32; 4],
    rotation: u16,
    flip_h: bool,
    flip_v: bool,
    alt: String,
}

impl Drawing {
    /// Puts what was read on a picture. Offsets from the page or the margin are left for
    /// `place_floating`, which knows the margins.
    fn apply(&self, image: &mut Image) {
        image.crop = self.crop;
        image.rotation = self.rotation;
        image.flip_h = self.flip_h;
        image.flip_v = self.flip_v;
        image.alt.clone_from(&self.alt);
        image.wrap = self.wrap;
        image.offset = [
            self.offset[0] as f32 / EMU_PER_PT,
            self.offset[1] as f32 / EMU_PER_PT,
        ];
        image.from_top = match self.from[1].as_str() {
            "page" | "margin" | "topMargin" => FromTop::Page,
            _ => FromTop::Paragraph,
        };
    }
}

const EMU_PER_PT: f32 = 12_700.0;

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

    fn current_merge(&self) -> Option<String> {
        self.fields
            .iter()
            .rev()
            .filter(|f| f.result)
            .find_map(Field::merge)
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
    /// Pictures placed from the page's edge or a margin, with what they are measured from.
    floating: Vec<(BlockId, [String; 2])>,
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
    // Elements open inside an `mc:Fallback`: Word writes a shape twice, for itself and for old
    // readers, and the second copy is skipped.
    let mut fallback = 0usize;
    loop {
        let event = reader.read_event().map_err(|e| bad(&e))?;
        match &event {
            Event::Start(_) if fallback > 0 => fallback += 1,
            Event::End(_) if fallback > 0 => fallback -= 1,
            _ if fallback > 0 => {}
            Event::Start(e) if e.name().as_ref() == "mc:Fallback" => fallback = 1,
            Event::Start(e) => element(&mut at, e, true, &mut doc, &mut placing, parts)?,
            Event::Empty(e) => element(&mut at, e, false, &mut doc, &mut placing, parts)?,
            Event::End(e) => end(&mut at, e.name().as_ref(), &mut doc, &mut placing, parts),
            Event::Eof => break,
            _ if at.in_pos_offset => {
                if let (Some(axis), Some(text)) = (at.pos_axis, decoded(&event)?)
                    && let Some(d) = at.drawing.as_mut()
                {
                    d.offset[axis] = text.trim().parse().unwrap_or(0);
                }
            }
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
    if let Some(c) = at.background {
        let mut s = doc.settings().clone();
        s.design.page_color = Some(c);
        doc.set_settings(s);
    }
    place_floating(&mut doc, &placing.floating);
    Ok(Loaded {
        doc,
        remapped: placing.remapped,
        merge_source: None,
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
    if name == "w:background" {
        at.background = attr(e, "w:color")?.as_deref().and_then(hex);
        return Ok(());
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
        "w:txbxContent" if start => {
            at.boxes.push((at.para.take(), at.run.take(), at.run_start));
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
                row.push(CellBuild {
                    paras: Vec::new(),
                    span: 1,
                    down: false,
                });
            }
        }
        "w:gridSpan" | "w:vMerge" if at.depth == 1 && at.para.is_none() => {
            if let Some(cell) = at
                .tables
                .last_mut()
                .and_then(|t| t.rows.last_mut())
                .and_then(|r| r.last_mut())
            {
                if name == "w:gridSpan" {
                    cell.span = num_attr(e, "w:val")?
                        .and_then(|v| u16::try_from(v).ok())
                        .unwrap_or(1)
                        .clamp(1, 64);
                } else {
                    cell.down = val(e)?.as_deref() != Some("restart");
                }
            }
        }
        "w:sectPr" if start && at.para.is_none() => at.sect = Some(Sect::default()),
        "w:pPr" if start => at.in_ppr = true,
        "w:r" if start => {
            at.run_start = at.pos();
            at.run = Some(TextFormat {
                link: at.current_link(),
                merge: at.current_merge(),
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
        "wp:inline" | "wp:anchor" if start => {
            at.drawing = Some(Drawing {
                behind: attr(e, "behindDoc")?.as_deref() == Some("1"),
                wrap: if name == "wp:inline" {
                    Wrap::Inline
                } else {
                    Wrap::Front
                },
                ..Drawing::default()
            });
        }
        "wp:wrapSquare"
        | "wp:wrapTight"
        | "wp:wrapThrough"
        | "wp:wrapTopAndBottom"
        | "wp:wrapNone" => {
            if let Some(d) = at.drawing.as_mut() {
                d.wrap = match name {
                    "wp:wrapTopAndBottom" => Wrap::TopBottom,
                    "wp:wrapNone" if d.behind => Wrap::Behind,
                    "wp:wrapNone" => Wrap::Front,
                    _ => Wrap::Square,
                };
            }
        }
        "wp:positionH" | "wp:positionV" if start => {
            let axis = usize::from(name == "wp:positionV");
            at.pos_axis = Some(axis);
            if let Some(d) = at.drawing.as_mut() {
                d.from[axis] = attr(e, "relativeFrom")?.unwrap_or_default();
            }
        }
        "wp:posOffset" if start => at.in_pos_offset = true,
        "wp:docPr" => {
            if let Some(d) = at.drawing.as_mut() {
                d.alt = attr(e, "descr")?.unwrap_or_default();
            }
        }
        "wp:extent" => {
            if let (Some(d), Some(cx), Some(cy)) =
                (at.drawing.as_mut(), num_attr(e, "cx")?, num_attr(e, "cy")?)
            {
                d.extent.get_or_insert((cx, cy));
            }
        }
        "a:blip" => {
            if let (Some(d), Some(id)) = (at.drawing.as_mut(), attr(e, "r:embed")?) {
                d.blip.get_or_insert(id);
            }
        }
        "a:srcRect" => {
            if let Some(d) = at.drawing.as_mut() {
                for (k, side) in ["l", "t", "r", "b"].iter().enumerate() {
                    let v = num_attr(e, side)?.unwrap_or(0);
                    d.crop[k] = (v as f32 / 100_000.0).clamp(0.0, 0.9);
                }
            }
        }
        "a:xfrm" => {
            // The picture's own turn, after its fill; a shape's comes without a picture.
            if let Some(d) = at.drawing.as_mut().filter(|d| d.blip.is_some()) {
                let rot = num_attr(e, "rot")?.unwrap_or(0);
                // Turns are kept in quarter turns, the nearest one.
                let quarter = ((rot as f64 / 5_400_000.0).round() as i64).rem_euclid(4);
                d.rotation = u16::try_from(quarter * 90).unwrap_or_default();
                d.flip_h = attr(e, "flipH")?.as_deref() == Some("1");
                d.flip_v = attr(e, "flipV")?.as_deref() == Some("1");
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

/// Pictures measured from the page's left edge are measured from the text's edge instead, and
/// those measured from the top margin from the page's top edge.
fn place_floating(doc: &mut Document, floating: &[(BlockId, [String; 2])]) {
    let page = doc.settings().page.clone();
    let pt = |mm: f32| mm * 72.0 / 25.4;
    for (id, from) in floating {
        let Some(mut image) = doc.paragraph(*id).ok().and_then(|p| p.image().cloned()) else {
            continue;
        };
        if from[0] == "page" {
            image.offset[0] -= pt(page.left_mm);
        }
        if from[1] == "margin" {
            image.offset[1] += pt(page.top_mm);
        }
        let _ = doc.set_image(*id, Some(image));
    }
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
        "w:txbxContent" => {
            if let Some((para, run, start)) = at.boxes.pop() {
                (at.para, at.run, at.run_start) = (para, run, start);
            }
        }
        "w:pPr" => at.in_ppr = false,
        "wp:inline" | "wp:anchor" => {
            if let (Some(d), Some(p)) = (at.drawing.take(), at.para.as_mut())
                && d.blip.is_some()
                && p.image_rel.is_none()
            {
                p.image_rel.clone_from(&d.blip);
                p.extent = d.extent;
                p.look = Some(d);
            }
        }
        "wp:positionH" | "wp:positionV" => at.pos_axis = None,
        "wp:posOffset" => at.in_pos_offset = false,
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

/// A page border line from Word's name for it; the kinds VietWord has not, as the nearest.
fn border_line(val: &str) -> BorderLine {
    match val {
        "dotted" | "dotDash" | "dotDotDash" => BorderLine::Dotted,
        "dashed" | "dashSmallGap" | "dashDotStroked" => BorderLine::Dashed,
        "triple" => BorderLine::Triple,
        "wave" | "doubleWave" => BorderLine::Wave,
        v if v.starts_with("thickThin") => BorderLine::ThickThin,
        v if v.starts_with("thinThick") => BorderLine::ThinThick,
        v if v.starts_with("double") => BorderLine::Double,
        _ => BorderLine::Single,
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
        "w:pgBorders" => {
            s.border_pages = match attr(e, "w:display")?.as_deref() {
                Some("firstPage") => BorderPages::FirstOnly,
                Some("notFirstPage") => BorderPages::AllButFirst,
                _ => BorderPages::All,
            };
            s.border_from_page = attr(e, "w:offsetFrom")?.as_deref() == Some("page");
        }
        // The sides of a page border; VietWord keeps one line for all four, the first one met.
        "w:top" | "w:left" | "w:bottom" | "w:right" if s.border.is_none() => {
            let line = match attr(e, "w:val")?.as_deref() {
                None | Some("none" | "nil") => return Ok(()),
                Some(v) => border_line(v),
            };
            let eighths = num_attr(e, "w:sz")?.unwrap_or(4).clamp(2, 96);
            let space = num_attr(e, "w:space")?.filter(|_| s.border_from_page);
            s.border = Some(PageBorder {
                line,
                color: attr(e, "w:color")?
                    .as_deref()
                    .and_then(hex)
                    .unwrap_or([0, 0, 0]),
                width_pt: eighths as f32 / 8.0,
                shadow: attr(e, "w:shadow")?.is_some_and(|v| v == "1" || v == "true" || v == "on"),
                pages: s.border_pages,
                space_pt: space.map_or(24.0, |v| v.clamp(0, 31) as f32),
            });
        }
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
    settings.base = parts.base.clone();
    settings.design.watermark = header.and_then(|h| h.watermark.clone());
    settings.design.border = s.border;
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
            };
            let pt = |t: i64| (t as f32 / 20.0 * 10.0).round() / 10.0;
            if let Some(h) = num_attr(e, "w:hanging")?.filter(|h| *h > 0) {
                p.props.first_line_pt = Some(-pt(h));
            } else if let Some(f) = num_attr(e, "w:firstLine")? {
                p.props.first_line_pt = (f > 0).then(|| pt(f));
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
        cell.paras.push(p);
        return;
    }
    let mut p = p;
    p.style = parts.style(p.style.take());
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
    // A merged cell is followed by the cells it covers, empty, so every row fills the grid.
    let mut merges = Vec::new();
    let ids: Vec<Vec<Vec<Option<u32>>>> = t
        .rows
        .iter()
        .enumerate()
        .map(|(r, row)| {
            let mut out = Vec::new();
            for cell in row {
                let col = out.len();
                if cell.span > 1 || cell.down {
                    merges.push((r, col, cell.span, cell.down));
                }
                out.push(cell.paras.iter().map(|p| Some(p.id.unwrap_or(0))).collect());
                for _ in 1..cell.span {
                    out.push(Vec::new());
                }
            }
            out
        })
        .collect();
    let (table, placed) = doc.push_table_with_ids(&ids);
    for (r, c, span, down) in merges {
        if span > 1 {
            let _ = doc.merge_cells(table, r, c, span);
        }
        if down {
            let _ = doc.set_merged_down(table, r, c, true);
        }
    }
    let pending = t
        .rows
        .into_iter()
        .flatten()
        .flat_map(|c| c.paras.into_iter());
    for (spot, p) in placed.into_iter().zip(pending) {
        if spot.remapped && p.id.is_some() {
            placing.remapped.push(spot.id);
        }
        let mut p = p;
        p.style = parts.style(p.style.take());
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
    // A list's hanging indent belongs to the list, which lays out its own marker.
    if p.props.list.is_some() {
        p.props.first_line_pt = None;
    }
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
        old.style = parts.style(old.style.take());
        (old.props.list, old.props.indent) = list_and_indent(&old, parts);
        if old.props.list.is_some() {
            old.props.first_line_pt = None;
        }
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
            Some({
                let mut image = Image::new(Arc::from(bytes.as_slice()), kind, wpt, hpt);
                if let Some(look) = &p.look {
                    look.apply(&mut image);
                    if look.from[0] == "page" || look.from[1] == "margin" {
                        placing.floating.push((id, look.from.clone()));
                    }
                }
                image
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

/// The list a mail merge takes its rows from, as `settings.xml` names it: the data source
/// relationship's target, else the `Data Source` of the connection string. `rels` are the
/// settings part's relationships.
pub(crate) fn merge_source(settings: &str, rels: &[Rel]) -> Result<Option<String>, DocxError> {
    let mut reader = Reader::from_str(settings);
    let (mut in_merge, mut source, mut connect) = (false, None, None);
    loop {
        match reader.read_event().map_err(|e| bad(&e))? {
            Event::Start(e) if e.name().as_ref() == "w:mailMerge" => in_merge = true,
            Event::End(e) if e.name().as_ref() == "w:mailMerge" => in_merge = false,
            Event::Start(e) | Event::Empty(e) if in_merge => match e.name().as_ref() {
                "w:dataSource" => source = attr(&e, "r:id")?,
                "w:connectString" => connect = val(&e)?,
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    let by_rel = source
        .and_then(|id| rels.iter().find(|r| r.id == id))
        .map(|r| {
            let t = r.target.as_str();
            t.strip_prefix("file:///")
                .or_else(|| t.strip_prefix("file://"))
                .unwrap_or(t)
                .to_owned()
        });
    let by_connect = connect.and_then(|c| {
        c.split(';').find_map(|kv| {
            let (k, v) = kv.split_once('=')?;
            k.trim()
                .eq_ignore_ascii_case("Data Source")
                .then(|| v.trim().to_owned())
        })
    });
    Ok(by_rel.or(by_connect).filter(|s| !s.is_empty()))
}
