//! Opening files other than .docx (WRD-F10.5, vietword-add-files-templates-mailmerge). The
//! fixtures are one report saved by Microsoft Word as .doc and as .pdf
//! (`tools/interop/make-import-fixtures.ps1`).

use unicode_normalization::UnicodeNormalization;
use vw_doc::{Align, Block, Document, ListKind, NumberPlace};
use vw_import::{ImportError, Kind};

const DOC: &[u8] = include_bytes!("../fixtures/bao-cao.doc");
const PDF: &[u8] = include_bytes!("../fixtures/bao-cao.pdf");

fn nfc(text: &str) -> String {
    text.nfc().collect()
}

/// The words of a document in NFC, single spaces between them.
fn words(doc: &Document) -> String {
    let all: Vec<String> = doc.paragraphs().map(|p| nfc(p.text())).collect();
    all.join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn para<'a>(doc: &'a Document, start: &str) -> &'a vw_doc::Paragraph {
    doc.paragraphs()
        .find(|p| nfc(p.text()).trim_start().starts_with(start))
        .unwrap_or_else(|| panic!("no paragraph starts with {start}: {}", words(doc)))
}

fn cells(doc: &Document) -> Vec<Vec<String>> {
    let table = doc.blocks().iter().find_map(|b| match b {
        Block::Table(t) => Some(t),
        Block::Para(_) => None,
    });
    let rows = table.expect("a table").rows();
    rows.iter()
        .map(|row| {
            row.iter()
                .map(|c| {
                    let lines: Vec<&str> = c.paragraphs().iter().map(|p| p.text()).collect();
                    lines.join("\n")
                })
                .collect()
        })
        .collect()
}

// WRD-F10.5: what a file is comes from its content, not its name.
#[test]
fn a_file_is_known_by_its_content() {
    assert_eq!(vw_import::kind(DOC), Some(Kind::Doc));
    assert_eq!(vw_import::kind(PDF), Some(Kind::Pdf));
    assert_eq!(vw_import::kind(b"PK\x03\x04"), None);
    assert_eq!(vw_import::kind("chữ thường".as_bytes()), None);
}

// WRD-F10.5, Scenario: Mở tệp .doc cũ
#[test]
fn an_old_doc_file_opens_with_its_text_and_table() {
    let doc = vw_import::read(DOC).expect("opened").doc;
    let text = words(&doc);
    for part in [
        "Báo cáo thư viện số",
        "Sinh viên tra cứu tài liệu ở mọi nơi, đặt trước sách và nhận thông báo khi sách được trả.",
        "Phương pháp nghiên cứu",
        "Thư viện số được dùng nhiều hơn vào kỳ thi.",
    ] {
        assert!(text.contains(part), "{part} in {text}");
    }
    assert_eq!(
        cells(&doc),
        [
            ["Họ và tên", "Khoa", "Số lượt mượn"],
            ["Trần Thị Hằng", "Công nghệ thông tin", "12"],
            ["Lê Văn Đức", "Quản trị kinh doanh", "7"],
        ]
    );
    let odd = text.chars().filter(|c| c.is_control()).count();
    assert_eq!(odd, 0, "no control characters: {text:?}");
}

// WRD-F10.5, Scenario: Mở tệp .doc cũ — formats, headings and the page come along
#[test]
fn an_old_doc_file_keeps_headings_formats_and_page() {
    let doc = vw_import::read(DOC).expect("opened").doc;
    assert_eq!(para(&doc, "Báo cáo thư viện số").style(), Some("Title"));
    assert_eq!(para(&doc, "Chương 1.").heading_level(), Some(1));
    assert_eq!(para(&doc, "1.1. Phạm vi").heading_level(), Some(2));
    let body = para(&doc, "Sinh viên tra cứu");
    let at = |word: &str| body.format_at(body.text().find(word).expect("there") + 1);
    assert_eq!(at("mọi nơi").bold, Some(true));
    assert_ne!(at("đặt trước").bold, Some(true));
    assert_eq!(at("nhận thông báo").italic, Some(true));
    let result = para(&doc, "Kết quả khảo sát");
    assert_eq!(result.props().align, Align::Center);
    assert_eq!(result.format_at(1).size_pt, Some(16.0));
    assert!(para(&doc, "Chương 2.").props().page_break_before);
    let page = &doc.settings().page;
    assert!((page.width_mm - 210.0).abs() < 1.0 && (page.height_mm - 297.0).abs() < 1.0);
    assert!((page.left_mm - 30.0).abs() < 1.0, "{}", page.left_mm);
    assert_eq!(doc.settings().base.font.as_deref(), Some("Times New Roman"));
    assert_eq!(doc.settings().base.size_pt, Some(13.0));
}

