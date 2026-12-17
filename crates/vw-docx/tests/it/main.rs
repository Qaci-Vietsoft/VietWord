//! vw-docx behaviour, from openspec/changes/vietword-add-agent-ready-core (capability
//! `vietword-agent`, requirement WRD-F14.1 "ID ổn định cho đối tượng trong tài liệu").

use std::io::Write;

use vw_doc::{BlockId, Document};
use zip::write::SimpleFileOptions;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const W14: &str = "http://schemas.microsoft.com/office/word/2010/wordml";

/// A .docx as Word writes it, built by hand so the reader is not tested against the writer.
fn docx(body: &str) -> Vec<u8> {
    docx_with(body, &[])
}

fn docx_with(body: &str, extra: &[(&str, &str)]) -> Vec<u8> {
    let document = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="{W}" xmlns:w14="{W14}" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" mc:Ignorable="w14"><w:body>{body}{sect}</w:body></w:document>"#,
        // A body that brings its own section properties keeps them.
        sect = if body.contains("<w:sectPr") {
            ""
        } else {
            "<w:sectPr/>"
        }
    );
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default();
    for (name, data) in [
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", RELS),
        ("word/document.xml", document.as_str()),
    ] {
        out.start_file(name, opts).expect("starts");
        out.write_all(data.as_bytes()).expect("writes");
    }
    for (name, data) in extra {
        out.start_file(*name, opts).expect("starts");
        out.write_all(data.as_bytes()).expect("writes");
    }
    out.finish().expect("finishes").into_inner()
}

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;

