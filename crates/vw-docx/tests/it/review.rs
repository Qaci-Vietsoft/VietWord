//! What a .docx keeps of an AI's work: openspec/changes/vietword-add-ai-plugin, WRD-F12.1
//! "AI viết lại có gắn nhãn" (the author and the label) and AI-F10 (formats as tracked
//! changes).

use std::io::Read;

use vw_doc::{Align, BlockId, Document, ListKind, ParaProps, Revision, RevisionKind, TextFormat};

use crate::docx;

const MODEL: &str = "qwen2.5:7b";
const AUTHOR: &str = "AI (qwen2.5:7b)";
/// "Tiếng Việt" with the marks as separate characters (NFD).
const NFD: &str = "Tie\u{302}\u{301}ng Vie\u{323}\u{302}t";

fn reopen(doc: &Document) -> Document {
    vw_docx::read(&vw_docx::write(doc).expect("writes"))
        .expect("reads")
        .doc
}

fn part(doc: &Document, name: &str) -> String {
    let bytes = vw_docx::write(doc).expect("writes");
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    let mut s = String::new();
    zip.by_name(name)
        .unwrap_or_else(|_| panic!("{name} is in the file"))
        .read_to_string(&mut s)
        .expect("reads");
    s
}

fn ai(text: &str) -> TextFormat {
    assert!(!text.is_empty());
    TextFormat {
        ai: Some(MODEL.into()),
        ..TextFormat::default()
    }
}

