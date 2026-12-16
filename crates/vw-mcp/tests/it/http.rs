//! The door on this computer: who gets in, and both generations of the protocol.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use vw_mcp::rpc::VERSION;
use vw_mcp::stdio::{self, Door};
use vw_mcp::{Jobs, Server, announce, announced, random_token, tools};

use crate::{CLAUDE, Desk, call, code, one_line, report, set_style, temp_dir, write};

struct App {
    server: Server,
    jobs: Jobs,
    desk: Desk,
    token: String,
    served: usize,
    wakes: Arc<AtomicUsize>,
    /// What the person does when asked.
    says: Option<bool>,
}

struct Reply {
    status: u16,
    head: String,
    body: Value,
}

impl Reply {
    fn error(&self) -> (u16, i64) {
        let code = self.body["error"]["code"].as_i64();
        (self.status, code.unwrap_or_default())
    }

    fn session(&self) -> Option<String> {
        let mut lines = self.head.lines();
        lines.find_map(|l| l.strip_prefix("mcp-session-id: ").map(str::to_owned))
    }

    /// The value a tool gave.
    fn value(&self) -> Value {
        let text = self.body["result"]["content"][0]["text"].as_str();
        serde_json::from_str(text.expect("text")).expect("JSON")
    }
}

impl App {
    fn new() -> App {
        let token = random_token();
        let wakes = Arc::new(AtomicUsize::new(0));
        let woken = Arc::clone(&wakes);
        let wake = move || {
            woken.fetch_add(1, Ordering::Relaxed);
        };
        let (server, jobs) = Server::start(0, &token, wake).expect("starts");
        App {
            server,
            jobs,
            desk: Desk::new(&report()),
            token,
            served: 0,
            wakes,
            says: None,
        }
    }

    fn door(&self) -> Door {
        Door {
            port: self.server.port(),
            token: self.token.clone(),
        }
    }

    /// Does the app's part, as it does between frames, until the client has its answer.
    fn during<T: Send + 'static>(&mut self, client: impl FnOnce() -> T + Send + 'static) -> T {
        let client = thread::spawn(client);
        while !client.is_finished() {
            self.serve();
            if let (Some(says), Some(q)) = (self.says, self.desk.gate.question()) {
                let id = q.id;
                self.desk.gate.answer(id, says);
            }
            thread::sleep(Duration::from_millis(1));
        }
        self.serve();
        client.join().expect("a reply")
    }

    fn serve(&mut self) {
        let Desk { gate, host, .. } = &mut self.desk;
        self.served += self.jobs.serve(gate, host);
    }

    fn raw(&mut self, request: String) -> Reply {
        let port = self.server.port();
        self.during(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connects");
            stream.write_all(request.as_bytes()).expect("sends");
            let mut all = String::new();
            stream.read_to_string(&mut all).expect("an answer");
            let (head, body) = all.split_once("\r\n\r\n").expect("a head");
            let status = head.split(' ').nth(1).and_then(|s| s.parse().ok());
            Reply {
                status: status.expect("a status"),
                head: head.to_owned(),
                body: serde_json::from_str(body).unwrap_or_default(),
            }
        })
    }

    /// A request with these headers besides the usual ones, or instead of them; an empty value
    /// leaves a header out.
    fn with(&mut self, method: &str, headers: &[(&str, &str)], body: &str) -> Reply {
        let mut all = vec![
            ("host", format!("127.0.0.1:{}", self.server.port())),
            ("authorization", format!("Bearer {}", self.token)),
            ("content-type", "application/json".to_owned()),
            ("content-length", body.len().to_string()),
        ];
        for (name, value) in headers {
            all.retain(|(n, _)| n != name);
            all.push((name, (*value).to_owned()));
        }
        all.retain(|(_, v)| !v.is_empty());
        let lines: String = all.iter().map(|(n, v)| format!("{n}: {v}\r\n")).collect();
        self.raw(format!("{method} /mcp HTTP/1.1\r\n{lines}\r\n{body}"))
    }

    /// A message in the version without sessions, with the headers that repeat what it says.
    fn post(&mut self, message: &Value, instead: &[(&str, &str)]) -> Reply {
        let params = &message["params"];
        let name = params["name"].as_str().or(params["uri"].as_str());
        let mut headers = vec![
            ("mcp-protocol-version", VERSION),
            ("mcp-method", message["method"].as_str().unwrap_or_default()),
            ("mcp-name", name.unwrap_or_default()),
        ];
        headers.extend(instead);
        self.with("POST", &headers, &message.to_string())
    }
}

