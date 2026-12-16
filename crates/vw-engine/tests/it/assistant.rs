//! What the AI assistant and outside agents need from the engine:
//! openspec/changes/vietword-add-ai-plugin, WRD-F12.1 "AI viết lại có gắn nhãn" and AI-F10
//! "Cổng MCP cho agent bên ngoài".

use serde_json::{Value, json};
use vw_doc::{Align, BlockId, Document, ListKind, RevisionKind};
use vw_engine::{Call, Origin, Positions, Session};

const MODEL: &str = "qwen2.5:7b";
/// "Tiếng Việt" with the marks as separate characters (NFD).
const NFD: &str = "Tie\u{302}\u{301}ng Vie\u{323}\u{302}t";

fn assistant() -> Origin {
    Origin::Assistant {
        model: MODEL.into(),
    }
}

fn agent() -> Origin {
    Origin::Agent {
        name: "Claude Desktop".into(),
        session: 7,
    }
}

fn session(texts: &[&str]) -> (Session, Vec<BlockId>) {
    let mut doc = Document::with_seed(5);
    let ids = texts.iter().map(|t| doc.push_paragraph(t, None)).collect();
    (Session::new(doc), ids)
}

fn call(command: &str, params: Value) -> Call {
    Call {
        command: command.into(),
        params,
    }
}

fn r(s: &Session, id: BlockId) -> String {
    s.doc().reference(id).expect("known")
}

/// The text of a paragraph an AI is named as the writer of, with the name.
fn labelled(s: &Session, id: BlockId) -> Vec<(String, String)> {
    let p = s.doc().paragraph(id).expect("known");
    p.spans()
        .into_iter()
        .filter_map(|(x, f)| Some((p.text()[x].to_owned(), f.ai.clone()?)))
        .collect()
}

/// Replaces a paragraph's text the way the assistant does: the new text after the old, then
/// the old one out, in one batch.
fn rewrite(s: &mut Session, id: BlockId, new: &str) {
    let len = s.doc().paragraph(id).expect("known").text().len();
    let target = r(s, id);
    let calls = [
        call(
            "text.insert",
            json!({"target": target, "text": new, "at": len}),
        ),
        call(
            "text.delete",
            json!({"target": target, "start": 0, "end": len}),
        ),
    ];
    s.run_batch(&calls, &assistant(), false).expect("applies");
}

// WRD-F12.1, Scenario: Viết lại văn phong học thuật
#[test]
fn accepted_ai_text_is_labelled_and_one_undo_brings_the_original_back() {
    for old in ["Bài này làm về thư viện.", NFD] {
        let (mut s, ids) = session(&[old]);
        let before = s.doc().clone();
        rewrite(&mut s, ids[0], "Đồ án nghiên cứu hệ thống thư viện.");
        let p = s.doc().paragraph(ids[0]).expect("known");
        assert_eq!(p.text(), "Đồ án nghiên cứu hệ thống thư viện.");
        assert!(p.revisions().is_empty(), "tracking is off");
        assert_eq!(
            labelled(&s, ids[0]),
            [(
                "Đồ án nghiên cứu hệ thống thư viện.".to_owned(),
                MODEL.to_owned()
            )]
        );
        assert!(s.undo());
        assert_eq!(s.doc().paragraphs().next(), before.paragraphs().next());
        assert!(!s.can_undo(), "it was one step");
    }
}

// WRD-F12.1, Scenario: Theo dõi thay đổi đang bật
#[test]
fn with_tracking_on_the_old_text_is_deleted_and_the_new_inserted_by_the_model() {
    let (mut s, ids) = session(&["Bài này làm về thư viện."]);
    s.set_tracking(true);
    rewrite(&mut s, ids[0], "Đồ án về thư viện.");
    let p = s.doc().paragraph(ids[0]).expect("known");
    assert_eq!(p.text(), "Bài này làm về thư viện.Đồ án về thư viện.");
    let marks: Vec<(&str, &str)> = p
        .revisions()
        .iter()
        .map(|r| {
            let kind = match r.kind {
                RevisionKind::Delete { .. } => "xóa",
                RevisionKind::Insert { .. } => "chèn",
                _ => "khác",
            };
            assert_eq!(r.author, "AI (qwen2.5:7b)");
            (kind, &p.text()[r.kind.range().expect("a range")])
        })
        .collect();
    assert!(marks.contains(&("xóa", "Bài này làm về thư viện.")));
    assert!(marks.contains(&("chèn", "Đồ án về thư viện.")));
}

