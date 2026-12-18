//! Tables, images, page setup, header and footer, links, tracked changes, comments, footnotes,
//! table of contents and captions in a .docx (WRD-F2.2, WRD-F2.3, WRD-F3.1, WRD-F3.2, WRD-F4.1–
//! F4.3, WRD-F6.1, WRD-F6.2, WRD-F7.1, WRD-F7.5): what VietWord writes comes back the same, and
//! the parts are where Word looks for them.

use std::collections::HashMap;
use std::io::Read;
use std::sync::Arc;

use vw_doc::{
    Align, Base, Block, BlockId, BorderLine, BorderPages, Design, Document, Image, ImageKind,
    NumberPlace, PageBorder, Revision, RevisionKind, Watermark,
};
use vw_docx::WriteOptions;

use super::{docx_with, id, para};

fn reopen(doc: &Document) -> Document {
    let bytes = vw_docx::write(doc).expect("writes");
    vw_docx::read(&bytes).expect("reads").doc
}

fn part(bytes: &[u8], name: &str) -> Option<String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    let mut f = zip.by_name(name).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).expect("text");
    Some(s)
}

// ---- WRD-F4.1 Khổ giấy và lề; WRD-F4.3 Đầu trang và chân trang

#[test]
fn page_setup_header_footer_and_page_numbers_survive_save_and_reopen() {
    let mut doc = Document::with_seed(3);
    doc.push_paragraph("Báo cáo tổng kết", None);
    let mut s = doc.settings().clone();
    (s.page.width_mm, s.page.height_mm) = (297.0, 210.0);
    (s.page.top_mm, s.page.left_mm) = (15.0, 25.0);
    s.header = "Trường Đại học FPT".into();
    s.footer = "Lưu hành nội bộ".into();
    s.numbers = NumberPlace::Footer;
    s.number_align = Align::Right;
    s.number_first_page = false;
    doc.set_settings(s.clone());

    let bytes = vw_docx::write(&doc).expect("writes");
    let footer = part(&bytes, "word/footer1.xml").expect("a footer part");
    assert!(footer.contains("PAGE"), "{footer}");
    let back = vw_docx::read(&bytes).expect("reads").doc;
    let got = back.settings();
    let close = |a: f32, b: f32| (a - b).abs() < 0.2;
    assert!(close(got.page.width_mm, 297.0) && close(got.page.height_mm, 210.0));
    assert!(close(got.page.top_mm, 15.0) && close(got.page.left_mm, 25.0));
    assert_eq!(got.header, s.header);
    assert_eq!(got.footer, s.footer);
    assert_eq!(got.numbers, NumberPlace::Footer);
    assert_eq!(got.number_align, Align::Right);
    assert!(!got.number_first_page);
}

// ---- WRD-F3.1 Bảng

#[test]
fn tables_survive_save_and_reopen_with_cell_ids_and_text() {
    let mut doc = Document::with_seed(4);
    let before = doc.push_paragraph("Danh sách nhóm", None);
    doc.push_paragraph("Hết", None);
    let t = doc.insert_table_after(before, 2, 3).expect("inserts");
    let cell = doc.table(t).expect("a table").rows()[1][2].paragraphs()[0].id();
    doc.insert_text(cell, 0, "Nguyễn Văn An").expect("types");

    let bytes = vw_docx::write(&doc).expect("writes");
    assert!(part(&bytes, "word/document.xml").is_some_and(|x| x.contains("<w:tbl>")));
    let back = vw_docx::read(&bytes).expect("reads").doc;
    let tables: Vec<_> = back
        .blocks()
        .iter()
        .filter_map(|b| match b {
            Block::Table(t) => Some(t),
            Block::Para(_) => None,
        })
        .collect();
    assert_eq!(tables.len(), 1);
    assert_eq!((tables[0].rows().len(), tables[0].cols()), (2, 3));
    let p = back.paragraph(cell).expect("the cell keeps its id");
    assert_eq!(p.text(), "Nguyễn Văn An");
    assert!(back.cell_of(cell).is_some_and(|(_, r, c)| (r, c) == (1, 2)));
    let body: Vec<&str> = back
        .blocks()
        .iter()
        .filter_map(|b| match b {
            Block::Para(p) => Some(p.text()),
            Block::Table(_) => None,
        })
        .collect();
    assert_eq!(body, ["Danh sách nhóm", "Hết"]);
}

