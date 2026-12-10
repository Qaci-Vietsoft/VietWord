//! Writing a .docx package: content types, relationships, document, styles, numbering.

use std::fmt::Write as _;
use std::io::{Cursor, Write};

use vw_doc::{Align, Document, ListKind, ParaProps, TextFormat, VertAlign};
use zip::write::SimpleFileOptions;

use crate::{DOCUMENT, DocxError, NUMBERING};

const NS_W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const NS_W14: &str = "http://schemas.microsoft.com/office/word/2010/wordml";
const NS_MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
const STYLES: &str = "word/styles.xml";
const DOCUMENT_RELS: &str = "word/_rels/document.xml.rels";

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/><Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/></Types>"#;
const PACKAGE_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
const PART_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/></Relationships>"#;

/// Word's named highlight colours. Other colours are written as shading.
pub(crate) const HIGHLIGHTS: [(&str, [u8; 3]); 16] = [
    ("yellow", [0xFF, 0xFF, 0x00]),
    ("green", [0x00, 0xFF, 0x00]),
    ("cyan", [0x00, 0xFF, 0xFF]),
    ("magenta", [0xFF, 0x00, 0xFF]),
    ("blue", [0x00, 0x00, 0xFF]),
    ("red", [0xFF, 0x00, 0x00]),
    ("darkBlue", [0x00, 0x00, 0x80]),
    ("darkCyan", [0x00, 0x80, 0x80]),
    ("darkGreen", [0x00, 0x80, 0x00]),
    ("darkMagenta", [0x80, 0x00, 0x80]),
    ("darkRed", [0x80, 0x00, 0x00]),
    ("darkYellow", [0x80, 0x80, 0x00]),
    ("darkGray", [0x80, 0x80, 0x80]),
    ("lightGray", [0xC0, 0xC0, 0xC0]),
    ("black", [0x00, 0x00, 0x00]),
    ("white", [0xFF, 0xFF, 0xFF]),
];

/// A paragraph style VietWord writes and shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuiltinStyle {
    /// The style id in the file, such as `Heading1`.
    pub id: &'static str,
    /// The name Word knows it by.
    pub word_name: &'static str,
    /// The name shown in VietWord.
    pub name_vi: &'static str,
    pub size_pt: f32,
    pub bold: bool,
    pub italic: bool,
    /// Space before, in points.
    pub before_pt: f32,
    /// Outline level, for headings.
    pub outline: Option<u8>,
}

/// Document defaults: Times New Roman 13pt, the usual size for Vietnamese administrative and
/// student documents.
pub const DEFAULT_FONT: &str = "Times New Roman";
pub const DEFAULT_SIZE_PT: f32 = 13.0;

pub const BUILTIN_STYLES: [BuiltinStyle; 5] = [
    BuiltinStyle {
        id: "Normal",
        word_name: "Normal",
        name_vi: "Bình thường",
        size_pt: DEFAULT_SIZE_PT,
        bold: false,
        italic: false,
        before_pt: 0.0,
        outline: None,
    },
    BuiltinStyle {
        id: "Title",
        word_name: "Title",
        name_vi: "Tiêu đề tài liệu",
        size_pt: 24.0,
        bold: true,
        italic: false,
        before_pt: 0.0,
        outline: None,
    },
    BuiltinStyle {
        id: "Heading1",
        word_name: "heading 1",
        name_vi: "Đề mục 1",
        size_pt: 16.0,
        bold: true,
        italic: false,
        before_pt: 12.0,
        outline: Some(0),
    },
    BuiltinStyle {
        id: "Heading2",
        word_name: "heading 2",
        name_vi: "Đề mục 2",
        size_pt: 14.0,
        bold: true,
        italic: false,
        before_pt: 10.0,
        outline: Some(1),
    },
    BuiltinStyle {
        id: "Heading3",
        word_name: "heading 3",
        name_vi: "Đề mục 3",
        size_pt: 13.0,
        bold: true,
        italic: true,
        before_pt: 8.0,
        outline: Some(2),
    },
];

fn escape(s: &str) -> String {
    quick_xml::escape::escape(s).into_owned()
}