#[test]
fn the_persons_own_typing_is_never_labelled_and_clearing_a_format_keeps_the_label() {
    let (mut s, ids) = session(&[""]);
    let target = r(&s, ids[0]);
    let insert = |s: &mut Session, text: &str, origin: &Origin| {
        s.run(
            "text.insert",
            &json!({"target": target, "text": text}),
            origin,
        )
        .expect("inserts");
    };
    insert(&mut s, "AI viết.", &assistant());
    insert(&mut s, " Tôi viết.", &Origin::User);
    let end = s.doc().paragraph(ids[0]).expect("known").text().len();
    s.run(
        "text.format",
        &json!({"target": target, "start": 0, "end": end, "clear": true}),
        &Origin::User,
    )
    .expect("formats");
    assert_eq!(
        labelled(&s, ids[0]),
        [("AI viết.".to_owned(), MODEL.to_owned())]
    );
}

// WRD-F12.2, Scenario: Dàn ý báo cáo đồ án
#[test]
fn a_paragraph_is_inserted_after_another_with_its_style_and_label() {
    let (mut s, ids) = session(&["Mở đầu", "Kết luận"]);
    let target = r(&s, ids[0]);
    // Both after the same paragraph: the last one listed comes first.
    let calls = [
        call(
            "para.insert",
            json!({"target": target, "text": "1.1. Lý do", "style": "Heading2"}),
        ),
        call(
            "para.insert",
            json!({"target": target, "text": "Chương 1", "style": "Heading1"}),
        ),
    ];
    s.run_batch(&calls, &assistant(), false).expect("applies");
    let seen: Vec<(&str, Option<&str>)> = s
        .doc()
        .paragraphs()
        .map(|p| (p.text(), p.style()))
        .collect();
    assert_eq!(
        seen,
        [
            ("Mở đầu", None),
            ("Chương 1", Some("Heading1")),
            ("1.1. Lý do", Some("Heading2")),
            ("Kết luận", None)
        ]
    );
    let new = s.doc().block_ids().nth(1).expect("there");
    assert_eq!(labelled(&s, new).len(), 1);
}

// AI-F10, Scenario: Agent định dạng báo cáo theo mẫu FPT
#[test]
fn an_agents_styles_numbering_and_formats_are_tracked_one_undo_and_rejectable() {
    let (mut s, ids) = session(&["Mục tiêu", "Phạm vi"]);
    let before = s.doc().clone();
    let mut calls = Vec::new();
    for id in &ids {
        let target = r(&s, *id);
        calls.push(call(
            "para.set_style",
            json!({"target": target, "style": "Heading2"}),
        ));
        calls.push(call(
            "para.set_props",
            json!({"target": target, "list": "number", "align": "justify"}),
        ));
        calls.push(call(
            "text.format",
            json!({"target": target, "start": 0, "end": "Mục".len(), "format": {"font": "Times New Roman"}}),
        ));
    }
    s.run_batch(&calls, &agent(), false).expect("applies");
    for id in &ids {
        let p = s.doc().paragraph(*id).expect("known");
        assert_eq!(p.props().list, Some(ListKind::Number));
        assert_eq!(p.props().align, Align::Justify);
        assert_eq!(
            p.revisions().len(),
            3,
            "each change can be judged by itself"
        );
        assert!(
            p.revisions()
                .iter()
                .all(|r| r.author == "AI (Claude Desktop)")
        );
        assert!(
            labelled(&s, *id).is_empty(),
            "the agent wrote none of the text"
        );
    }
    let after = s.doc().clone();

    let mut undone = s.clone();
    assert!(undone.undo());
    assert!(!undone.can_undo(), "one batch is one step");
    assert_eq!(undone.doc(), &before);

    s.run(
        "agent.session.reject",
        &json!({"session": 7}),
        &Origin::User,
    )
    .expect("rejects");
    assert_ne!(s.doc(), &after);
    assert!(s.doc().paragraphs().eq(before.paragraphs()));
}

