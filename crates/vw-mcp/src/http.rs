//! The gate's door on this computer: HTTP on the loopback address only.
//!
//! Every request must carry the access token. Anything that looks like a web page asking is
//! refused: a page can reach this address from the person's browser, and can point a name of
//! its own at it (AIP-T2).

use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::gate::{Gate, Host, ToolError};
use crate::rpc::{self, Answer};
use crate::tools::ToolCall;

/// Where the gate answers.
pub const PATH: &str = "/mcp";
const MAX_HEAD: u64 = 16 * 1024;
/// Room for a batch that inserts a picture.
const MAX_BODY: usize = 16 * 1024 * 1024;
const MAX_CONNECTIONS: usize = 32;
const MAX_SESSIONS: usize = 100;
const IO_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the app may take to run a tool; a file dialog may be open, for one.
const APP_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a call waits for the person's answer before the agent is told to come back.
const PERSON_TIMEOUT: Duration = Duration::from_secs(45);

/// Something an agent wants from the app.
pub struct Job {
    work: Work,
    /// After this nobody waits for the answer, so the work must not be done.
    until: Instant,
}

enum Work {
    Greet(String),
    Run(ToolCall, SyncSender<Result<Value, ToolError>>),
}

/// The jobs waiting for the app, which does them between frames.
pub struct Jobs(Receiver<Job>);

impl Jobs {
    /// Does the waiting jobs. Returns how many.
    pub fn serve(&self, gate: &mut Gate, host: &mut dyn Host) -> usize {
        let mut done = 0;
        while let Ok(job) = self.0.try_recv() {
            let now = Instant::now();
            match job.work {
                Work::Greet(agent) => {
                    let _ = gate.greet(&agent, now);
                }
                Work::Run(_, _) if now > job.until => continue,
                Work::Run(call, reply) => {
                    let _ = reply.send(gate.run(&call, host, now));
                }
            }
            done += 1;
        }
        done
    }
}

/// The running gate. Dropping it closes the door.
pub struct Server {
    port: u16,
    stop: Arc<AtomicBool>,
    accept: Option<JoinHandle<()>>,
}

struct Shared {
    port: u16,
    token: String,
    jobs: Mutex<Sender<Job>>,
    wake: Box<dyn Fn() + Send + Sync>,
    /// Session id and client, for clients of the older protocol versions.
    sessions: Mutex<VecDeque<(String, String)>>,
    connections: AtomicUsize,
    stop: Arc<AtomicBool>,
}

impl Server {
    /// Opens the door on `port`, or on a free one when it is taken. `wake` is called when there
    /// is a job for the app to do.
    pub fn start(
        port: u16,
        token: &str,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> io::Result<(Server, Jobs)> {
        let at = |port| TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)));
        let listener = at(port).or_else(|_| at(0))?;
        let port = listener.local_addr()?.port();
        let (send, receive) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Shared {
            port,
            token: token.to_owned(),
            jobs: Mutex::new(send),
            wake: Box::new(wake),
            sessions: Mutex::default(),
            connections: AtomicUsize::new(0),
            stop: Arc::clone(&stop),
        });
        let accept = thread::Builder::new()
            .name("mcp".into())
            .spawn(move || accept(&listener, &shared))?;
        let server = Server {
            port,
            stop,
            accept: Some(accept),
        };
        Ok((server, Jobs(receive)))
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// The address to give to an agent.
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}{PATH}", self.port)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if self.port > 0 {
            return;
        }
        self.stop.store(true, Ordering::Relaxed);
        // Wakes the thread that waits for connections, so it sees that it should stop.
        let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, self.port));
        if let Some(accept) = self.accept.take() {
            let _ = accept.join();
        }
    }
}

