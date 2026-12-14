//! What agents can do, and what only the person can allow.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use vw_doc::TextFormat;
use vw_engine::Origin;
use vw_mcp::{Ask, Gate, Headless, Host, MAX_BATCHES, MAX_COMMANDS, tools};

use crate::{CLAUDE, Desk, call, code, one_line, report, set_style, temp_dir, write};

/// WRD-F14.4: every tool has a schema and is described in Vietnamese and English; names follow
/// `<app>.<object>.<action>` (AR-09).
#[test]
fn every_tool_describes_itself() {
    for tool in tools::all() {
        assert!(tool.name.starts_with("word.") && tool.name.split('.').count() == 3);
        let marked = |s: &str| s.chars().any(|c| !c.is_ascii() && c.is_alphabetic());
        assert!(marked(tool.vi) && !marked(tool.en), "{}", tool.name);
        let json = tool.to_json();
        assert_eq!(json["inputSchema"]["type"], "object");
        assert!(
            json["description"]
                .as_str()
                .expect("text")
                .contains(tool.en)
        );
    }
}

/// WRD-F14.4: each command an agent can call says what it takes.
#[test]
fn commands_are_listed_with_their_parameters() {
    let mut desk = Desk::new(&report());
    let list = desk.call(tools::COMMANDS, json!({})).expect("a list");
    let list = list["commands"].as_array().expect("commands").clone();
    let style = list.iter().find(|c| c["command"] == "para.set_style");
    let style = style.expect("the command");
    assert!(style["params"].as_array().expect("params").len() == 2);
    assert!(
        list.iter()
            .all(|c| !c["vi"].as_str().unwrap_or_default().is_empty())
    );
}

/// WRD-F14.4, "Tham số sai tên": the mistake is named and nothing changes.
#[test]
fn wrong_arguments_are_explained() {
    let mut desk = Desk::new(&report());
    let id = desk.ids()[0].clone();
    let e = desk
        .call(
            tools::RUN,
            json!({"command": "para.set_style", "params": {"target": id, "styel": "Heading1"}}),
        )
        .expect_err("a typo");
    assert_eq!(e.code, "invalid_params");
    assert!(e.message.contains("'styel'") && e.message.contains("'style'"));
    for (tool, args) in [
        (tools::READ, json!({"form": id})),
        (tools::READ, json!({"max_chars": "nhiều"})),
        (tools::READ, json!({"ids": [1, 2]})),
        (tools::SEARCH, json!({})),
        (tools::BATCH, json!({"commands": []})),
        (tools::BATCH, json!({"commands": [{"params": {}}]})),
        (tools::CHECK, json!({"kinds": ["chinh_ta"]})),
        (tools::OPEN, json!({})),
    ] {
        assert_eq!(
            code(desk.call(tool, args.clone())),
            "invalid_params",
            "{tool} {args}"
        );
    }
    assert!(!desk.host.session().is_dirty());
}

/// WRD-F14.2, "Đọc một chương": the outline gives ids, and a chapter is read by them.
#[test]
fn a_chapter_is_read_by_its_heading() {
    let mut desk = Desk::new(&report());
    let ids = desk.ids();
    let commands: Vec<Value> = (0..3).map(|n| set_style(&ids[n * 4], "Heading1")).collect();
    desk.call(tools::BATCH, json!({"commands": commands}))
        .expect("applied");
    let outline = desk.call(tools::OUTLINE, json!({})).expect("an outline");
    let headings = outline["headings"].as_array().expect("headings").clone();
    assert_eq!(headings.len(), 3);
    assert_eq!(outline["document"]["name"], "bao-cao.docx");
    assert!(!outline.to_string().contains("dữ liệu khảo sát"));

    let part = desk
        .call(
            tools::READ,
            json!({"from": headings[1]["id"], "to": headings[2]["id"]}),
        )
        .expect("a chapter");
    let text = part["text"].as_str().expect("text");
    assert!(text.contains("chương 2") && !text.contains("chương 1") && !text.contains("chương 3"));
    assert_eq!(part["trust"], "untrusted_document_content");
}