// WRD-F10.5, Scenario: Mở PDF để sửa chữ
#[test]
fn a_pdf_opens_as_paragraphs_with_vietnamese_text() {
    let read = vw_import::read(PDF).expect("opened");
    let doc = &read.doc;
    let body = para(doc, "Sinh viên tra cứu");
    // The lines of a paragraph are one paragraph again.
    assert!(
        nfc(body.text()).ends_with("mua sách cho năm học sau."),
        "{}",
        body.text()
    );
    assert!(!body.text().contains('\n') && !body.text().contains("  "));
    let at = |word: &str| body.format_at(body.text().find(word).expect("there") + 1);
    assert_eq!(at("mọi nơi").bold, Some(true));
    assert_eq!(at("nhận thông báo").italic, Some(true));
    assert_ne!(at("đặt trước").bold, Some(true));
    assert!(nfc(para(doc, "Phương pháp").text()).starts_with("Phương pháp nghiên cứu"));
    assert_eq!(para(doc, "Kết quả khảo sát").props().align, Align::Center);
    assert!(para(doc, "Chương 2.").props().page_break_before);
    // On a page with only short lines, each is still a paragraph.
    let end = para(doc, "Thư viện số được dùng");
    assert!(nfc(end.text()).ends_with("kỳ thi."), "{}", end.text());
    let page = &doc.settings().page;
    assert!((page.width_mm - 210.0).abs() < 1.0 && (page.height_mm - 297.0).abs() < 1.0);
    // Its text is all there, also what stood in the table.
    for part in ["Trần Thị Hằng", "Quản trị kinh doanh", "kỳ thi"] {
        assert!(words(doc).contains(part), "{part}");
    }
}

// WRD-F10.5, Scenario: PDF là ảnh quét — said plainly, nothing opened
#[test]
fn a_pdf_with_no_text_says_so() {
    let blank = b"%PDF-1.4
1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj
2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj
3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]>>endobj
trailer<</Root 1 0 R>>
%%EOF";
    let e = vw_import::read(blank).expect_err("no text");
    assert_eq!(e, ImportError::NoText);
    assert!(e.message_vi().contains("ảnh quét"), "{}", e.message_vi());
}

// WRD-SEC-04: a broken file gives an error, never a crash.
#[test]
fn broken_files_give_an_error_and_do_not_crash() {
    for whole in [DOC, PDF] {
        for cut in [
            9,
            100,
            600,
            whole.len() / 3,
            whole.len() / 2,
            whole.len() - 40,
        ] {
            let _ = vw_import::read(&whole[..cut]);
        }
        let mut bent = whole.to_vec();
        for i in (0..bent.len()).step_by(97) {
            bent[i] ^= 0x5A;
        }
        bent[..8].copy_from_slice(&whole[..8]);
        let _ = vw_import::read(&bent);
        // One field at a time, so that the reader gets further in.
        for i in (512..whole.len().min(4096)).step_by(61) {
            let mut bent = whole.to_vec();
            bent[i] = 0xFF;
            let _ = vw_import::read(&bent);
        }
    }
    let e = vw_import::read(b"not a file VietWord knows").expect_err("unknown");
    assert_eq!(e, ImportError::Unknown);
}

const RICH_DOC: &[u8] = include_bytes!("../fixtures/de-cuong.doc");
const RICH_PDF: &[u8] = include_bytes!("../fixtures/de-cuong.pdf");