fn para(id: &str, style: Option<&str>, runs: &[&str]) -> String {
    let style = style.map_or(String::new(), |s| {
        format!(r#"<w:pPr><w:pStyle w:val="{s}"/></w:pPr>"#)
    });
    let runs: String = runs
        .iter()
        .map(|r| format!(r#"<w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">{r}</w:t></w:r>"#))
        .collect();
    format!(r#"<w:p w14:paraId="{id}" w14:textId="77777777">{style}{runs}</w:p>"#)
}

fn texts(doc: &Document) -> Vec<(String, Option<String>)> {
    doc.paragraphs()
        .map(|p| (p.text().to_owned(), p.style().map(str::to_owned)))
        .collect()
}

fn id(hex: &str) -> BlockId {
    BlockId::parse_reference(&format!("p:{hex}")).expect("valid")
}

// Scenario: ID giữ qua lưu và mở lại (the part that does not need Microsoft Word)
#[test]
fn reading_takes_ids_styles_and_text_from_the_file() {
    let nfd = "Nguye\u{302}\u{303}n Va\u{306}n An";
    let body = [
        para("0000A001", Some("Heading1"), &["Chương 1. ", "Tổng quan"]),
        para("0000A002", None, &[nfd, " &amp; cộng sự"]),
    ]
    .concat();
    let loaded = vw_docx::read(&docx(&body)).expect("reads");

    assert!(loaded.remapped.is_empty());
    let ids: Vec<BlockId> = loaded.doc.block_ids().collect();
    assert_eq!(ids, [id("0000A001"), id("0000A002")]);
    assert_eq!(
        texts(&loaded.doc),
        [
            (
                "Chương 1. Tổng quan".to_owned(),
                Some("Heading1".to_owned())
            ),
            (format!("{nfd} & cộng sự"), None),
        ],
        "runs join; text is kept as written, NFD included"
    );
}

// Scenario: Tài liệu có `w14:paraId` trùng
#[test]
fn a_duplicate_id_in_the_file_gets_a_new_one_and_is_reported() {
    let body = [
        para("0000A001", None, &["Đoạn một"]),
        para("0000A001", None, &["Đoạn hai, chép từ đoạn một"]),
        para("90000000", None, &["ID ngoài khoảng của Word"]),
    ]
    .concat();
    let loaded = vw_docx::read(&docx(&body)).expect("reads");
    let ids: Vec<BlockId> = loaded.doc.block_ids().collect();

    assert_eq!(ids[0], id("0000A001"), "the first keeps its id");
    assert_ne!(ids[1], ids[0]);
    assert_eq!(loaded.remapped, [ids[1], ids[2]]);
}

#[test]
fn a_paragraph_without_an_id_gets_one() {
    let body = r#"<w:p><w:r><w:t>Không có ID</w:t></w:r></w:p>"#;
    let loaded = vw_docx::read(&docx(body)).expect("reads");
    assert_eq!(loaded.doc.paragraphs().count(), 1);
    assert!(
        loaded.remapped.is_empty(),
        "nothing was taken from the file to remap"
    );
}

#[test]
fn saving_and_reopening_keeps_ids_styles_and_text() {
    let mut doc = Document::with_seed(21);
    doc.push_paragraph("Chương 2. Cơ sở lý thuyết", Some("Heading1"));
    doc.push_paragraph("Dấu <, > và & phải được thoát; \"nháy\" cũng vậy.", None);
    doc.push_paragraph("  hai khoảng trắng đầu dòng", None);
    doc.push_paragraph("", None);

    let reopened = vw_docx::read(&vw_docx::write(&doc).expect("writes")).expect("reads");
    assert!(reopened.remapped.is_empty());
    assert_eq!(
        reopened.doc.block_ids().collect::<Vec<_>>(),
        doc.block_ids().collect::<Vec<_>>()
    );
    assert_eq!(texts(&reopened.doc), texts(&doc));
}

// Word only keeps w14:paraId when the w14 namespace is declared and marked ignorable.
#[test]
fn the_written_file_declares_w14_so_word_keeps_the_ids() {
    let mut doc = Document::with_seed(4);
    let p = doc.push_paragraph("Một đoạn", None);
    let bytes = vw_docx::write(&doc).expect("writes");

    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    for part in ["[Content_Types].xml", "_rels/.rels", "word/document.xml"] {
        assert!(zip.by_name(part).is_ok(), "{part} is there");
    }
    let mut xml = String::new();
    std::io::Read::read_to_string(
        &mut zip.by_name("word/document.xml").expect("part"),
        &mut xml,
    )
    .expect("utf-8");
    assert!(xml.contains(&format!(r#"xmlns:w14="{W14}""#)));
    assert!(xml.contains(r#"mc:Ignorable="w14""#));
    assert!(xml.contains(&format!(r#"w14:paraId="{p}""#)));
}

#[test]
fn a_file_that_is_not_a_docx_is_refused_with_a_code() {
    for bytes in [&b"not a zip at all"[..], &[]] {
        let err = vw_docx::read(bytes).expect_err("refused");
        assert_eq!(err.code(), "not_docx");
        assert!(!err.message_vi().is_empty());
    }
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    out.start_file("hello.txt", SimpleFileOptions::default())
        .expect("starts");
    let zip_without_document = out.finish().expect("finishes").into_inner();
    assert_eq!(
        vw_docx::read(&zip_without_document).map(|_| ()),
        Err(vw_docx::DocxError::NotDocx)
    );
}

#[test]
fn broken_xml_is_refused_without_a_panic() {
    let err = vw_docx::read(&docx("<w:p><w:r><w:t>chưa đóng thẻ</w:p>")).expect_err("refused");
    assert_eq!(err.code(), "bad_xml");
}

// --- Formatting in .docx (WRD-F10.1: mở và lưu .docx giữ định dạng) ---

use vw_doc::{Align, ListKind, ParaProps, TextFormat, VertAlign};

type Spans = Vec<Vec<(String, TextFormat)>>;
type Change = fn(&mut TextFormat);

fn spans_of(doc: &Document) -> Spans {
    doc.paragraphs()
        .map(|p| {
            p.spans()
                .into_iter()
                .map(|(r, f)| (p.text()[r].to_owned(), f.clone()))
                .collect()
        })
        .collect()
}

#[test]
fn character_and_paragraph_formatting_survive_save_and_reopen() {
    let mut doc = Document::with_seed(8);
    let a = doc.push_paragraph("Đậm nghiêng gạch to đỏ tô x2", Some("Heading1"));
    let fmt: [(&str, Change); 7] = [
        ("Đậm", |f| f.bold = Some(true)),
        ("nghiêng", |f| f.italic = Some(true)),
        ("gạch", |f| {
            f.underline = Some(true);
            f.strike = Some(true);
        }),
        ("to", |f| {
            f.size_pt = Some(16.5);
            f.font = Some("Times New Roman".into());
        }),
        ("đỏ", |f| f.color = Some([0xC0, 0x00, 0x00])),
        ("tô", |f| f.highlight = Some([0xFF, 0xFF, 0x00])),
        ("2", |f| f.vert = Some(VertAlign::Super)),
    ];
    for (word, change) in fmt {
        let text = doc.paragraph(a).expect("known").text().to_owned();
        let start = text.rfind(word).expect("word");
        doc.format_text(a, start, start + word.len(), change)
            .expect("formats");
    }
    let props = [
        ParaProps {
            align: Align::Center,
            ..ParaProps::default()
        },
        ParaProps {
            list: Some(ListKind::Bullet),
            indent: 1,
            ..ParaProps::default()
        },
        ParaProps {
            list: Some(ListKind::Number),
            ..ParaProps::default()
        },
        ParaProps {
            align: Align::Justify,
            indent: 2,
            line_spacing: Some(1.5),
            ..ParaProps::default()
        },
    ];
    for p in &props {
        let id = doc.push_paragraph("Đoạn có thuộc tính", None);
        doc.set_props(id, p.clone()).expect("sets");
    }

    let back = vw_docx::read(&vw_docx::write(&doc).expect("writes"))
        .expect("reads")
        .doc;
    assert_eq!(spans_of(&back), spans_of(&doc));
    let got: Vec<ParaProps> = back
        .paragraphs()
        .skip(1)
        .map(|p| p.props().clone())
        .collect();
    assert_eq!(got, props);
    assert_eq!(
        back.paragraphs()
            .next()
            .and_then(|p| p.style().map(str::to_owned)),
        Some("Heading1".into())
    );
}

#[test]
fn reading_takes_word_run_and_paragraph_properties() {
    let body = r#"<w:p w14:paraId="00000010"><w:pPr><w:jc w:val="center"/><w:spacing w:after="120" w:line="360" w:lineRule="auto"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman"/><w:b/><w:i w:val="0"/><w:color w:val="FF0000"/><w:sz w:val="28"/><w:highlight w:val="yellow"/></w:rPr><w:t>Cộng hòa</w:t></w:r><w:r><w:rPr><w:u w:val="single"/><w:vertAlign w:val="subscript"/><w:color w:val="auto"/></w:rPr><w:t>2</w:t></w:r></w:p>"#;
    let doc = vw_docx::read(&docx(body)).expect("reads").doc;
    let p = doc.paragraphs().next().expect("one");
    assert_eq!(p.props().align, Align::Center);
    assert_eq!(p.props().line_spacing, Some(1.5));
    let s = p.spans();
    let f = s[0].1;
    assert_eq!(
        (f.bold, f.italic, f.size_pt),
        (Some(true), Some(false), Some(14.0))
    );
    assert_eq!(
        (f.color, f.highlight),
        (Some([255, 0, 0]), Some([255, 255, 0]))
    );
    assert_eq!(f.font.as_deref(), Some("Times New Roman"));
    let g = s[1].1;
    assert_eq!(
        (g.underline, g.vert, g.color),
        (Some(true), Some(VertAlign::Sub), None)
    );
}

#[test]
fn lists_are_read_from_the_numbering_part() {
    let numbering = r#"<?xml version="1.0" encoding="UTF-8"?><w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:abstractNum w:abstractNumId="5"><w:lvl w:ilvl="0"><w:numFmt w:val="decimal"/></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="6"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum><w:num w:numId="3"><w:abstractNumId w:val="5"/></w:num><w:num w:numId="4"><w:abstractNumId w:val="6"/></w:num></w:numbering>"#;
    let item = |num: u32, lvl: u32| {
        format!(
            r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{lvl}"/><w:numId w:val="{num}"/></w:numPr></w:pPr><w:r><w:t>mục</w:t></w:r></w:p>"#
        )
    };
    let body = [item(3, 0), item(4, 1)].concat();
    let doc = vw_docx::read(&docx_with(&body, &[("word/numbering.xml", numbering)]))
        .expect("reads")
        .doc;
    let lists: Vec<(Option<ListKind>, u8)> = doc
        .paragraphs()
        .map(|p| (p.props().list, p.props().indent))
        .collect();
    assert_eq!(
        lists,
        [(Some(ListKind::Number), 0), (Some(ListKind::Bullet), 1)]
    );
}

#[test]
fn the_written_package_has_styles_and_numbering_word_needs() {
    let mut doc = Document::with_seed(2);
    let id = doc.push_paragraph("Mục", Some("Heading1"));
    doc.set_props(
        id,
        ParaProps {
            list: Some(ListKind::Bullet),
            ..ParaProps::default()
        },
    )
    .expect("sets");
    let bytes = vw_docx::write(&doc).expect("writes");
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    let mut part = |name: &str| {
        let mut s = String::new();
        std::io::Read::read_to_string(&mut zip.by_name(name).expect(name), &mut s).expect("utf-8");
        s
    };
    let styles = part("word/styles.xml");
    for style in ["Normal", "Title", "Heading1", "Heading2", "Heading3"] {
        assert!(
            styles.contains(&format!(r#"w:styleId="{style}""#)),
            "{style}"
        );
    }
    assert!(part("word/numbering.xml").contains("bullet"));
    let rels = part("word/_rels/document.xml.rels");
    assert!(rels.contains("styles.xml") && rels.contains("numbering.xml"));
    let types = part("[Content_Types].xml");
    assert!(types.contains("/word/styles.xml") && types.contains("/word/numbering.xml"));
}
mod interop;
mod mailmerge;
mod objects;
mod review;

/// The same package with `from` replaced by `to` in one part, as another program might do.
fn replace_in_part(bytes: &[u8], name: &str, from: &str, to: &str) -> Vec<u8> {
    use std::io::Read;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).expect("there");
        let part = file.name().expect("a name").into_owned();
        let mut data = Vec::new();
        file.read_to_end(&mut data).expect("reads");
        if part == name {
            let text = String::from_utf8(data).expect("UTF-8");
            assert!(text.contains(from), "{from} is in {name}");
            data = text.replace(from, to).into_bytes();
        }
        out.start_file(part, SimpleFileOptions::default())
            .expect("starts");
        out.write_all(&data).expect("writes");
    }
    out.finish().expect("finishes").into_inner()
}