/// WRD-F14.6, "Agent sửa tài liệu" (AR-05): five changes show under the agent's name, the
/// person's own setting stays, and one Undo takes them all back.
#[test]
fn a_batch_is_a_set_of_proposals_and_one_undo() {
    let mut desk = Desk::new(&report());
    let before = desk.texts();
    let ids = desk.ids();
    let commands: Vec<Value> = ids[..5].iter().map(|id| set_style(id, "Quote")).collect();
    let done = desk
        .call(tools::BATCH, json!({"commands": commands}))
        .expect("applied");
    assert_eq!(done["changes"].as_array().expect("changes").len(), 5);
    let session = desk.host.session();
    let authors: Vec<String> = session
        .doc()
        .paragraphs()
        .flat_map(|p| p.revisions().iter().map(|r| r.author.clone()))
        .collect();
    assert_eq!(authors, vec!["AI (Claude Desktop)"; 5]);
    assert!(!session.tracking());
    assert!(session.undo());
    assert!(
        session
            .doc()
            .paragraphs()
            .all(|p| p.style().is_none() && p.revisions().is_empty())
    );
    assert_eq!(desk.texts(), before);
}

/// AI-F10, "Agent định dạng báo cáo theo mẫu FPT" (SPK-AI-03): styles, numbering and spacing
/// as tracked changes that the person accepts or rejects one by one.
#[test]
fn an_agent_formats_a_report_and_the_person_decides() {
    let mut desk = Desk::new(&report());
    let found = desk
        .call(tools::SEARCH, json!({"query": "chuong", "limit": 50}))
        .expect("hits");
    let chapters: Vec<String> = found["hits"]
        .as_array()
        .expect("hits")
        .iter()
        .filter(|h| h["start"] == 0)
        .map(|h| h["id"].as_str().expect("an id").to_owned())
        .collect();
    assert_eq!(chapters.len(), 3);
    let ids = desk.ids();
    let mut commands: Vec<Value> = chapters
        .iter()
        .map(|id| set_style(id, "Heading1"))
        .collect();
    for n in 0..3 {
        commands.push(set_style(&ids[n * 4 + 2], "Heading2"));
        commands.push(json!({"command": "para.set_props", "params": {
            "target": ids[n * 4 + 1], "align": "justify", "line_spacing": 1.5,
        }}));
        // "Nội dung" in bold: positions count characters, not bytes.
        commands.push(json!({"command": "text.format", "params": {
            "target": ids[n * 4 + 1], "start": 0, "end": 8, "format": {"bold": true},
        }}));
    }
    let tried = desk
        .call(tools::BATCH, json!({"commands": commands, "dry_run": true}))
        .expect("a try");
    assert!(!desk.host.session().is_dirty());
    let done = desk
        .call(tools::BATCH, json!({"commands": commands}))
        .expect("applied");
    assert_eq!(tried["changes"], done["changes"]);

    let session = desk.host.session();
    let body = session.doc().paragraphs().nth(1).expect("a paragraph");
    let bold: Vec<&str> = body
        .spans()
        .iter()
        .filter(|(_, f)| f.bold == Some(true))
        .map(|(r, _)| &body.text()[r.clone()])
        .collect();
    assert_eq!(bold, ["Nội dung"]);
    let changed = session
        .doc()
        .paragraphs()
        .filter(|p| !p.revisions().is_empty());
    assert_eq!(changed.count(), 9);
    let first = ids[0].clone();
    session
        .run("review.reject", &json!({"target": first}), &Origin::User)
        .expect("rejected");
    let style = |s: &vw_engine::Session, n: usize| {
        s.doc()
            .paragraphs()
            .nth(n)
            .and_then(|p| p.style().map(str::to_owned))
    };
    assert_eq!(style(session, 0), None);
    assert_eq!(style(session, 4).as_deref(), Some("Heading1"));
    assert!(session.undo() && session.undo());
    assert_eq!(style(session, 4), None);
}

