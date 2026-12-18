//! Writing a .docx package: content types, relationships, document, styles, numbering.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{Cursor, Write};
use std::sync::Arc;

use vw_doc::{
    Align, Block, BlockId, BorderLine, BorderPages, Comment, Document, Footnote, FromTop, Image,
    ImageKind, ListKind, NumberPlace, ParaProps, Paragraph, RevisionKind, Table, TextFormat,
    VertAlign, Watermark, Wrap,
};
use zip::write::SimpleFileOptions;

use crate::{DOCUMENT, DocxError, NUMBERING, WriteOptions, ai};

const NS_W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const NS_W14: &str = "http://schemas.microsoft.com/office/word/2010/wordml";
const NS_MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const NS_PIC: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
const STYLES: &str = "word/styles.xml";
const SETTINGS: &str = "word/settings.xml";
const DOCUMENT_RELS: &str = "word/_rels/document.xml.rels";

const PACKAGE_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;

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

pub const BUILTIN_STYLES: [BuiltinStyle; 9] = [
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
    BuiltinStyle {
        id: "Subtitle",
        word_name: "Subtitle",
        name_vi: "Tiêu đề phụ",
        size_pt: 15.0,
        bold: false,
        italic: false,
        before_pt: 0.0,
        outline: None,
    },
    BuiltinStyle {
        id: "Heading4",
        word_name: "heading 4",
        name_vi: "Đề mục 4",
        size_pt: 13.0,
        bold: true,
        italic: false,
        before_pt: 6.0,
        outline: Some(3),
    },
    BuiltinStyle {
        id: "Heading5",
        word_name: "heading 5",
        name_vi: "Đề mục 5",
        size_pt: 13.0,
        bold: false,
        italic: true,
        before_pt: 6.0,
        outline: Some(4),
    },
    BuiltinStyle {
        id: "Heading6",
        word_name: "heading 6",
        name_vi: "Đề mục 6",
        size_pt: 13.0,
        bold: false,
        italic: false,
        before_pt: 6.0,
        outline: Some(5),
    },
];

pub(crate) fn escape(s: &str) -> String {
    quick_xml::escape::escape(s).into_owned()
}

fn rgb(c: [u8; 3]) -> String {
    format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// Twentieths of a point per millimetre.
const TWIPS_PER_MM: f32 = 1440.0 / 25.4;
/// DrawingML units per point.
const EMU_PER_PT: f32 = 12_700.0;

fn twips(mm: f32) -> i64 {
    (mm * TWIPS_PER_MM).round() as i64
}

/// The width of the text area, in twips.
fn text_width_twips(doc: &Document) -> i64 {
    let p = &doc.settings().page;
    twips(p.width_mm - p.left_mm - p.right_mm).max(720)
}

/// The bookmark a table of contents entry points at.
fn toc_bookmark(heading: BlockId) -> String {
    format!("_Toc{heading}")
}

/// Whether a paragraph is an entry of a table of contents.
fn is_entry(p: &Paragraph) -> bool {
    p.props().toc.is_some()
}

/// One relationship of the main part.
struct Rel {
    id: String,
    kind: &'static str,
    target: String,
    external: bool,
}

/// The state of one write: relationships, media and counters.
struct Out<'a> {
    doc: &'a Document,
    options: &'a WriteOptions,
    rels: Vec<Rel>,
    media: Vec<(String, Arc<[u8]>)>,
    links: HashMap<String, String>,
    /// Headings an entry of the table of contents points at.
    toc_targets: HashSet<BlockId>,
    /// Footnote id in the file, by the note's id in the document.
    note_ids: HashMap<u32, usize>,
    /// Comment id in the file, by the comment's id in the document.
    comment_ids: HashMap<u32, usize>,
    captions: HashMap<String, u32>,
    next_mark: u32,
    next_drawing: u32,
    /// Entries of the table of contents still to write, in reading order (to open and close
    /// the field around them).
    entry_flags: HashMap<BlockId, (bool, bool)>,
}

const REL_BASE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

impl<'a> Out<'a> {
    fn new(doc: &'a Document, options: &'a WriteOptions) -> Self {
        let order: Vec<&Paragraph> = doc.paragraphs().collect();
        let mut entry_flags = HashMap::new();
        for (i, p) in order.iter().enumerate() {
            if is_entry(p) {
                let first = i == 0 || !is_entry(order[i - 1]);
                let last = i + 1 == order.len() || !is_entry(order[i + 1]);
                entry_flags.insert(p.id(), (first, last));
            }
        }
        Out {
            doc,
            options,
            rels: Vec::new(),
            media: Vec::new(),
            links: HashMap::new(),
            toc_targets: order.iter().filter_map(|p| p.props().toc).collect(),
            note_ids: doc
                .notes_in_order()
                .iter()
                .enumerate()
                .map(|(i, n)| (n.id, i + 1))
                .collect(),
            comment_ids: doc
                .comments()
                .iter()
                .enumerate()
                .map(|(i, c)| (c.id, i))
                .collect(),
            captions: HashMap::new(),
            next_mark: 1,
            next_drawing: 1,
            entry_flags,
        }
    }

    fn rel(&mut self, kind: &'static str, target: String, external: bool) -> String {
        let id = format!("rId{}", self.rels.len() + 1);
        self.rels.push(Rel {
            id: id.clone(),
            kind,
            target,
            external,
        });
        id
    }

    fn mark(&mut self) -> u32 {
        self.next_mark += 1;
        self.next_mark
    }

