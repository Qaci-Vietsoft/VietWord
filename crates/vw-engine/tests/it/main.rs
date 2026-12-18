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
        // Settings commands (page.setup, review.accept…) take only optional parameters; what
        // matters to an agent is that each parameter is named once and typed.
        let mut names: Vec<&str> = c.params.iter().map(|p| p.name).collect();
        names.sort_unstable();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "{}: a parameter named twice", c.id);
        assert!(c.params.iter().all(|p| !p.name.is_empty()), "{}", c.id);
        if c.params.iter().any(|p| p.name == "target") && !c.id.starts_with("review.") {
            assert!(
                c.params.iter().any(|p| p.name == "target" && p.required),
                "{}: an edit names its target",
                c.id
            );
        }
    }
}

// --- WRD-F14.8 "Nhật ký hoạt động agent và hoàn tác cả phiên" ---

fn agent_in(session: u64) -> Origin {
    Origin::Agent {
        name: "Claude Desktop".into(),
        session,
    }
}

// Scenario: Xem agent đã làm gì
#[test]
fn the_log_has_one_row_per_agent_call_with_time_agent_tool_and_count() {
    let (mut s, ids) = session();
    let batches = [&ids[0..1], &ids[1..3], &ids[3..5]];
    for batch in batches {
        let calls: Vec<Call> = batch
            .iter()
            .map(|id| set_style(&s, *id, "Heading1"))
            .collect();
        s.run_batch(&calls, &agent(), false).expect("applies");
    }
    s.run(
        "para.set_style",
        &set_style(&s, ids[0], "Heading2").params,
        &Origin::User,
    )
    .expect("the person's own edit is not logged");

    let log = s.agent_log();
    assert_eq!(log.len(), 3);
    for (entry, batch) in log.iter().zip(batches) {
        assert!(entry.at_ms > 0);
        assert_eq!(entry.agent, "Claude Desktop");
        assert_eq!(entry.tool, "word.batch.apply");
        assert_eq!(entry.targets.len(), batch.len(), "objects changed");
        assert_eq!(entry.outcome, "ok");
    }
    assert!(log.windows(2).all(|w| w[0].at_ms <= w[1].at_ms));
}

#[test]
fn the_log_records_failures_and_dry_runs_but_no_document_text() {
    let (mut s, ids) = session();
    let secret = "Nội dung bí mật của luận văn";
    let insert = Call {
        command: "text.insert".into(),
        params: json!({"target": reference(&s, ids[0]), "text": secret}),
    };
    s.run_batch(std::slice::from_ref(&insert), &agent(), true)
        .expect("dry run");
    s.run(&insert.command, &insert.params, &agent())
        .expect("applies");
    let gone = json!({"target": "p:00000001", "style": "Heading1"});
    s.run("para.set_style", &gone, &agent())
        .expect_err("no such block");

    let log = s.agent_log();
    assert_eq!(log.len(), 3);
    assert!(log[0].dry_run);
    assert_eq!(log[1].tool, "word.command.run");
    assert_eq!(log[1].commands, ["text.insert"]);
    assert_eq!(log[2].outcome, "stale_id");
    let exported = s.agent_log_json().to_string();
    assert!(
        !exported.contains("bí mật"),
        "the log keeps ids, never text"
    );
    assert!(exported.contains(&reference(&s, ids[0]).as_str().expect("str").to_owned()));
}

#[test]
fn the_log_keeps_at_most_1000_entries() {
    let (mut s, ids) = session();
    let call = set_style(&s, ids[0], "Heading1");
    for _ in 0..1_005 {
        s.run(&call.command, &call.params, &agent()).expect("runs");
    }
    assert_eq!(s.agent_log().len(), 1_000);
}

