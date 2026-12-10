//! vw-engine behaviour, from openspec/changes/vietword-add-agent-ready-core (capability
//! `vietword-agent`): WRD-F14.6 "Thay đổi của agent là đề xuất, lô lệnh nguyên tử, có chạy thử"
//! and WRD-F14.4 "Công cụ tự mô tả" (invalid parameters).

use serde_json::{Value, json};
use vw_doc::{BlockId, Document};
use vw_engine::{Call, Origin, Session};

fn agent() -> Origin {
    Origin::Agent {
        name: "Claude Desktop".into(),
        session: 1,
    }
}

/// A session over a report with five chapter titles in body style.
fn session() -> (Session, Vec<BlockId>) {
    let mut doc = Document::with_seed(3);
    let ids = (1..=5)
        .map(|n| doc.push_paragraph(&format!("Chương {n}. Nội dung chương {n}"), None))
        .collect();
    (Session::new(doc), ids)
}

fn set_style(session: &Session, id: BlockId, style: &str) -> Call {
    Call {
        command: "para.set_style".into(),
        params: json!({"target": session.doc().reference(id).expect("known"), "style": style}),
    }
}

fn reference(session: &Session, id: BlockId) -> Value {
    json!(session.doc().reference(id).expect("known"))
}

// Scenario: Tài liệu đang tắt theo dõi thay đổi
#[test]
fn agent_changes_are_tracked_even_when_tracking_is_off() {
    let (mut s, ids) = session();
    assert!(!s.tracking());
    let calls: Vec<Call> = ids[..4]
        .iter()
        .map(|id| set_style(&s, *id, "Heading1"))
        .collect();
    s.run_batch(&calls, &agent(), false).expect("applies");

    for id in &ids[..4] {
        let p = s.doc().paragraph(*id).expect("still there");
        assert_eq!(p.style(), Some("Heading1"));
        let revs = p.revisions();
        assert_eq!(revs.len(), 1, "one tracked change per paragraph");
        assert_eq!(revs[0].author, "AI (Claude Desktop)");
    }
    assert!(!s.tracking(), "the person's tracking setting is unchanged");

    // The person then types: not tracked, because their tracking is off.
    let typed = Call {
        command: "text.insert".into(),
        params: json!({"target": reference(&s, ids[4]), "text": " Thêm câu."}),
    };
    s.run(&typed.command, &typed.params, &Origin::User)
        .expect("types");
    let last = s.doc().paragraph(ids[4]).expect("there");
    assert!(last.text().ends_with(" Thêm câu."));
    assert!(last.revisions().is_empty());
}

#[test]
fn the_persons_edits_are_tracked_when_they_turned_tracking_on() {
    let (mut s, ids) = session();
    s.set_tracking(true);
    s.run(
        "text.insert",
        &json!({"target": reference(&s, ids[0]), "text": "!"}),
        &Origin::User,
    )
    .expect("types");
    let revs = s
        .doc()
        .paragraph(ids[0])
        .expect("there")
        .revisions()
        .to_vec();
    assert_eq!(revs.len(), 1);
    assert!(!revs[0].author.starts_with("AI"));
    assert_eq!(revs[0].agent_session, None);
}

// Scenario: Lô lệnh lỗi giữa chừng
#[test]
fn a_failing_command_leaves_the_document_and_undo_history_unchanged() {
    let (mut s, ids) = session();
    let gone = ids[4];
    let gone_ref = reference(&s, gone);
    s.run(
        "para.delete",
        &json!({"target": gone_ref.clone()}),
        &Origin::User,
    )
    .expect("deletes");
    let before = s.doc().clone();
    let depth = s.undo_depth();

    let mut calls: Vec<Call> = (0..10)
        .map(|k| set_style(&s, ids[k % 4], "Heading2"))
        .collect();
    calls[6] = Call {
        command: "para.set_style".into(),
        params: json!({"target": gone_ref, "style": "Heading2"}),
    };
    let err = s.run_batch(&calls, &agent(), false).expect_err("fails");

    assert_eq!(err.index, 6, "the seventh command is the one that failed");
    assert_eq!(err.error.code(), "stale_id");
    assert_eq!(s.doc(), &before, "nothing from the batch is applied");
    assert_eq!(s.undo_depth(), depth, "no undo step added");
}