fn message(method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": VERSION,
        "io.modelcontextprotocol/clientInfo": {"name": CLAUDE, "version": "1"},
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    json!({"jsonrpc": "2.0", "id": 7, "method": method, "params": params})
}

fn tool(name: &str, args: Value) -> Value {
    message("tools/call", json!({"name": name, "arguments": args}))
}

/// A message in the versions with sessions.
fn old(method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
}

/// platform-mcp, "Cổng tắt mặc định và chỉ nhận kết nối trên máy": another computer on the
/// network finds nothing.
#[test]
fn only_this_computer_can_connect() {
    let app = App::new();
    let port = app.server.port();
    assert_eq!(app.server.url(), format!("http://127.0.0.1:{port}/mcp"));
    assert!(TcpStream::connect(("127.0.0.1", port)).is_ok());
    // Connecting a UDP socket sends nothing; it only picks the address used on the network.
    let lan = UdpSocket::bind("0.0.0.0:0").and_then(|s| {
        s.connect("192.0.2.1:9")?;
        s.local_addr()
    });
    let Ok(lan) = lan.map(|a| a.ip()) else {
        return; // not on a network, so nobody else can connect either
    };
    if !lan.is_loopback() && !lan.is_unspecified() {
        let at = SocketAddr::new(lan, port);
        let tried = TcpStream::connect_timeout(&at, Duration::from_secs(1));
        assert!(tried.is_err(), "reachable on {lan}");
    }
}

/// AIP-T2, "Trang web gọi cổng", "không có mã truy cập": refused before the app hears of it.
#[test]
fn web_pages_and_strangers_are_refused() {
    let mut app = App::new();
    let body = tool(tools::READ, json!({})).to_string();
    let port = app.server.port();
    let token = app.token.clone();
    let rebound = format!("trang-la.example:{port}");
    let wrong = format!("Bearer {}", random_token());
    let basic = format!("Basic {token}");
    for (header, status) in [
        (("origin", "https://trang-la.example"), 403),
        (("origin", "null"), 403),
        (("origin", "http://127.0.0.1"), 403),
        (("sec-fetch-site", "cross-site"), 403),
        (("host", rebound.as_str()), 403),
        (("host", "127.0.0.1"), 403),
        (("host", ""), 403),
        (("authorization", ""), 401),
        (("authorization", wrong.as_str()), 401),
        (("authorization", "Bearer"), 401),
        (("authorization", basic.as_str()), 401),
        (("transfer-encoding", "chunked"), 411),
    ] {
        let r = app.with("POST", &[header], &body);
        assert_eq!(r.status, status, "{header:?}");
        assert_eq!(r.body, Value::Null);
        assert!(!r.head.contains("access-control"));
    }
    for method in ["GET", "OPTIONS", "PUT"] {
        assert_eq!(app.with(method, &[], "").status, 405, "{method}");
    }
    let huge = [("content-length", "99999999999")];
    assert_eq!(app.with("POST", &huge, "").status, 413);
    let key = format!("authorization: Bearer {token}\r\n\r\n");
    let here = format!("host: 127.0.0.1:{port}\r\n");
    for (start, status) in [
        (format!("POST /khac HTTP/1.1\r\n{here}"), 404),
        (
            format!("POST /mcp HTTP/1.1\r\n{here}host: a.example\r\n"),
            400,
        ),
        (
            format!("POST /mcp HTTP/1.1\r\n{here}không phải tiêu đề\r\n"),
            400,
        ),
        (format!("POST /mcp\r\n{here}"), 400),
    ] {
        assert_eq!(app.raw(format!("{start}{key}")).status, status, "{start}");
    }
    assert_eq!((app.served, app.wakes.load(Ordering::Relaxed)), (0, 0));
    assert!(app.desk.gate.agents().is_empty());
}

/// A gate without a token lets nobody in, not everybody.
#[test]
fn an_empty_token_opens_nothing() {
    let mut app = App::new();
    let (server, jobs) = Server::start(0, "", || {}).expect("starts");
    (app.server, app.jobs, app.token) = (server, jobs, String::new());
    let list = message("tools/list", json!({}));
    assert_eq!(app.post(&list, &[]).status, 401);
}

