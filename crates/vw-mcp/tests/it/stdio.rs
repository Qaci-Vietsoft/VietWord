//! The way in for agents that start a program: one JSON message a line.

use std::io::{self, BufReader, Cursor, Read};
use std::sync::Mutex;
use std::sync::mpsc::{self, Sender};
use std::time::Instant;

use serde_json::{Value, json};
use vw_mcp::{Gate, Headless, ToolCall, ToolError, rpc, stdio, tools};

use crate::{CLAUDE, one_line, report, set_style, temp_dir, write};

fn lines(messages: &[Value]) -> Cursor<String> {
    Cursor::new(messages.iter().map(|m| format!("{m}\n")).collect())
}

fn answers(out: Vec<u8>) -> Vec<Value> {
    let out = String::from_utf8(out).expect("UTF-8");
    out.lines()
        .map(|l| serde_json::from_str(l).expect("JSON"))
        .collect()
}

fn find(answers: &[Value], id: u64) -> &Value {
    answers.iter().find(|a| a["id"] == id).expect("an answer")
}

/// What a tool answered, as text.
fn text(answers: &[Value], id: u64) -> &str {
    let result = &find(answers, id)["result"];
    result["content"][0]["text"].as_str().expect("text")
}

fn request(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

fn hello() -> Value {
    let params = json!({
        "protocolVersion": "2025-11-25",
        "capabilities": {},
        "clientInfo": {"name": CLAUDE, "version": "1"},
    });
    request(1, "initialize", params)
}

/// platform-mcp, "Ứng dụng chưa mở": the agent connects and lists tools; a call says what is
/// missing.
#[test]
fn an_agent_connects_before_the_app_is_open() {
    let mut out = Vec::new();
    let meta = json!({"_meta": {
        "io.modelcontextprotocol/protocolVersion": rpc::VERSION,
        "io.modelcontextprotocol/clientCapabilities": {},
    }});
    let input = lines(&[
        request(9, "server/discover", meta),
        hello(),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        request(2, "tools/list", json!({})),
        request(
            3,
            "tools/call",
            json!({"name": tools::OUTLINE, "arguments": {}}),
        ),
        request(
            4,
            "resources/read",
            json!({"uri": "vietword://agent-guide/en"}),
        ),
    ]);
    stdio::serve(input, &mut out, |call| stdio::forward(call, None)).expect("served");
    let all = answers(out);
    assert_eq!(all.len(), 5);
    let discovered = &find(&all, 9)["result"];
    assert_eq!(discovered["supportedVersions"][0], rpc::VERSION);
    assert_eq!(find(&all, 1)["result"]["protocolVersion"], "2025-11-25");
    let listed = find(&all, 2)["result"]["tools"].as_array().expect("tools");
    assert_eq!(listed.len(), tools::all().len());
    assert!(text(&all, 3).contains("app_not_running") && text(&all, 3).contains("Cài đặt AI"));
    let guide = &find(&all, 4)["result"]["contents"][0]["text"];
    assert!(guide.as_str().expect("text").contains("word.batch.apply"));
}

/// WRD-F14.4: every code a call can fail with is explained in both guides.
#[test]
fn the_guides_explain_the_codes_of_the_gate() {
    for code in [
        "app_busy",
        "app_not_running",
        "bad_token",
        "batch_too_large",
        "cannot_open",
        "cannot_save",
        "disconnected",
        "needs_user_confirmation",
        "outside_agent_folder",
        "rate_limited",
    ] {
        for guide in [vw_agent::GUIDE_VI, vw_agent::GUIDE_EN] {
            assert!(guide.contains(&format!("`{code}`")), "{code}");
        }
    }
}

/// WRD-F14 over stdio without a window: only the files under the chosen folder, nobody to ask.
#[test]
fn an_agent_works_on_a_folder_without_the_app() {
    let dir = temp_dir("Đồ án");
    let path = write(&dir, "bao-cao.docx", &report());
    let bytes = std::fs::read(&path).expect("there");
    let doc = vw_docx::read(&bytes).expect("reads").doc;
    let first = doc.paragraphs().next().expect("one").id();
    let first = doc.reference(first).expect("known");
    let outside = write(&temp_dir("Riêng"), "x.docx", &one_line("Riêng tư"));
    let sealed = std::fs::read(&outside).expect("there");
    let call = |id, tool: &str, args: Value| {
        request(id, "tools/call", json!({"name": tool, "arguments": args}))
    };
    let both = Mutex::new((Gate::unattended(vec![dir.clone()]), Headless::default()));
    let run = |call: &ToolCall| {
        let mut both = both.lock().expect("free");
        let (gate, host) = &mut *both;
        gate.run(call, host, Instant::now())
    };
    let mut all = Vec::new();
    let batch = json!({"commands": [set_style(&first, "Heading1")]});
    // Like an agent, waits for each answer: calls sent together may run in any order.
    for message in [
        call(2, tools::OPEN, json!({"path": path})),
        call(3, tools::BATCH, batch),
        call(4, tools::SAVE, json!({"path": dir.join("da-sua.docx")})),
        call(5, tools::OPEN, json!({"path": outside})),
        call(6, tools::SAVE, json!({"path": outside})),
    ] {
        let mut out = Vec::new();
        stdio::serve(lines(&[hello(), message]), &mut out, run).expect("served");
        all.extend(answers(out));
    }
    for id in [2, 3, 4] {
        assert_eq!(
            find(&all, id)["result"]["isError"],
            false,
            "{}",
            text(&all, id)
        );
    }
    for id in [5, 6] {
        assert!(text(&all, id).contains("outside_agent_folder"));
    }
    assert_eq!(std::fs::read(&outside).expect("there"), sealed);
    let saved = std::fs::read(dir.join("da-sua.docx")).expect("saved");
    let saved = vw_docx::read(&saved).expect("reads").doc;
    let first = saved.paragraphs().next().expect("one");
    assert_eq!(first.style(), Some("Heading1"));
    assert_eq!(first.revisions()[0].author, "AI (Claude Desktop)");
}

/// Bad lines are answered or skipped, and the next message still gets its answer.
#[test]
fn noise_does_not_stop_the_bridge() {
    let mut out = Vec::new();
    let ping = request(2, "ping", json!({}));
    let input = format!("\n{{hỏng\n{}\n[]\n{ping}\n", hello());
    let never = |_: &ToolCall| -> Result<Value, ToolError> { unreachable!("no tool is called") };
    stdio::serve(Cursor::new(input), &mut out, never).expect("served");
    let all = answers(out);
    assert_eq!(all[0]["error"]["code"], -32700);
    assert!(find(&all, 2)["result"].is_object());
}

/// Gives one message a read, and says when all were read.
struct Input(Vec<String>, Option<Sender<()>>);

impl Read for Input {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.0.is_empty() {
            self.1.take();
            return Ok(0);
        }
        let line = self.0.remove(0);
        buf[..line.len()].copy_from_slice(line.as_bytes());
        Ok(line.len())
    }
}