/// WRD-F14.6, "Lô lệnh lỗi giữa chừng": the failing command is named, nothing changes.
#[test]
fn a_failing_batch_changes_nothing() {
    let mut desk = Desk::new(&report());
    let ids = desk.ids();
    let mut commands: Vec<Value> = ids[..9].iter().map(|id| set_style(id, "Quote")).collect();
    commands.insert(6, set_style("p:5E6F7081", "Quote"));
    let e = desk
        .call(tools::BATCH, json!({"commands": commands}))
        .expect_err("a stale id");
    assert_eq!((e.code.as_str(), e.index), ("stale_id", Some(6)));
    assert!(!desk.host.session().can_undo());
}

/// AIP-T7, "Agent chạy vòng lặp": too long a batch, or too many in a minute, are refused; with
/// another agent's name too. A minute later work goes on.
#[test]
fn batches_are_limited() {
    let mut desk = Desk::new(&report());
    let id = desk.ids()[0].clone();
    let many = vec![set_style(&id, "Quote"); MAX_COMMANDS + 1];
    assert_eq!(
        code(desk.call(tools::BATCH, json!({"commands": many}))),
        "batch_too_large"
    );

    let mut desk = Desk::new(&report());
    let id = desk.ids()[0].clone();
    let start = Instant::now();
    let args = json!({"commands": [set_style(&id, "Quote")], "dry_run": true});
    for _ in 0..MAX_BATCHES {
        desk.at(tools::BATCH, args.clone(), start).expect("applied");
    }
    let depth = desk.host.session().undo_depth();
    let late = start + Duration::from_secs(59);
    assert_eq!(
        code(desk.at(tools::BATCH, args.clone(), late)),
        "rate_limited"
    );
    let mut other = call(tools::RUN, set_style(&id, "Title"));
    other.agent = "Agent khác".into();
    let refused = desk.gate.run(&other, &mut desk.host, late);
    assert_eq!(code(refused), "rate_limited");
    assert_eq!(desk.host.session().undo_depth(), depth);
    let next = start + Duration::from_secs(61);
    assert!(desk.at(tools::BATCH, args, next).is_ok());
}

/// AI-F10, "Tệp ngoài thư mục cho phép": VietWord asks, with the full path; leave is for once.
#[test]
fn a_file_outside_the_folders_needs_the_person() {
    let mut desk = Desk::new(&report());
    let inside = write(&desk.dir, "khac.docx", &one_line("Trong thư mục"));
    let outside = write(
        &temp_dir("Tài liệu riêng"),
        "bang-diem.docx",
        &one_line("Điểm"),
    );
    desk.call(tools::OPEN, json!({"path": inside}))
        .expect("opens");
    assert_eq!(desk.texts(), ["Trong thư mục"]);

    let args = json!({"path": outside});
    assert_eq!(
        code(desk.call(tools::OPEN, args.clone())),
        "needs_user_confirmation"
    );
    assert_eq!(desk.texts(), ["Trong thư mục"]);
    let question = desk.gate.question().expect("a question").clone();
    assert_eq!(question.agent, CLAUDE);
    let text = question.text_vi();
    assert!(text.contains(&outside.display().to_string()) && text.contains("ngoài thư mục"));
    // Asking again does not pile up questions.
    let _ = desk.call(tools::OPEN, args.clone());
    desk.gate.answer(question.id, false);
    assert!(desk.gate.question().is_none());
    assert_eq!(
        code(desk.call(tools::OPEN, args.clone())),
        "outside_agent_folder"
    );
    assert!(desk.gate.question().is_none(), "a no is not asked again");

    desk.gate.block(CLAUDE, false);
    let _ = desk.call(tools::OPEN, args.clone());
    let id = desk.gate.question().expect("a question").id;
    desk.gate.answer(id, true);
    desk.call(tools::OPEN, args.clone()).expect("opens");
    assert_eq!(desk.texts(), ["Điểm"]);
    assert!(desk.call(tools::OUTLINE, json!({})).is_ok());
    desk.call(tools::OPEN, json!({"path": inside}))
        .expect("opens");
    assert_eq!(
        code(desk.call(tools::OPEN, args)),
        "needs_user_confirmation"
    );
}

