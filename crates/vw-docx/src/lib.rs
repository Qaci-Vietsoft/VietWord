//! VietWord .docx reader and writer (L2).
//!
//! Paragraph ids come from `w14:paraId`, so an id an agent saw survives a save and reopen
//! (WRD-F14.1). A taken or out-of-range id gets a new one and is reported in
//! [`Loaded::remapped`]. Anything this module does not model yet is not kept: that comes with
//! the pass-through work (task 2.1).
//!
//! Elements are matched by the prefixes Word writes (`w:`, `w14:`). Paragraphs inside tables
//! are read as body paragraphs until tables are modelled.

use std::io::{Cursor, Read, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};
use vw_doc::{BlockId, Document};
use zip::write::SimpleFileOptions;

/// The main part of a .docx.
const DOCUMENT: &str = "word/document.xml";
/// No part is read past this size (a zip bomb would otherwise fill memory).
const MAX_PART_BYTES: u64 = 256 * 1024 * 1024;
const NS_W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const NS_W14: &str = "http://schemas.microsoft.com/office/word/2010/wordml";
const NS_MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
const PACKAGE_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;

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
    let part = zip.by_name(DOCUMENT).map_err(|_| DocxError::NotDocx)?;
    let mut raw = Vec::new();
    part.take(MAX_PART_BYTES + 1)
        .read_to_end(&mut raw)
        .map_err(|e| DocxError::BadXml(e.to_string()))?;
    if raw.len() as u64 > MAX_PART_BYTES {
        return Err(DocxError::BadXml("phần nội dung quá lớn".into()));
    }
    let xml = String::from_utf8(raw).map_err(|_| DocxError::BadXml("không phải UTF-8".into()))?;
    parse_document(&xml)
}

/// A paragraph being read.
struct Pending {
    /// The `w14:paraId` in the file; 0 when it was there but not a hex number.
    id: Option<u32>,
    style: Option<String>,
    text: String,
}

fn parse_document(xml: &str) -> Result<Loaded, DocxError> {
    let bad = |e: quick_xml::Error| DocxError::BadXml(e.to_string());
    let mut reader = Reader::from_str(xml);
    let mut doc = Document::with_seed(seed());
    let mut remapped = Vec::new();
    let mut para: Option<Pending> = None;
    let mut in_text = false;
    loop {
        match reader.read_event().map_err(bad)? {
            Event::Start(e) => match e.name().as_ref() {
                "w:p" => para = Some(pending(&e)?),
                "w:t" => in_text = true,
                _ => {}
            },
            Event::Empty(e) => match (e.name().as_ref(), para.as_mut()) {
                ("w:p", _) => finish(&mut doc, &mut remapped, pending(&e)?),
                ("w:pStyle", Some(p)) => p.style = attr(&e, "w:val")?,
                ("w:tab", Some(p)) => p.text.push('\t'),
                ("w:br", Some(p)) => p.text.push('\n'),
                _ => {}
            },
            Event::End(e) => match e.name().as_ref() {
                "w:p" => {
                    if let Some(p) = para.take() {
                        finish(&mut doc, &mut remapped, p);
                    }
                }
                "w:t" => in_text = false,
                _ => {}
            },
            Event::Text(t) => {
                if let (true, Some(p)) = (in_text, para.as_mut()) {
                    p.text.push_str(&t.xml_content(XmlVersion::Implicit1_0));
                }
            }
            Event::CData(t) => {
                if let (true, Some(p)) = (in_text, para.as_mut()) {
                    p.text.push_str(&t.xml_content(XmlVersion::Implicit1_0));
                }
            }
            Event::GeneralRef(r) => {
                if let (true, Some(p)) = (in_text, para.as_mut()) {
                    let c = if r.is_char_ref() {
                        r.resolve_char_ref().map_err(bad)?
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
                    p.text.push(c);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if para.is_some() {
        return Err(DocxError::BadXml("đoạn văn chưa đóng".into()));
    }
    Ok(Loaded { doc, remapped })
}

fn attr(e: &BytesStart<'_>, name: &str) -> Result<Option<String>, DocxError> {
    let bad = |e: &dyn std::fmt::Display| DocxError::BadXml(e.to_string());
    match e.try_get_attribute(name).map_err(|e| bad(&e))? {
        Some(a) => Ok(Some(
            a.normalized_value(XmlVersion::Implicit1_0)
                .map_err(|e| bad(&e))?
                .into_owned(),
        )),
        None => Ok(None),
    }
}

fn pending(e: &BytesStart<'_>) -> Result<Pending, DocxError> {
    let id = attr(e, "w14:paraId")?.map(|hex| u32::from_str_radix(&hex, 16).unwrap_or(0));
    Ok(Pending {
        id,
        style: None,
        text: String::new(),
    })
}

fn finish(doc: &mut Document, remapped: &mut Vec<BlockId>, p: Pending) {
    match p.id {
        Some(id) => {
            let placed = doc.push_paragraph_with_id(&p.text, p.style.as_deref(), id);
            if placed.remapped {
                remapped.push(placed.id);
            }
        }
        None => {
            doc.push_paragraph(&p.text, p.style.as_deref());
        }
    }
}

/// Seed for new ids: different on each open, so two copies of one file rarely clash.
fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64)
}

/// Writes a .docx file Word can open.
pub fn write(doc: &Document) -> Result<Vec<u8>, DocxError> {
    let mut xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="{NS_W}" xmlns:w14="{NS_W14}" xmlns:mc="{NS_MC}" mc:Ignorable="w14"><w:body>"#
    );
    for p in doc.paragraphs() {
        xml.push_str(&format!(r#"<w:p w14:paraId="{}">"#, p.id()));
        if let Some(style) = p.style() {
            xml.push_str(&format!(
                r#"<w:pPr><w:pStyle w:val="{}"/></w:pPr>"#,
                escape(style)
            ));
        }
        if !p.text().is_empty() {
            xml.push_str("<w:r>");
            push_run_text(&mut xml, p.text());
            xml.push_str("</w:r>");
        }
        xml.push_str("</w:p>");
    }
    xml.push_str("</w:body></w:document>");

    let failed = |e: &dyn std::fmt::Display| DocxError::Write(e.to_string());
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", PACKAGE_RELS),
        (DOCUMENT, xml.as_str()),
    ] {
        zip.start_file(name, SimpleFileOptions::default())
            .map_err(|e| failed(&e))?;
        zip.write_all(data.as_bytes()).map_err(|e| failed(&e))?;
    }
    Ok(zip.finish().map_err(|e| failed(&e))?.into_inner())
}

/// Run content: text in `w:t` (spaces kept), tabs and line breaks as their own elements.
fn push_run_text(xml: &mut String, text: &str) {
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            xml.push_str("<w:br/>");
        }
        for (j, piece) in line.split('\t').enumerate() {
            if j > 0 {
                xml.push_str("<w:tab/>");
            }
            if !piece.is_empty() {
                xml.push_str(r#"<w:t xml:space="preserve">"#);
                xml.push_str(&escape(piece));
                xml.push_str("</w:t>");
            }
        }
    }
}

fn escape(s: &str) -> String {
    quick_xml::escape::escape(s).into_owned()
}