// Scenario: Hoàn tác cả phiên agent, giữ chữ của người dùng
#[test]
fn rejecting_an_agent_session_undoes_its_changes_and_keeps_the_persons_typing() {
    let mut doc = Document::with_seed(11);
    let ids: Vec<BlockId> = (1..=20)
        .map(|n| doc.push_paragraph(&format!("Mục {n}"), None))
        .collect();
    let mut s = Session::new(doc);
    let before = s.doc().clone();

    let calls: Vec<Call> = ids
        .iter()
        .map(|id| set_style(&s, *id, "Heading2"))
        .collect();
    s.run_batch(&calls, &agent_in(7), false).expect("applies");
    let last = *ids.last().expect("20");
    let note = Call {
        command: "text.insert".into(),
        params: json!({"target": reference(&s, last), "text": " (AI thêm)"}),
    };
    s.run(&note.command, &note.params, &agent_in(8))
        .expect("another agent session");
    s.run(
        "text.insert",
        &json!({"target": reference(&s, last), "text": " Câu tôi gõ."}),
        &Origin::User,
    )
    .expect("the person types");

    let out = s
        .run(
            "agent.session.reject",
            &json!({"session": 7}),
            &Origin::User,
        )
        .expect("rejects");
    assert_eq!(out["changes"].as_array().map(Vec::len), Some(20));
    for id in &ids {
        let p = s.doc().paragraph(*id).expect("still there");
        assert_eq!(p.style(), before.paragraph(*id).expect("known").style());
    }
    let p = s.doc().paragraph(last).expect("known");
    assert_eq!(
        p.text(),
        "Mục 20 (AI thêm) Câu tôi gõ.",
        "session 8 and the person's text stay"
    );
    assert_eq!(p.revisions().len(), 1, "only session 8's mark is left");

    assert!(s.undo(), "the reject is one undo step");
    assert_eq!(
        s.doc().paragraph(ids[0]).expect("known").style(),
        Some("Heading2")
    );
}

#[test]
fn accepting_an_agent_session_keeps_its_changes_without_marks() {
    let (mut s, ids) = session();
    let calls: Vec<Call> = ids
        .iter()
        .map(|id| set_style(&s, *id, "Heading1"))
        .collect();
    s.run_batch(&calls, &agent(), false).expect("applies");
    s.run(
        "agent.session.accept",
        &json!({"session": 1}),
        &Origin::User,
    )
    .expect("accepts");
    for id in &ids {
        let p = s.doc().paragraph(*id).expect("known");
        assert_eq!(p.style(), Some("Heading1"));
        assert!(p.revisions().is_empty());
    }
}

// An agent's changes are proposals: it cannot accept or reject a session itself (AR-05).
#[test]
fn an_agent_cannot_accept_or_reject_a_session() {
    let (mut s, ids) = session();
    let call = set_style(&s, ids[0], "Heading1");
    s.run(&call.command, &call.params, &agent())
        .expect("applies");
    for command in ["agent.session.accept", "agent.session.reject"] {
        let err = s
            .run(command, &json!({"session": 1}), &agent())
            .expect_err("the person decides");
        assert_eq!(err.code(), "user_only");
    }
    assert_eq!(
        s.doc().paragraph(ids[0]).expect("known").revisions().len(),
        1
    );
}

// --- Editing commands the app's Home tab uses (WRD-F1.1–F1.4), redo, typing as one undo step ---

fn one_para(text: &str) -> (Session, BlockId) {
    let mut doc = Document::with_seed(17);
    let id = doc.push_paragraph(text, None);
    (Session::new(doc), id)
}

fn user(s: &mut Session, command: &str, params: Value) -> Value {
    s.run(command, &params, &Origin::User)
        .unwrap_or_else(|e| panic!("{command}: {}", e.message_vi()))
}

#[test]
fn formatting_a_range_reports_the_change() {
    let (mut s, id) = one_para("Đại học FPT");
    let r = reference(&s, id);
    let out = user(
        &mut s,
        "text.format",
        json!({"target": r, "start": "Đại học ".len(), "end": "Đại học FPT".len(), "format": {"bold": true, "color": "#C00000", "size": 14}}),
    );
    assert_eq!(out["changes"][0]["property"], "format");
    let p = s.doc().paragraph(id).expect("known");
    let (range, f) = p.spans()[1].clone();
    assert_eq!(&p.text()[range], "FPT");
    assert_eq!(
        (f.bold, f.color, f.size_pt),
        (Some(true), Some([0xC0, 0, 0]), Some(14.0))
    );

    user(
        &mut s,
        "text.format",
        json!({"target": r, "start": 0, "end": "Đại học FPT".len(), "clear": true}),
    );
    assert_eq!(
        s.doc().paragraph(id).expect("known").runs().len(),
        1,
        "back to plain text"
    );
}