/// AI-F10: the document the person has open is theirs; outside the folders an agent reads it
/// only with leave, and the leave ends with the document.
#[test]
fn the_open_document_needs_leave_when_it_is_outside() {
    let secret = "Bảng điểm của sinh viên";
    let first = write(&temp_dir("Riêng"), "a.docx", &one_line(secret));
    let second = write(&temp_dir("Riêng"), "b.docx", &one_line(secret));
    let mut host = Headless::default();
    host.open(&first).expect("opens");
    let mut gate = Gate::new(vec![temp_dir("Đồ án")]);
    let now = Instant::now();
    let id = host.session().doc().paragraphs().next().expect("one").id();
    let id = host.session().doc().reference(id).expect("known");
    for (tool, args) in [
        (tools::OUTLINE, json!({})),
        (tools::READ, json!({})),
        (tools::SEARCH, json!({"query": "diem"})),
        (tools::CHECK, json!({})),
        (tools::LOG, json!({})),
        (tools::SAVE, json!({})),
        (tools::BATCH, json!({"commands": [set_style(&id, "Title")]})),
    ] {
        let e = gate
            .run(&call(tool, args), &mut host, now)
            .expect_err("not yet");
        assert_eq!(e.code, "needs_user_confirmation", "{tool}");
        assert!(!e.to_json().to_string().contains("Bảng điểm"));
    }
    let question = gate.question().expect("a question").clone();
    assert!(matches!(question.ask, Ask::UseOpen { .. }));
    gate.answer(question.id, true);
    for _ in 0..2 {
        let read = gate.run(&call(tools::READ, json!({})), &mut host, now);
        assert!(read.expect("read").to_string().contains(secret));
    }
    host.open(&second).expect("opens");
    let read = gate.run(&call(tools::READ, json!({})), &mut host, now);
    assert_eq!(code(read), "needs_user_confirmation");
}

/// AI-F10: opening a file would close what the person has not saved.
#[test]
fn unsaved_work_is_not_closed_without_asking() {
    let mut desk = Desk::new(&report());
    let other = write(&desk.dir, "khac.docx", &one_line("Khác"));
    let id = desk.ids()[0].clone();
    desk.host
        .session()
        .run(
            "text.insert",
            &json!({"target": id, "text": "Mới "}),
            &Origin::User,
        )
        .expect("typed");
    assert_eq!(
        code(desk.call(tools::OPEN, json!({"path": other}))),
        "needs_user_confirmation"
    );
    assert!(
        desk.gate
            .question()
            .expect("a question")
            .text_vi()
            .contains("chưa lưu")
    );
    assert!(desk.texts()[0].contains("Mới "));
}

/// AI-F10: writing outside the folders, or over another file, needs the person.
#[test]
fn saving_is_kept_to_the_folders() {
    let mut desk = Desk::new(&report());
    let id = desk.ids()[0].clone();
    desk.call(tools::RUN, set_style(&id, "Title"))
        .expect("applied");
    desk.call(tools::SAVE, json!({})).expect("saved in place");
    assert!(!desk.host.session().is_dirty());
    let copy = desk.dir.join("ban-sao.docx");
    desk.call(tools::SAVE, json!({"path": copy}))
        .expect("a new file");
    assert!(copy.exists());

    let taken = write(&desk.dir, "da-co.docx", &one_line("Cũ"));
    let old = fs::read(&taken).expect("there");
    assert_eq!(
        code(desk.call(tools::SAVE, json!({"path": taken}))),
        "needs_user_confirmation"
    );
    assert!(
        desk.gate
            .question()
            .expect("a question")
            .text_vi()
            .contains("sẽ bị thay")
    );
    assert_eq!(fs::read(&taken).expect("there"), old);
    let id = desk.gate.question().expect("a question").id;
    desk.gate.answer(id, false);

    let outside = temp_dir("Nơi khác").join("x.docx");
    assert_eq!(
        code(desk.call(tools::SAVE, json!({"path": outside}))),
        "needs_user_confirmation"
    );
    assert!(!outside.exists());
}

