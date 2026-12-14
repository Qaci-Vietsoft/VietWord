//! The "do AI tạo" label in a file's custom properties (WRD-F12.1, PLT-LEG-20): one property a
//! person can read in any word processor, and one that says which text it is.
//!
//! The second lists, for each model, the paragraphs by id with character ranges:
//! `qwen2.5:7b|0000A010:0-12,0000A011:0-40;other|…`.

use std::fmt::Write as _;

use vw_doc::{BlockId, Document};

pub(crate) const PART: &str = "docProps/custom.xml";
pub(crate) const REL: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/custom-properties";
pub(crate) const CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.custom-properties+xml";
pub(crate) const RANGES: &str = "VietSoft.AI";
const READABLE: &str = "Nội dung do AI tạo";
const FMTID: &str = "{D5CDD505-2E9C-101B-9397-08002B2CF9AE}";

/// Stretches of text by the model that wrote them, models in order of appearance.
type Labels = Vec<(String, Vec<String>)>;

fn labels(doc: &Document) -> Labels {
    let mut all: Labels = Vec::new();
    for p in doc.paragraphs() {
        let chars = |byte: usize| p.text()[..byte].chars().count();
        let mut last: Option<(String, usize, usize)> = None;
        let mut close = |l: Option<(String, usize, usize)>| {
            if let Some((model, s, e)) = l {
                let range = format!("{}:{}-{}", p.id(), chars(s), chars(e));
                match all.iter_mut().find(|(m, _)| *m == model) {
                    Some((_, ranges)) => ranges.push(range),
                    None => all.push((model, vec![range])),
                }
            }
        };
        for (r, f) in p.spans() {
            match (&f.ai, &mut last) {
                // Cut only by a format: still one stretch.
                (Some(m), Some((model, _, e))) if m == model && *e == r.start => *e = r.end,
                (ai, _) => {
                    close(last.take());
                    last = ai.clone().map(|m| (m, r.start, r.end));
                }
            }
        }
        close(last);
    }
    all
}

/// The custom properties part, or None when no text is labelled.
pub(crate) fn part(doc: &Document) -> Option<String> {
    let all = labels(doc);
    if all.is_empty() {
        return None;
    }
    let models: Vec<&str> = all.iter().map(|(m, _)| m.as_str()).collect();
    let readable = format!("Có, bởi {}", models.join(", "));
    let ranges: Vec<String> = all
        .iter()
        .map(|(m, r)| format!("{}|{}", encode(m), r.join(",")))
        .collect();
    let mut x = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes">"#,
    );
    for (pid, (name, value)) in [(READABLE, readable), (RANGES, ranges.join(";"))]
        .into_iter()
        .enumerate()
    {
        // Property ids start at 2.
        let _ = write!(
            x,
            r#"<property fmtid="{FMTID}" pid="{}" name="{name}"><vt:lpwstr>{}</vt:lpwstr></property>"#,
            pid + 2,
            crate::write::escape(&value)
        );
    }
    x.push_str("</Properties>");
    Some(x)
}

/// Labels the text the property names. A range that no longer fits (the file was edited in
/// another program) is cut to the text there is.
pub(crate) fn apply(doc: &mut Document, value: &str) {
    for group in value.split(';') {
        let Some((model, ranges)) = group.split_once('|') else {
            continue;
        };
        let model = decode(model);
        for range in ranges.split(',') {
            let Some((id, start, end)) = parse_range(range) else {
                continue;
            };
            let Ok(p) = doc.paragraph(id) else {
                continue;
            };
            let text = p.text();
            let byte = |n: usize| text.char_indices().nth(n).map_or(text.len(), |(i, _)| i);
            let (s, e) = (byte(start), byte(end));
            if s < e {
                let _ = doc.format_text(id, s, e, |f| f.ai = Some(model.clone()));
            }
        }
    }
}

fn parse_range(s: &str) -> Option<(BlockId, usize, usize)> {
    let (id, range) = s.split_once(':')?;
    let (start, end) = range.split_once('-')?;
    Some((
        BlockId::parse_reference(&format!("p:{id}")).ok()?,
        start.parse().ok()?,
        end.parse().ok()?,
    ))
}

/// The characters the list itself uses, as `%XX`.
const RESERVED: [(char, &str); 3] = [('%', "%25"), ('|', "%7C"), (';', "%3B")];

fn encode(s: &str) -> String {
    RESERVED
        .iter()
        .fold(s.to_owned(), |s, (c, code)| s.replace(*c, code))
}

fn decode(s: &str) -> String {
    RESERVED
        .iter()
        .rev()
        .fold(s.to_owned(), |s, (c, code)| s.replace(code, &c.to_string()))
}
