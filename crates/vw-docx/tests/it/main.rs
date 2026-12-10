//! vw-docx behaviour, from openspec/changes/vietword-add-agent-ready-core (capability
//! `vietword-agent`, requirement WRD-F14.1 "ID ổn định cho đối tượng trong tài liệu").

use std::io::Write;

use vw_doc::{BlockId, Document};
use zip::write::SimpleFileOptions;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const W14: &str = "http://schemas.microsoft.com/office/word/2010/wordml";

/// A .docx as Word writes it, built by hand so the reader is not tested against the writer.
fn docx(body: &str) -> Vec<u8> {
    let document = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="{W}" xmlns:w14="{W14}" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" mc:Ignorable="w14"><w:body>{body}<w:sectPr/></w:body></w:document>"#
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
