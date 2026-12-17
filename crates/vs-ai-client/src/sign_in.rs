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

use crate::chatgpt::{self, Session};
use crate::wire::encode;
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

/// Where a sign-in is going.
enum Mode {
    /// A gateway that gives the app a key of the person's account.
    Gateway,
    /// OpenAI, for the person's ChatGPT plan.
    ChatGpt {
        auth: String,
        redirect: String,
        /// The client issued on an earlier sign-in, when there was one.
        client: Option<String>,
    },
}

/// A sign-in under way: the page to open, and the port the key comes back to.
pub struct SignIn {
    provider: Provider,
    listener: TcpListener,
    verifier: String,
    state: String,
    url: String,
    mode: Mode,
}

/// A port on this computer only, for the browser to come back to.
fn listen(port: u16) -> Result<(TcpListener, u16), AiError> {
    let failed = |e: std::io::Error| {
        AiError::SignIn(format!(
            "Không mở được cổng trên máy để nhận kết nối ({e})."
        ))
    };
    let listener = TcpListener::bind(("127.0.0.1", port))
        .or_else(|_| TcpListener::bind(("127.0.0.1", 0)))
        .map_err(failed)?;
    let port = listener.local_addr().map_err(failed)?.port();
    Ok((listener, port))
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
        let (listener, port) = listen(0)?;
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
            mode: Mode::Gateway,
        })
    }

    /// Starts signing in with the person's ChatGPT plan at OpenAI (`auth`, such as
    /// [`crate::CHATGPT_AUTH`]), for this computer's `host` id; `previous` is the session of an
    /// earlier sign-in, whose issued client is used again.
    pub fn chatgpt(
        provider: Provider,
        auth: &str,
        host: &str,
        previous: Option<&Secret>,
    ) -> Result<SignIn, AiError> {
        let auth = auth.trim_end_matches('/').to_owned();
        // OpenAI's example port first; only the port may change between sign-ins.
        let (listener, port) = listen(1455)?;
        let redirect = format!("http://127.0.0.1:{port}/auth/callback");
        let verifier = random(32)?;
        let state = random(16)?;
        let nonce = random(16)?;
        let challenge = base64url(&Sha256::digest(verifier.as_bytes()));
        let client = chatgpt::issued_client(previous);
        let mut fields = vec![(
            "client_id",
            client.clone().unwrap_or(chatgpt::FIRST_CLIENT.into()),
        )];
        if client.is_none() {
            // Shown to the person when they agree; only on the first registration.
            fields.push(("agent_name_hint", chatgpt::APP_NAME.into()));
        }
        fields.extend([
            ("ext_agent_host_id", host.to_owned()),
            ("response_type", "code".into()),
            ("redirect_uri", redirect.clone()),
            ("scope", chatgpt::SCOPES.into()),
            ("resource", chatgpt::RESOURCE.into()),
            ("code_challenge", challenge),
            ("code_challenge_method", "S256".into()),
            ("state", state.clone()),
            ("nonce", nonce),
        ]);
        let query: Vec<String> = fields
            .iter()
            .map(|(k, v)| format!("{k}={}", encode(v)))
            .collect();
        let url = format!("{auth}/api/accounts/authorize?{}", query.join("&"));
        Ok(SignIn {
            provider,
            listener,
            verifier,
            state,
            url,
            mode: Mode::ChatGpt {
                auth,
                redirect,
                client,
            },
        })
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
        if let Mode::ChatGpt {
            auth,
            redirect,
            client,
        } = &self.mode
        {
            if path != "/auth/callback" {
                answer(stream, "404 Not Found", "Không có trang này", "");
                return None;
            }
            return Some(self.chatgpt_callback(stream, query, auth, redirect, client.as_deref()));
        }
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

    /// OpenAI came back: checks it, then swaps the code for the person's session.
    fn chatgpt_callback(
        &self,
        stream: &mut TcpStream,
        query: &str,
        auth: &str,
        redirect: &str,
        client: Option<&str>,
    ) -> Result<Secret, AiError> {
        let param = |name: &str| {
            query
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .find(|(n, _)| *n == name)
                .map(|(_, v)| decode(v))
                .filter(|v| !v.is_empty())
        };
        let failed = |stream: &mut TcpStream, why: &str| {
            answer(stream, "400 Bad Request", "Chưa kết nối được", why);
            Err(AiError::SignIn(why.to_owned()))
        };
        if param("state").as_deref() != Some(self.state.as_str()) {
            return failed(
                stream,
                "Kết quả trả về không khớp với lần bấm đăng nhập này, nên VietWord không dùng nó. Hãy bấm Tiếp tục với ChatGPT lần nữa.",
            );
        }
        if param("error").is_some() {
            return failed(
                stream,
                "Bạn chưa cho phép VietWord dùng gói ChatGPT. Bấm Tiếp tục với ChatGPT nếu muốn thử lại.",
            );
        }
        let Some(code) = param("code") else {
            return failed(stream, "OpenAI không trả về mã đăng nhập. Hãy thử lại.");
        };
        let issued = param("client_id");
        let client_id = match (client, issued.as_deref()) {
            (Some(kept), Some(other)) if kept != other => {
                return failed(
                    stream,
                    "Kết quả đăng nhập mang mã ứng dụng khác với lần trước, nên VietWord không dùng nó. Hãy đăng nhập lại.",
                );
            }
            (Some(kept), _) => kept.to_owned(),
            (None, Some(issued)) => issued.to_owned(),
            (None, None) => return failed(stream, "OpenAI không trả về mã ứng dụng. Hãy thử lại."),
        };
        if let Some(scope) = param("scope")
            && !scope.split(' ').any(|s| s == "chatgpt.tokens.use.direct")
        {
            return failed(stream, chatgpt::NO_PLAN);
        }
        let url = format!("{auth}/api/accounts/oauth/token");
        let fields = [
            ("grant_type", "authorization_code"),
            ("client_id", client_id.as_str()),
            ("code", code.as_str()),
            ("code_verifier", self.verifier.as_str()),
            ("redirect_uri", redirect),
            ("resource", chatgpt::RESOURCE),
        ];
        let tokens = match chatgpt::post_form(&self.provider, &url, &fields) {
            Ok(Ok(tokens)) => tokens,
            Ok(Err(code)) => {
                return failed(
                    stream,
                    &format!("OpenAI không đổi được mã đăng nhập ({code}). Hãy thử lại."),
                );
            }
            Err(e) => return failed(stream, &e.message_vi()),
        };
        // The ID token is not read: VietWord does not need to know who the person is.
        match Session::from_tokens(auth, &client_id, &tokens, None) {
            Ok(session) => {
                answer(
                    stream,
                    "200 OK",
                    "VietWord đã kết nối gói ChatGPT",
                    "Bạn có thể đóng trang này và quay lại VietWord.",
                );
                Ok(session.secret())
            }
            Err(e) => failed(stream, &e.message_vi()),
        }
    }
}
