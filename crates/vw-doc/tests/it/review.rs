//! Tracked formatting, paragraph properties and new paragraphs, and the "do AI tạo" label:
//! what WRD-F12.1 and AI-F10 (openspec/changes/vietword-add-ai-plugin) need from the model.

use vw_doc::{
    Align, BlockId, Document, ListKind, ParaProps, Revision, RevisionKind, Run, TextFormat,
};

/// "Tiếng Việt" with the marks as separate characters (NFD).
const NFD: &str = "Tie\u{302}\u{301}ng Vie\u{323}\u{302}t";

fn by(author: &str, kind: RevisionKind) -> Revision {
    Revision {
        kind,
        author: author.into(),
        agent_session: Some(1),
    }
}

fn bold() -> TextFormat {
    TextFormat {
        bold: Some(true),
        ..TextFormat::default()
    }
}

/// Makes `start..end` bold as a tracked change, the way the engine does.
fn embolden(doc: &mut Document, id: BlockId, start: usize, end: usize) {
    let old = doc.paragraph(id).expect("known").runs_in(start..end);
    doc.format_text(id, start, end, |f| f.bold = Some(true))
        .expect("formats");
    doc.add_revision(id, by("AI (An)", RevisionKind::Format { start, end, old }))
        .expect("records");
}

fn formats(doc: &Document, id: BlockId) -> Vec<(String, Option<bool>)> {
    let p = doc.paragraph(id).expect("known");
    p.spans()
        .into_iter()
        .map(|(r, f)| (p.text()[r].to_owned(), f.bold))
        .collect()
}

// AI-F10, Scenario: Agent định dạng báo cáo theo mẫu FPT ("từ chối được từng thay đổi")
#[test]
fn rejecting_a_tracked_format_brings_the_old_format_back() {
    for text in ["Kết quả khảo sát", NFD] {
        let mut doc = Document::with_seed(1);
        let id = doc.push_paragraph(text, None);
        let end = text.char_indices().nth(3).expect("long enough").0;
        doc.format_text(id, 0, end, |f| f.italic = Some(true))
            .expect("formats");
        let before = doc.clone();
        embolden(&mut doc, id, 0, text.len());
        assert_ne!(doc.paragraph(id), before.paragraph(id));
        assert_eq!(doc.reject_revisions(|_| true), 1);
        assert_eq!(doc.paragraph(id), before.paragraph(id));
    }
}

#[test]
fn a_tracked_format_follows_edits_inside_it() {
    let mut doc = Document::with_seed(1);
    let id = doc.push_paragraph("một hai ba", None);
    embolden(&mut doc, id, 0, "một hai ba".len());
    // Plain text typed in the middle is not part of the change.
    doc.insert_text_with(id, "một".len(), " (mới)", TextFormat::default())
        .expect("inserts");
    // Some of the formatted text goes.
    let hai = doc
        .paragraph(id)
        .expect("known")
        .text()
        .find("hai")
        .expect("there");
    doc.delete_text(id, hai, hai + "hai ".len())
        .expect("deletes");
    doc.reject_revisions(|_| true);
    assert_eq!(formats(&doc, id), [("một (mới) ba".to_owned(), None)]);
}

#[test]
fn a_tracked_format_splits_and_merges_with_its_paragraph() {
    let mut doc = Document::with_seed(1);
    let id = doc.push_paragraph("đầu cuối", None);
    embolden(&mut doc, id, 0, "đầu cuối".len());
    let second = doc.split_paragraph(id, "đầu ".len()).expect("splits");
    let range = |doc: &Document, id| {
        doc.paragraph(id).expect("known").revisions()[0]
            .kind
            .range()
            .expect("a range")
    };
    assert_eq!(range(&doc, id), 0.."đầu ".len());
    assert_eq!(range(&doc, second), 0.."cuối".len());
    doc.merge_with_next(id).expect("merges");
    doc.reject_revisions(|_| true);
    assert_eq!(formats(&doc, id), [("đầu cuối".to_owned(), None)]);
}

