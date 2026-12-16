//! The way in for agents that start a program and talk to it over its input and output.
//!
//! The bridge answers what does not need the document itself, so an agent can connect before
//! VietWord is open, and sends tool calls on to the running app.

use std::collections::HashSet;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::gate::{Gate, Host, ToolError};
use crate::http::{PATH, not_running};
use crate::rpc::{self, Answer};
use crate::tools::ToolCall;

/// Where the app's gate is, and the token for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Door {
    pub port: u16,
    pub token: String,
}

/// The app answers within this time even while it waits for the person.
const TIMEOUT: Duration = Duration::from_secs(90);

/// Serves an agent: one JSON message a line in, one a line out. Tool calls go through `call`,
/// each on its own thread, since one may wait for the person.
pub fn serve(
    input: impl BufRead,
    output: impl Write + Send,
    call: impl Fn(&ToolCall) -> Result<Value, ToolError> + Sync,
) -> io::Result<()> {
    let output = Mutex::new(output);
    let cancelled: Mutex<HashSet<String>> = Mutex::default();
    let mut session: Option<String> = None;
    let write = |answer: Answer| {
        if let Some(body) = answer.body {
            let mut out = output.lock().unwrap_or_else(PoisonError::into_inner);
            // The agent may be gone; the loop ends when its input does.
            let _ = writeln!(out, "{body}").and_then(|()| out.flush());
        }
    };
    thread::scope(|scope| {
        for line in input.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                write(Answer::not_json());
                continue;
            };
            if let Some(client) = rpc::opens_session(&message) {
                session = Some(client);
            }
            if message["method"] == "notifications/cancelled" {
                let id = message["params"]["requestId"].to_string();
                let mut gone = cancelled.lock().unwrap_or_else(PoisonError::into_inner);
                gone.insert(id);
                continue;
            }
            if message["method"] != "tools/call" {
                write(rpc::answer(&message, session.as_deref(), &call));
                continue;
            }
            let (session, cancelled, write, call) = (session.clone(), &cancelled, &write, &call);
            scope.spawn(move || {
                let answer = rpc::answer(&message, session.as_deref(), call);
                let mut gone = cancelled.lock().unwrap_or_else(PoisonError::into_inner);
                let wanted = !gone.remove(&message["id"].to_string());
                drop(gone);
                if wanted {
                    write(answer);
                }
            });
        }
        Ok(())
    })
}

/// Sends a tool call to the app. `door` is asked for each time: the app may have been opened,
/// or the token changed, since the last call.
pub fn forward(call: &ToolCall, door: Option<Door>) -> Result<Value, ToolError> {
    let door = door.ok_or_else(not_running)?;
    let request = rpc::tool_request(call);
    let (status, body) = post(&door, &request, &call.tool).map_err(|e| match e.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => ToolError::new(
            "app_busy",
            "VietWord không trả lời kịp. Hãy báo người dùng rồi gọi lại.",
        ),
        _ => not_running(),
    })?;
    if status == 401 {
        return Err(ToolError::new(
            "bad_token",
            "Mã truy cập không còn đúng. Nhờ người dùng tắt rồi bật lại cổng trong Cài đặt AI.",
        ));
    }
    let result = &body["result"];
    let text = result["content"][0]["text"].as_str().unwrap_or_default();
    let value: Value = serde_json::from_str(text).map_err(|_| not_running())?;
    if result["isError"] != true {
        return Ok(value);
    }
    let e = &value["error"];
    Err(ToolError {
        code: e["code"].as_str().unwrap_or_default().to_owned(),
        message: e["message"].as_str().unwrap_or_default().to_owned(),
        index: e["index"].as_u64().and_then(|i| usize::try_from(i).ok()),
    })
}

fn post(door: &Door, message: &Value, name: &str) -> io::Result<(u16, Value)> {
    let at = SocketAddr::from((Ipv4Addr::LOCALHOST, door.port));
    // A closed door is not always refused at once; some systems just let the time run out.
    let mut stream = TcpStream::connect_timeout(&at, Duration::from_secs(2))
        .map_err(|_| io::Error::from(io::ErrorKind::ConnectionRefused))?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let body = message.to_string();
    let head = format!(
        "POST {PATH} HTTP/1.1\r\nhost: 127.0.0.1:{}\r\nauthorization: Bearer {}\r\ncontent-type: application/json\r\naccept: application/json, text/event-stream\r\nmcp-protocol-version: {}\r\nmcp-method: tools/call\r\nmcp-name: {name}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        door.port,
        door.token,
        rpc::VERSION,
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let bad = || io::Error::from(io::ErrorKind::InvalidData);
    let status = line.split(' ').nth(1).and_then(|s| s.parse().ok());
    let status = status.ok_or_else(bad)?;
    while reader.read_line(&mut line)? > 2 {
        line.clear();
    }
    let mut body = Vec::new();
    reader.take(64 * 1024 * 1024).read_to_end(&mut body)?;
    Ok((status, serde_json::from_slice(&body).unwrap_or_default()))
}

/// Serves an agent without the app: one document at a time, no window, nobody to ask. Files
/// outside `gate`'s folders are refused.
pub fn serve_unattended(
    input: impl BufRead,
    output: impl Write + Send,
    gate: Gate,
    host: impl Host + Send,
) -> io::Result<()> {
    let both = Mutex::new((gate, host));
    serve(input, output, |call| {
        let mut both = both.lock().unwrap_or_else(PoisonError::into_inner);
        let (gate, host) = &mut *both;
        gate.run(call, host, Instant::now())
    })
}