// ---- WRD-F3.2 Hình ảnh

const PNG_40X20: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0, 0,
    40, 0, 0, 0, 20, 8, 6, 0, 0, 0, 0xDE, 0xAD,
];

#[test]
fn images_are_saved_as_media_and_come_back_the_same() {
    let mut doc = Document::with_seed(5);
    let pic = doc.push_paragraph("", None);
    let image = Image::new(Arc::from(PNG_40X20), ImageKind::Png, 150.0, 75.0);
    doc.set_image(pic, Some(image.clone())).expect("sets");

    let bytes = vw_docx::write(&doc).expect("writes");
    let types = part(&bytes, "[Content_Types].xml").expect("content types");
    assert!(types.contains(r#"Extension="png""#), "{types}");
    let back = reopen(&doc);
    let got = back.paragraph(pic).expect("known").image().expect("has it");
    assert_eq!(got.kind, ImageKind::Png);
    assert_eq!(&got.data[..], PNG_40X20);
    assert_eq!((got.width_pt, got.height_pt), (150.0, 75.0));
}

// WRD-F3.2: what was done to a picture (crop, turn, flips, description, wrapping, place) is
// written where Word reads it and comes back the same.
#[test]
fn a_cropped_turned_described_floating_picture_comes_back_the_same() {
    let mut doc = Document::with_seed(5);
    let anchor = doc.push_paragraph("Hệ thống gồm ba phần, mỗi phần một máy chủ.", None);
    let mut image = Image::new(Arc::from(PNG_40X20), ImageKind::Png, 120.0, 90.0);
    image.crop = [0.1, 0.05, 0.2, 0.0];
    image.rotation = 90;
    image.flip_h = true;
    image.alt = "Sơ đồ khối của hệ thống".into();
    image.wrap = vw_doc::Wrap::Square;
    image.offset = [250.0, 12.0];
    doc.set_image(anchor, Some(image.clone())).expect("sets");

    let bytes = vw_docx::write(&doc).expect("writes");
    let xml = part(&bytes, "word/document.xml").expect("the body");
    for piece in [
        "<wp:anchor",
        "<wp:wrapSquare",
        r#"<a:srcRect l="10000" t="5000" r="20000""#,
        r#"rot="5400000""#,
        r#"flipH="1""#,
        r#"descr="Sơ đồ khối của hệ thống""#,
    ] {
        assert!(xml.contains(piece), "{piece}");
    }
    let back = reopen(&doc);
    let got = back
        .paragraph(anchor)
        .expect("known")
        .image()
        .expect("has it");
    assert_eq!(got.wrap, image.wrap);
    assert_eq!((got.rotation, got.flip_h, got.flip_v), (90, true, false));
    assert_eq!(got.alt, image.alt);
    for k in 0..4 {
        assert!(
            (got.crop[k] - image.crop[k]).abs() < 0.001,
            "{:?}",
            got.crop
        );
    }
    for k in 0..2 {
        assert!(
            (got.offset[k] - image.offset[k]).abs() < 0.1,
            "{:?}",
            got.offset
        );
    }
    assert!((got.width_pt - 120.0).abs() < 0.1 && (got.height_pt - 90.0).abs() < 0.1);
    assert_eq!(
        back.paragraph(anchor).expect("known").text(),
        doc.paragraph(anchor).expect("known").text()
    );

    // Each way of wrapping is written as Word names it, and read back.
    for wrap in vw_doc::Wrap::ALL {
        let mut d = Document::with_seed(9);
        let p = d.push_paragraph("Chữ", None);
        let mut i = Image::new(Arc::from(PNG_40X20), ImageKind::Png, 30.0, 15.0);
        i.wrap = wrap;
        d.set_image(p, Some(i)).expect("sets");
        let back = reopen(&d);
        let got = back
            .paragraph(p)
            .expect("known")
            .image()
            .expect("has it")
            .wrap;
        assert_eq!(got, wrap);
    }
}

// ---- WRD-F7.5 Liên kết; WRD-F6.1 Theo dõi thay đổi; WRD-F6.2 Bình luận; WRD-F7.1 Chú thích

#[test]
fn links_tracked_changes_comments_and_footnotes_survive_save_and_reopen() {
    let mut doc = Document::with_seed(6);
    let text = "Xem trang trường. Kết quả rất tốt.";
    let p = doc.push_paragraph(text, None);
    let link = (4, "Xem trang trường".len());
    doc.format_text(p, link.0, link.1, |f| {
        f.link = Some("https://fpt.edu.vn".into());
    })
    .expect("links");
    let del = (
        "Xem trang trường. Kết quả ".len(),
        "Xem trang trường. Kết quả rất ".len(),
    );
    doc.add_revision(
        p,
        Revision {
            kind: RevisionKind::Delete {
                start: del.0,
                end: del.1,
            },
            author: "Cô Lan".into(),
            agent_session: None,
        },
    )
    .expect("marks");
    doc.add_revision(
        p,
        Revision {
            kind: RevisionKind::Insert { start: 0, end: 4 },
            author: "AI (Claude Desktop)".into(),
            agent_session: Some(1),
        },
    )
    .expect("marks");
    doc.add_comment(p, 0, 3, "Cô Lan", "Nêu tên trang")
        .expect("comments");
    doc.add_note(p, "Xem trang trường".len(), "fpt.edu.vn, truy cập 2026.")
        .expect("notes");

    let bytes = vw_docx::write(&doc).expect("writes");
    for name in ["word/comments.xml", "word/footnotes.xml"] {
        assert!(part(&bytes, name).is_some(), "{name}");
    }
    let back = reopen(&doc);
    let q = back.paragraph(p).expect("known");
    assert_eq!(q.text(), text);
    assert_eq!(
        q.format_at(link.1).link.as_deref(),
        Some("https://fpt.edu.vn")
    );
    assert_eq!(q.format_at(link.0).link, None);
    let mut marks: Vec<(RevisionKind, String)> = q
        .revisions()
        .iter()
        .map(|r| (r.kind.clone(), r.author.clone()))
        .collect();
    marks.sort_by_key(|(k, _)| k.range().map(|r| r.start));
    assert_eq!(
        marks,
        [
            (
                RevisionKind::Insert { start: 0, end: 4 },
                "AI (Claude Desktop)".to_owned()
            ),
            (
                RevisionKind::Delete {
                    start: del.0,
                    end: del.1
                },
                "Cô Lan".to_owned()
            ),
        ]
    );
    let c = &back.comments()[0];
    assert_eq!(
        (c.para, c.start, c.end, c.author.as_str(), c.text.as_str()),
        (p, 0, 3, "Cô Lan", "Nêu tên trang")
    );
    let n = &back.notes()[0];
    assert_eq!(
        (n.para, n.at, n.text.as_str()),
        (p, "Xem trang trường".len(), "fpt.edu.vn, truy cập 2026.")
    );
}

// ---- WRD-F4.2 Ngắt trang; khoảng cách đoạn

#[test]
fn page_breaks_and_paragraph_spacing_survive_save_and_reopen() {
    let mut doc = Document::with_seed(7);
    doc.push_paragraph("Chương 1", None);
    let ch2 = doc.push_paragraph("Chương 2", None);
    let mut props = doc.paragraph(ch2).expect("known").props().clone();
    props.page_break_before = true;
    props.space_before = Some(12.0);
    props.space_after = Some(6.0);
    doc.set_props(ch2, props.clone()).expect("sets");
    let back = reopen(&doc);
    assert_eq!(back.paragraph(ch2).expect("known").props(), &props);
}

// Word puts a manual page break in a run of its own paragraph (Ctrl+Enter).
#[test]
fn a_page_break_from_word_starts_the_next_paragraph_on_a_new_page() {
    let body = format!(
        r#"{}<w:p w14:paraId="0000A002"><w:r><w:br w:type="page"/></w:r></w:p>{}"#,
        para("0000A001", None, &["Chương 1"]),
        para("0000A003", None, &["Chương 2"]),
    );
    let doc = vw_docx::read(&docx_with(&body, &[])).expect("reads").doc;
    let p = doc.paragraph(id("0000A003")).expect("known");
    assert!(p.props().page_break_before);
    assert!(
        doc.paragraphs().all(|p| !p.text().contains('\n')),
        "a page break is not a line break"
    );
}

// ---- WRD-F2.2 Mục lục; WRD-F2.3 Chú thích hình, bảng

#[test]
fn a_table_of_contents_and_captions_survive_with_their_targets() {
    let mut doc = Document::with_seed(8);
    let title = doc.push_paragraph("Mục lục", Some("TOCHeading"));
    let entry = doc.push_paragraph("Chương 1. Tổng quan", Some("TOC1"));
    let heading = doc.push_paragraph("Chương 1. Tổng quan", Some("Heading1"));
    let cap = doc.push_paragraph("Sơ đồ hệ thống", Some("Caption"));
    let mut props = doc.paragraph(entry).expect("known").props().clone();
    props.toc = Some(heading);
    doc.set_props(entry, props).expect("sets");
    let mut props = doc.paragraph(cap).expect("known").props().clone();
    props.caption = Some("Hình".into());
    doc.set_props(cap, props).expect("sets");

    let pages: HashMap<BlockId, u32> = [(heading, 3)].into();
    let bytes = vw_docx::write_with(
        &doc,
        &WriteOptions {
            heading_pages: pages,
        },
    )
    .expect("writes");
    let xml = part(&bytes, "word/document.xml").expect("document");
    assert!(xml.contains("PAGEREF"), "the entry points at the heading");
    assert!(
        xml.contains("SEQ"),
        "the caption number is a field Word updates"
    );

    let back = vw_docx::read(&bytes).expect("reads").doc;
    assert_eq!(back.paragraph(title).expect("known").text(), "Mục lục");
    let e = back.paragraph(entry).expect("known");
    assert_eq!(
        e.text(),
        "Chương 1. Tổng quan",
        "the page number is not text"
    );
    assert_eq!(e.props().toc, Some(heading));
    let c = back.paragraph(cap).expect("known");
    assert_eq!(
        c.text(),
        "Sơ đồ hệ thống",
        "the label and number are not text"
    );
    assert_eq!(c.props().caption.as_deref(), Some("Hình"));
}

// Reading what Word writes, built by hand: a link through the part's relationships and a
// deletion by a reviewer.
#[test]
fn a_link_and_a_deletion_written_by_word_are_read() {
    let body = r#"<w:p w14:paraId="0000B001"><w:hyperlink r:id="rId9"><w:r><w:t>trang trường</w:t></w:r></w:hyperlink><w:del w:id="1" w:author="Thầy Minh"><w:r><w:delText> cũ</w:delText></w:r></w:del></w:p>"#;
    let body = body.replace(
        "<w:p ",
        r#"<w:p xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" "#,
    );
    let rels = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId9" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://fpt.edu.vn" TargetMode="External"/></Relationships>"#;
    let doc = vw_docx::read(&docx_with(&body, &[("word/_rels/document.xml.rels", rels)]))
        .expect("reads")
        .doc;
    let p = doc.paragraph(id("0000B001")).expect("known");
    assert_eq!(p.text(), "trang trường cũ");
    assert_eq!(p.format_at(3).link.as_deref(), Some("https://fpt.edu.vn"));
    assert_eq!(
        p.revisions()
            .iter()
            .map(|r| (r.kind.clone(), r.author.as_str()))
            .collect::<Vec<_>>(),
        [(
            RevisionKind::Delete {
                start: "trang trường".len(),
                end: "trang trường cũ".len()
            },
            "Thầy Minh"
        )]
    );
}

// ---- WRD-F4.4 Thiết kế trang

// WRD-F4.4, Scenario: Watermark "BẢN NHÁP" ("mọi trang có chữ BẢN NHÁP mờ, đủ dấu, nằm sau nội
// dung"): the watermark is in every header Word shows, the first page's too when it differs,
// behind the text; with the page colour, the border and the theme it comes back the same.
// WRD-F12.6, Scenario: Định dạng theo chủ đề Giáng sinh: so does the headings' own font.
#[test]
fn a_watermark_page_colour_border_and_theme_come_back_the_same() {
    let mut doc = Document::with_seed(5);
    doc.push_paragraph("Báo cáo thực tập", Some("Heading1"));
    doc.push_paragraph("Nội dung chính", None);
    let mut s = doc.settings().clone();
    s.footer = "Lưu hành nội bộ".into();
    s.numbers = NumberPlace::Footer;
    s.number_first_page = false;
    s.design = Design {
        watermark: Some(Watermark {
            text: "BẢN NHÁP".into(),
            diagonal: true,
            color: [0xC0, 0xC0, 0xC0],
        }),
        page_color: Some([0xFF, 0xF2, 0xCC]),
        border: Some(PageBorder {
            line: BorderLine::Double,
            color: [0x1F, 0x38, 0x64],
            width_pt: 1.5,
            ..PageBorder::default()
        }),
    };
    s.base = Base {
        font: Some("Arial".into()),
        size_pt: Some(12.0),
        heading_color: Some([0x2F, 0x54, 0x96]),
        heading_font: Some("Palatino Linotype".into()),
    };
    doc.set_settings(s.clone());

    let bytes = vw_docx::write(&doc).expect("writes");
    let document = part(&bytes, "word/document.xml").expect("the body");
    let refs = document.matches("<w:headerReference").count();
    assert_eq!(refs, 2, "the usual header and the first page's: {document}");
    for name in ["word/header1.xml", "word/header2.xml"] {
        let h = part(&bytes, name).unwrap_or_else(|| panic!("{name}"));
        assert!(h.contains(r#"string="BẢN NHÁP""#), "{name}: {h}");
        assert!(h.contains("z-index:-"), "behind the text: {h}");
    }
    assert!(document.contains(r#"<w:background w:color="FFF2CC"/>"#));
    assert!(document.contains("<w:pgBorders"));
    let styles = part(&bytes, "word/styles.xml").expect("styles");
    assert!(
        styles.contains(r#"w:ascii="Palatino Linotype""#),
        "the headings' font is in their styles: {styles}"
    );
    let settings = part(&bytes, "word/settings.xml").expect("settings");
    assert!(
        settings.contains("<w:displayBackgroundShape/>"),
        "{settings}"
    );

    let back = vw_docx::read(&bytes).expect("reads").doc;
    let got = back.settings();
    assert_eq!(got.design, s.design);
    assert_eq!(got.base, s.base);
    assert_eq!(got.header, "", "the watermark is not header text");
    assert_eq!(got.footer, s.footer);

    // A level watermark and no border stay so.
    let mut level = s.clone();
    level.design.watermark = Some(Watermark {
        text: "MẬT".into(),
        diagonal: false,
        color: [0xFF, 0x00, 0x00],
    });
    level.design.border = None;
    doc.set_settings(level.clone());
    assert_eq!(reopen(&doc).settings().design, level.design);
}

// WRD-F4.4: a watermark, page border and page colour as Word writes them (a VML text path in the
// header, the shape type first) are read.
#[test]
fn a_watermark_and_page_border_made_in_word_are_read() {
    const VML: &str = r#"xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:w10="urn:schemas-microsoft-com:office:word""#;
    let header = format!(
        r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:hdr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" {VML}><w:p><w:pPr><w:pStyle w:val="Header"/></w:pPr><w:r><w:rPr><w:noProof/></w:rPr><w:pict><v:shapetype id="_x0000_t136" coordsize="21600,21600" o:spt="136" adj="10800" path="m@7,l@8,m@5,21600l@6,21600e"><v:path textpathok="t" o:connecttype="custom"/><v:textpath on="t" fitshape="t"/><o:lock v:ext="edit" text="t" shapetype="t"/></v:shapetype><v:shape id="PowerPlusWaterMarkObject357922611" o:spid="_x0000_s2050" type="#_x0000_t136" style="position:absolute;margin-left:0;margin-top:0;width:494.9pt;height:164.95pt;rotation:315;z-index:-251657216;mso-position-horizontal:center;mso-position-horizontal-relative:margin;mso-position-vertical:center;mso-position-vertical-relative:margin" o:allowincell="f" fillcolor="silver" stroked="f"><v:fill opacity=".5"/><v:textpath style="font-family:&quot;Times New Roman&quot;;font-size:1pt" string="MẬT"/><w10:wrap anchorx="margin" anchory="margin"/></v:shape></w:pict></w:r></w:p></w:hdr>"##
    );
    let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId8" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/header" Target="header1.xml"/></Relationships>"#;
    let body = format!(
        "{}{}",
        para("00000A01", None, &["Công văn số 12"]),
        r#"<w:sectPr><w:headerReference w:type="default" r:id="rId8"/><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1134" w:right="1134" w:bottom="1134" w:left="1701" w:header="567" w:footer="567" w:gutter="0"/><w:pgBorders w:offsetFrom="page"><w:top w:val="double" w:sz="4" w:space="24" w:color="auto"/><w:left w:val="double" w:sz="4" w:space="24" w:color="auto"/><w:bottom w:val="double" w:sz="4" w:space="24" w:color="auto"/><w:right w:val="double" w:sz="4" w:space="24" w:color="auto"/></w:pgBorders></w:sectPr>"#
    );
    let bytes = docx_with(
        &body,
        &[
            ("word/_rels/document.xml.rels", rels),
            ("word/header1.xml", &header),
        ],
    );
    let doc = vw_docx::read(&bytes).expect("reads").doc;
    let d = &doc.settings().design;
    let w = d.watermark.as_ref().expect("the watermark");
    assert_eq!(
        (w.text.as_str(), w.diagonal, w.color),
        ("MẬT", true, [0xC0, 0xC0, 0xC0])
    );
    let b = d.border.expect("the page border");
    assert_eq!(
        (b.line, b.color, b.width_pt),
        (BorderLine::Double, [0, 0, 0], 0.5)
    );
    assert_eq!(doc.settings().header, "");
}

// WRD-F4.4, Scenario: Viền trang tùy chỉnh: every kind of line, with or without a shadow, at
// some space from the edge, on some pages, comes back the same.
#[test]
fn a_custom_page_border_comes_back_the_same() {
    let pages = [
        BorderPages::All,
        BorderPages::FirstOnly,
        BorderPages::AllButFirst,
    ];
    for (k, line) in BorderLine::ALL.into_iter().enumerate() {
        let mut doc = Document::with_seed(5);
        doc.push_paragraph("Khóa luận tốt nghiệp", Some("Title"));
        let mut s = doc.settings().clone();
        s.design.border = Some(PageBorder {
            line,
            color: [0x1F, 0x38, 0x64],
            width_pt: 1.5,
            shadow: k % 2 == 0,
            pages: pages[k % 3],
            space_pt: 18.0,
        });
        doc.set_settings(s.clone());
        assert_eq!(
            reopen(&doc).settings().design.border,
            s.design.border,
            "{line:?}"
        );
    }
}

// WRD-F4.4, Scenario: Viền trang tùy chỉnh: a border as Word writes it, thin outside thick, with
// a shadow, on every page but the first, keeps all of that.
#[test]
fn a_page_border_made_in_word_keeps_its_kind_and_pages() {
    let side = |s: &str| {
        format!(
            r#"<w:{s} w:val="thinThickSmallGap" w:sz="24" w:space="20" w:color="C00000" w:shadow="1"/>"#
        )
    };
    let body = format!(
        r#"{}<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgBorders w:offsetFrom="page" w:display="notFirstPage">{}{}{}{}</w:pgBorders></w:sectPr>"#,
        para("00000A02", None, &["Lời cảm ơn"]),
        side("top"),
        side("left"),
        side("bottom"),
        side("right"),
    );
    let doc = vw_docx::read(&docx_with(&body, &[])).expect("reads").doc;
    let b = doc.settings().design.border.expect("the page border");
    assert_eq!(
        (b.line, b.color, b.width_pt, b.shadow, b.pages, b.space_pt),
        (
            BorderLine::ThinThick,
            [0xC0, 0, 0],
            3.0,
            true,
            BorderPages::AllButFirst,
            20.0
        )
    );
}