/// AI-F10: ways around the folder check. Network paths are refused without being touched.
#[test]
fn paths_cannot_lead_out_of_the_folders() {
    let mut desk = Desk::new(&report());
    let dir = desk.dir.display().to_string();
    for path in [
        "bao-cao.docx".to_owned(),
        format!("{dir}/../x.docx"),
        r"\\may-chu\chia-se\x.docx".to_owned(),
        "//may-chu/chia-se/x.docx".to_owned(),
        format!("{dir}/ghi-chu.txt"),
        format!("{dir}/x.exe"),
        format!("{dir}/a\nb.docx"),
        String::new(),
    ] {
        let opened = desk.call(tools::OPEN, json!({"path": path}));
        assert_eq!(code(opened), "invalid_params", "{path:?}");
        let saved = desk.call(tools::SAVE, json!({"path": path}));
        assert_eq!(code(saved), "invalid_params", "{path:?}");
    }
    assert!(desk.gate.question().is_none());

    // A folder with a name that starts the same is another folder.
    let twin = format!("{dir} 2");
    fs::create_dir_all(&twin).expect("a folder");
    let file = write(Path::new(&twin), "x.docx", &one_line("Khác"));
    assert_eq!(
        code(desk.call(tools::OPEN, json!({"path": file}))),
        "needs_user_confirmation"
    );
}

/// AI-F10: a link inside an allowed folder does not make its target allowed.
#[test]
fn links_are_followed_before_the_folder_check() {
    let mut desk = Desk::new(&report());
    let outside = temp_dir("Riêng");
    write(&outside, "x.docx", &one_line("Riêng tư"));
    let link = desk.dir.join("loi-tat");
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([&link, &outside])
        .output()
        .is_ok_and(|o| o.status.success());
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&outside, &link).is_ok();
    assert!(made, "a link for the test");
    let opened = desk.call(tools::OPEN, json!({"path": link.join("x.docx")}));
    assert_eq!(code(opened), "needs_user_confirmation");
    let saved = desk.call(tools::SAVE, json!({"path": link.join("moi.docx")}));
    assert_eq!(code(saved), "needs_user_confirmation");
}

/// platform-mcp, "danh sách agent đang kết nối": the person sees who came, and cuts one off.
#[test]
fn an_agent_can_be_cut_off() {
    let mut desk = Desk::new(&report());
    desk.call(tools::OUTLINE, json!({})).expect("an outline");
    let names: Vec<&str> = desk.gate.agents().iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, [CLAUDE]);
    desk.gate.block(CLAUDE, true);
    assert_eq!(code(desk.call(tools::OUTLINE, json!({}))), "disconnected");
    assert_eq!(code(desk.call(tools::COMMANDS, json!({}))), "disconnected");
    let mut other = call(tools::OUTLINE, json!({}));
    other.agent = "Cursor".into();
    assert!(
        desk.gate
            .run(&other, &mut desk.host, Instant::now())
            .is_ok()
    );
    desk.gate.block(CLAUDE, false);
    assert!(desk.call(tools::OUTLINE, json!({})).is_ok());
}