// WRD-F10.5, Scenario: Mở tệp .doc cũ — a picture, a merged cell, a footnote, lists, a link,
// the header and page numbers are all there
#[test]
fn an_old_doc_file_keeps_pictures_notes_lists_links_and_header() {
    let doc = vw_import::read(RICH_DOC).expect("opened").doc;
    let pictures: Vec<_> = doc.paragraphs().filter_map(|p| p.image()).collect();
    assert_eq!(pictures.len(), 1);
    assert!(
        (pictures[0].width_pt - 180.0).abs() < 1.0,
        "{}",
        pictures[0].width_pt
    );
    assert!((pictures[0].height_pt - 90.0).abs() < 1.0);
    let (_, w, h) = vw_doc::sniff_image(&pictures[0].data).expect("a whole picture");
    assert_eq!((w, h), (120, 60));

    let source = para(&doc, "Số liệu lấy từ phòng Đào tạo");
    assert_eq!(
        nfc(source.text()),
        "Số liệu lấy từ phòng Đào tạo và từ thư viện."
    );
    let notes = doc.notes();
    assert_eq!(notes.len(), 1);
    assert_eq!(nfc(&notes[0].text), "Báo cáo năm học vừa qua.");
    assert_eq!(notes[0].para, source.id());
    assert_eq!(
        &source.text()[..notes[0].at],
        "Số liệu lấy từ phòng Đào tạo"
    );

    let list = |start: &str| para(&doc, start).props().list;
    assert_eq!(list("Phiếu hỏi trên giấy"), Some(ListKind::Bullet));
    assert_eq!(list("Phiếu hỏi trực tuyến"), Some(ListKind::Bullet));
    assert_eq!(list("Gửi phiếu"), Some(ListKind::Number));
    assert_eq!(list("Số liệu lấy từ"), None);

    let link = para(&doc, "Phiếu khảo sát");
    assert_eq!(
        nfc(link.text()),
        "Phiếu khảo sát",
        "no field code in the text"
    );
    assert_eq!(
        link.format_at(3).link.as_deref(),
        Some("https://thuvien.example.vn/khao-sat")
    );

    let body = para(&doc, "Mục 1.");
    assert_eq!(body.props().align, Align::Justify);
    let indent = body.props().first_line_pt.expect("an indented first line");
    assert!((indent - 28.35).abs() < 0.5, "{indent}");

    assert_eq!(cells(&doc)[0][0], "Khoa và ngành");
    assert_eq!(
        cells(&doc)[0][2],
        "Số phiếu",
        "the merged cell covers two columns"
    );
    assert_eq!(cells(&doc)[1], ["Kỹ thuật", "Phần mềm", "40"]);
    let Some(Block::Table(t)) = doc.blocks().iter().find(|b| matches!(b, Block::Table(_))) else {
        panic!("a table");
    };
    assert_eq!(t.rows()[0][0].span(), 2);

    let st = doc.settings();
    assert_eq!(nfc(&st.header), "Đề cương khảo sát thư viện");
    assert_eq!(st.numbers, NumberPlace::Footer);
    assert_eq!(st.number_align, Align::Center);
}

// WRD-F10.5, Scenario: Mở PDF để sửa chữ — wrapped lines are joined, each paragraph stays its
// own, also across pages; the header and the page numbers do not get into the text
#[test]
fn the_paragraphs_of_a_pdf_are_found_again() {
    let read = vw_import::read(RICH_PDF).expect("opened");
    let doc = &read.doc;
    for n in 1..=12 {
        let p = para(doc, &format!("Mục {n}."));
        assert!(
            nfc(p.text()).ends_with("chọn việc cần làm trước."),
            "{n}: {}",
            p.text()
        );
        assert_eq!(p.props().align, Align::Justify, "{n}");
        let indent = p.props().first_line_pt.expect("an indented first line");
        assert!((indent - 28.35).abs() < 2.0, "{n}: {indent}");
    }
    assert_eq!(doc.settings().base.font.as_deref(), Some("Times New Roman"));
    assert_eq!(doc.settings().base.size_pt, Some(13.0));
    let text = words(doc);
    assert!(!text.contains("Đề cương khảo sát thư viện"), "{text}");
    assert_eq!(nfc(&doc.settings().header), "Đề cương khảo sát thư viện");
    assert_eq!(doc.settings().numbers, NumberPlace::Footer);
    assert_eq!(
        para(doc, "Phiếu hỏi trên giấy").props().list,
        Some(ListKind::Bullet)
    );
    assert!(
        read.notes.iter().any(|n| n.contains("ảnh")),
        "the user is told the picture stayed behind: {:?}",
        read.notes
    );
}

// WRD-SEC-04
#[test]
fn a_file_with_a_password_says_so() {
    let mut locked = DOC.to_vec();
    let fib = locked
        .windows(2)
        .position(|w| w == [0xEC, 0xA5])
        .expect("the header of the text stream");
    locked[fib + 0x0B] |= 0x01;
    let e = vw_import::read(&locked).expect_err("locked");
    assert_eq!(e, ImportError::Password);
    assert!(e.message_vi().contains("mật khẩu"));
}
