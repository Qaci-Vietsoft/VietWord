//! VietWord .docx reader and writer (L2).
//!
//! Paragraph ids come from `w14:paraId`, so an id an agent saw survives a save and reopen
//! (WRD-F14.1). A taken or out-of-range id gets a new one and is reported in
//! [`Loaded::remapped`]. Read and written: paragraphs with their style and properties
//! (alignment, lists, indent, spacing, page breaks), character formatting and links, tables,
//! inline PNG and JPEG images, page size and margins, header and footer with page numbers,
//! tracked changes (text, formats, properties, new paragraphs), the "do AI tạo" label, comments, footnotes, the table of contents and captions.
//! Anything else is not kept yet: that comes with the pass-through work (task 2.1).
//!
//! Elements are matched by the prefixes Word writes (`w:`, `w14:`, `r:`, `wp:`, `a:`). A table
//! inside a table cell is read as paragraphs of that cell.

mod ai;
mod read;
mod write;

use std::collections::HashMap;
use std::io::{Cursor, Read};

use vw_doc::{BlockId, Document};

pub use write::{BUILTIN_STYLES, BuiltinStyle, DEFAULT_FONT, DEFAULT_SIZE_PT};

/// The main part of a .docx.
const DOCUMENT: &str = "word/document.xml";
const NUMBERING: &str = "word/numbering.xml";
const DOCUMENT_RELS: &str = "word/_rels/document.xml.rels";
/// No part is read past this size (a zip bomb would otherwise fill memory).
const MAX_PART_BYTES: u64 = 256 * 1024 * 1024;

/// A document read from a file.
#[derive(Debug)]
pub struct Loaded {
    pub doc: Document,
    /// Paragraphs whose id in the file was taken or out of range, by their new id.
    pub remapped: Vec<BlockId>,
    /// The list a mail merge document takes its rows from (`w:mailMerge` in the settings), as
    /// the file names it. Never opened here: the app asks first (WRD-SEC-08).
    pub merge_source: Option<String>,
}

/// Why a file could not be read or written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocxError {
    /// Not a zip, or no `word/document.xml`.
    NotDocx,
    /// A part is not well-formed XML.
    BadXml(String),
    /// Writing the zip failed.
    Write(String),
}

impl DocxError {
    pub fn code(&self) -> &'static str {
        match self {
            DocxError::NotDocx => "not_docx",
            DocxError::BadXml(_) => "bad_xml",
            DocxError::Write(_) => "write_failed",
        }
    }

    /// Message for the user, in Vietnamese.
    pub fn message_vi(&self) -> String {
        match self {
            DocxError::NotDocx => "Tệp này không phải tài liệu .docx.".into(),
            DocxError::BadXml(d) => format!("Tài liệu bị hỏng, không đọc được nội dung ({d})."),
            DocxError::Write(d) => format!("Không ghi được tệp ({d})."),
        }
    }
}

