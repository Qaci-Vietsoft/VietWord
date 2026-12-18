//! The first sheet of an .xlsx workbook, as rows of text.

use std::collections::{BTreeMap, HashMap};
use std::io::{Cursor, Read as _};

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::{List, ListError};

/// No part is read past this size (a zip bomb would otherwise fill memory).
const MAX_PART_BYTES: u64 = 64 * 1024 * 1024;

type Zip<'a> = zip::ZipArchive<Cursor<&'a [u8]>>;

fn bad(why: impl std::fmt::Display) -> ListError {
    ListError::Unreadable(why.to_string())
}

fn part(zip: &mut Zip<'_>, name: &str) -> Result<Option<String>, ListError> {
    let Ok(file) = zip.by_name(name) else {
        return Ok(None);
    };
    let mut text = String::new();
    file.take(MAX_PART_BYTES)
        .read_to_string(&mut text)
        .map_err(bad)?;
    Ok(Some(text))
}

/// An attribute by its name without a prefix (`r:id` and `id` alike).
fn attr(e: &BytesStart<'_>, local: &str) -> Option<String> {
    e.attributes().flatten().find_map(|a| {
        (a.key.local_name().as_ref() == local)
            .then(|| a.normalized_value(XmlVersion::Implicit1_0).ok())
            .flatten()
            .map(std::borrow::Cow::into_owned)
    })
}

fn text_of(event: &Event<'_>) -> Option<String> {
    match event {
        Event::Text(t) => Some(t.xml_content(XmlVersion::Implicit1_0).into_owned()),
        Event::CData(t) => Some(t.xml_content(XmlVersion::Implicit1_0).into_owned()),
        Event::GeneralRef(r) => {
            let c = if r.is_char_ref() {
                r.resolve_char_ref().ok().flatten()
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
            c.map(String::from)
        }
        _ => None,
    }
}

/// A part a relationship of the workbook points at, as a name in the package.
fn resolve(target: &str) -> String {
    match target.strip_prefix('/') {
        Some(abs) => abs.to_owned(),
        None => format!("xl/{target}"),
    }
}

/// The first sheet's part and the shared strings part.
fn parts(zip: &mut Zip<'_>) -> Result<(String, String), ListError> {
    let mut sheet = "xl/worksheets/sheet1.xml".to_owned();
    let mut strings = "xl/sharedStrings.xml".to_owned();
    let first = match part(zip, "xl/workbook.xml")? {
        Some(xml) => {
            let mut reader = Reader::from_str(&xml);
            let mut first = None;
            loop {
                match reader.read_event().map_err(bad)? {
                    Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == "sheet" => {
                        first = attr(&e, "id");
                        break;
                    }
                    Event::Eof => break,
                    _ => {}
                }
            }
            first
        }
        None => return Err(bad("không phải sổ tính .xlsx")),
    };
    if let Some(xml) = part(zip, "xl/_rels/workbook.xml.rels")? {
        let mut reader = Reader::from_str(&xml);
        loop {
            match reader.read_event().map_err(bad)? {
                Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == "Relationship" => {
                    let (id, kind, target) = (attr(&e, "Id"), attr(&e, "Type"), attr(&e, "Target"));
                    let Some(target) = target else { continue };
                    if id.is_some() && id == first {
                        sheet = resolve(&target);
                    } else if kind.is_some_and(|k| k.ends_with("/sharedStrings")) {
                        strings = resolve(&target);
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
    }
    Ok((sheet, strings))
}

/// The shared strings: each `si` is the text of its `t` elements, phonetic hints left out.
fn shared_strings(xml: &str) -> Result<Vec<String>, ListError> {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    let (mut in_t, mut in_phonetic) = (false, false);
    loop {
        let event = reader.read_event().map_err(bad)?;
        match &event {
            Event::Start(e) => match e.local_name().as_ref() {
                "si" => out.push(String::new()),
                "t" => in_t = true,
                "rPh" => in_phonetic = true,
                _ => {}
            },
            Event::End(e) => match e.local_name().as_ref() {
                "t" => in_t = false,
                "rPh" => in_phonetic = false,
                _ => {}
            },
            Event::Empty(e) if e.local_name().as_ref() == "si" => out.push(String::new()),
            Event::Eof => break,
            _ if in_t && !in_phonetic => {
                if let (Some(s), Some(last)) = (text_of(&event), out.last_mut()) {
                    last.push_str(&s);
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// The column of a cell reference such as "AB12", from 0.
fn column(reference: &str) -> Option<usize> {
    let letters: String = reference
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect();
    if letters.is_empty() || letters.len() > 3 {
        return None;
    }
    let n = letters.bytes().fold(0usize, |n, b| {
        n * 26 + usize::from(b.to_ascii_uppercase() - b'A') + 1
    });
    Some(n - 1)
}

/// A cell being read.
#[derive(Default)]
struct Cell {
    col: usize,
    kind: String,
    value: String,
}

fn cell_text(cell: Cell, strings: &[String]) -> String {
    match cell.kind.as_str() {
        "s" => cell
            .value
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|i| strings.get(i).cloned())
            .unwrap_or_default(),
        "e" => String::new(),
        _ => cell.value,
    }
}

pub(crate) fn read_xlsx(bytes: &[u8]) -> Result<List, ListError> {
    let mut zip =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| bad("không phải sổ tính .xlsx"))?;
    let (sheet, strings) = parts(&mut zip)?;
    let strings = match part(&mut zip, &strings)? {
        Some(xml) => shared_strings(&xml)?,
        None => Vec::new(),
    };
    let xml = part(&mut zip, &sheet)?.ok_or_else(|| bad("sổ tính không có trang tính"))?;
    let mut reader = Reader::from_str(&xml);
    let mut rows: BTreeMap<usize, HashMap<usize, String>> = BTreeMap::new();
    let mut row_no = 0usize;
    let mut next_col = 0usize;
    let mut cell: Option<Cell> = None;
    let mut in_value = false;
    loop {
        let event = reader.read_event().map_err(bad)?;
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                let empty = matches!(event, Event::Empty(_));
                match e.local_name().as_ref() {
                    "row" => {
                        row_no = attr(e, "r")
                            .and_then(|r| r.parse().ok())
                            .unwrap_or(row_no + 1);
                        next_col = 0;
                    }
                    "c" => {
                        let col = attr(e, "r").as_deref().and_then(column).unwrap_or(next_col);
                        next_col = col + 1;
                        let c = Cell {
                            col,
                            kind: attr(e, "t").unwrap_or_default(),
                            value: String::new(),
                        };
                        if !empty {
                            cell = Some(c);
                        }
                    }
                    "v" | "t" if !empty && cell.is_some() => in_value = true,
                    _ => {}
                }
            }
            Event::End(e) => match e.local_name().as_ref() {
                "v" | "t" => in_value = false,
                "c" => {
                    if let Some(c) = cell.take() {
                        let col = c.col;
                        let text = cell_text(c, &strings);
                        if !text.is_empty() {
                            rows.entry(row_no).or_default().insert(col, text);
                        }
                    }
                }
                _ => {}
            },
            Event::Eof => break,
            _ if in_value => {
                if let (Some(s), Some(c)) = (text_of(&event), cell.as_mut()) {
                    c.value.push_str(&s);
                }
            }
            _ => {}
        }
    }
    let width = rows
        .values()
        .flat_map(|r| r.keys())
        .max()
        .map_or(0, |m| m + 1);
    let grid = rows
        .into_values()
        .map(|mut r| {
            (0..width)
                .map(|c| r.remove(&c).unwrap_or_default())
                .collect()
        })
        .collect();
    crate::text::table(grid, None)
}
