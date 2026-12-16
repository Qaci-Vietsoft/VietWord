//! Files made by Microsoft Word, and one laid out like a Google Docs export, open with their
//! content and come back the same after a save (WRD-F10.1 "Mở và lưu docx giữ nguyên nội
//! dung", scenario "Mở lại bằng Microsoft Word": the part that needs no Word). The corpus is
//! in tests/fixtures/interop and is made by tools/interop; checking the saved files in Word
//! itself is tools/interop/check-in-word.ps1.

use std::io::Read;

use unicode_normalization::UnicodeNormalization;
use vw_doc::{Align, Block, Document, ListKind, NumberPlace, Paragraph, RevisionKind, VertAlign};

fn bytes(path: &str) -> Vec<u8> {
    let full = format!(
        "{}/tests/fixtures/interop/{path}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

fn open(path: &str) -> Document {
    vw_docx::read(&bytes(path)).expect("opens").doc
}

fn reopen(doc: &Document) -> Document {
    vw_docx::read(&vw_docx::write(doc).expect("writes"))
        .expect("reads")
        .doc
}

fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// The paragraph whose text is `needle`, else the first that holds it, compared in NFC. (A
/// table of contents repeats the headings, with a page number after them.)
fn para<'a>(doc: &'a Document, needle: &str) -> &'a Paragraph {
    let needle = nfc(needle);
    doc.paragraphs()
        .find(|p| p.props().toc.is_none() && nfc(p.text()).trim() == needle)
        .or_else(|| doc.paragraphs().find(|p| nfc(p.text()).contains(&needle)))
        .unwrap_or_else(|| panic!("no paragraph with {needle:?}"))
}

fn count(doc: &Document, needle: &str) -> usize {
    let needle = nfc(needle);
    doc.paragraphs()
        .map(|p| nfc(p.text()).matches(&needle).count())
        .sum()
}

/// The format of the text `needle` in `p`.
fn format_of(p: &Paragraph, needle: &str) -> vw_doc::TextFormat {
    let at = p
        .text()
        .find(needle)
        .unwrap_or_else(|| panic!("{needle:?} not in {:?}", p.text()));
    p.format_at(at + 1)
}

fn tables(doc: &Document) -> Vec<&vw_doc::Table> {
    doc.blocks()
        .iter()
        .filter_map(|b| match b {
            Block::Table(t) => Some(t),
            Block::Para(_) => None,
        })
        .collect()
}

fn images(doc: &Document) -> Vec<&vw_doc::Image> {
    doc.paragraphs().filter_map(Paragraph::image).collect()
}

fn links(doc: &Document) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for p in doc.paragraphs() {
        for (r, f) in p.spans() {
            if let Some(url) = &f.link {
                out.push((nfc(&p.text()[r]), url.clone()));
            }
        }
    }
    out
}

fn lists(doc: &Document, kind: ListKind) -> Vec<(String, u8)> {
    doc.paragraphs()
        .filter(|p| p.props().list == Some(kind))
        .map(|p| (nfc(p.text()), p.props().indent))
        .collect()
}

/// The changed text of every tracked insertion and deletion, with its author.
fn revisions(doc: &Document) -> Vec<(&'static str, String, String)> {
    let mut out = Vec::new();
    for p in doc.paragraphs() {
        for r in p.revisions() {
            let (kind, range) = match &r.kind {
                RevisionKind::Insert { start, end } => ("chèn", *start..*end),
                RevisionKind::Delete { start, end } => ("xóa", *start..*end),
                RevisionKind::Format { start, end, .. } => ("định dạng", *start..*end),
                _ => continue,
            };
            out.push((kind, nfc(&p.text()[range]), r.author.clone()));
        }
    }
    out
}

fn notes(doc: &Document) -> Vec<String> {
    doc.notes_in_order().iter().map(|n| nfc(&n.text)).collect()
}