#[test]
fn a_bad_format_value_is_explained() {
    let (mut s, id) = one_para("abc");
    let r = reference(&s, id);
    for format in [
        json!({"bold": "có"}),
        json!({"color": "đỏ"}),
        json!({"weight": 700}),
    ] {
        let err = s
            .run(
                "text.format",
                &json!({"target": r, "start": 0, "end": 1, "format": format}),
                &Origin::User,
            )
            .expect_err("refused");
        assert_eq!(err.code(), "invalid_params");
        assert!(!err.message_vi().is_empty());
    }
}

#[test]
fn typing_with_a_format_uses_it() {
    let (mut s, id) = one_para("Chữ ");
    let r = reference(&s, id);
    user(
        &mut s,
        "text.insert",
        json!({"target": r, "text": "đậm", "format": {"bold": true}}),
    );
    let p = s.doc().paragraph(id).expect("known");
    assert_eq!(p.spans()[1].1.bold, Some(true));
}

#[test]
fn enter_backspace_and_delete_are_commands() {
    let (mut s, id) = one_para("Dòng mộtDòng hai");
    let r = reference(&s, id);
    user(
        &mut s,
        "para.split",
        json!({"target": r, "at": "Dòng một".len()}),
    );
    let texts: Vec<String> = s.doc().paragraphs().map(|p| p.text().to_owned()).collect();
    assert_eq!(texts, ["Dòng một", "Dòng hai"]);

    user(
        &mut s,
        "text.delete",
        json!({"target": r, "start": 0, "end": "Dòng ".len()}),
    );
    user(&mut s, "para.merge_next", json!({"target": r}));
    assert_eq!(s.doc().paragraph(id).expect("known").text(), "mộtDòng hai");
    assert_eq!(s.doc().paragraphs().count(), 1);
}

#[test]
fn paragraph_props_are_a_command_with_checked_values() {
    let (mut s, id) = one_para("Mục một");
    let r = reference(&s, id);
    user(
        &mut s,
        "para.set_props",
        json!({"target": r, "align": "center", "list": "bullet", "indent": 1, "line_spacing": 1.5}),
    );
    let props = s.doc().paragraph(id).expect("known").props().clone();
    assert_eq!(props.align, vw_doc::Align::Center);
    assert_eq!(props.list, Some(vw_doc::ListKind::Bullet));
    assert_eq!((props.indent, props.line_spacing), (1, Some(1.5)));

    user(&mut s, "para.set_props", json!({"target": r, "list": null}));
    let props = s.doc().paragraph(id).expect("known").props().clone();
    assert_eq!(props.list, None, "null takes the list off");
    assert_eq!(
        props.align,
        vw_doc::Align::Center,
        "what is not named stays"
    );

    let err = s
        .run(
            "para.set_props",
            &json!({"target": r, "align": "giữa"}),
            &Origin::User,
        )
        .expect_err("refused");
    assert_eq!(err.code(), "invalid_params");
}

// These edits cannot be recorded as tracked changes yet, so agents may not make them (AR-05).
// Deleting text can (a tracked deletion, tabs::an_agents_deletion_is_tracked_and_keeps_the_text),
// and so can formats and paragraph properties
// (assistant::an_agents_styles_numbering_and_formats_are_tracked_one_undo_and_rejectable).
#[test]
fn edits_that_cannot_be_tracked_are_refused_to_agents() {
    let (mut s, id) = one_para("Văn bản");
    let r = reference(&s, id);
    for (command, params) in [
        ("para.split", json!({"target": r, "at": 1})),
        ("para.merge_next", json!({"target": r})),
    ] {
        let err = s.run(command, &params, &agent()).expect_err("refused");
        assert_eq!(err.code(), "unsupported", "{command}");
    }
    assert_eq!(s.doc().paragraph(id).expect("known").text(), "Văn bản");
}