    fn link(&mut self, url: &str) -> String {
        if let Some(id) = self.links.get(url) {
            return id.clone();
        }
        let id = self.rel("hyperlink", url.to_owned(), true);
        self.links.insert(url.to_owned(), id.clone());
        id
    }

    fn document(&mut self) -> String {
        let mut xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="{NS_W}" xmlns:w14="{NS_W14}" xmlns:mc="{NS_MC}" xmlns:r="{NS_R}" xmlns:wp="{NS_WP}" xmlns:a="{NS_A}" xmlns:pic="{NS_PIC}" mc:Ignorable="w14">"#
        );
        let doc = self.doc;
        if let Some(c) = doc.settings().design.page_color {
            let _ = write!(xml, r#"<w:background w:color="{}"/>"#, rgb(c));
        }
        xml.push_str("<w:body>");
        for b in doc.blocks() {
            match b {
                Block::Para(p) => self.paragraph(&mut xml, p),
                Block::Table(t) => self.table(&mut xml, t),
            }
        }
        self.section(&mut xml);
        xml.push_str("</w:body></w:document>");
        xml
    }

    fn table(&mut self, xml: &mut String, t: &Table) {
        let cols = t.cols().max(1);
        let w = text_width_twips(self.doc) / cols as i64;
        xml.push_str(r#"<w:tbl><w:tblPr><w:tblW w:w="0" w:type="auto"/><w:tblBorders>"#);
        for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
            let _ = write!(
                xml,
                r#"<w:{side} w:val="single" w:sz="4" w:space="0" w:color="auto"/>"#
            );
        }
        xml.push_str(r#"</w:tblBorders><w:tblLook w:val="04A0" w:firstRow="1" w:lastRow="0" w:firstColumn="1" w:lastColumn="0" w:noHBand="0" w:noVBand="1"/></w:tblPr><w:tblGrid>"#);
        for _ in 0..cols {
            let _ = write!(xml, r#"<w:gridCol w:w="{w}"/>"#);
        }
        xml.push_str("</w:tblGrid>");
        let rows = t.rows();
        for (r, row) in rows.iter().enumerate() {
            xml.push_str("<w:tr>");
            for (c, cell) in row.iter().enumerate() {
                if cell.span() == 0 {
                    continue;
                }
                let span = i64::from(cell.span());
                let _ = write!(
                    xml,
                    r#"<w:tc><w:tcPr><w:tcW w:w="{}" w:type="dxa"/>"#,
                    w * span
                );
                if span > 1 {
                    let _ = write!(xml, r#"<w:gridSpan w:val="{span}"/>"#);
                }
                let below = rows
                    .get(r + 1)
                    .and_then(|next| next.get(c))
                    .is_some_and(vw_doc::Cell::merged_down);
                if cell.merged_down() {
                    xml.push_str("<w:vMerge/>");
                } else if below {
                    xml.push_str(r#"<w:vMerge w:val="restart"/>"#);
                }
                xml.push_str("</w:tcPr>");
                for p in cell.paragraphs() {
                    self.paragraph(xml, p);
                }
                xml.push_str("</w:tc>");
            }
            xml.push_str("</w:tr>");
        }
        xml.push_str("</w:tbl>");
    }

    fn paragraph(&mut self, xml: &mut String, p: &Paragraph) {
        let _ = write!(xml, r#"<w:p w14:paraId="{}">"#, p.id());
        let mut ppr = paragraph_props(p.style(), p.props());
        self.paragraph_changes(&mut ppr, p);
        if !ppr.is_empty() {
            let _ = write!(xml, "<w:pPr>{ppr}</w:pPr>");
        }
        let bookmark = self.toc_targets.contains(&p.id()).then(|| self.mark());
        if let Some(b) = bookmark {
            let _ = write!(
                xml,
                r#"<w:bookmarkStart w:id="{b}" w:name="{}"/>"#,
                toc_bookmark(p.id())
            );
        }
        let (first_entry, last_entry) = self.entry_flags.get(&p.id()).copied().unwrap_or_default();
        if first_entry {
            field_start(xml, r#"TOC \o "1-3" \h \z \u"#);
        }
        if let Some(label) = &p.props().caption {
            let n = self.captions.entry(label.clone()).or_insert(0);
            *n += 1;
            let n = *n;
            push_plain(xml, &format!("{label} "));
            field_start(xml, &format!(r"SEQ {} \* ARABIC", label.replace(' ', "_")));
            push_plain(xml, &n.to_string());
            field_end(xml);
            push_plain(xml, ". ");
        }
        if let Some(image) = p.image() {
            self.drawing(xml, image);
        }
        self.runs(xml, p);
        if let Some(heading) = p.props().toc {
            xml.push_str("<w:r><w:tab/></w:r>");
            field_start(xml, &format!(r"PAGEREF {} \h", toc_bookmark(heading)));
            if let Some(page) = self.options.heading_pages.get(&heading) {
                push_plain(xml, &page.to_string());
            }
            field_end(xml);
        }
        if last_entry {
            field_end(xml);
        }
        if let Some(b) = bookmark {
            let _ = write!(xml, r#"<w:bookmarkEnd w:id="{b}"/>"#);
        }
        xml.push_str("</w:p>");
    }

    /// The marks of a tracked new paragraph and of tracked properties, the last children of
    /// `w:pPr`. Word keeps one property change for style and properties together.
    fn paragraph_changes(&mut self, ppr: &mut String, p: &Paragraph) {
        let (mut style, mut props) = (p.style(), p.props());
        let mut changed: Option<&str> = None;
        for r in p.revisions().iter().rev() {
            match &r.kind {
                RevisionKind::Created => {
                    let mark = self.mark();
                    let _ = write!(
                        ppr,
                        r#"<w:rPr><w:ins w:id="{mark}" w:author="{}"/></w:rPr>"#,
                        escape(&r.author)
                    );
                }
                RevisionKind::Style { old } => {
                    style = old.as_deref();
                    changed.get_or_insert(&r.author);
                }
                RevisionKind::Props { old } => {
                    props = old;
                    changed.get_or_insert(&r.author);
                }
                _ => {}
            }
        }
        if let Some(author) = changed {
            let mark = self.mark();
            let _ = write!(
                ppr,
                r#"<w:pPrChange w:id="{mark}" w:author="{}"><w:pPr>{}</w:pPr></w:pPrChange>"#,
                escape(author),
                paragraph_props(style, props)
            );
        }
    }

    /// The text of a paragraph, cut where format, tracked changes, comments or footnotes
    /// start or end.
    fn runs(&mut self, xml: &mut String, p: &Paragraph) {
        let doc = self.doc;
        let len = p.text().len();
        let spans = p.spans();
        let comments: Vec<&Comment> = doc.comments().iter().filter(|c| c.para == p.id()).collect();
        let notes: Vec<&Footnote> = doc.notes().iter().filter(|n| n.para == p.id()).collect();
        let mut points: Vec<usize> = vec![0, len];
        points.extend(spans.iter().flat_map(|(r, _)| [r.start, r.end]));
        points.extend(
            p.revisions()
                .iter()
                .filter_map(|r| r.kind.range())
                .flat_map(|r| [r.start, r.end]),
        );
        // Where the format before a tracked change changed.
        let olds: Vec<(usize, &TextFormat, &str)> = p
            .revisions()
            .iter()
            .filter_map(|r| match &r.kind {
                RevisionKind::Format { start, old, .. } => Some((*start, old, r.author.as_str())),
                _ => None,
            })
            .flat_map(|(start, old, author)| {
                let mut at = start;
                old.iter().map(move |run| {
                    at += run.len;
                    (at, &run.format, author)
                })
            })
            .collect();
        points.extend(olds.iter().map(|(end, ..)| *end));
        points.extend(comments.iter().flat_map(|c| [c.start, c.end]));
        points.extend(notes.iter().map(|n| n.at));
        points.retain(|x| *x <= len && p.text().is_char_boundary(*x));
        points.sort_unstable();
        points.dedup();
        for (k, &x) in points.iter().enumerate() {
            for n in notes.iter().filter(|n| n.at == x) {
                if let Some(id) = self.note_ids.get(&n.id) {
                    let _ = write!(
                        xml,
                        r#"<w:r><w:rPr><w:rStyle w:val="FootnoteReference"/><w:vertAlign w:val="superscript"/></w:rPr><w:footnoteReference w:id="{id}"/></w:r>"#
                    );
                }
            }
            for c in comments.iter().filter(|c| c.end == x) {
                if let Some(id) = self.comment_ids.get(&c.id) {
                    let _ = write!(
                        xml,
                        r#"<w:commentRangeEnd w:id="{id}"/><w:r><w:rPr><w:rStyle w:val="CommentReference"/></w:rPr><w:commentReference w:id="{id}"/></w:r>"#
                    );
                }
            }
            for c in comments.iter().filter(|c| c.start == x) {
                if let Some(id) = self.comment_ids.get(&c.id) {
                    let _ = write!(xml, r#"<w:commentRangeStart w:id="{id}"/>"#);
                }
            }
            let Some(&next) = points.get(k + 1) else {
                break;
            };
            let format = spans
                .iter()
                .find(|(r, _)| r.contains(&x))
                .map(|(_, f)| (*f).clone())
                .unwrap_or_default();
            let revision =
                p.revisions()
                    .iter()
                    .filter(|r| match r.kind {
                        RevisionKind::Insert { start, end }
                        | RevisionKind::Delete { start, end } => start <= x && next <= end,
                        _ => false,
                    })
                    .min_by_key(|r| !matches!(r.kind, RevisionKind::Delete { .. }));
            let link = format.link.as_deref().map(|u| self.link(u));
            if let Some(id) = &link {
                let _ = write!(xml, r#"<w:hyperlink r:id="{id}">"#);
            }
            let deleted = revision.is_some_and(|r| matches!(r.kind, RevisionKind::Delete { .. }));
            if let Some(r) = revision {
                let tag = if deleted { "del" } else { "ins" };
                let mark = self.mark();
                let _ = write!(
                    xml,
                    r#"<w:{tag} w:id="{mark}" w:author="{}">"#,
                    escape(&r.author)
                );
            }
            let merge = format.merge.as_deref().map(merge_instr);
            if let Some(instr) = &merge {
                field_start(xml, instr);
            }
            xml.push_str("<w:r>");
            let mut rpr = run_props(&format);
            if link.is_some() {
                rpr.insert_str(0, r#"<w:rStyle w:val="Hyperlink"/>"#);
            }
            let reformatted = p
                .revisions()
                .iter()
                .any(|r| matches!(r.kind, RevisionKind::Format { start, end, .. } if start <= x && next <= end));
            // The run of the old format that ends first after `x` covers it.
            let old = olds.iter().filter(|(end, ..)| *end >= next);
            if let (true, Some((_, old, author))) = (reformatted, old.min_by_key(|(end, ..)| *end))
            {
                let mark = self.mark();
                let _ = write!(
                    rpr,
                    r#"<w:rPrChange w:id="{mark}" w:author="{}"><w:rPr>{}</w:rPr></w:rPrChange>"#,
                    escape(author),
                    run_props(old)
                );
            }
            if !rpr.is_empty() {
                let _ = write!(xml, "<w:rPr>{rpr}</w:rPr>");
            }
            push_run_text(xml, &p.text()[x..next], deleted);
            xml.push_str("</w:r>");
            if merge.is_some() {
                field_end(xml);
            }
            if let Some(r) = revision {
                let tag = if matches!(r.kind, RevisionKind::Delete { .. }) {
                    "del"
                } else {
                    "ins"
                };
                let _ = write!(xml, "</w:{tag}>");
            }
            if link.is_some() {
                xml.push_str("</w:hyperlink>");
            }
        }
    }

    fn drawing(&mut self, xml: &mut String, image: &Image) {
        let n = self.next_drawing;
        self.next_drawing += 1;
        let name = format!("media/image{n}.{}", image.kind.extension());
        self.media
            .push((format!("word/{name}"), image.data.clone()));
        let rid = self.rel("image", name, false);
        let emu = |pt: f32| (pt * EMU_PER_PT).round() as i64;
        let (cx, cy) = (emu(image.width_pt), emu(image.height_pt));
        // A quarter turn needs room for the turned picture around the unturned one.
        let (ex, ey) = if image.rotation % 180 == 90 {
            (((cy - cx) / 2).max(0), ((cx - cy) / 2).max(0))
        } else {
            (0, 0)
        };
        let extent = format!(
            r#"<wp:extent cx="{cx}" cy="{cy}"/><wp:effectExtent l="{ex}" t="{ey}" r="{ex}" b="{ey}"/>"#
        );
        let descr = if image.alt.is_empty() {
            String::new()
        } else {
            format!(r#" descr="{}""#, escape(&image.alt))
        };
        let doc_pr = format!(r#"<wp:docPr id="{n}" name="Ảnh {n}"{descr}/>"#);
        // Cropping, in thousandths of a percent of the whole picture.
        let pct = |f: f32| (f * 100_000.0).round() as i64;
        let mut src = String::new();
        for (k, side) in ["l", "t", "r", "b"].iter().enumerate() {
            if pct(image.crop[k]) != 0 {
                let _ = write!(src, r#" {side}="{}""#, pct(image.crop[k]));
            }
        }
        let src_rect = if src.is_empty() {
            String::new()
        } else {
            format!("<a:srcRect{src}/>")
        };
        let mut turn = String::new();
        if image.rotation != 0 {
            let _ = write!(turn, r#" rot="{}""#, i64::from(image.rotation) * 60_000);
        }
        if image.flip_h {
            turn.push_str(r#" flipH="1""#);
        }
        if image.flip_v {
            turn.push_str(r#" flipV="1""#);
        }
        let graphic = format!(
            r#"<wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr><a:graphic><a:graphicData uri="{NS_PIC}"><pic:pic><pic:nvPicPr><pic:cNvPr id="{n}" name="image{n}.{ext}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="{rid}"/>{src_rect}<a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm{turn}><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic>"#,
            ext = image.kind.extension()
        );
        xml.push_str("<w:r><w:drawing>");
        if image.wrap == Wrap::Inline {
            let _ = write!(
                xml,
                r#"<wp:inline distT="0" distB="0" distL="0" distR="0">{extent}{doc_pr}{graphic}</wp:inline>"#
            );
        } else {
            let behind = u8::from(image.wrap == Wrap::Behind);
            let from_top = match image.from_top {
                FromTop::Paragraph => "paragraph",
                FromTop::Page => "page",
            };
            let wrap = match image.wrap {
                Wrap::Square => r#"<wp:wrapSquare wrapText="bothSides"/>"#,
                Wrap::TopBottom => "<wp:wrapTopAndBottom/>",
                Wrap::Inline | Wrap::Behind | Wrap::Front => "<wp:wrapNone/>",
            };
            let _ = write!(
                xml,
                r#"<wp:anchor distT="0" distB="0" distL="114300" distR="114300" simplePos="0" relativeHeight="{z}" behindDoc="{behind}" locked="0" layoutInCell="1" allowOverlap="1"><wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="column"><wp:posOffset>{x}</wp:posOffset></wp:positionH><wp:positionV relativeFrom="{from_top}"><wp:posOffset>{y}</wp:posOffset></wp:positionV>{extent}{wrap}{doc_pr}{graphic}</wp:anchor>"#,
                z = 251_658_240 + n,
                x = emu(image.offset[0]),
                y = emu(image.offset[1]),
            );
        }
        xml.push_str("</w:drawing></w:r>");
    }

    /// Page size and margins, and the header and footer parts.
    fn section(&mut self, xml: &mut String) {
        let s = self.doc.settings();
        let first_differs = s.numbers != NumberPlace::None && !s.number_first_page;
        xml.push_str("<w:sectPr>");
        let watermark = s.design.watermark.as_ref();
        for (kind, text, numbered) in [
            ("header", &s.header, s.numbers == NumberPlace::Header),
            ("footer", &s.footer, s.numbers == NumberPlace::Footer),
        ] {
            let mark = watermark.filter(|_| kind == "header");
            if text.is_empty() && !numbered && mark.is_none() {
                continue;
            }
            let parts: &[(&str, bool)] = if first_differs {
                &[("default", numbered), ("first", false)]
            } else {
                &[("default", numbered)]
            };
            for &(which, with_number) in parts {
                let name = format!("{kind}{}.xml", if which == "first" { 2 } else { 1 });
                let rid = self.rel(kind, name.clone(), false);
                let _ = write!(xml, r#"<w:{kind}Reference w:type="{which}" r:id="{rid}"/>"#);
                self.media.push((
                    format!("word/{name}"),
                    Arc::from(
                        header_part(kind, text, with_number, s.number_align, mark).into_bytes(),
                    ),
                ));
            }
        }
        let p = &s.page;
        let orient = if p.landscape() {
            r#" w:orient="landscape""#
        } else {
            ""
        };
        let _ = write!(
            xml,
            r#"<w:pgSz w:w="{}" w:h="{}"{orient}/><w:pgMar w:top="{}" w:right="{}" w:bottom="{}" w:left="{}" w:header="567" w:footer="567" w:gutter="0"/>"#,
            twips(p.width_mm),
            twips(p.height_mm),
            twips(p.top_mm),
            twips(p.right_mm),
            twips(p.bottom_mm),
            twips(p.left_mm),
        );
        if let Some(b) = s.design.border {
            let line = match b.line {
                BorderLine::Single => "single",
                BorderLine::Dotted => "dotted",
                BorderLine::Dashed => "dashed",
                BorderLine::Double => "double",
                BorderLine::Triple => "triple",
                BorderLine::ThickThin => "thickThinSmallGap",
                BorderLine::ThinThick => "thinThickSmallGap",
                BorderLine::Wave => "wave",
            };
            // Eighths of a point, within what Word takes.
            let size = (b.width_pt * 8.0).round().clamp(2.0, 48.0) as u32;
            let display = match b.pages {
                BorderPages::All => "",
                BorderPages::FirstOnly => r#" w:display="firstPage""#,
                BorderPages::AllButFirst => r#" w:display="notFirstPage""#,
            };
            let space = b.space_pt.round().clamp(0.0, 31.0) as u32;
            let shadow = if b.shadow { r#" w:shadow="1""# } else { "" };
            let _ = write!(xml, r#"<w:pgBorders w:offsetFrom="page"{display}>"#);
            for side in ["top", "left", "bottom", "right"] {
                let _ = write!(
                    xml,
                    r#"<w:{side} w:val="{line}" w:sz="{size}" w:space="{space}" w:color="{}"{shadow}/>"#,
                    rgb(b.color)
                );
            }
            xml.push_str("</w:pgBorders>");
        }
        if first_differs {
            xml.push_str("<w:titlePg/>");
        }
        xml.push_str("</w:sectPr>");
    }

    fn footnotes(&self) -> String {
        let mut x = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:footnotes xmlns:w="{NS_W}"><w:footnote w:type="separator" w:id="-1"><w:p><w:pPr><w:spacing w:after="0" w:line="240" w:lineRule="auto"/></w:pPr><w:r><w:separator/></w:r></w:p></w:footnote><w:footnote w:type="continuationSeparator" w:id="0"><w:p><w:pPr><w:spacing w:after="0" w:line="240" w:lineRule="auto"/></w:pPr><w:r><w:continuationSeparator/></w:r></w:p></w:footnote>"#
        );
        for n in self.doc.notes_in_order() {
            let Some(id) = self.note_ids.get(&n.id) else {
                continue;
            };
            let _ = write!(
                x,
                r#"<w:footnote w:id="{id}"><w:p><w:pPr><w:pStyle w:val="FootnoteText"/></w:pPr><w:r><w:rPr><w:rStyle w:val="FootnoteReference"/><w:vertAlign w:val="superscript"/></w:rPr><w:footnoteRef/></w:r><w:r><w:t xml:space="preserve"> {}</w:t></w:r></w:p></w:footnote>"#,
                escape(&n.text)
            );
        }
        x.push_str("</w:footnotes>");
        x
    }

    fn comments(&self) -> String {
        let mut x = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:comments xmlns:w="{NS_W}">"#
        );
        for c in self.doc.comments() {
            let Some(id) = self.comment_ids.get(&c.id) else {
                continue;
            };
            let initials: String = c
                .author
                .split_whitespace()
                .filter_map(|w| w.chars().next())
                .collect();
            let _ = write!(
                x,
                r#"<w:comment w:id="{id}" w:author="{}" w:initials="{}">"#,
                escape(&c.author),
                escape(&initials)
            );
            for (i, line) in c.text.split('\n').enumerate() {
                x.push_str(r#"<w:p><w:pPr><w:pStyle w:val="CommentText"/></w:pPr>"#);
                if i == 0 {
                    x.push_str(r#"<w:r><w:rPr><w:rStyle w:val="CommentReference"/></w:rPr><w:annotationRef/></w:r>"#);
                }
                push_plain(&mut x, line);
                x.push_str("</w:p>");
            }
            x.push_str("</w:comment>");
        }
        x.push_str("</w:comments>");
        x
    }
}

/// A run with plain text.
fn push_plain(xml: &mut String, text: &str) {
    if !text.is_empty() {
        let _ = write!(
            xml,
            r#"<w:r><w:t xml:space="preserve">{}</w:t></w:r>"#,
            escape(text)
        );
    }
}

/// Opens a field: what follows, up to [`field_end`], is its last result.
fn field_start(xml: &mut String, instr: &str) {
    let _ = write!(
        xml,
        r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> {} </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>"#,
        // Quotes stay as they are: Word reads them in the instruction.
        quick_xml::escape::partial_escape(instr)
    );
}

/// Word's instruction for a merge field; a name with a space in it is quoted.
fn merge_instr(name: &str) -> String {
    if name.chars().any(char::is_whitespace) {
        format!("MERGEFIELD \"{name}\" \\* MERGEFORMAT")
    } else {
        format!("MERGEFIELD {name} \\* MERGEFORMAT")
    }
}

fn field_end(xml: &mut String) {
    xml.push_str(r#"<w:r><w:fldChar w:fldCharType="end"/></w:r>"#);
}

/// VML, which Word uses for text watermarks.
const NS_V: &str = "urn:schemas-microsoft-com:vml";
const NS_O: &str = "urn:schemas-microsoft-com:office:office";
const NS_W10: &str = "urn:schemas-microsoft-com:office:word";

/// The shape type of text set along a path, as the VML specification defines it.
const TEXT_PATH_TYPE: &str = r##"<v:shapetype id="_x0000_t136" coordsize="21600,21600" o:spt="136" adj="10800" path="m@7,l@8,m@5,21600l@6,21600e"><v:formulas><v:f eqn="sum #0 0 10800"/><v:f eqn="prod #0 2 1"/><v:f eqn="sum 21600 0 @1"/><v:f eqn="sum 0 0 @2"/><v:f eqn="sum 21600 0 @3"/><v:f eqn="if @0 @3 0"/><v:f eqn="if @0 21600 @1"/><v:f eqn="if @0 0 @2"/><v:f eqn="if @0 @4 21600"/><v:f eqn="mid @5 @6"/><v:f eqn="mid @8 @5"/><v:f eqn="mid @7 @8"/><v:f eqn="mid @6 @7"/><v:f eqn="sum @6 0 @5"/></v:formulas><v:path textpathok="t" o:connecttype="custom" o:connectlocs="@9,0;@10,10800;@11,21600;@12,10800" o:connectangles="270,180,90,0"/><v:textpath on="t" fitshape="t"/><v:handles><v:h position="#0,bottomRight" xrange="6629,14971"/></v:handles><o:lock v:ext="edit" text="t" shapetype="t"/></v:shapetype>"##;

/// A text watermark: a half-transparent text path behind the text, in the middle of the page.
fn watermark_paragraph(x: &mut String, w: &Watermark) {
    // About as wide as the text area of a portrait A4 page, as tall as the words need.
    let chars = w.text.chars().count().max(1) as f32;
    let width = 440.0_f32;
    let height = (width / chars * 1.6).clamp(40.0, 180.0);
    let rotation = if w.diagonal { ";rotation:315" } else { "" };
    let _ = write!(
        x,
        r##"<w:p><w:pPr><w:pStyle w:val="Header"/></w:pPr><w:r><w:rPr><w:noProof/></w:rPr><w:pict>{TEXT_PATH_TYPE}<v:shape id="PowerPlusWaterMarkObject" o:spid="_x0000_s2049" type="#_x0000_t136" style="position:absolute;margin-left:0;margin-top:0;width:{width:.1}pt;height:{height:.1}pt{rotation};z-index:-251657216;mso-position-horizontal:center;mso-position-horizontal-relative:margin;mso-position-vertical:center;mso-position-vertical-relative:margin" o:allowincell="f" fillcolor="{}" stroked="f"><v:fill opacity=".5"/><v:textpath style="font-family:&quot;Times New Roman&quot;;font-size:1pt" string="{}"/><w10:wrap anchorx="margin" anchory="margin"/></v:shape></w:pict></w:r></w:p>"##,
        format_args!("#{}", rgb(w.color).to_lowercase()),
        escape(&w.text)
    );
}

/// A header or footer part: its text centred, one line a paragraph, then the page number, and
/// in a header the watermark.
fn header_part(
    kind: &str,
    text: &str,
    number: bool,
    align: Align,
    watermark: Option<&Watermark>,
) -> String {
    let (tag, style) = if kind == "header" {
        ("hdr", "Header")
    } else {
        ("ftr", "Footer")
    };
    let mut x = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:{tag} xmlns:w="{NS_W}" xmlns:r="{NS_R}" xmlns:v="{NS_V}" xmlns:o="{NS_O}" xmlns:w10="{NS_W10}">"#
    );
    let mut any = false;
    if let Some(w) = watermark {
        watermark_paragraph(&mut x, w);
        any = true;
    }
    for line in text.split('\n').filter(|l| !l.is_empty()) {
        let _ = write!(
            x,
            r#"<w:p><w:pPr><w:pStyle w:val="{style}"/><w:jc w:val="center"/></w:pPr>"#
        );
        push_plain(&mut x, line);
        x.push_str("</w:p>");
        any = true;
    }
    if number {
        let jc = match align {
            Align::Center | Align::Justify => "center",
            Align::Right => "right",
            Align::Left => "left",
        };
        let _ = write!(
            x,
            r#"<w:p><w:pPr><w:pStyle w:val="{style}"/><w:jc w:val="{jc}"/></w:pPr>"#
        );
        field_start(&mut x, "PAGE");
        push_plain(&mut x, "1");
        field_end(&mut x);
        x.push_str("</w:p>");
        any = true;
    }
    if !any {
        let _ = write!(
            x,
            r#"<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr></w:p>"#
        );
    }
    let _ = write!(x, "</w:{tag}>");
    x
}

pub(crate) fn package(doc: &Document, options: &WriteOptions) -> Result<Vec<u8>, DocxError> {
    let failed = |e: &dyn std::fmt::Display| DocxError::Write(e.to_string());
    let mut out = Out::new(doc, options);
    out.rel("styles", "styles.xml".into(), false);
    out.rel("numbering", "numbering.xml".into(), false);
    out.rel("settings", "settings.xml".into(), false);
    let has_notes = !doc.notes().is_empty();
    let has_comments = !doc.comments().is_empty();
    if has_notes {
        out.rel("footnotes", "footnotes.xml".into(), false);
    }
    if has_comments {
        out.rel("comments", "comments.xml".into(), false);
    }
    let document = out.document();
    let mut parts: Vec<(String, Vec<u8>)> = vec![
        (DOCUMENT.into(), document.into_bytes()),
        (STYLES.into(), styles(doc).into_bytes()),
        (NUMBERING.into(), numbering().into_bytes()),
        (
            SETTINGS.into(),
            settings(has_notes, doc.settings().design.page_color.is_some()).into_bytes(),
        ),
    ];
    if has_notes {
        parts.push(("word/footnotes.xml".into(), out.footnotes().into_bytes()));
    }
    if has_comments {
        parts.push(("word/comments.xml".into(), out.comments().into_bytes()));
    }
    let mut types = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>"#,
    );
    let mut kinds: Vec<ImageKind> = Vec::new();
    for p in doc.paragraphs() {
        if let Some(i) = p.image()
            && !kinds.contains(&i.kind)
        {
            kinds.push(i.kind);
        }
    }
    for k in kinds {
        let _ = write!(
            types,
            r#"<Default Extension="{}" ContentType="{}"/>"#,
            k.extension(),
            k.mime()
        );
    }
    const MAIN: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let mut overrides = vec![
        ("/word/document.xml".to_owned(), "document.main+xml"),
        ("/word/styles.xml".to_owned(), "styles+xml"),
        ("/word/numbering.xml".to_owned(), "numbering+xml"),
        ("/word/settings.xml".to_owned(), "settings+xml"),
    ];
    if has_notes {
        overrides.push(("/word/footnotes.xml".into(), "footnotes+xml"));
    }
    if has_comments {
        overrides.push(("/word/comments.xml".into(), "comments+xml"));
    }
    for r in &out.rels {
        match r.kind {
            "header" => overrides.push((format!("/word/{}", r.target), "header+xml")),
            "footer" => overrides.push((format!("/word/{}", r.target), "footer+xml")),
            _ => {}
        }
    }
    for (name, kind) in overrides {
        let _ = write!(
            types,
            r#"<Override PartName="{name}" ContentType="{MAIN}.{kind}"/>"#
        );
    }
    let custom = ai::part(doc);
    if custom.is_some() {
        let _ = write!(
            types,
            r#"<Override PartName="/{}" ContentType="{}"/>"#,
            ai::PART,
            ai::CONTENT_TYPE
        );
    }
    types.push_str("</Types>");
    let mut rels = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    for r in &out.rels {
        let mode = if r.external {
            r#" TargetMode="External""#
        } else {
            ""
        };
        let _ = write!(
            rels,
            r#"<Relationship Id="{}" Type="{REL_BASE}/{}" Target="{}"{mode}/>"#,
            r.id,
            r.kind,
            escape(&r.target)
        );
    }
    rels.push_str("</Relationships>");
    parts.push(("[Content_Types].xml".into(), types.into_bytes()));
    let mut package_rels = PACKAGE_RELS.to_owned();
    if let Some(custom) = custom {
        package_rels = package_rels.replace(
            "</Relationships>",
            &format!(
                r#"<Relationship Id="rId2" Type="{}" Target="{}"/></Relationships>"#,
                ai::REL,
                ai::PART
            ),
        );
        // Before the three that are moved to the front below.
        parts.insert(0, (ai::PART.into(), custom.into_bytes()));
    }
    parts.push(("_rels/.rels".into(), package_rels.into_bytes()));
    parts.push((DOCUMENT_RELS.into(), rels.into_bytes()));

    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut write_part = |name: &str, data: &[u8]| -> Result<(), DocxError> {
        zip.start_file(name, SimpleFileOptions::default())
            .map_err(|e| failed(&e))?;
        zip.write_all(data).map_err(|e| failed(&e))
    };
    // The content types first, as packages usually have them.
    parts.rotate_right(3);
    for (name, data) in &parts {
        write_part(name, data)?;
    }
    for (name, data) in &out.media {
        write_part(name, data)?;
    }
    Ok(zip.finish().map_err(|e| failed(&e))?.into_inner())
}

fn settings(footnotes: bool, background: bool) -> String {
    let notes = if footnotes {
        r#"<w:footnotePr><w:footnote w:id="-1"/><w:footnote w:id="0"/></w:footnotePr>"#
    } else {
        ""
    };
    // Word shows a page colour only when asked to.
    let background = if background {
        "<w:displayBackgroundShape/>"
    } else {
        ""
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:settings xmlns:w="{NS_W}">{background}<w:defaultTabStop w:val="720"/>{notes}<w:compat><w:compatSetting w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="15"/></w:compat></w:settings>"#
    )
}

/// `w:pPr` children, in schema order.
fn paragraph_props(style: Option<&str>, p: &ParaProps) -> String {
    let mut x = String::new();
    if let Some(s) = style {
        let _ = write!(x, r#"<w:pStyle w:val="{}"/>"#, escape(s));
    }
    if p.page_break_before {
        x.push_str("<w:pageBreakBefore/>");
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
    let mut spacing = String::new();
    if let Some(b) = p.space_before {
        let _ = write!(spacing, r#" w:before="{}""#, (b * 20.0).round() as u32);
    }
    if let Some(a) = p.space_after {
        let _ = write!(spacing, r#" w:after="{}""#, (a * 20.0).round() as u32);
    }
    if let Some(ls) = p.line_spacing {
        let _ = write!(
            spacing,
            r#" w:line="{}" w:lineRule="auto""#,
            (ls * 240.0).round() as u32
        );
    }
    if !spacing.is_empty() {
        let _ = write!(x, "<w:spacing{spacing}/>");
    }
    let mut ind = String::new();
    if p.list.is_none() && p.indent > 0 {
        let _ = write!(ind, r#" w:left="{}""#, u32::from(p.indent) * 720);
    }
    match p.first_line_pt {
        Some(pt) if p.list.is_none() && pt > 0.0 => {
            let _ = write!(ind, r#" w:firstLine="{}""#, (pt * 20.0).round() as i64);
        }
        Some(pt) if p.list.is_none() && pt < 0.0 => {
            let _ = write!(ind, r#" w:hanging="{}""#, (-pt * 20.0).round() as i64);
        }
        _ => {}
    }
    if !ind.is_empty() {
        let _ = write!(x, "<w:ind{ind}/>");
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

/// Run content: text in `w:t` (`w:delText` when deleted, spaces kept), tabs and line breaks
/// as their own elements.
fn push_run_text(xml: &mut String, text: &str, deleted: bool) {
    let tag = if deleted { "w:delText" } else { "w:t" };
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            xml.push_str("<w:br/>");
        }
        for (j, piece) in line.split('\t').enumerate() {
            if j > 0 {
                xml.push_str("<w:tab/>");
            }
            if !piece.is_empty() {
                let _ = write!(
                    xml,
                    r#"<{tag} xml:space="preserve">{}</{tag}>"#,
                    escape(piece)
                );
            }
        }
    }
}

fn styles(doc: &Document) -> String {
    let mut x = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="{NS_W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="{f}" w:hAnsi="{f}" w:eastAsia="{f}" w:cs="{f}"/><w:sz w:val="{s}"/><w:szCs w:val="{s}"/><w:lang w:val="vi-VN" w:eastAsia="en-US" w:bidi="ar-SA"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>"#,
        f = escape(doc.settings().base.font.as_deref().unwrap_or(DEFAULT_FONT)),
        s = (doc.settings().base.size_pt.unwrap_or(DEFAULT_SIZE_PT) * 2.0).round() as u32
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
            if let Some(f) = &doc.settings().base.heading_font {
                let f = escape(f);
                let _ = write!(
                    x,
                    r#"<w:rFonts w:ascii="{f}" w:hAnsi="{f}" w:eastAsia="{f}" w:cs="{f}"/>"#
                );
            }
            if s.bold {
                x.push_str("<w:b/>");
            }
            if s.italic {
                x.push_str("<w:i/>");
            }
            if let Some(c) = doc.settings().base.heading_color {
                let _ = write!(x, r#"<w:color w:val="{}"/>"#, rgb(c));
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
    extra_styles(&mut x, text_width_twips(doc));
    x.push_str("</w:styles>");
    x
}

/// Styles for the table of contents, captions, footnotes, comments, links, header and footer.
fn extra_styles(x: &mut String, right_tab: i64) {
    let para = |x: &mut String, id: &str, name: &str, ppr: &str, rpr: &str| {
        let _ = write!(
            x,
            r#"<w:style w:type="paragraph" w:styleId="{id}"><w:name w:val="{name}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:uiPriority w:val="39"/><w:unhideWhenUsed/><w:pPr>{ppr}</w:pPr><w:rPr>{rpr}</w:rPr></w:style>"#
        );
    };
    para(
        x,
        "TOCHeading",
        "TOC Heading",
        r#"<w:keepNext/><w:spacing w:before="240" w:after="120"/><w:jc w:val="center"/>"#,
        r#"<w:b/><w:sz w:val="28"/><w:szCs w:val="28"/>"#,
    );
    for level in 1..=3 {
        let tabs = format!(
            r#"<w:tabs><w:tab w:val="right" w:leader="dot" w:pos="{right_tab}"/></w:tabs><w:spacing w:after="60"/><w:ind w:left="{}"/>"#,
            (level - 1) * 240
        );
        para(
            x,
            &format!("TOC{level}"),
            &format!("toc {level}"),
            &tabs,
            "",
        );
    }
    para(
        x,
        "Caption",
        "caption",
        r#"<w:spacing w:after="200"/><w:jc w:val="center"/>"#,
        r#"<w:i/><w:sz w:val="24"/><w:szCs w:val="24"/>"#,
    );
    para(
        x,
        "FootnoteText",
        "footnote text",
        r#"<w:spacing w:after="0" w:line="240" w:lineRule="auto"/>"#,
        r#"<w:sz w:val="20"/><w:szCs w:val="20"/>"#,
    );
    para(
        x,
        "CommentText",
        "annotation text",
        "",
        r#"<w:sz w:val="20"/><w:szCs w:val="20"/>"#,
    );
    para(x, "Header", "header", r#"<w:spacing w:after="0"/>"#, "");
    para(x, "Footer", "footer", r#"<w:spacing w:after="0"/>"#, "");
    let chars = [
        (
            "FootnoteReference",
            "footnote reference",
            r#"<w:vertAlign w:val="superscript"/>"#,
        ),
        (
            "CommentReference",
            "annotation reference",
            r#"<w:sz w:val="16"/><w:szCs w:val="16"/>"#,
        ),
        (
            "Hyperlink",
            "Hyperlink",
            r#"<w:color w:val="0563C1"/><w:u w:val="single"/>"#,
        ),
    ];
    for (id, name, rpr) in chars {
        let _ = write!(
            x,
            r#"<w:style w:type="character" w:styleId="{id}"><w:name w:val="{name}"/><w:uiPriority w:val="99"/><w:unhideWhenUsed/><w:rPr>{rpr}</w:rPr></w:style>"#
        );
    }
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