// Scenario: Chạy thử trước khi áp dụng
#[test]
fn a_dry_run_lists_the_changes_and_changes_nothing() {
    let (mut s, ids) = session();
    let before = s.doc().clone();
    let calls: Vec<Call> = ids
        .iter()
        .map(|id| set_style(&s, *id, "Heading1"))
        .collect();

    let outcome = s.run_batch(&calls, &agent(), true).expect("dry run");

    assert_eq!(outcome.changes.len(), 5);
    for (change, id) in outcome.changes.iter().zip(&ids) {
        assert_eq!(json!(change.target), reference(&s, *id));
        assert_eq!(change.property, "style");
        assert_eq!(change.old, Value::Null);
        assert_eq!(change.new, json!("Heading1"));
    }
    assert_eq!(s.doc(), &before);
    assert!(!s.is_dirty());
    assert_eq!(s.undo_depth(), 0);
}

// Scenario (vietword-ai AI-F10): one Undo removes a whole agent batch.
#[test]
fn one_undo_removes_a_whole_agent_batch() {
    let (mut s, ids) = session();
    let before = s.doc().clone();
    let calls: Vec<Call> = ids
        .iter()
        .map(|id| set_style(&s, *id, "Heading1"))
        .collect();
    s.run_batch(&calls, &agent(), false).expect("applies");
    assert!(s.is_dirty());
    assert_ne!(s.doc(), &before);

    assert!(s.undo());
    assert_eq!(s.doc(), &before);
}

// Scenario: Tham số sai tên (WRD-F14.4)
#[test]
fn a_misspelled_parameter_is_refused_with_a_suggestion() {
    let (mut s, ids) = session();
    let before = s.doc().clone();
    let err = s
        .run(
            "para.set_style",
            &json!({"target": reference(&s, ids[0]), "styel": "Heading1"}),
            &agent(),
        )
        .expect_err("refused");
    assert_eq!(err.code(), "invalid_params");
    assert!(
        err.message_vi()
            .contains("Không có tham số 'styel'. Có phải 'style'?"),
        "{}",
        err.message_vi()
    );
    assert_eq!(s.doc(), &before);
}

#[test]
fn wrong_types_missing_parameters_and_unknown_commands_are_refused() {
    let (mut s, ids) = session();
    let target = reference(&s, ids[0]);
    let cases = [
        ("para.set_style", json!({"target": target, "style": 5})),
        ("para.set_style", json!({"style": "Heading1"})),
        (
            "para.set_style",
            json!({"target": "p:nothex!", "style": "Heading1"}),
        ),
    ];
    for (command, params) in cases {
        let err = s.run(command, &params, &agent()).expect_err("refused");
        assert!(
            ["invalid_params", "bad_reference"].contains(&err.code()),
            "{command} {params}: {}",
            err.code()
        );
    }
    let err = s
        .run("para.explode", &json!({}), &agent())
        .expect_err("refused");
    assert_eq!(err.code(), "unknown_command");
}

// WRD-F14.4: every command describes its parameters, so agents can discover them.
#[test]
fn every_command_describes_itself_in_vietnamese_and_english() {
    let s = Session::new(Document::with_seed(1));
    let list = s.commands();
    assert!(list.len() >= 3);
    for c in list {
        assert!(
            !c.description_vi.is_empty() && !c.description_en.is_empty(),
            "{}",
            c.id
        );
        assert!(c.params.iter().any(|p| p.required) || c.params.is_empty());
    }
}