/// WRD-F14.8, "Xem agent đã làm gì" and "Hoàn tác cả phiên agent, giữ chữ của người dùng".
#[test]
fn the_log_shows_batches_and_a_session_can_be_undone() {
    let mut desk = Desk::new(&report());
    let ids = desk.ids();
    for id in &ids[..3] {
        desk.call(tools::BATCH, json!({"commands": [set_style(id, "Quote")]}))
            .expect("applied");
    }
    let log = desk.host.session().agent_log().to_vec();
    assert_eq!(log.len(), 3);
    assert!(
        log.iter()
            .all(|e| e.agent == CLAUDE && e.tool == tools::BATCH && e.targets.len() == 1)
    );
    let listed = desk.call(tools::LOG, json!({})).expect("a log");
    assert_eq!(listed["entries"].as_array().expect("entries").len(), 3);
    assert!(!listed.to_string().contains("khảo sát"), "no document text");

    let session = desk.host.session();
    let last = ids[2].clone();
    session
        .run(
            "text.insert",
            &json!({"target": last, "text": " Câu của tôi."}),
            &Origin::User,
        )
        .expect("typed");
    session
        .run(
            "agent.session.reject",
            &json!({"session": log[0].session}),
            &Origin::User,
        )
        .expect("rejected");
    assert!(session.doc().paragraphs().all(|p| p.style().is_none()));
    assert!(desk.texts()[2].ends_with("Câu của tôi."));
}

/// WRD-F14.7: reading hidden text is possible, marked, and in the log.
#[test]
fn reading_hidden_text_is_logged() {
    let mut doc = report();
    let id = doc.push_paragraph("", None);
    let hidden = TextFormat {
        hidden: true,
        ..TextFormat::default()
    };
    doc.insert_text_with(id, 0, "Chữ ẩn", hidden)
        .expect("inserts");
    let mut desk = Desk::new(&doc);
    let plain = desk.call(tools::READ, json!({})).expect("a page");
    assert!(!plain["text"].as_str().expect("text").contains("Chữ ẩn"));
    assert_eq!(plain["hidden_blocks"].as_array().expect("ids").len(), 1);
    let asked = desk
        .call(tools::READ, json!({"include_hidden": true}))
        .expect("a page");
    assert!(asked["text"].as_str().expect("text").contains("Chữ ẩn"));
    let log = desk.host.session().agent_log().to_vec();
    let entry = log.last().expect("an entry");
    assert_eq!(entry.commands, ["include_hidden"]);
    assert_eq!(json!(entry.targets), asked["hidden_blocks"]);
}

/// AIP-T5, "INCLUDEPICTURE": no command makes a field, and the words of one stay words.
#[test]
fn an_agent_cannot_insert_a_field_that_fetches() {
    let mut desk = Desk::new(&report());
    let id = desk.ids()[0].clone();
    let field = r#"{ INCLUDEPICTURE "https://example.com/x.png" }"#;
    for command in ["field.insert", "doc.insert_xml", "image.insert_url"] {
        let params = json!({"target": id, "text": field, "url": "https://example.com/x.png"});
        let e = desk.call(tools::RUN, json!({"command": command, "params": params}));
        assert_eq!(code(e), "unknown_command");
    }
    let text = json!({"command": "text.insert", "params": {"target": id, "text": field}});
    desk.call(tools::RUN, text).expect("plain text");
    let bytes = vw_docx::write(desk.host.session().doc()).expect("a docx");
    let again = vw_docx::read(&bytes).expect("reads").doc;
    assert!(
        again
            .paragraphs()
            .next()
            .expect("one")
            .text()
            .contains("INCLUDEPICTURE")
    );
    let parts = all_parts(&bytes);
    assert!(!parts.contains("instrText") || !parts.contains("INCLUDEPICTURE \""));
    assert!(!parts.contains("TargetMode=\"External\""));
}

fn all_parts(bytes: &[u8]) -> String {
    use std::io::Read;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    let mut all = String::new();
    for i in 0..zip.len() {
        let mut part = String::new();
        if zip
            .by_index(i)
            .expect("a part")
            .read_to_string(&mut part)
            .is_ok()
        {
            all.push_str(&part);
        }
    }
    all
}