/// platform-mcp, "Agent liệt kê công cụ", in the version without sessions.
#[test]
fn a_current_client_discovers_lists_and_calls() {
    let mut app = App::new();
    let r = app.post(&message("server/discover", json!({})), &[]);
    assert_eq!(r.status, 200);
    let result = &r.body["result"];
    assert_eq!(result["supportedVersions"][0], VERSION);
    assert_eq!(result["resultType"], "complete");
    assert!(result["capabilities"]["tools"].is_object());
    let server = &result["_meta"]["io.modelcontextprotocol/serverInfo"];
    assert_eq!(server["name"], "VietSoft");
    assert!(r.session().is_none());
    assert_eq!(app.desk.gate.agents()[0].name, CLAUDE);

    let r = app.post(&message("tools/list", json!({})), &[]);
    let listed = r.body["result"]["tools"].as_array().expect("tools").len();
    assert_eq!(listed, tools::all().len());

    let id = app.desk.ids()[0].clone();
    let batch = json!({"commands": [set_style(&id, "Heading1")]});
    let r = app.post(&tool(tools::BATCH, batch), &[]);
    assert_eq!((r.status, &r.body["id"]), (200, &json!(7)));
    assert_eq!(r.body["result"]["isError"], false);
    assert_eq!(r.value()["changes"][0]["target"], json!(id));
    let outline = app.post(&tool(tools::OUTLINE, json!({})), &[]).value();
    assert_eq!(outline["headings"][0]["text"], "Chương 1. Cơ sở lý thuyết");
    assert!(app.wakes.load(Ordering::Relaxed) >= 3);

    let guide = json!({"uri": "vietword://agent-guide/vi"});
    let r = app.post(&message("resources/read", guide), &[]);
    let text = r.body["result"]["contents"][0]["text"].as_str();
    assert_eq!(text, Some(vw_agent::GUIDE_VI));
}