// AI-F10: "các thay đổi về kiểu và đánh số hiện dưới dạng thay đổi được theo dõi"
#[test]
fn rejecting_tracked_properties_brings_the_first_ones_back() {
    let mut doc = Document::with_seed(1);
    let id = doc.push_paragraph("Mục tiêu", None);
    for (align, list) in [
        (Align::Justify, None),
        (Align::Center, Some(ListKind::Number)),
    ] {
        let props = ParaProps {
            align,
            list,
            ..ParaProps::default()
        };
        let old = doc.set_props(id, props).expect("sets");
        doc.add_revision(id, by("AI (An)", RevisionKind::Props { old }))
            .expect("records");
    }
    assert_eq!(
        doc.paragraph(id).expect("known").revisions().len(),
        1,
        "two changes by one author in one session are one change"
    );
    doc.reject_revisions(|_| true);
    assert_eq!(
        doc.paragraph(id).expect("known").props(),
        &ParaProps::default()
    );
}

#[test]
fn rejecting_a_new_paragraph_removes_it_unless_someone_wrote_in_it() {
    let mut doc = Document::with_seed(1);
    let first = doc.push_paragraph("Mở đầu", None);
    let mut add = |doc: &mut Document, text: &str| {
        let id = doc.insert_paragraph_after(first, text, None).expect("adds");
        doc.add_revision(id, by("AI (An)", RevisionKind::Created))
            .expect("records");
        let end = text.len();
        doc.add_revision(id, by("AI (An)", RevisionKind::Insert { start: 0, end }))
            .expect("records");
        id
    };
    let alone = add(&mut doc, "Đoạn của AI.");
    let shared = add(&mut doc, "Đoạn của AI.");
    doc.insert_text(shared, 0, "Chữ của người dùng. ")
        .expect("types");
    doc.reject_revisions(|_| true);
    assert!(doc.paragraph(alone).is_err(), "the AI's paragraph is gone");
    assert_eq!(
        doc.paragraph(shared).expect("kept").text(),
        "Chữ của người dùng. "
    );
}

#[test]
fn rejecting_the_only_paragraph_leaves_an_empty_one() {
    let mut doc = Document::with_seed(1);
    let id = doc.push_paragraph("Đoạn của AI.", None);
    let end = "Đoạn của AI.".len();
    for kind in [
        RevisionKind::Created,
        RevisionKind::Insert { start: 0, end },
    ] {
        doc.add_revision(id, by("AI (An)", kind)).expect("records");
    }
    doc.reject_revisions(|_| true);
    assert_eq!(doc.paragraphs().count(), 1);
    assert_eq!(doc.paragraph(id).expect("kept").text(), "");
}

// WRD-F12.1, Scenario: Viết lại văn phong học thuật ("có dấu hiệu do AI tạo")
#[test]
fn text_typed_in_or_after_ai_text_is_not_labelled() {
    let mut doc = Document::with_seed(1);
    let id = doc.push_paragraph("", None);
    let ai = TextFormat {
        ai: Some("qwen2.5:7b".into()),
        ..bold()
    };
    doc.insert_text_with(id, 0, "Câu do AI viết.", ai)
        .expect("inserts");
    doc.insert_text(id, "Câu".len(), " này").expect("types");
    let len = doc.paragraph(id).expect("known").text().len();
    doc.insert_text(id, len, " Câu tôi viết.").expect("types");
    let p = doc.paragraph(id).expect("known");
    let labelled: String = p
        .spans()
        .into_iter()
        .filter(|(_, f)| f.ai.is_some())
        .map(|(r, _)| &p.text()[r])
        .collect();
    assert_eq!(labelled, "Câu do AI viết.");
    assert!(
        p.spans().iter().all(|(_, f)| f.bold == Some(true)),
        "the rest of the format is inherited as before"
    );
}

#[test]
fn rejecting_a_format_keeps_the_ai_label() {
    let mut doc = Document::with_seed(1);
    let id = doc.push_paragraph("", None);
    let ai = TextFormat {
        ai: Some("qwen2.5:7b".into()),
        ..TextFormat::default()
    };
    doc.insert_text_with(id, 0, "Câu do AI viết.", ai)
        .expect("inserts");
    let end = doc.paragraph(id).expect("known").text().len();
    // A file's record of the old format does not carry the label.
    let old = vec![Run {
        len: end,
        format: TextFormat::default(),
    }];
    doc.format_text(id, 0, end, |f| f.bold = Some(true))
        .expect("formats");
    doc.add_revision(id, by("An", RevisionKind::Format { start: 0, end, old }))
        .expect("records");
    doc.reject_revisions(|_| true);
    let p = doc.paragraph(id).expect("known");
    assert_eq!(p.spans()[0].1.ai.as_deref(), Some("qwen2.5:7b"));
    assert_eq!(p.spans()[0].1.bold, None);
}
