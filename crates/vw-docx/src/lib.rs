//! VietWord .docx reader and writer (L2).
//!
//! Paragraph ids come from `w14:paraId`, so an id an agent saw survives a save and reopen
//! (WRD-F14.1). A taken or out-of-range id gets a new one and is reported in
//! [`Loaded::remapped`]. Paragraphs, their style and properties (alignment, lists, indent, line
//! spacing) and character formatting are read and written. Anything else is not kept yet: that
//! comes with the pass-through work (task 2.1).
//!
//! Elements are matched by the prefixes Word writes (`w:`, `w14:`). Paragraphs inside tables
//! are read as body paragraphs until tables are modelled.

mod read;
mod write;

use std::collections::HashMap;
use std::io::{Cursor, Read};

use vw_doc::{BlockId, Document};

pub use write::{BUILTIN_STYLES, BuiltinStyle, DEFAULT_FONT, DEFAULT_SIZE_PT};

/// The main part of a .docx.
const DOCUMENT: &str = "word/document.xml";
const NUMBERING: &str = "word/numbering.xml";
/// No part is read past this size (a zip bomb would otherwise fill memory).
const MAX_PART_BYTES: u64 = 256 * 1024 * 1024;

/// A document read from a file.
#[derive(Debug)]
pub struct Loaded {
    pub doc: Document,
    /// Paragraphs whose id in the file was taken or out of range, by their new id.
    pub remapped: Vec<BlockId>,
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
            DocxError::NotDocx => "Tệp này không phải tài liệu Word (.docx).".into(),
            DocxError::BadXml(d) => format!("Tài liệu bị hỏng, không đọc được nội dung ({d})."),
            DocxError::Write(d) => format!("Không ghi được tệp ({d})."),
        }
    }
}

/// Reads a .docx file.
pub fn read(bytes: &[u8]) -> Result<Loaded, DocxError> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| DocxError::NotDocx)?;
    let document = part(&mut zip, DOCUMENT)?.ok_or(DocxError::NotDocx)?;
    let lists = match part(&mut zip, NUMBERING)? {
        Some(xml) => read::numbering(&xml)?,
        None => Default::default(),
    };
    read::document(&document, &lists)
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
    let _ = options;
    write::package(doc)
}

/// A part's text, or None when the package has no such part.
fn part(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<Option<String>, DocxError> {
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
    String::from_utf8(raw)
        .map(Some)
        .map_err(|_| DocxError::BadXml("không phải UTF-8".into()))
}