/// Reads a .docx file.
pub fn read(bytes: &[u8]) -> Result<Loaded, DocxError> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| DocxError::NotDocx)?;
    let document = part(&mut zip, DOCUMENT)?.ok_or(DocxError::NotDocx)?;
    let mut parts = read::Parts::default();
    if let Some(xml) = part(&mut zip, NUMBERING)? {
        parts.lists = read::numbering(&xml)?;
    }
    let rels = match part(&mut zip, DOCUMENT_RELS)? {
        Some(xml) => read::rels(&xml)?,
        None => Vec::new(),
    };
    let mut styles = None;
    let mut theme = None;
    let mut settings = None;
    for r in rels {
        let name = resolve(&r.target);
        match r.kind.as_str() {
            "styles" => styles = part(&mut zip, &name)?,
            "theme" => theme = part(&mut zip, &name)?,
            "settings" => settings = part(&mut zip, &name)?.map(|xml| (name, xml)),
            "hyperlink" => {
                parts.links.insert(r.id, r.target);
            }
            "image" => {
                if let Some(bytes) = part_bytes(&mut zip, &name)? {
                    parts.media.insert(r.id, bytes);
                }
            }
            "header" | "footer" => {
                if let Some(xml) = part(&mut zip, &name)? {
                    parts.headers.insert(r.id, read::header(&xml)?);
                }
            }
            "footnotes" => {
                if let Some(xml) = part(&mut zip, &name)? {
                    parts.notes = read::annotations(&xml, "w:footnote")?
                        .into_iter()
                        .map(|(id, (_, text))| (id, text))
                        .collect();
                }
            }
            "comments" => {
                if let Some(xml) = part(&mut zip, &name)? {
                    parts.comments = read::annotations(&xml, "w:comment")?;
                }
            }
            _ => {}
        }
    }
    // A damaged style part costs the body font, not the document.
    if let Some(xml) = styles
        && let Ok((base, ids)) = read::styles(&xml, theme.as_deref())
    {
        parts.base = base;
        parts.style_ids = ids;
    }
    let mut loaded = read::document(&document, &parts)?;
    // A damaged settings part costs the merge source, not the document.
    if let Some((name, xml)) = settings {
        let rels_name = match name.rsplit_once('/') {
            Some((dir, file)) => format!("{dir}/_rels/{file}.rels"),
            None => format!("_rels/{name}.rels"),
        };
        let rels = match part(&mut zip, &rels_name) {
            Ok(Some(x)) => read::rels(&x).unwrap_or_default(),
            _ => Vec::new(),
        };
        loaded.merge_source = read::merge_source(&xml, &rels).unwrap_or(None);
    }
    // A damaged property part costs the label, not the document.
    if let Ok(Some(xml)) = part(&mut zip, ai::PART)
        && let Ok(Some(ranges)) = read::custom_property(&xml, ai::RANGES)
    {
        ai::apply(&mut loaded.doc, &ranges);
    }
    Ok(loaded)
}

/// The part a relationship of the main part points at, as a name in the package.
fn resolve(target: &str) -> String {
    let joined = match target.strip_prefix('/') {
        Some(abs) => abs.to_owned(),
        None => format!("word/{target}"),
    };
    let mut out: Vec<&str> = Vec::new();
    for seg in joined.split('/') {
        match seg {
            ".." => {
                out.pop();
            }
            "." | "" => {}
            s => out.push(s),
        }
    }
    out.join("/")
}

/// What the writer cannot work out from the document alone.
#[derive(Debug, Clone, Default)]
pub struct WriteOptions {
    /// The page each heading starts on, as laid out on screen: written into the table of
    /// contents so it reads right before Word updates its fields.
    pub heading_pages: HashMap<BlockId, u32>,
}

/// Writes a .docx file Word can open.
pub fn write(doc: &Document) -> Result<Vec<u8>, DocxError> {
    write_with(doc, &WriteOptions::default())
}

/// [`write`], with page numbers for the table of contents.
pub fn write_with(doc: &Document, options: &WriteOptions) -> Result<Vec<u8>, DocxError> {
    write::package(doc, options)
}

/// A part's bytes, or None when the package has no such part.
fn part_bytes(
    zip: &mut zip::ZipArchive<Cursor<&[u8]>>,
    name: &str,
) -> Result<Option<Vec<u8>>, DocxError> {
    let Ok(file) = zip.by_name(name) else {
        return Ok(None);
    };
    let mut raw = Vec::new();
    file.take(MAX_PART_BYTES + 1)
        .read_to_end(&mut raw)
        .map_err(|e| DocxError::BadXml(e.to_string()))?;
    if raw.len() as u64 > MAX_PART_BYTES {
        return Err(DocxError::BadXml("phần nội dung quá lớn".into()));
    }
    Ok(Some(raw))
}

/// A part's text, or None when the package has no such part.
fn part(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<Option<String>, DocxError> {
    match part_bytes(zip, name)? {
        Some(raw) => String::from_utf8(raw)
            .map(Some)
            .map_err(|_| DocxError::BadXml("không phải UTF-8".into())),
        None => Ok(None),
    }
}