/// What a current client can get wrong, and the answer the protocol asks for.
#[test]
fn protocol_mistakes_have_their_codes() {
    let mut app = App::new();
    let list = message("tools/list", json!({}));
    let mut future = list.clone();
    future["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] = json!("2099-01-01");
    let r = app.post(&future, &[("mcp-protocol-version", "2099-01-01")]);
    assert_eq!(r.error(), (400, -32022));
    assert_eq!(r.body["error"]["data"]["requested"], "2099-01-01");

    for header in [
        ("mcp-protocol-version", "2025-11-25"),
        ("mcp-protocol-version", ""),
        ("mcp-method", "tools/call"),
        ("mcp-method", ""),
    ] {
        let r = app.post(&list, &[header]);
        assert_eq!(r.error(), (400, -32020), "{header:?}");
    }
    let outline = tool(tools::OUTLINE, json!({}));
    let r = app.post(&outline, &[("mcp-name", tools::READ)]);
    assert_eq!(r.error(), (400, -32020));
    let coded = vw_engine::encode_base64(tools::OUTLINE.as_bytes());
    let coded = format!("=?base64?{coded}?=");
    assert_eq!(app.post(&outline, &[("mcp-name", &coded)]).status, 200);

    let mut bare = list;
    let meta = bare["params"]["_meta"].as_object_mut().expect("an object");
    meta.remove("io.modelcontextprotocol/clientCapabilities");
    assert_eq!(app.post(&bare, &[]).error(), (400, -32602));

    let r = app.post(&message("word/khong-co", json!({})), &[]);
    assert_eq!(r.error(), (404, -32601));
    let r = app.post(&tool("word.khong.co", json!({})), &[]);
    assert_eq!(r.error(), (200, -32602));
    let r = app.post(&tool(tools::READ, json!({"form": "p:1"})), &[]);
    assert_eq!(r.body["result"]["isError"], true);
    assert_eq!(r.value()["error"]["code"], "invalid_params");

    assert_eq!(app.with("POST", &[], "{hỏng").error(), (400, -32700));
    let note = json!({"jsonrpc": "2.0", "method": "notifications/x", "params": {}});
    let r = app.with("POST", &[], &note.to_string());
    assert_eq!((r.status, r.body), (202, Value::Null));
}

/// Clients of the versions before 2026-07-28 open a session with `initialize`.
#[test]
fn an_older_client_works_in_a_session() {
    let mut app = App::new();
    let mut hello = json!({
        "protocolVersion": "2025-06-18",
        "capabilities": {},
        "clientInfo": {"name": "Cursor", "version": "1"},
    });
    let r = app.with("POST", &[], &old("initialize", hello.clone()).to_string());
    assert_eq!(r.status, 200);
    assert_eq!(r.body["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(r.body["result"]["serverInfo"]["name"], "VietSoft");
    let session = r.session().expect("a session");
    let mine = [("mcp-session-id", session.as_str())];

    let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    assert_eq!(app.with("POST", &mine, &note.to_string()).status, 202);
    let list = old("tools/list", json!({}));
    let r = app.with("POST", &mine, &list.to_string());
    assert!(r.body["result"]["tools"].is_array());
    // Some clients turn the dots in a name into underscores.
    let outline = old("tools/call", json!({"name": "word_document_outline"})).to_string();
    let r = app.with("POST", &mine, &outline);
    assert_eq!(r.value()["document"]["name"], "bao-cao.docx");
    assert_eq!(app.desk.gate.agents()[0].name, "Cursor");
    let two = json!([old("ping", json!({})), list]).to_string();
    let r = app.with("POST", &mine, &two);
    assert_eq!(r.body.as_array().expect("answers").len(), 2);

    let lost = [("mcp-session-id", "khong-co")];
    assert_eq!(app.with("POST", &lost, &outline).status, 404);
    assert_eq!(app.with("POST", &[], &outline).status, 400);
    assert_eq!(app.with("DELETE", &mine, "").status, 204);
    assert_eq!(app.with("POST", &mine, &outline).status, 404);

    hello["protocolVersion"] = json!("2020-01-01");
    let r = app.with("POST", &[], &old("initialize", hello).to_string());
    assert_eq!(r.body["result"]["protocolVersion"], "2025-11-25");
}

/// AI-F10: the call waits while the person is asked, and goes on with their answer.
#[test]
fn a_call_waits_for_the_person() {
    for says in [true, false] {
        let mut app = App::new();
        let outside = write(&temp_dir("Riêng"), "x.docx", &one_line("Riêng tư"));
        app.says = Some(says);
        let r = app.post(&tool(tools::OPEN, json!({"path": outside})), &[]);
        if says {
            assert_eq!(r.value()["opened"], "x.docx");
            assert_eq!(app.desk.texts(), ["Riêng tư"]);
        } else {
            assert_eq!(r.value()["error"]["code"], "outside_agent_folder");
        }
    }
}

/// The bridge an agent starts sends calls on to the app, under the agent's name.
#[test]
fn the_bridge_reaches_the_app() {
    let mut app = App::new();
    let id = app.desk.ids()[0].clone();
    let door = app.door();
    let title = call(tools::RUN, set_style(&id, "Title"));
    let done = app.during(move || stdio::forward(&title, Some(door)));
    assert_eq!(done.expect("applied")["changes"][0]["new"], "Title");
    assert_eq!(app.desk.gate.agents()[0].name, CLAUDE);

    let door = app.door();
    let commands = json!({"commands": [set_style("p:5E6F7081", "Title")]});
    let stale = call(tools::BATCH, commands);
    let failed = app.during(move || stdio::forward(&stale, Some(door)));
    let failed = failed.expect_err("a stale id");
    assert_eq!((failed.code.as_str(), failed.index), ("stale_id", Some(0)));

    let door = Door {
        token: random_token(),
        ..app.door()
    };
    let outline = call(tools::OUTLINE, json!({}));
    let refused = app.during(move || stdio::forward(&outline, Some(door)));
    assert_eq!(code(refused), "bad_token");
}

/// Turning the switch off closes the door at once, and the bridge no longer finds it.
#[test]
fn stopping_closes_the_door() {
    let app = App::new();
    let (port, door) = (app.server.port(), app.door());
    drop(app);
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    let outline = call(tools::OUTLINE, json!({}));
    assert_eq!(
        code(stdio::forward(&outline, Some(door))),
        "app_not_running"
    );

    let dir = temp_dir("VietSoft");
    assert_eq!(announced(&dir), None);
    announce(&dir, Some(port)).expect("written");
    assert_eq!(announced(&dir), Some(port));
    announce(&dir, None).expect("removed");
    announce(&dir, None).expect("already gone");
    assert_eq!(announced(&dir), None);
}

/// A taken port does not stop the gate, and every token is new.
#[test]
fn a_taken_port_gives_another() {
    let first = App::new();
    let token = random_token();
    let (second, _jobs) = Server::start(first.server.port(), &token, || {}).expect("starts");
    assert_ne!(second.port(), first.server.port());
    assert!(token.len() == 64 && token != first.token);
}
