//! Connecting in one step through a gateway that lets other apps ask for a key (OAuth PKCE).
//!
//! The app opens the gateway's page in the browser; the person uses their own account there and
//! allows the app; the browser comes back to a port on this computer with a one-time code; the
//! app swaps the code, with the secret only it knows, for a key of the person's account. Nobody
//! copies or pastes a key, and no chat product's sign-in is used (ADR-0012).

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;
use sha2::{Digest, Sha256};

use crate::{AiError, Cancel, Model, Provider, Secret, wire};

/// A family of models with a one-click button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Claude,
    ChatGpt,
    Gemini,
}

impl Family {
    pub const ALL: [Family; 3] = [Family::Claude, Family::ChatGpt, Family::Gemini];

    pub fn label(self) -> &'static str {
        match self {
            Family::Claude => "Claude",
            Family::ChatGpt => "ChatGPT",
            Family::Gemini => "Gemini",
        }
    }

    /// How the gateway names this family's models, the preferred line first.
    fn prefixes(self) -> &'static [&'static str] {
        match self {
            Family::Claude => &["anthropic/claude-sonnet", "anthropic/claude-"],
            Family::ChatGpt => &["openai/gpt-"],
            Family::Gemini => &["google/gemini-"],
        }
    }
}

/// Words in a model's name that mean it is not for writing text in a chat.
const NOT_CHAT: [&str; 12] = [
    "image", "banana", "audio", "tts", "oss", "embed", "search", "realtime", "live", "cyber",
    "lyria", "codex",
];
/// Words that mean a smaller or a costlier line, when a plain one of the same version exists.
const SIDE_LINE: [&str; 7] = ["mini", "nano", "lite", "flash", "small", "pro", "max"];

/// The first version number in a model's name after its family, as its parts.
fn version(rest: &str) -> Vec<u32> {
    let start = rest.find(|c: char| c.is_ascii_digit());
    let Some(start) = start else {
        return Vec::new();
    };
    let digits = &rest[start..];
    let end = digits
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(digits.len());
    digits[..end]
        .split('.')
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// One chat model of each family, for the one-click buttons: the newest version, the plain line
/// before a smaller or costlier one.
pub fn featured(models: &[Model]) -> Vec<(Family, &Model)> {
    let chat = |m: &&Model| !m.id.contains(':') && !NOT_CHAT.iter().any(|w| m.id.contains(w));
    Family::ALL
        .into_iter()
        .filter_map(|family| {
            family.prefixes().iter().find_map(|prefix| {
                models
                    .iter()
                    .filter(chat)
                    .filter_map(|m| m.id.strip_prefix(prefix).map(|rest| (m, rest)))
                    .max_by_key(|(m, rest)| {
                        let plain = !SIDE_LINE.iter().any(|w| rest.contains(w));
                        (version(rest), plain, std::cmp::Reverse(m.id.len()))
                    })
                    .map(|(m, _)| (family, m))
            })
        })
        .collect()
}

/// A sign-in under way: the page to open, and the port the key comes back to.
pub struct SignIn {
    provider: Provider,
    listener: TcpListener,
    verifier: String,
    state: String,
    url: String,
}

const BASE64URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Base64url without padding (RFC 4648 section 5).
fn base64url(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 2);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
        for i in 0..=chunk.len() {
            let six = (n >> (18 - 6 * i)) & 63;
            out.push(char::from(BASE64URL[six as usize]));
        }
    }
    out
}

fn random(n: usize) -> Result<String, AiError> {
    let mut bytes = vec![0u8; n];
    getrandom::fill(&mut bytes).map_err(|_| {
        AiError::SignIn("Máy không tạo được mã ngẫu nhiên để kết nối an toàn.".into())
    })?;
    Ok(base64url(&bytes))
}

/// Percent-encodes a value for a query string.
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok());
        match (bytes[i], hex.and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(b)) => {
                out.push(b);
                i += 3;
            }
            (b'+', _) => {
                out.push(b' ');
                i += 1;
            }
            (b, _) => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// How long one browser request may take to arrive in full.
const READ_TIMEOUT: Duration = Duration::from_secs(5);
/// The most of a request read: a callback address is short.
const MAX_REQUEST: usize = 16 * 1024;

/// The request line's target, such as `/callback?code=…`.
fn read_target(stream: &mut TcpStream) -> Option<String> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(READ_TIMEOUT)).ok()?;
    let mut raw = Vec::new();
    let mut buf = [0u8; 1024];
    while !raw.windows(4).any(|w| w == b"\r\n\r\n") && raw.len() < MAX_REQUEST {
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..n]);
    }
    let text = String::from_utf8_lossy(&raw);
    let line = text.lines().next()?;
    let mut parts = line.split(' ');
    (parts.next()? == "GET").then_some(())?;
    parts.next().map(str::to_owned)
}

