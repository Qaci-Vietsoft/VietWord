//! VietWord .docx reader and writer (L2).
//!
//! Paragraph ids come from `w14:paraId`, so an id an agent saw survives a save and reopen
//! (WRD-F14.1). A taken or out-of-range id gets a new one and is reported in
//! [`Loaded::remapped`]. Anything this module does not model yet is not kept: that comes with
//! the pass-through work (task 2.1).

use vw_doc::{BlockId, Document};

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
    /// `word/document.xml` is not well-formed.
    BadXml(String),
    /// Writing the zip failed.
    Write(String),
}

impl DocxError {
    pub fn code(&self) -> &'static str {
        todo!()
    }

    pub fn message_vi(&self) -> String {
        todo!()
    }
}

/// Reads a .docx file.
pub fn read(_bytes: &[u8]) -> Result<Loaded, DocxError> {
    todo!()
}

/// Writes a .docx file Word can open.
pub fn write(_doc: &Document) -> Result<Vec<u8>, DocxError> {
    todo!()
}
