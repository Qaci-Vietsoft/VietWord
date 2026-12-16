//! Connecting in one step: the person allows the app on the gateway's own page in the browser,
//! and the key comes back to the app by itself (platform-ai-gateway, "Kết nối một chạm").

use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use vs_ai_client::{
    AiError, Cancel, Family, Kind, Model, Policy, Provider, SignIn, Status, check, featured,
};

use crate::mock::{Mock, Reply};
use crate::{open, temp_dir};

const KEY: &str = "sk-or-v1-khoa-thu-cua-nguoi-dung";
const CODE: &str = "ma-mot-lan-7c1e";

/// The gateway: gives a key for a code, checks the key, lists its models.
fn gateway() -> Mock {
    Mock::new(|r| {
        if r.line.starts_with("POST") && r.line.contains("/auth/keys") {
            return Reply::json(200, &format!(r#"{{"key":"{KEY}","user_id":"u1"}}"#));
        }
        if r.line.contains("/models") {
            let ids = [
                "anthropic/claude-sonnet-thu",
                "openai/gpt-thu",
                "google/gemini-thu",
            ];
            let data: Vec<String> = ids.iter().map(|id| format!(r#"{{"id":"{id}"}}"#)).collect();
            return Reply::json(200, &format!(r#"{{"data":[{}]}}"#, data.join(",")));
        }
        if r.line.contains("/key") {
            return Reply::json(200, r#"{"data":{}}"#);
        }
        Reply::json(404, "{}")
    })
}

fn decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).expect("hex");
                out.push(u8::from_str_radix(hex, 16).expect("hex"));
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).expect("UTF-8")
}

/// A query parameter of an address.
fn param(url: &str, name: &str) -> Option<String> {
    let query = url.split_once('?')?.1;
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(n, _)| *n == name)
        .map(|(_, v)| decode(v))
}

/// What the browser does after the person allows the app: opens the callback address.
fn browse(callback: &str, query: &str) -> String {
    let rest = callback
        .strip_prefix("http://localhost:")
        .expect("a localhost callback");
    let (port, path) = rest.split_once('/').expect("a path");
    let mut stream = TcpStream::connect(("127.0.0.1", port.parse::<u16>().expect("a port")))
        .expect("the app listens");
    let request = format!("GET /{path}?{query} HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n");
    stream.write_all(request.as_bytes()).expect("sent");
    let mut page = String::new();
    let _ = stream.read_to_string(&mut page);
    page
}

fn base64url(bytes: &[u8]) -> String {
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - chunk.len()));
        for i in 0..=chunk.len() {
            out.push(char::from(ABC[(n >> (18 - 6 * i) & 63) as usize]));
        }
    }
    out
}

fn start(mock: &Mock) -> (Provider, SignIn) {
    let provider = Provider::at(Kind::OpenRouter, &mock.url).expect("an address");
    let page = format!("{}/auth", mock.url);
    let sign = SignIn::start(provider.clone(), &page).expect("listening");
    (provider, sign)
}

/// platform-ai-gateway, "Kết nối một chạm rồi dùng Claude": the key comes back without pasting,
/// for the code the person's own browser brought, proven by the PKCE verifier.
#[test]
fn allowing_the_app_in_the_browser_brings_the_key_back_by_itself() {
    let mock = gateway();
    let (provider, sign) = start(&mock);
    let url = sign.url().to_owned();
    assert!(url.starts_with(&format!("{}/auth?", mock.url)), "{url}");
    let callback = param(&url, "callback_url").expect("a callback");
    let state = param(&url, "state").expect("a state");
    let challenge = param(&url, "code_challenge").expect("a challenge");
    assert_eq!(
        param(&url, "code_challenge_method").as_deref(),
        Some("S256")
    );

    let browser = thread::spawn(move || browse(&callback, &format!("code={CODE}&state={state}")));
    let key = sign
        .finish(&Cancel::default(), Duration::from_secs(20))
        .expect("a key");
    let page = browser.join().expect("the browser");
    assert_eq!(key.expose(), KEY);
    assert!(page.contains("VietWord") && page.contains("200"), "{page}");

    let swap = mock
        .got()
        .into_iter()
        .find(|g| g.line.contains("/auth/keys"))
        .expect("the code was swapped for a key");
    let body = swap.json();
    assert_eq!(body["code"], CODE);
    assert_eq!(body["code_challenge_method"], "S256");
    let verifier = body["code_verifier"].as_str().expect("a verifier");
    assert_eq!(base64url(&Sha256::digest(verifier.as_bytes())), challenge);

    // Then one click on Claude: the key checks out and the assistant is ready.
    let checked = check(&provider, Some(key)).expect("models");
    let picks = featured(&checked.models);
    let claude = picks
        .iter()
        .find(|(f, _)| *f == Family::Claude)
        .map(|(_, m)| m.id.clone())
        .expect("a Claude model");
    let mut ai = open(&temp_dir(), Policy::default());
    ai.connect(&checked, &claude).expect("connected");
    assert!(matches!(ai.status(), Status::Ready { .. }));
}