#[test]
fn redo_brings_back_what_undo_took_until_a_new_edit() {
    let (mut s, id) = one_para("a");
    let r = reference(&s, id);
    assert!(!s.can_undo() && !s.can_redo());
    user(&mut s, "text.insert", json!({"target": r, "text": "b"}));
    assert!(s.undo());
    assert!(s.can_redo());
    assert!(s.redo());
    assert_eq!(s.doc().paragraph(id).expect("known").text(), "ab");
    assert!(s.undo());
    user(&mut s, "text.insert", json!({"target": r, "text": "c"}));
    assert!(!s.can_redo(), "a new edit drops what could be redone");
    assert!(!s.redo());
}

#[test]
fn typing_in_a_row_is_one_undo_step() {
    let (mut s, id) = one_para("");
    let r = reference(&s, id);
    for ch in ["X", "i", "n"] {
        s.run_grouped(
            "text.insert",
            &json!({"target": r, "text": ch}),
            &Origin::User,
            "typing",
        )
        .expect("types");
    }
    s.break_group();
    s.run_grouped(
        "text.insert",
        &json!({"target": r, "text": " chào"}),
        &Origin::User,
        "typing",
    )
    .expect("types");
    assert_eq!(s.undo_depth(), 2);
    assert!(s.undo());
    assert_eq!(s.doc().paragraph(id).expect("known").text(), "Xin");
}

#[test]
fn saving_clears_the_dirty_mark_until_the_next_edit() {
    let (mut s, id) = one_para("a");
    let r = reference(&s, id);
    user(&mut s, "text.insert", json!({"target": r, "text": "b"}));
    assert!(s.is_dirty());
    s.mark_saved();
    assert!(!s.is_dirty());
    assert!(s.undo());
    assert!(
        s.is_dirty(),
        "undo after a save changes the file's content again"
    );
}

mod assistant;
mod mailmerge;
mod tabs;

// WRD-F12.6, Scenario: Làm thư chúc Giáng sinh: a new paragraph goes in with its stretches of
// bold and colour, centred, in one command; the stretches must make up its text.
#[test]
fn a_paragraph_goes_in_with_stretches_of_format_and_its_alignment() {
    let (mut s, ids) = session();
    let greeting = "Kính gửi Quý khách,";
    let params = json!({
        "target": reference(&s, ids[0]),
        "text": greeting,
        "align": "center",
        "runs": [
            {"text": "Kính gửi ", "format": {"bold": true}},
            {"text": "Quý khách", "format": {"color": "#B71C1C"}},
            {"text": ","}
        ]
    });
    let assistant = Origin::Assistant {
        model: "haiku".into(),
    };
    s.run("para.insert", &params, &assistant).expect("inserted");
    let p = s.doc().paragraphs().nth(1).expect("the new paragraph");
    assert_eq!(p.text(), greeting);
    assert_eq!(p.props().align, vw_doc::Align::Center);
    let at = |needle: &str| {
        let start = greeting.find(needle).expect("in the text");
        p.spans()
            .into_iter()
            .find(|(r, _)| r.contains(&start))
            .map(|(_, f)| f.clone())
            .expect("a span")
    };
    assert_eq!(at("Kính").bold, Some(true));
    assert_eq!(at("Quý").color, Some([0xB7, 0x1C, 0x1C]));
    assert_eq!(at("Quý").bold, None, "each stretch its own format");
    assert!(at(",").ai.is_some(), "labelled as written by AI");

    let wrong = json!({
        "target": reference(&s, ids[0]),
        "text": greeting,
        "runs": [{"text": "Kính gửi"}]
    });
    let err = s
        .run("para.insert", &wrong, &assistant)
        .expect_err("stretches that do not make up the text are refused");
    assert_eq!(err.code(), "invalid_params");
}