fn labelled(doc: &Document) -> Vec<(BlockId, String, String)> {
    doc.paragraphs()
        .flat_map(|p| {
            p.spans()
                .into_iter()
                .filter_map(|(r, f)| Some((p.id(), p.text()[r].to_owned(), f.ai.clone()?)))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn record(doc: &mut Document, id: BlockId, author: &str, kind: RevisionKind) {
    doc.add_revision(
        id,
        Revision {
            kind,
            author: author.into(),
            agent_session: None,
        },
    )
    .expect("records");
}

// WRD-F12.1, Scenario: Viết lại văn phong học thuật ("trong siêu dữ liệu tệp")
#[test]
fn the_ai_label_is_in_the_files_properties_and_comes_back() {
    let mut doc = Document::with_seed(2);
    let a = doc.push_paragraph("Tôi viết câu này. ", None);
    let len = doc.paragraph(a).expect("known").text().len();
    doc.insert_text_with(a, len, NFD, ai(NFD)).expect("inserts");
    let b = doc.push_paragraph("", Some("Heading1"));
    doc.insert_text_with(b, 0, "Chương 1; \"Mở đầu\"", ai("x"))
        .expect("inserts");
    // A name with the characters the property uses itself.
    let c = doc.push_paragraph("", None);
    let odd = TextFormat {
        ai: Some("hãng/mô-hình|v1;2,3%".into()),
        bold: Some(true),
        ..TextFormat::default()
    };
    doc.insert_text_with(c, 0, "Câu khác.", odd)
        .expect("inserts");

    let custom = part(&doc, "docProps/custom.xml");
    assert!(
        custom.contains("do AI tạo"),
        "a person can read it: {custom}"
    );
    assert!(custom.contains(MODEL));
    let bytes = vw_docx::write(&doc).expect("writes");
    let zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    let first = zip.name_for_index(0).expect("a part").expect("a name");
    assert_eq!(first, "[Content_Types].xml", "as packages usually start");
    assert_eq!(labelled(&reopen(&doc)), labelled(&doc));
}

#[test]
fn a_file_without_ai_text_says_nothing_about_ai() {
    let mut doc = Document::with_seed(2);
    doc.push_paragraph("Tôi viết câu này.", None);
    let bytes = vw_docx::write(&doc).expect("writes");
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    assert!(zip.by_name("docProps/custom.xml").is_err());
}

// The text of a labelled paragraph was shortened in another program.
#[test]
fn a_label_past_the_end_of_the_text_is_cut_not_an_error() {
    let mut doc = Document::with_seed(2);
    let id = doc.push_paragraph("", None);
    doc.insert_text_with(id, 0, "Một câu rất dài do AI viết.", ai("x"))
        .expect("inserts");
    let bytes = vw_docx::write(&doc).expect("writes");
    let edited = crate::replace_in_part(&bytes, "word/document.xml", " rất dài do AI viết.", "");
    let back = vw_docx::read(&edited).expect("reads").doc;
    assert_eq!(
        labelled(&back),
        [(id, "Một câu".to_owned(), MODEL.to_owned())]
    );
}

// WRD-F12.1, Scenario: Theo dõi thay đổi đang bật
#[test]
fn the_models_name_is_the_author_of_the_change_in_the_file() {
    let mut doc = Document::with_seed(2);
    let id = doc.push_paragraph("Câu cũ.", None);
    let old = "Câu cũ.".len();
    doc.insert_text_with(id, old, "Câu mới.", ai("x"))
        .expect("inserts");
    let end = doc.paragraph(id).expect("known").text().len();
    record(
        &mut doc,
        id,
        AUTHOR,
        RevisionKind::Delete { start: 0, end: old },
    );
    record(
        &mut doc,
        id,
        AUTHOR,
        RevisionKind::Insert { start: old, end },
    );
    let xml = part(&doc, "word/document.xml");
    for tag in ["w:ins", "w:del"] {
        let at = xml.find(&format!("<{tag} ")).expect("marked");
        let tag = &xml[at..at + xml[at..].find('>').expect("closed")];
        assert!(tag.contains(&format!(r#"w:author="{AUTHOR}""#)), "{tag}");
    }
    let back = reopen(&doc);
    assert_eq!(
        back.paragraph(id).expect("known").revisions(),
        doc.paragraph(id).expect("known").revisions()
    );
}

// AI-F10, Scenario: Agent định dạng báo cáo theo mẫu FPT
#[test]
fn tracked_formats_properties_styles_and_new_paragraphs_survive_a_save() {
    let mut doc = Document::with_seed(2);
    let id = doc.push_paragraph("Mục tiêu đề tài", None);
    let italic = "Mục ".len().."Mục tiêu".len();
    doc.format_text(id, italic.start, italic.end, |f| f.italic = Some(true))
        .expect("formats");
    let before = doc.clone();

    let end = "Mục tiêu đề tài".len();
    let old = doc.paragraph(id).expect("known").runs_in(0..end);
    doc.format_text(id, 0, end, |f| f.font = Some("Times New Roman".into()))
        .expect("formats");
    record(
        &mut doc,
        id,
        AUTHOR,
        RevisionKind::Format { start: 0, end, old },
    );
    let old = doc.set_style(id, Some("Heading2")).expect("sets");
    record(&mut doc, id, AUTHOR, RevisionKind::Style { old });
    let props = ParaProps {
        align: Align::Justify,
        list: Some(ListKind::Number),
        ..ParaProps::default()
    };
    let old = doc.set_props(id, props).expect("sets");
    record(&mut doc, id, AUTHOR, RevisionKind::Props { old });
    let new = doc
        .insert_paragraph_after(id, "Đoạn mới.", None)
        .expect("inserts");
    record(&mut doc, new, AUTHOR, RevisionKind::Created);
    let end = "Đoạn mới.".len();
    record(
        &mut doc,
        new,
        AUTHOR,
        RevisionKind::Insert { start: 0, end },
    );

    let mut back = reopen(&doc);
    assert!(
        back.paragraphs().eq(doc.paragraphs()) || {
            // The order of the marks on a paragraph may differ; what they say may not.
            back.paragraphs().zip(doc.paragraphs()).all(|(a, b)| {
                a.text() == b.text()
                    && a.style() == b.style()
                    && a.props() == b.props()
                    && a.runs() == b.runs()
                    && a.revisions().len() == b.revisions().len()
                    && a.revisions().iter().all(|r| b.revisions().contains(r))
            })
        }
    );
    back.reject_revisions(|_| true);
    assert!(back.paragraphs().eq(before.paragraphs()));
}

// A file another program wrote, with the old properties inside the change marks.
#[test]
fn old_properties_in_change_marks_do_not_replace_the_current_ones() {
    let bytes = docx(
        r#"<w:p w14:paraId="00000A01"><w:pPr><w:pStyle w:val="Heading1"/><w:jc w:val="center"/><w:rPr><w:ins w:id="9" w:author="Lan"/></w:rPr><w:pPrChange w:id="1" w:author="Minh"><w:pPr><w:pStyle w:val="Title"/><w:jc w:val="right"/></w:pPr></w:pPrChange></w:pPr><w:r><w:rPr><w:b/><w:rPrChange w:id="2" w:author="Minh"><w:rPr><w:i/><w:sz w:val="40"/></w:rPr></w:rPrChange></w:rPr><w:t>Đề cương</w:t></w:r></w:p>"#,
    );
    let mut doc = vw_docx::read(&bytes).expect("reads").doc;
    let p = doc.paragraphs().next().expect("one").clone();
    assert_eq!(p.style(), Some("Heading1"));
    assert_eq!(p.props().align, Align::Center);
    let f = p.spans()[0].1.clone();
    assert_eq!((f.bold, f.italic, f.size_pt), (Some(true), None, None));
    let authors: Vec<&str> = p.revisions().iter().map(|r| r.author.as_str()).collect();
    assert!(authors.contains(&"Minh") && authors.contains(&"Lan"));

    doc.reject_revisions(|r| r.author == "Minh");
    let p = doc.paragraphs().next().expect("one");
    assert_eq!(p.style(), Some("Title"));
    assert_eq!(p.props().align, Align::Right);
    let f = p.spans()[0].1.clone();
    assert_eq!(
        (f.bold, f.italic, f.size_pt),
        (None, Some(true), Some(20.0))
    );
}

#[test]
fn an_old_page_setup_in_a_change_mark_is_not_the_current_one() {
    let bytes = crate::replace_in_part(
        &docx(r#"<w:p><w:r><w:t>Báo cáo</w:t></w:r></w:p>"#),
        "word/document.xml",
        "<w:sectPr/>",
        r#"<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:sectPrChange w:id="1" w:author="Minh"><w:sectPr><w:pgSz w:w="16838" w:h="11906" w:orient="landscape"/></w:sectPr></w:sectPrChange></w:sectPr>"#,
    );
    let doc = vw_docx::read(&bytes).expect("reads").doc;
    assert!(!doc.settings().page.landscape());
    assert!((doc.settings().page.height_mm - 297.0).abs() < 1.0);
}