fn rgb(c: [u8; 3]) -> String {
    format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

pub(crate) fn package(doc: &Document) -> Result<Vec<u8>, DocxError> {
    let failed = |e: &dyn std::fmt::Display| DocxError::Write(e.to_string());
    let document = document(doc);
    let styles = styles();
    let numbering = numbering();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", PACKAGE_RELS),
        (DOCUMENT_RELS, PART_RELS),
        (DOCUMENT, document.as_str()),
        (STYLES, styles.as_str()),
        (NUMBERING, numbering.as_str()),
    ] {
        zip.start_file(name, SimpleFileOptions::default())
            .map_err(|e| failed(&e))?;
        zip.write_all(data.as_bytes()).map_err(|e| failed(&e))?;
    }
    Ok(zip.finish().map_err(|e| failed(&e))?.into_inner())
}

fn document(doc: &Document) -> String {
    let mut xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="{NS_W}" xmlns:w14="{NS_W14}" xmlns:mc="{NS_MC}" mc:Ignorable="w14"><w:body>"#
    );
    for p in doc.paragraphs() {
        let _ = write!(xml, r#"<w:p w14:paraId="{}">"#, p.id());
        let ppr = paragraph_props(p.style(), p.props());
        if !ppr.is_empty() {
            let _ = write!(xml, "<w:pPr>{ppr}</w:pPr>");
        }
        for (range, format) in p.spans() {
            xml.push_str("<w:r>");
            let rpr = run_props(format);
            if !rpr.is_empty() {
                let _ = write!(xml, "<w:rPr>{rpr}</w:rPr>");
            }
            push_run_text(&mut xml, &p.text()[range]);
            xml.push_str("</w:r>");
        }
        xml.push_str("</w:p>");
    }
    // A4, margins 2 cm top and bottom, 3 cm left, 2 cm right (Decree 30/2020).
    xml.push_str(r#"<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1134" w:right="1134" w:bottom="1134" w:left="1701" w:header="567" w:footer="567" w:gutter="0"/></w:sectPr></w:body></w:document>"#);
    xml
}

/// `w:pPr` children, in schema order.
fn paragraph_props(style: Option<&str>, p: &ParaProps) -> String {
    let mut x = String::new();
    if let Some(s) = style {
        let _ = write!(x, r#"<w:pStyle w:val="{}"/>"#, escape(s));
    }
    if let Some(list) = p.list {
        let num = match list {
            ListKind::Bullet => 1,
            ListKind::Number => 2,
        };
        let _ = write!(
            x,
            r#"<w:numPr><w:ilvl w:val="{}"/><w:numId w:val="{num}"/></w:numPr>"#,
            p.indent
        );
    }
    if let Some(ls) = p.line_spacing {
        let _ = write!(
            x,
            r#"<w:spacing w:line="{}" w:lineRule="auto"/>"#,
            (ls * 240.0).round() as u32
        );
    }
    if p.list.is_none() && p.indent > 0 {
        let _ = write!(x, r#"<w:ind w:left="{}"/>"#, u32::from(p.indent) * 720);
    }
    let jc = match p.align {
        Align::Left => None,
        Align::Center => Some("center"),
        Align::Right => Some("right"),
        Align::Justify => Some("both"),
    };
    if let Some(jc) = jc {
        let _ = write!(x, r#"<w:jc w:val="{jc}"/>"#);
    }
    x
}

/// `w:rPr` children, in schema order.
fn run_props(f: &TextFormat) -> String {
    let mut x = String::new();
    let toggle = |x: &mut String, tag: &str, v: Option<bool>| match v {
        Some(true) => {
            let _ = write!(x, "<w:{tag}/>");
        }
        Some(false) => {
            let _ = write!(x, r#"<w:{tag} w:val="0"/>"#);
        }
        None => {}
    };
    if let Some(font) = &f.font {
        let font = escape(font);
        let _ = write!(
            x,
            r#"<w:rFonts w:ascii="{font}" w:hAnsi="{font}" w:cs="{font}"/>"#
        );
    }
    toggle(&mut x, "b", f.bold);
    toggle(&mut x, "i", f.italic);
    toggle(&mut x, "strike", f.strike);
    if f.hidden {
        x.push_str("<w:vanish/>");
    }
    if let Some(c) = f.color {
        let _ = write!(x, r#"<w:color w:val="{}"/>"#, rgb(c));
    }
    if let Some(s) = f.size_pt {
        let half = (s * 2.0).round() as u32;
        let _ = write!(x, r#"<w:sz w:val="{half}"/><w:szCs w:val="{half}"/>"#);
    }
    let named = f
        .highlight
        .and_then(|h| HIGHLIGHTS.iter().find(|(_, c)| *c == h));
    if let Some((name, _)) = named {
        let _ = write!(x, r#"<w:highlight w:val="{name}"/>"#);
    }
    match f.underline {
        Some(true) => x.push_str(r#"<w:u w:val="single"/>"#),
        Some(false) => x.push_str(r#"<w:u w:val="none"/>"#),
        None => {}
    }
    if let (Some(h), None) = (f.highlight, named) {
        let _ = write!(
            x,
            r#"<w:shd w:val="clear" w:color="auto" w:fill="{}"/>"#,
            rgb(h)
        );
    }
    let vert = match f.vert {
        Some(VertAlign::Super) => Some("superscript"),
        Some(VertAlign::Sub) => Some("subscript"),
        Some(VertAlign::Baseline) => Some("baseline"),
        None => None,
    };
    if let Some(v) = vert {
        let _ = write!(x, r#"<w:vertAlign w:val="{v}"/>"#);
    }
    x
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

fn styles() -> String {
    let mut x = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="{NS_W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="{f}" w:hAnsi="{f}" w:eastAsia="{f}" w:cs="{f}"/><w:sz w:val="{s}"/><w:szCs w:val="{s}"/><w:lang w:val="vi-VN" w:eastAsia="en-US" w:bidi="ar-SA"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>"#,
        f = DEFAULT_FONT,
        s = (DEFAULT_SIZE_PT * 2.0) as u32
    );
    for s in BUILTIN_STYLES {
        let default = if s.id == "Normal" {
            r#" w:default="1""#
        } else {
            ""
        };
        let _ = write!(
            x,
            r#"<w:style w:type="paragraph"{default} w:styleId="{}"><w:name w:val="{}"/>"#,
            s.id, s.word_name
        );
        if s.id != "Normal" {
            x.push_str(r#"<w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/>"#);
            let _ = write!(
                x,
                r#"<w:spacing w:before="{}" w:after="120"/>"#,
                (s.before_pt * 20.0) as u32
            );
            if let Some(level) = s.outline {
                let _ = write!(x, r#"<w:outlineLvl w:val="{level}"/>"#);
            }
            x.push_str("</w:pPr><w:rPr>");
            if s.bold {
                x.push_str("<w:b/>");
            }
            if s.italic {
                x.push_str("<w:i/>");
            }
            let half = (s.size_pt * 2.0) as u32;
            let _ = write!(
                x,
                r#"<w:sz w:val="{half}"/><w:szCs w:val="{half}"/></w:rPr>"#
            );
        } else {
            x.push_str("<w:qFormat/>");
        }
        x.push_str("</w:style>");
    }
    x.push_str("</w:styles>");
    x
}

fn numbering() -> String {
    let mut x = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:numbering xmlns:w="{NS_W}">"#
    );
    let bullets = ["•", "◦", "▪"];
    for (abs, bullet) in [(0, true), (1, false)] {
        let _ = write!(
            x,
            r#"<w:abstractNum w:abstractNumId="{abs}"><w:multiLevelType w:val="hybridMultilevel"/>"#
        );
        for level in 0u32..9 {
            let (fmt, text) = if bullet {
                ("bullet", bullets[level as usize % 3].to_owned())
            } else {
                ("decimal", format!("%{}.", level + 1))
            };
            let _ = write!(
                x,
                r#"<w:lvl w:ilvl="{level}"><w:start w:val="1"/><w:numFmt w:val="{fmt}"/><w:lvlText w:val="{text}"/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="{}" w:hanging="360"/></w:pPr></w:lvl>"#,
                720 * (level + 1)
            );
        }
        x.push_str("</w:abstractNum>");
    }
    x.push_str(r#"<w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num></w:numbering>"#);
    x
}