fn comments(doc: &Document) -> Vec<(String, String)> {
    doc.comments()
        .iter()
        .map(|c| {
            let on = doc
                .paragraph(c.para)
                .map(|p| nfc(p.text().get(c.start..c.end).unwrap_or_default()))
                .unwrap_or_default();
            (nfc(&c.text), on)
        })
        .collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.2
}

fn part(bytes: &[u8], name: &str) -> Option<String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    let mut f = zip.by_name(name).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).expect("text");
    Some(s)
}

const CORPUS: [&str; 5] = [
    "word/bao-cao-do-an.docx",
    "word/cong-van-thong-bao.docx",
    "word/nhan-xet-theo-doi.docx",
    "word/chu-to-hop-ngang.docx",
    "google/google-docs-ke-hoach.docx",
];

// WRD-F10.1, scenario "Mở lại bằng Microsoft Word": a student report made in Word.
#[test]
fn a_report_from_word_opens_with_headings_lists_table_picture_notes_and_page_setup() {
    let doc = open("word/bao-cao-do-an.docx");

    assert_eq!(
        para(&doc, "BÁO CÁO ĐỒ ÁN TỐT NGHIỆP").style(),
        Some("Title")
    );
    assert_eq!(
        para(&doc, "Chương 1. Tổng quan đề tài").heading_level(),
        Some(1)
    );
    assert_eq!(
        para(&doc, "1.1. Lý do chọn đề tài").heading_level(),
        Some(2)
    );
    let body = para(&doc, "Việc mượn trả chậm");
    assert_eq!(format_of(body, "Việc mượn trả chậm").bold, Some(true));
    assert_eq!(format_of(body, "khó thống kê").italic, Some(true));
    assert_eq!(format_of(body, "ứng dụng quản lý").underline, Some(true));
    assert!(links(&doc).contains(&(
        "trang thư viện".to_owned(),
        "https://example.edu.vn/thu-vien".to_owned()
    )));
    assert_eq!(lists(&doc, ListKind::Bullet).len(), 3, "three bullets");
    assert_eq!(lists(&doc, ListKind::Number).len(), 3, "three steps");

    let t = tables(&doc);
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].rows().len(), 4);
    assert_eq!(count(&doc, "Phiếu mượn: ngày mượn, hạn trả (ô gộp)"), 1);
    let cells: Vec<String> = t[0].rows()[0]
        .iter()
        .map(|c| nfc(c.paragraphs()[0].text()))
        .collect();
    assert_eq!(cells, ["STT", "Bảng", "Mô tả"]);
    assert_eq!(images(&doc).len(), 1);
    let caption = para(&doc, "Sơ đồ hệ thống quản lý thư viện");
    assert!(caption.props().caption.is_some(), "a numbered caption");
    assert_eq!(
        notes(&doc),
        ["Số liệu khảo sát tháng 9 năm 2026 tại cơ sở Hòa Lạc."]
    );
    assert_eq!(comments(&doc).len(), 1);
    assert_eq!(comments(&doc)[0].0, "Nên thêm sơ đồ luồng dữ liệu.");
    let toc = doc.paragraphs().filter(|p| p.props().toc.is_some()).count();
    assert!(toc >= 4, "the table of contents points at the headings");

    let s = doc.settings();
    assert!(near(s.page.top_mm, 20.0) && near(s.page.left_mm, 30.0) && near(s.page.right_mm, 20.0));
    assert_eq!(s.header, "Trường Đại học – Khoa Công nghệ thông tin");
    assert_eq!(
        (s.numbers, s.number_align),
        (NumberPlace::Footer, Align::Center)
    );
}