/// An agent that gave up on a call does not get its answer.
#[test]
fn a_cancelled_call_is_not_answered() {
    let messages = [
        hello(),
        request(2, "tools/call", json!({"name": tools::OUTLINE})),
        json!({
            "jsonrpc": "2.0",
            "method": "notifications/cancelled",
            "params": {"requestId": 2},
        }),
        request(3, "ping", json!({})),
    ];
    let (all_read, wait) = mpsc::channel::<()>();
    let messages = messages.iter().map(|m| format!("{m}\n")).collect();
    let input = Input(messages, Some(all_read));
    let wait = Mutex::new(wait);
    let slow = |_: &ToolCall| {
        // Ends when the sender is gone: the cancellation was read before that.
        let _ = wait.lock().expect("free").recv();
        Ok(json!({}))
    };
    let mut out = Vec::new();
    stdio::serve(BufReader::new(input), &mut out, slow).expect("served");
    let all = answers(out);
    assert!(all.iter().all(|a| a["id"] != 2));
    assert!(find(&all, 3)["result"].is_object());
}

/// The name an agent gives itself is shown to the person and signs its changes: no tricks.
#[test]
fn an_agent_name_is_made_fit_to_show() {
    let name = |n: &str| rpc::client_name(&json!({"name": n}));
    assert_eq!(name("Claude Desktop"), "Claude Desktop");
    assert_eq!(name("a\u{202e}b\nc\u{200b}"), "abc");
    assert_eq!(name(&"á".repeat(500)).chars().count(), 60);
    assert_eq!(name("  "), "Agent");
    assert_eq!(rpc::client_name(&Value::Null), "Agent");
}