/// A small page in the browser tab, in Vietnamese. The browser may hang up first; that is fine.
fn answer(stream: &mut TcpStream, status: &str, title: &str, text: &str) {
    let body = format!(
        "<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\"><title>VietWord</title></head>\
         <body style=\"font-family:sans-serif;max-width:32rem;margin:4rem auto;line-height:1.5\">\
         <h1 style=\"font-size:1.4rem\">{title}</h1><p>{text}</p></body></html>"
    );
    let head = format!(
        "HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\n\
         connection: close\r\ncache-control: no-store\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

impl SignIn {
    /// Opens a port on this computer for the key to come back to, and makes the page address.
    /// `page` is the gateway's page for allowing an app, such as [`crate::Kind::sign_in_page`].
    pub fn start(provider: Provider, page: &str) -> Result<SignIn, AiError> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| {
            AiError::SignIn(format!(
                "Không mở được cổng trên máy để nhận kết nối ({e})."
            ))
        })?;
        let port = listener
            .local_addr()
            .map_err(|e| AiError::SignIn(format!("Không mở được cổng trên máy ({e}).")))?
            .port();
        let verifier = random(32)?;
        let state = random(16)?;
        let challenge = base64url(&Sha256::digest(verifier.as_bytes()));
        let callback = format!("http://localhost:{port}/callback");
        let url = format!(
            "{page}?callback_url={}&code_challenge={challenge}&code_challenge_method=S256&state={state}&key_label=VietWord",
            encode(&callback)
        );
        Ok(SignIn {
            provider,
            listener,
            verifier,
            state,
            url,
        })
    }

    /// Starts signing in with the person's ChatGPT plan at OpenAI (`auth`, such as
    /// [`crate::CHATGPT_AUTH`]), for this computer's `host` id; `previous` is the session of an
    /// earlier sign-in, whose issued client is used again.
    pub fn chatgpt(
        _provider: Provider,
        _auth: &str,
        _host: &str,
        _previous: Option<&Secret>,
    ) -> Result<SignIn, AiError> {
        Err(AiError::SignIn("Chưa làm.".into()))
    }

    /// The page to open in the browser.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Waits for the browser to come back, then swaps the code for the key. Blocks: call it off
    /// the UI thread. Stops on `cancel` or after `wait`; the port closes when this returns.
    pub fn finish(self, cancel: &Cancel, wait: Duration) -> Result<Secret, AiError> {
        self.listener
            .set_nonblocking(true)
            .map_err(|e| AiError::SignIn(format!("Không chờ được kết nối ({e}).")))?;
        let until = Instant::now() + wait;
        loop {
            if cancel.is_cancelled() {
                return Err(AiError::SignIn("Đã hủy kết nối.".into()));
            }
            if Instant::now() >= until {
                return Err(AiError::SignIn(
                    "Đã hết thời gian chờ trình duyệt. Hãy bấm lại để thử lần nữa.".into(),
                ));
            }
            match self.listener.accept() {
                Ok((mut stream, _)) => {
                    if let Some(done) = self.callback(&mut stream) {
                        return done;
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(40));
                }
                Err(e) => return Err(AiError::SignIn(format!("Không chờ được kết nối ({e})."))),
            }
        }
    }

    /// Handles one browser request: `None` when it was not the callback (a page icon, say).
    fn callback(&self, stream: &mut TcpStream) -> Option<Result<Secret, AiError>> {
        let target = read_target(stream)?;
        let (path, query) = target.split_once('?').unwrap_or((&target, ""));
        if path != "/callback" {
            answer(stream, "404 Not Found", "Không có trang này", "");
            return None;
        }
        let param = |name: &str| {
            query
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .find(|(n, _)| *n == name)
                .map(|(_, v)| decode(v))
        };
        let failed = |stream: &mut TcpStream, why: String| {
            answer(stream, "400 Bad Request", "Chưa kết nối được", &why);
            Some(Err(AiError::SignIn(why)))
        };
        if param("state").as_deref() != Some(self.state.as_str()) {
            return failed(
                stream,
                "Mã trả về không khớp với lần bấm kết nối này, nên VietWord không dùng nó. Hãy bấm kết nối lại trong VietWord.".into(),
            );
        }
        let Some(code) = param("code").filter(|c| !c.is_empty()) else {
            return failed(
                stream,
                "Bạn chưa cho phép VietWord. Hãy bấm kết nối lại trong VietWord nếu muốn thử lần nữa.".into(),
            );
        };
        let body = json!({
            "code": code,
            "code_verifier": self.verifier,
            "code_challenge_method": "S256",
        });
        let url = format!("{}/auth/keys", self.provider.url());
        let key = wire::post_json(&self.provider, &url, &body)
            .map(|v| v["key"].as_str().filter(|k| !k.is_empty()).map(Secret::new));
        match key {
            Ok(Some(key)) => {
                answer(
                    stream,
                    "200 OK",
                    "VietWord đã kết nối",
                    "Bạn có thể đóng trang này và quay lại VietWord.",
                );
                Some(Ok(key))
            }
            Ok(None) => failed(stream, "Cổng kết nối không trả về khóa.".into()),
            Err(e) => failed(stream, e.message_vi()),
        }
    }
}