#[test]
fn an_agents_new_paragraph_is_tracked_and_goes_when_its_session_is_rejected() {
    let (mut s, ids) = session(&["Lời mở đầu"]);
    let target = r(&s, ids[0]);
    s.run(
        "para.insert",
        &json!({"target": target, "text": "Đoạn của agent."}),
        &agent(),
    )
    .expect("inserts");
    let new = s.doc().block_ids().nth(1).expect("there");
    let p = s.doc().paragraph(new).expect("known");
    assert!(
        p.revisions()
            .iter()
            .any(|r| r.kind == RevisionKind::Created)
    );
    assert_eq!(labelled(&s, new)[0].1, "Claude Desktop");
    s.run(
        "agent.session.reject",
        &json!({"session": 7}),
        &Origin::User,
    )
    .expect("rejects");
    assert_eq!(s.doc().paragraphs().count(), 1);
    assert!(s.undo(), "the decision can be undone");
    assert_eq!(s.doc().paragraphs().count(), 2);
}

/// A window tells by the version whether the pages it laid out are still of this document.
#[test]
fn the_version_changes_with_the_document_and_only_then() {
    let (mut s, ids) = session(&["Kết quả khảo sát", NFD]);
    let target = r(&s, ids[1]);
    let insert = |at: usize| json!({"target": target, "text": "Ồ! ", "at": at});
    let mut seen = vec![s.version()];
    s.run("text.insert", &insert(0), &Origin::User)
        .expect("inserts");
    seen.push(s.version());
    s.run_batch(&[call("text.insert", insert(0))], &agent(), false)
        .expect("applies");
    seen.push(s.version());
    assert!(s.undo());
    seen.push(s.version());
    assert!(s.redo());
    seen.push(s.version());
    let now = s.version();
    let mut each = seen.clone();
    each.sort_unstable();
    each.dedup();
    assert_eq!(each.len(), seen.len(), "{seen:?}");

    s.run_batch(&[call("text.insert", insert(0))], &agent(), true)
        .expect("a dry run");
    s.run("text.insert", &insert(9_999), &Origin::User)
        .expect_err("past the end");
    s.mark_saved();
    assert_eq!(s.version(), now);
}

// WRD-F14.3 gives agents character positions; the engine works in bytes.
#[test]
fn positions_can_be_given_in_characters() {
    for (text, start, end, word) in [
        ("Kết quả khảo sát", 4, 7, "quả"),
        (NFD, 0, 7, "Tie\u{302}\u{301}ng"),
    ] {
        let (mut s, ids) = session(&[text]);
        let target = r(&s, ids[0]);
        // The second call counts in the text the first one left.
        let calls = [
            call(
                "text.insert",
                json!({"target": target, "text": "Ồ! ", "at": 0}),
            ),
            call(
                "text.format",
                json!({"target": target, "start": start + 3, "end": end + 3, "format": {"bold": true}}),
            ),
        ];
        s.run_batch_at(&calls, &agent(), false, Positions::Chars)
            .expect("applies");
        let p = s.doc().paragraph(ids[0]).expect("known");
        let bold: Vec<&str> = p
            .spans()
            .into_iter()
            .filter(|(_, f)| f.bold == Some(true))
            .map(|(x, _)| &p.text()[x])
            .collect();
        assert_eq!(bold, [word]);
    }
}

#[test]
fn a_character_position_past_the_end_is_refused() {
    let (mut s, ids) = session(&["Ngắn"]);
    let target = r(&s, ids[0]);
    let calls = [call(
        "text.insert",
        json!({"target": target, "text": "x", "at": 5}),
    )];
    let err = s
        .run_batch_at(&calls, &agent(), false, Positions::Chars)
        .expect_err("refused");
    assert_eq!(err.error.code(), "not_a_char_boundary");
    assert_eq!(s.doc().paragraph(ids[0]).expect("known").text(), "Ngắn");
}