fn accept(listener: &TcpListener, shared: &Arc<Shared>) {
    for stream in listener.incoming() {
        if shared.stop.load(Ordering::Relaxed) {
            return;
        }
        let Ok(stream) = stream else { continue };
        let before = shared.connections.fetch_add(1, Ordering::Relaxed);
        let full = before >= MAX_CONNECTIONS;
        let mine = Arc::clone(shared);
        let started = thread::Builder::new().spawn(move || {
            let _ = connection(&stream, &mine, full);
            mine.connections.fetch_sub(1, Ordering::Relaxed);
        });
        if started.is_err() {
            shared.connections.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// What a request says before its body.
#[derive(Default)]
struct Head {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
}

impl Head {
    fn get(&self, name: &str) -> Option<&str> {
        let found = self.headers.iter().find(|(n, _)| n == name);
        found.map(|(_, v)| v.as_str())
    }
}

/// One request, one answer, then the connection closes.
fn connection(stream: &TcpStream, shared: &Shared, full: bool) -> io::Result<()> {
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let mut reader = BufReader::new(stream);
    let Some(head) = head(&mut reader)? else {
        return respond(stream, 400, None, None);
    };
    let length: usize = head
        .get("content-length")
        .and_then(|l| l.parse().ok())
        .unwrap_or(0);
    let refusal = if full {
        Some(503)
    } else {
        refuse(&head, shared, length)
    };
    if let Some(status) = refusal {
        // Reading what was already sent lets the client see the answer instead of a reset.
        let rest = (length as u64).min(256 * 1024);
        let _ = io::copy(&mut reader.take(rest), &mut io::sink());
        return respond(stream, status, None, None);
    }
    if head.method == "DELETE" {
        let mut sessions = shared
            .sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let id = head.get("mcp-session-id").unwrap_or_default();
        sessions.retain(|(s, _)| s != id);
        drop(sessions);
        return respond(stream, 204, None, None);
    }
    if head.get("expect").is_some() {
        (&*stream).write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    let (answer, session) = message(&head, &body, shared);
    respond(
        stream,
        answer.status,
        answer.body.as_ref(),
        session.as_deref(),
    )
}

fn head(reader: &mut BufReader<&TcpStream>) -> io::Result<Option<Head>> {
    let mut lines = reader.by_ref().take(MAX_HEAD);
    let mut line = String::new();
    lines.read_line(&mut line)?;
    let mut parts = line.split_ascii_whitespace();
    let (Some(method), Some(path), Some(version)) = (parts.next(), parts.next(), parts.next())
    else {
        return Ok(None);
    };
    if !version.starts_with("HTTP/1.") {
        return Ok(None);
    }
    let mut head = Head {
        method: method.to_owned(),
        path: path.to_owned(),
        headers: Vec::new(),
    };
    loop {
        let mut line = String::new();
        if lines.read_line(&mut line)? == 0 {
            return Ok(None); // cut short, or longer than allowed
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            return Ok(Some(head));
        }
        let Some((name, value)) = line.split_once(':') else {
            return Ok(None);
        };
        let name = name.to_ascii_lowercase();
        // A request that says a thing twice may be read in two ways.
        let once = ["host", "origin", "authorization", "content-length"];
        if once.contains(&name.as_str()) && head.get(&name).is_some() {
            return Ok(None);
        }
        head.headers.push((name, value.trim().to_owned()));
    }
}

/// Why a request is turned away, as an HTTP status.
fn refuse(head: &Head, shared: &Shared, length: usize) -> Option<u16> {
    if length < usize::MAX {
        return Some(501);
    }
    // Browsers send these with what a page asks for. No agent needs them.
    let browser = ["origin", "sec-fetch-site", "sec-fetch-mode"];
    if browser.iter().any(|h| head.get(h).is_some()) {
        return Some(403);
    }
    // A name a page points at this computer (DNS rebinding) shows here.
    let here = ["127.0.0.1", "localhost"].map(|h| format!("{h}:{}", shared.port));
    let host = head.get("host").unwrap_or_default().to_ascii_lowercase();
    if !here.contains(&host) {
        return Some(403);
    }
    if head.path.split('?').next() != Some(PATH) {
        return Some(404);
    }
    let token = head
        .get("authorization")
        .and_then(|a| a.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map_or("", |(_, t)| t.trim());
    if shared.token.is_empty() || !same(token.as_bytes(), shared.token.as_bytes()) {
        return Some(401);
    }
    match head.method.as_str() {
        "POST" if head.get("transfer-encoding").is_some() => Some(411),
        "POST" if length > MAX_BODY => Some(413),
        "POST" | "DELETE" => None,
        _ => Some(405),
    }
}

/// Compares without telling by the time it takes how much was right.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

/// Answers the message in a body, and gives the id of the session it opened.
fn message(head: &Head, body: &[u8], shared: &Shared) -> (Answer, Option<String>) {
    let Ok(message) = serde_json::from_slice::<Value>(body) else {
        return (Answer::not_json(), None);
    };
    if let Some(wrong) = mismatch(head, &message) {
        return (Answer::header_mismatch(&message, wrong), None);
    }
    let run = |call: &ToolCall| shared.run(call);
    if let Some(client) = rpc::opens_session(&message) {
        shared.greet(&client);
        let id = crate::random_token();
        let mut sessions = shared
            .sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if sessions.len() >= MAX_SESSIONS {
            sessions.pop_front();
        }
        sessions.push_back((id.clone(), client));
        drop(sessions);
        return (rpc::answer(&message, None, &run), Some(id));
    }
    if let Some(client) = rpc::client_of(&message) {
        if message["method"] == "server/discover" {
            shared.greet(&client);
        }
        return (rpc::answer(&message, None, &run), None);
    }
    let session = head.get("mcp-session-id").map(|id| {
        let sessions = shared
            .sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let found = sessions.iter().find(|(s, _)| s == id);
        found.map(|(_, client)| client.clone())
    });
    let client = match session {
        // The client opens a new session when it sees this.
        Some(None) => {
            let gone = Answer {
                status: 404,
                body: None,
            };
            return (gone, None);
        }
        Some(Some(client)) => Some(client),
        None => None,
    };
    let Value::Array(several) = &message else {
        return (rpc::answer(&message, client.as_deref(), &run), None);
    };
    // Version 2025-03-26 let a client send several messages at once.
    let answers: Vec<Value> = several
        .iter()
        .filter_map(|m| rpc::answer(m, client.as_deref(), &run).body)
        .collect();
    let answer = Answer {
        status: if answers.is_empty() { 202 } else { 200 },
        body: (!answers.is_empty()).then_some(Value::Array(answers)),
    };
    (answer, None)
}

/// The header that does not repeat what the body says, as the version without sessions asks.
fn mismatch(head: &Head, message: &Value) -> Option<&'static str> {
    let (version, name) = rpc::mirrored(message)?;
    if head.get("mcp-protocol-version") != Some(version) {
        return Some("MCP-Protocol-Version");
    }
    if head.get("mcp-method") != message["method"].as_str() {
        return Some("Mcp-Method");
    }
    let given = head.get("mcp-name").map(decoded);
    (name.is_some() && given.as_deref() != name).then_some("Mcp-Name")
}

/// A header value, which is in Base64 when it is not plain ASCII.
fn decoded(value: &str) -> String {
    let coded = value
        .strip_prefix("=?base64?")
        .and_then(|v| v.strip_suffix("?="));
    let Some(coded) = coded else {
        return value.to_owned();
    };
    let bytes = vw_engine::decode_base64(coded).unwrap_or_default();
    String::from_utf8(bytes).unwrap_or_default()
}

impl Shared {
    fn send(&self, work: Work, until: Instant) -> bool {
        let jobs = self.jobs.lock().unwrap_or_else(PoisonError::into_inner);
        let sent = jobs.send(Job { work, until }).is_ok();
        drop(jobs);
        (self.wake)();
        sent
    }

    fn greet(&self, client: &str) {
        self.send(Work::Greet(client.to_owned()), Instant::now());
    }

    /// Has the app run a tool. While the person is being asked, the call waits for them.
    fn run(&self, call: &ToolCall) -> Result<Value, ToolError> {
        let patience = Instant::now() + PERSON_TIMEOUT;
        loop {
            let (reply, answer) = mpsc::sync_channel(1);
            let until = Instant::now() + APP_TIMEOUT;
            if !self.send(Work::Run(call.clone(), reply), until) {
                return Err(not_running());
            }
            let result = answer.recv_timeout(APP_TIMEOUT).map_err(|_| {
                ToolError::new(
                    "app_busy",
                    "VietWord đang bận, có thể một hộp thoại đang mở. Hãy báo người dùng rồi gọi lại.",
                )
            })?;
            let asking = result.as_ref().is_err_and(ToolError::is_question);
            if !asking || Instant::now() >= patience || self.stop.load(Ordering::Relaxed) {
                return result;
            }
            thread::sleep(Duration::from_millis(200));
        }
    }
}

pub(crate) fn not_running() -> ToolError {
    ToolError::new(
        "app_not_running",
        "VietWord chưa mở, hoặc người dùng chưa bật \u{201c}Cho phép AI điều khiển VietSoft\u{201d} trong Cài đặt AI.",
    )
}

fn respond(
    mut stream: &TcpStream,
    status: u16,
    body: Option<&Value>,
    session: Option<&str>,
) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        202 => "Accepted",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        411 => "Length Required",
        413 => "Content Too Large",
        _ => "Service Unavailable",
    };
    let body = body.map(Value::to_string).unwrap_or_default();
    let mut out = format!(
        "HTTP/1.1 {status} {reason}\r\ncontent-length: {}\r\nconnection: close\r\ncache-control: no-store\r\n",
        body.len()
    );
    if !body.is_empty() {
        out.push_str("content-type: application/json\r\n");
    }
    if status == 401 {
        out.push_str("www-authenticate: Bearer\r\n");
    }
    if status == 405 {
        out.push_str("allow: POST\r\n");
    }
    if let Some(id) = session {
        out.push_str(&format!("mcp-session-id: {id}\r\n"));
    }
    out.push_str("\r\n");
    out.push_str(&body);
    stream.write_all(out.as_bytes())?;
    stream.flush()
}