/// platform-ai-gateway, "Mã trả về không khớp lần bấm".
#[test]
fn a_code_for_another_attempt_is_not_swapped_for_a_key() {
    let mock = gateway();
    let (_, sign) = start(&mock);
    let callback = param(sign.url(), "callback_url").expect("a callback");
    let browser =
        thread::spawn(move || browse(&callback, &format!("code={CODE}&state=lan-bam-khac")));
    let got = sign.finish(&Cancel::default(), Duration::from_secs(20));
    let _ = browser.join();
    let message = got
        .as_ref()
        .map_err(AiError::message_vi)
        .err()
        .unwrap_or_default();
    assert!(got.is_err() && !message.is_empty(), "{message}");
    assert!(mock.got().iter().all(|g| !g.line.contains("/auth/keys")));
}

/// platform-ai-gateway, "Người dùng bấm Hủy khi đang chờ": waiting stops soon after, and the
/// port is closed.
#[test]
fn cancelling_stops_the_wait_and_closes_the_port() {
    let mock = gateway();
    let (_, sign) = start(&mock);
    let callback = param(sign.url(), "callback_url").expect("a callback");
    let cancel = Cancel::default();
    let stop = cancel.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        stop.cancel();
    });
    let began = Instant::now();
    let got = sign.finish(&cancel, Duration::from_secs(600));
    assert!(got.is_err());
    assert!(began.elapsed() < Duration::from_secs(5));
    let port = callback
        .strip_prefix("http://localhost:")
        .and_then(|r| r.split('/').next())
        .and_then(|p| p.parse::<u16>().ok())
        .expect("a port");
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
}

/// platform-ai-gateway, "Kết nối một chạm rồi dùng Claude": the one-click buttons get a chat
/// model of each family, not a variant for images, batches or another use.
#[test]
fn each_family_gets_a_chat_model_of_its_own() {
    let model = |id: &str| Model {
        id: id.to_owned(),
        context: 100_000,
        max_output: None,
    };
    let models: Vec<Model> = [
        "anthropic/claude-haiku-thu",
        "anthropic/claude-sonnet-thu:batch",
        "anthropic/claude-sonnet-thu",
        "google/gemini-nano-banana-thu",
        "google/gemini-thu",
        "openai/gpt-oss-thu",
        "openai/gpt-thu-image",
        "openai/gpt-thu",
        "qwen/qwen-thu",
    ]
    .iter()
    .map(|id| model(id))
    .collect();
    let picks = featured(&models);
    let of = |family: Family| {
        picks
            .iter()
            .find(|(f, _)| *f == family)
            .map(|(_, m)| m.id.as_str())
    };
    assert_eq!(of(Family::Claude), Some("anthropic/claude-sonnet-thu"));
    assert_eq!(of(Family::ChatGpt), Some("openai/gpt-thu"));
    assert_eq!(of(Family::Gemini), Some("google/gemini-thu"));
    // Only the gateway has the page for it.
    assert!(Kind::OpenRouter.sign_in_page().is_some());
    assert!(Kind::Anthropic.sign_in_page().is_none());
}
