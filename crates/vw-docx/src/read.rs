//! Parsing `word/document.xml` and `word/numbering.xml`.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};
use vw_doc::{Align, Document, ListKind, ParaProps, TextFormat, VertAlign};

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

/// A paragraph being read.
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
}

/// Where in the XML the reader is.
#[derive(Default)]
struct At {
    para: Option<Pending>,
    in_ppr: bool,
    run: Option<TextFormat>,
    in_rpr: bool,
    in_text: bool,
}

impl At {
    fn push_text(&mut self, s: &str) {
        if let (Some(p), Some(f)) = (self.para.as_mut(), self.run.as_ref()) {
            p.runs.push((s.to_owned(), f.clone()));
        }
    }
}

pub(crate) fn document(xml: &str, lists: &HashMap<u32, ListKind>) -> Result<Loaded, DocxError> {
    let mut reader = Reader::from_str(xml);
    let mut doc = Document::with_seed(seed());
    let mut remapped = Vec::new();
    let mut at = At::default();
    loop {
        match reader.read_event().map_err(|e| bad(&e))? {
            Event::Start(e) => element(&mut at, &e, true, &mut doc, &mut remapped, lists)?,
            Event::Empty(e) => element(&mut at, &e, false, &mut doc, &mut remapped, lists)?,
            Event::End(e) => match e.name().as_ref() {
                "w:p" => {
                    if let Some(p) = at.para.take() {
                        finish(&mut doc, &mut remapped, p, lists);
                    }
                }
                "w:pPr" => at.in_ppr = false,
                "w:r" => at.run = None,
                "w:rPr" => at.in_rpr = false,
                "w:t" => at.in_text = false,
                _ => {}
            },
            Event::Text(t) if at.in_text => at.push_text(&t.xml_content(XmlVersion::Implicit1_0)),
            Event::CData(t) if at.in_text => at.push_text(&t.xml_content(XmlVersion::Implicit1_0)),
            Event::GeneralRef(r) if at.in_text => {
                let c = if r.is_char_ref() {
                    r.resolve_char_ref().map_err(|e| bad(&e))?
                } else {
                    match &*r {
                        "amp" => Some('&'),
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "quot" => Some('"'),
                        "apos" => Some('\''),
                        _ => None,
                    }
                };
                let c = c.ok_or_else(|| DocxError::BadXml("tham chiếu ký tự lạ".into()))?;
                at.push_text(c.encode_utf8(&mut [0; 4]));
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if at.para.is_some() {
        return Err(DocxError::BadXml("đoạn văn chưa đóng".into()));
    }
    Ok(Loaded { doc, remapped })
}

fn element(
    at: &mut At,
    e: &BytesStart<'_>,
    start: bool,
    doc: &mut Document,
    remapped: &mut Vec<vw_doc::BlockId>,
    lists: &HashMap<u32, ListKind>,
) -> Result<(), DocxError> {
    let name = e.name();
    let name = name.as_ref();
    match name {
        "w:p" => {
            let p = Pending {
                id: attr(e, "w14:paraId")?.map(|h| u32::from_str_radix(&h, 16).unwrap_or(0)),
                ..Pending::default()
            };
            if start {
                at.para = Some(p);
            } else {
                finish(doc, remapped, p, lists);
            }
            return Ok(());
        }
        "w:pPr" if start => at.in_ppr = true,
        "w:r" if start => at.run = Some(TextFormat::default()),
        "w:rPr" if start => at.in_rpr = true,
        "w:t" if start => at.in_text = true,
        "w:tab" if at.run.is_some() && !at.in_rpr => at.push_text("\t"),
        "w:br" if at.run.is_some() => at.push_text("\n"),
        _ => {}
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

fn para_property(name: &str, e: &BytesStart<'_>, p: &mut Pending) -> Result<(), DocxError> {
    match name {
        "w:pStyle" => p.style = val(e)?,
        "w:jc" => {
            p.props.align = match val(e)?.as_deref() {
                Some("center") => Align::Center,
                Some("right" | "end") => Align::Right,
                Some("both" | "distribute") => Align::Justify,
                _ => Align::Left,
            }
        }
        "w:spacing" => {
            let rule = attr(e, "w:lineRule")?;
            let line = num_attr(e, "w:line")?;
            if let (None | Some("auto"), Some(line)) = (rule.as_deref(), line) {
                p.props.line_spacing = Some((line as f32 / 240.0 * 100.0).round() / 100.0);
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

fn finish(
    doc: &mut Document,
    remapped: &mut Vec<vw_doc::BlockId>,
    mut p: Pending,
    lists: &HashMap<u32, ListKind>,
) {
    let style = p.style.as_deref();
    let id = match p.id {
        Some(raw) => {
            let placed = doc.push_paragraph_with_id("", style, raw);
            if placed.remapped {
                remapped.push(placed.id);
            }
            placed.id
        }
        None => doc.push_paragraph("", style),
    };
    for (text, format) in p.runs.drain(..) {
        // The id was just placed, so these cannot fail.
        let _ = doc.append_run(id, &text, format);
    }
    match p.num_id.filter(|n| *n != 0) {
        Some(n) => {
            p.props.list = Some(lists.get(&n).copied().unwrap_or(ListKind::Bullet));
            p.props.indent = p.level;
        }
        None => {
            let levels = p.indent_twips.unwrap_or(0).max(0) as f32 / 720.0;
            p.props.indent = (levels.round() as u8).min(8);
        }
    }
    let _ = doc.set_props(id, p.props);
}

/// Seed for new ids: different on each open, so two copies of one file rarely clash.
fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64)
}
