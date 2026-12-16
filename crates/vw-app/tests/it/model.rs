//! A model provider on this computer that speaks the OpenAI-compatible protocol, for tests.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

pub const MODEL: &str = "mo-hinh-thu";
pub const KEY: &str = "sk-gia-dung-cho-test-9f3a";
/// A Claude model, as a gateway lists it.
pub const CLAUDE: &str = "anthropic/claude-sonnet-thu";

/// What the model writes, in pieces, for the body of a request. `None` waits a little.
type Says = dyn Fn(&str) -> Vec<Option<String>> + Send + Sync;

pub struct Server {
    port: u16,
    sent: Arc<Mutex<Vec<String>>>,
}

/// Always the same answer.
pub fn reply(text: &str) -> impl Fn(&str) -> String + Send + Sync + use<> {
    let text = text.to_owned();
    move |_: &str| text.clone()
}

/// An answer with a pause in it: the text before and after.
pub struct Slow(String, String);

pub fn slow(before: &str, after: &str) -> Slow {
    Slow(before.to_owned(), after.to_owned())
}

/// Anything [`Server::start`] can answer with.
pub trait Answers {
    fn says(self) -> Box<Says>;
}

impl<F: Fn(&str) -> String + Send + Sync + 'static> Answers for F {
    fn says(self) -> Box<Says> {
        Box::new(move |body| {
            // In small pieces, as models do; cut between characters.
            let text: Vec<char> = self(body).chars().collect();
            let pieces = text.chunks(7);
            pieces.map(|p| Some(p.iter().collect())).collect()
        })
    }
}

impl Answers for Slow {
    fn says(self) -> Box<Says> {
        Box::new(move |_| {
            let mut out = vec![Some(self.0.clone())];
            out.extend(vec![None; 20]);
            out.push(Some(self.1.clone()));
            out
        })
    }
}

impl Server {
    pub fn start(answers: impl Answers) -> Server {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("a port");
        let port = listener.local_addr().expect("an address").port();
        let sent = Arc::new(Mutex::new(Vec::new()));
        let (says, log) = (Arc::new(answers.says()), Arc::clone(&sent));
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (says, log) = (Arc::clone(&says), Arc::clone(&log));
                thread::spawn(move || serve(&stream, &**says, &log));
            }
        });
        Server { port, sent }
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/v1", self.port)
    }

    /// The bodies of the chat requests so far.
    pub fn sent(&self) -> Vec<String> {
        self.sent.lock().expect("free").clone()
    }
}

fn serve(stream: &TcpStream, says: &Says, log: &Mutex<Vec<String>>) -> Option<()> {
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first).ok()?;
    let (mut length, mut key) = (0, None);
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        let Some((name, value)) = line.trim().split_once(':') else {
            break;
        };
        match name.to_ascii_lowercase().as_str() {
            "content-length" => length = value.trim().parse().ok()?,
            "authorization" => key = Some(value.trim().to_owned()),
            _ => {}
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    let mut out = stream;
    if key.is_some_and(|k| k != format!("Bearer {KEY}")) {
        let body = json!({"error": {"message": "Incorrect API key"}}).to_string();
        return respond(out, "401 Unauthorized", &body);
    }
    if first.contains("/auth/keys") {
        // A gateway gives the person's key for the code their browser brought.
        return respond(out, "200 OK", &json!({"key": KEY}).to_string());
    }
    if first.starts_with("GET") {
        let models = json!({"data": [
            {"id": "mo-hinh-khac"}, {"id": MODEL}, {"id": CLAUDE},
            {"id": "openai/gpt-thu"}, {"id": "google/gemini-thu"},
        ]});
        return respond(out, "200 OK", &models.to_string());
    }
    let body = String::from_utf8(body).ok()?;
    log.lock().ok()?.push(body.clone());
    let head = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
    out.write_all(head.as_bytes()).ok()?;
    for piece in says(&body) {
        match piece {
            Some(text) => event(out, &json!({"choices": [{"delta": {"content": text}}]}))?,
            None => {
                thread::sleep(Duration::from_millis(25));
                // Keeps the line alive, so a cancelled request ends soon.
                event(out, &json!({"choices": [{"delta": {"content": ""}}]}))?;
            }
        }
    }
    event(
        out,
        &json!({"choices": [{"delta": {}, "finish_reason": "stop"}]}),
    )?;
    out.write_all(b"data: [DONE]\n\n").ok()
}

fn event(mut out: &TcpStream, data: &Value) -> Option<()> {
    out.write_all(format!("data: {data}\n\n").as_bytes()).ok()?;
    out.flush().ok()
}

fn respond(mut out: &TcpStream, status: &str, body: &str) -> Option<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    out.write_all(head.as_bytes()).ok()?;
    out.write_all(body.as_bytes()).ok()
}