// WRD-F10.1: the body font Word's Normal style sets is the document's, before and after a save.
#[test]
fn the_body_font_and_size_of_a_file_are_kept_after_a_save() {
    for (path, font, size) in [
        ("word/bao-cao-do-an.docx", "Times New Roman", 13.0),
        ("google/google-docs-ke-hoach.docx", "Arial", 11.0),
    ] {
        let doc = open(path);
        let base = &doc.settings().base;
        assert_eq!(
            (base.font.as_deref(), base.size_pt),
            (Some(font), Some(size)),
            "{path}"
        );
        let saved = vw_docx::write(&doc).expect("writes");
        let styles = part(&saved, "word/styles.xml").expect("styles");
        assert!(
            styles.contains(&format!(r#"w:ascii="{font}""#)),
            "{path}: {font} is the default font in the saved file"
        );
        assert!(styles.contains(&format!(r#"<w:sz w:val="{}"/>"#, (size * 2.0) as u32)));
        assert_eq!(&reopen(&doc).settings().base, base, "{path}");
    }
}

// WRD-F10.1 with WRD-F3.2, Scenario: Ảnh bao chữ vuông. The logo Word placed with square
// wrapping, 360 pt to the right of the text's edge, stays there and keeps its wrapping after a
// save, instead of becoming a picture on a line of its own.
#[test]
fn a_floating_logo_from_word_keeps_its_place_and_wrapping() {
    let doc = open("word/cong-van-thong-bao.docx");
    let logo = doc
        .paragraphs()
        .find_map(|p| p.image().cloned())
        .expect("the logo");
    assert_eq!(logo.wrap, vw_doc::Wrap::Square);
    assert!((logo.offset[0] - 360.0).abs() < 0.5, "{:?}", logo.offset);
    assert!(logo.offset[1] > 0.0, "below the top of its paragraph");
    let again = reopen(&doc);
    let back = again
        .paragraphs()
        .find_map(|p| p.image().cloned())
        .expect("the logo");
    assert_eq!(back.wrap, logo.wrap);
    assert!((back.offset[0] - logo.offset[0]).abs() < 0.1);
    assert!((back.offset[1] - logo.offset[1]).abs() < 0.1);
}

// WRD-F10.1: an administrative letter made in Word, with a borderless heading table, a text box
// and a floating picture.
#[test]
fn a_letter_from_word_keeps_its_heading_table_text_box_picture_and_first_line_indent() {
    let doc = open("word/cong-van-thong-bao.docx");

    let t = tables(&doc);
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].rows().len(), 2);
    for text in [
        "BỘ GIÁO DỤC VÀ ĐÀO TẠO",
        "CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM",
        "Độc lập - Tự do - Hạnh phúc",
    ] {
        assert_eq!(count(&doc, text), 1, "{text}");
    }
    let date = para(&doc, "Hà Nội, ngày 08 tháng 12 năm 2026");
    assert_eq!(date.props().align, Align::Right);
    assert_eq!(format_of(date, "Hà Nội").italic, Some(true));
    assert_eq!(para(&doc, "THÔNG BÁO").props().align, Align::Center);
    let body = para(&doc, "Nhà trường thông báo lịch bảo vệ");
    assert!(
        body.props().first_line_pt.is_some_and(|pt| pt > 20.0),
        "the 1 cm first line indent"
    );
    assert!(para(&doc, "Thời gian:").text().contains('\t'));
    assert_eq!(
        count(&doc, "Ghi chú: mang theo thẻ sinh viên."),
        1,
        "the text box's text is there once, not lost and not twice"
    );
    assert_eq!(images(&doc).len(), 1, "the floating logo");
    let last = doc
        .paragraphs()
        .filter(|p| !p.text().trim().is_empty())
        .last()
        .expect("text");
    assert_eq!(nfc(last.text()), "- Lưu: VT, ĐT.");
    assert_eq!(count(&doc, "Nơi nhận:"), 1);

    let again = reopen(&doc);
    assert!(
        para(&again, "Nhà trường thông báo lịch bảo vệ")
            .props()
            .first_line_pt
            .is_some_and(|pt| pt > 20.0)
    );
}

// WRD-F6.2 "Theo dõi thay đổi", scenario "Mở track changes của Word": a reviewed draft.
#[test]
fn tracked_changes_and_a_reply_made_in_word_are_read_and_kept() {
    let doc = open("word/nhan-xet-theo-doi.docx");
    let r = revisions(&doc);
    let has = |kind: &str, text: &str| r.iter().any(|(k, t, _)| *k == kind && t == text);

    assert!(has("chèn", "chưa đầy đủ"), "{r:?}");
    // Word joins the two deletions, side by side, into one.
    assert!(has("xóa", "sơ sài và thiếu số liệu hiệu năng"), "{r:?}");
    assert!(has("định dạng", "chức năng chính"), "{r:?}");
    assert!(r.iter().all(|(_, _, a)| a == "VietSoft QA"));
    let texts: Vec<String> = comments(&doc).into_iter().map(|(t, _)| t).collect();
    assert!(texts.contains(&"Ít nhất 15 tài liệu, có tài liệu tiếng Anh.".to_owned()));
    assert!(texts.contains(&"Đã bổ sung 18 tài liệu.".to_owned()));

    let again = reopen(&doc);
    assert_eq!(revisions(&again), r);
    assert_eq!(comments(&again), comments(&doc));
}

// WRD-F10.1 and platform-vietnamese-text: composed letters, symbols, raised and lowered text,
// and a landscape page from Word.
#[test]
fn composed_letters_symbols_and_a_landscape_page_from_word_are_kept() {
    let doc = open("word/chu-to-hop-ngang.docx");

    assert_eq!(
        count(
            &doc,
            "Tiếng Việt tổ hợp: Nguyễn Thị Ánh Tuyết học ở Đà Nẵng."
        ),
        1
    );
    let chem = para(&doc, "Công thức nước");
    assert_eq!(format_of(chem, "2O").vert, Some(VertAlign::Sub));
    assert_eq!(
        format_of(chem, "2").vert.or(Some(VertAlign::Sub)),
        Some(VertAlign::Sub)
    );
    let price = para(&doc, "Giá cũ 150.000 đ");
    assert_eq!(format_of(price, "Giá cũ").strike, Some(true));
    assert!(price.text().contains("→") && price.text().contains("©"));
    let big = para(&doc, "Chữ Arial cỡ 16");
    let f = format_of(big, "Arial");
    assert_eq!((f.font.as_deref(), f.size_pt), (Some("Arial"), Some(16.0)));
    let s = &doc.settings().page;
    assert!(s.landscape());
    assert!(near(s.left_mm, 12.7) && near(s.right_mm, 12.7));
    assert!(para(&doc, "Trang hai").props().page_break_before);
}

// WRD-F10.1: a file laid out the way Google Docs exports one.
#[test]
fn a_google_docs_export_opens_with_its_styles_lists_table_picture_and_suggestions() {
    let doc = open("google/google-docs-ke-hoach.docx");

    assert_eq!(
        para(&doc, "Kế hoạch hoạt động câu lạc bộ").style(),
        Some("Title")
    );
    assert_eq!(para(&doc, "Học kỳ Xuân 2027").style(), Some("Subtitle"));
    assert_eq!(para(&doc, "1. Mục tiêu").heading_level(), Some(1));
    let body = para(&doc, "bốn buổi chia sẻ");
    assert_eq!(format_of(body, "bốn buổi chia sẻ").bold, Some(true));
    assert_eq!(format_of(body, "một cuộc thi nhỏ").italic, Some(true));
    assert!(links(&doc).contains(&(
        "biểu mẫu đăng ký".to_owned(),
        "https://forms.example.edu.vn/clb".to_owned()
    )));
    let bullets = lists(&doc, ListKind::Bullet);
    assert_eq!(bullets.len(), 4);
    assert!(bullets.contains(&("Bài tập ở nhà".to_owned(), 1)));
    assert_eq!(lists(&doc, ListKind::Number).len(), 2);
    let t = tables(&doc);
    assert_eq!(t.len(), 1);
    assert_eq!((t[0].rows().len(), t[0].cols()), (3, 3));
    assert_eq!(count(&doc, "Người phụ trách"), 1);
    let pics = images(&doc);
    assert_eq!(pics.len(), 1);
    assert!(near(pics[0].width_pt, 216.0) && near(pics[0].height_pt, 108.0));
    let r = revisions(&doc);
    assert!(r.contains(&("xóa", "2 triệu".to_owned(), "Người góp ý".to_owned())));
    assert!(r.contains(&("chèn", "3 triệu đồng".to_owned(), "Người góp ý".to_owned())));
    assert_eq!(
        comments(&doc),
        [(
            "Đã gửi email cho văn phòng khoa.".to_owned(),
            "Cần xin xác nhận của khoa.".to_owned()
        )]
    );
    assert_eq!(
        notes(&doc),
        ["Biểu mẫu mở tới hết ngày 15 tháng 1 năm 2027."]
    );
    assert_eq!(
        count(&doc, "Trường Đại học Bách khoa Đà Nẵng"),
        1,
        "NFD text"
    );
    let s = &doc.settings().page;
    assert!(near(s.width_mm, 215.9) && near(s.height_mm, 279.4) && near(s.left_mm, 25.4));
}

/// Everything the corpus tests look at, to compare a file with itself after a save.
#[derive(Debug, PartialEq)]
struct Shape {
    texts: Vec<(String, Option<String>)>,
    props: Vec<vw_doc::ParaProps>,
    tables: Vec<(usize, usize)>,
    images: Vec<(usize, i32, i32)>,
    links: Vec<(String, String)>,
    revisions: Vec<(&'static str, String, String)>,
    notes: Vec<String>,
    comments: Vec<(String, String)>,
    settings: vw_doc::Settings,
}

fn shape(doc: &Document) -> Shape {
    Shape {
        texts: doc
            .paragraphs()
            .map(|p| (nfc(p.text()), p.style().map(str::to_owned)))
            .collect(),
        props: doc.paragraphs().map(|p| p.props().clone()).collect(),
        tables: tables(doc)
            .iter()
            .map(|t| (t.rows().len(), t.cols()))
            .collect(),
        images: images(doc)
            .iter()
            .map(|i| {
                (
                    i.data.len(),
                    i.width_pt.round() as i32,
                    i.height_pt.round() as i32,
                )
            })
            .collect(),
        links: links(doc),
        revisions: revisions(doc),
        notes: notes(doc),
        comments: comments(doc),
        settings: doc.settings().clone(),
    }
}

// WRD-F10.1, scenario "Mở lại bằng Microsoft Word": what VietWord read from a file comes back
// the same after VietWord saves it.
#[test]
fn every_file_in_the_corpus_comes_back_the_same_after_save_and_reopen() {
    for path in CORPUS {
        let doc = open(path);
        let before = shape(&doc);
        let after = shape(&reopen(&doc));
        assert_eq!(after.texts, before.texts, "{path}: text and styles");
        assert_eq!(after.props, before.props, "{path}: paragraph properties");
        assert_eq!(after.tables, before.tables, "{path}: tables");
        assert_eq!(after.images, before.images, "{path}: pictures");
        assert_eq!(after.links, before.links, "{path}: links");
        assert_eq!(after.revisions, before.revisions, "{path}: tracked changes");
        assert_eq!(after.notes, before.notes, "{path}: footnotes");
        assert_eq!(after.comments, before.comments, "{path}: comments");
        assert_eq!(after.settings, before.settings, "{path}: page and header");
    }
}

// WRD-F3.1: a merged cell from Word spans its columns, before and after a save.
#[test]
fn a_merged_cell_from_word_spans_two_columns_and_keeps_the_span_after_a_save() {
    let doc = open("word/bao-cao-do-an.docx");
    let t = tables(&doc)[0];
    let last = &t.rows()[3];
    let spans: Vec<u16> = last.iter().map(vw_doc::Cell::span).collect();
    assert_eq!(spans.iter().sum::<u16>() as usize, t.cols());
    assert!(spans.contains(&2), "{spans:?}");

    let again = reopen(&doc);
    let t = tables(&again)[0];
    let spans_again: Vec<u16> = t.rows()[3].iter().map(vw_doc::Cell::span).collect();
    assert_eq!(spans_again, spans);
}
