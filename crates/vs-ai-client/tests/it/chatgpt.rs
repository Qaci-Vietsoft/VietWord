//! The person's ChatGPT plan, through OpenAI's "ChatGPT plan usage" sign-in: OAuth with PKCE
//! back to 127.0.0.1, the session kept in the key store and renewed by itself, the Responses API
//! streamed (requirement "Dùng gói ChatGPT của người dùng", AI-F01, AI-F02).
//!
//! One server on this computer plays both OpenAI's sign-in and its API; no test leaves it.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::mock::{Got, Mock, Reply};
use crate::{DAY, open, request, temp_dir};
use vs_ai_client::{AiError, Cancel, Kind, Policy, Provider, Secret, SignIn, Status, Stop, check};

const SCOPE: &str = "chatgpt.tokens.use.direct email offline_access openid profile resource.invoke";
const HOST: &str = "urn:uuid:5f0c2d1e-8a4b-4c3d-9e2f-1a2b3c4d5e6f";
const ANSWER: [&str; 2] = ["Ứng dụng vận hành ", "ổn định."];

/// The form fields of a request body.
fn form(got: &Got) -> HashMap<String, String> {
    got.body
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(k, v)| (decode(k), decode(v)))
        .collect()
}

fn decode(v: &str) -> String {
    let bytes = v.replace('+', " ");
    let bytes = bytes.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 3 <= bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).expect("ascii");
            out.push(u8::from_str_radix(hex, 16).expect("hex"));
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).expect("UTF-8")
}

/// The query of an address, decoded.
fn query(url: &str) -> HashMap<String, String> {
    let q = url.split_once('?').map_or("", |(_, q)| q);
    q.split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(k, v)| (decode(k), decode(v)))
        .collect()
}

fn sse(event: &str, data: &str) -> String {
    format!("event: {event}\ndata: {data}\n\n")
}

fn answer_stream() -> Reply {
    let pieces: Vec<String> = ANSWER
        .iter()
        .map(|t| {
            sse(
                "response.output_text.delta",
                &format!(r#"{{"type":"response.output_text.delta","delta":"{t}"}}"#),
            )
        })
        .chain([sse(
            "response.completed",
            r#"{"type":"response.completed","response":{"usage":{"input_tokens":30,"output_tokens":8}}}"#,
        )])
        .collect();
    let refs: Vec<&str> = pieces.iter().map(String::as_str).collect();
    let mut reply = Reply::stream(&refs);
    reply
        .headers
        .push(("content-type", "text/event-stream".to_owned()));
    reply
}

fn tokens(access: &str, refresh: &str, expires_in: u64) -> Reply {
    Reply::json(
        200,
        &format!(
            r#"{{"access_token":"{access}","refresh_token":"{refresh}","id_token":"x.y.z","token_type":"Bearer","expires_in":{expires_in},"scope":"{SCOPE}"}}"#
        ),
    )
}

/// OpenAI as far as these tests need it. The first token is short-lived when `short` is set,
/// and so is the first renewal; the second renewal lasts an hour.
fn openai(short: bool, chat: Reply) -> Mock {
    let renewals = Arc::new(AtomicU32::new(0));
    Mock::new(move |r| {
        let path = r.line.split(' ').nth(1).unwrap_or_default();
        match path {
            "/api/accounts/oauth/token" => {
                let f = form(r);
                if f.get("grant_type").map(String::as_str) == Some("refresh_token") {
                    let n = renewals.fetch_add(1, Ordering::SeqCst) + 1;
                    let life = if short && n == 1 { 0 } else { 3600 };
                    tokens(
                        &format!("ma-truy-cap-{}", n + 1),
                        &format!("ma-gia-han-{}", n + 1),
                        life,
                    )
                } else {
                    tokens(
                        "ma-truy-cap-1",
                        "ma-gia-han-1",
                        if short { 0 } else { 3600 },
                    )
                }
            }
            "/models" => Reply::json(
                200,
                r#"{"models":[{"slug":"gpt-6.1-sol","display_name":"GPT-6.1","visibility":"list"},{"slug":"mo-hinh-an","visibility":"hide"}]}"#,
            ),
            "/responses" => chat.clone(),
            _ => Reply::json(404, "{}"),
        }
    })
}

fn provider(mock: &Mock) -> Provider {
    Provider::at(Kind::ChatGpt, &mock.url).expect("an address")
}

/// The browser comes back to the app's address with these values in the query.
fn come_back(redirect: &str, values: &[(&str, &str)]) {
    let rest = redirect
        .strip_prefix("http://127.0.0.1:")
        .expect("on 127.0.0.1");
    let (port, path) = rest.split_once('/').expect("a path");
    let port: u16 = port.parse().expect("a port");
    let q: Vec<String> = values
        .iter()
        .map(|(k, v)| format!("{k}={}", v.replace(' ', "+")))
        .collect();
    let get = format!(
        "GET /{path}?{} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
        q.join("&")
    );
    std::thread::spawn(move || {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).expect("the app listens");
        s.write_all(get.as_bytes()).expect("sent");
        let mut page = String::new();
        let _ = s.read_to_string(&mut page);
    });
}

/// Signs in on the stand-in: the person allows it, and OpenAI issues `client`.
fn sign_in(mock: &Mock, previous: Option<&Secret>, client: &str) -> Result<Secret, AiError> {
    let sign = SignIn::chatgpt(provider(mock), &mock.url, HOST, previous).expect("started");
    let q = query(sign.url());
    come_back(
        &q["redirect_uri"],
        &[
            ("code", "ma-cho-phep"),
            ("scope", SCOPE),
            ("state", &q["state"]),
            ("client_id", client),
        ],
    );
    sign.finish(&Cancel::default(), Duration::from_secs(20))
}

// Scenario: Đăng nhập ChatGPT là dùng
#[test]
fn signing_in_with_chatgpt_then_the_plan_answers() {
    let mock = openai(false, answer_stream());
    let sign = SignIn::chatgpt(provider(&mock), &mock.url, HOST, None).expect("started");
    let q = query(sign.url());
    assert!(
        sign.url()
            .starts_with(&format!("{}/api/accounts/authorize?", mock.url))
    );
    assert_eq!(q["client_id"], "dynamic_agent_client");
    assert_eq!(q["agent_name_hint"], "VietWord");
    assert_eq!(q["ext_agent_host_id"], HOST);
    assert_eq!(q["response_type"], "code");
    assert_eq!(q["code_challenge_method"], "S256");
    assert_eq!(q["resource"], "https://api.openai.com/v1");
    let scopes: Vec<&str> = q["scope"].split(' ').collect();
    for s in SCOPE.split(' ') {
        assert!(scopes.contains(&s), "{s} in {scopes:?}");
    }
    let redirect = q["redirect_uri"].clone();
    assert!(redirect.starts_with("http://127.0.0.1:") && redirect.ends_with("/auth/callback"));
    assert!(!q["state"].is_empty() && !q["nonce"].is_empty());
    let challenge = q["code_challenge"].clone();

    come_back(
        &redirect,
        &[
            ("code", "ma-cho-phep"),
            ("scope", SCOPE),
            ("state", &q["state"]),
            ("client_id", "khach-da-cap"),
        ],
    );
    let session = sign
        .finish(&Cancel::default(), Duration::from_secs(20))
        .expect("signed in");

    let exchange = &mock.got()[0];
    assert!(exchange.line.starts_with("POST /api/accounts/oauth/token"));
    let f = form(exchange);
    assert_eq!(f["grant_type"], "authorization_code");
    assert_eq!(f["client_id"], "khach-da-cap");
    assert_eq!(f["code"], "ma-cho-phep");
    assert_eq!(f["redirect_uri"], redirect);
    assert_eq!(f["resource"], "https://api.openai.com/v1");
    let verifier = f["code_verifier"].as_bytes();
    let digest = Sha256::digest(verifier);
    assert_eq!(
        base64url(&digest),
        challenge,
        "the verifier matches the challenge"
    );
    assert!(!f.contains_key("client_secret"));

    let p = provider(&mock);
    let checked = check(&p, Some(session)).expect("models");
    let ids: Vec<&str> = checked.models.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["gpt-6.1-sol"], "only the models listed for people");
    let mut ai = open(&temp_dir(), Policy::default());
    ai.connect(&checked, "gpt-6.1-sol").expect("connected");
    ai.consent(&p, "hôm nay").expect("saved");
    assert!(matches!(ai.status(), Status::Ready { .. }));

    let prepared = ai
        .prepare(request("Viết lại: app chạy ok."), DAY)
        .expect("ready");
    let mut shown = String::new();
    let answer = prepared
        .send(&Cancel::default(), &mut |t| shown.push_str(t))
        .expect("an answer");
    assert_eq!(answer.text, ANSWER.concat());
    assert_eq!(shown, answer.text);
    assert_eq!(answer.stop, Stop::Done);
    assert_eq!(
        (answer.input_tokens, answer.output_tokens),
        (Some(30), Some(8))
    );

    let sent = mock
        .got()
        .into_iter()
        .rfind(|g| g.line.starts_with("POST /responses"));
    let sent = sent.expect("asked");
    assert_eq!(sent.header("authorization"), Some("Bearer ma-truy-cap-1"));
    let body = sent.json();
    assert_eq!(body["model"], "gpt-6.1-sol");
    assert_eq!(body["store"], false);
    assert_eq!(body["stream"], true);
    assert_eq!(body["instructions"], "Bạn giúp viết tiếng Việt.");
    assert_eq!(body["input"][0]["role"], "user");
    assert_eq!(body["input"][0]["content"], "Viết lại: app chạy ok.");
    for field in [
        "temperature",
        "max_output_tokens",
        "previous_response_id",
        "user",
    ] {
        assert!(body.get(field).is_none(), "{field} is not sent");
    }
}

fn base64url(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
        for i in 0..=chunk.len() {
            out.push(char::from(A[((n >> (18 - 6 * i)) & 63) as usize]));
        }
    }
    out
}

// Scenario: Người dùng không đồng ý
#[test]
fn a_refusal_in_the_browser_exchanges_nothing() {
    let mock = openai(false, answer_stream());
    let sign = SignIn::chatgpt(provider(&mock), &mock.url, HOST, None).expect("started");
    let q = query(sign.url());
    come_back(
        &q["redirect_uri"],
        &[("error", "access_denied"), ("state", &q["state"])],
    );
    let error = sign
        .finish(&Cancel::default(), Duration::from_secs(20))
        .expect_err("refused");
    assert!(matches!(error, AiError::SignIn(_)), "{error:?}");
    assert!(error.message_vi().contains("chưa cho phép"), "{error}");
    assert!(mock.got().is_empty(), "no code was exchanged");
}

/// A code that comes back for another sign-in is not used.
#[test]
fn a_code_for_another_sign_in_is_refused() {
    let mock = openai(false, answer_stream());
    let sign = SignIn::chatgpt(provider(&mock), &mock.url, HOST, None).expect("started");
    let q = query(sign.url());
    come_back(
        &q["redirect_uri"],
        &[
            ("code", "ma-cho-phep"),
            ("state", "khac"),
            ("client_id", "k"),
        ],
    );
    let error = sign.finish(&Cancel::default(), Duration::from_secs(20));
    assert!(matches!(error, Err(AiError::SignIn(_))), "{error:?}");
    assert!(mock.got().is_empty());
}

/// Without the permission to use the plan, the session is not kept.
#[test]
fn a_session_without_the_plan_scope_is_not_used() {
    let mock = Mock::new(|_| {
        Reply::json(
            200,
            r#"{"access_token":"a","refresh_token":"r","expires_in":3600,"scope":"openid profile email"}"#,
        )
    });
    let error = sign_in(&mock, None, "khach").expect_err("no plan usage");
    assert!(error.message_vi().contains("gói ChatGPT"), "{error}");
}

// Scenario: Phiên hết hạn
#[test]
fn an_expired_session_is_renewed_and_the_new_one_kept() {
    let mock = openai(true, answer_stream());
    let session = sign_in(&mock, None, "khach-da-cap").expect("signed in");
    let p = provider(&mock);
    let checked = check(&p, Some(session)).expect("models");
    let mut ai = open(&temp_dir(), Policy::default());
    ai.connect(&checked, "gpt-6.1-sol").expect("connected");
    ai.consent(&p, "hôm nay").expect("saved");

    let prepared = ai.prepare(request("Chào bạn."), DAY).expect("ready");
    let id = ai.started(&prepared, "bây giờ").expect("logged");
    let result = prepared.send(&Cancel::default(), &mut |_| {});
    assert!(result.is_ok(), "{result:?}");
    ai.finished(id, &prepared, &result, DAY).expect("saved");

    let renewals: Vec<HashMap<String, String>> = mock
        .got()
        .iter()
        .filter(|g| g.line.starts_with("POST /api/accounts/oauth/token"))
        .map(form)
        .filter(|f| f["grant_type"] == "refresh_token")
        .collect();
    assert!(!renewals.is_empty());
    for f in &renewals {
        assert_eq!(f["client_id"], "khach-da-cap", "the issued one");
        assert_eq!(f["resource"], "https://api.openai.com/v1");
        assert!(!f.contains_key("scope"), "the grant is kept as it is");
    }
    let sent = mock
        .got()
        .into_iter()
        .rfind(|g| g.line.starts_with("POST /responses"));
    let bearer = sent.and_then(|g| g.header("authorization").map(str::to_owned));
    let newest = format!("Bearer ma-truy-cap-{}", renewals.len() + 1);
    assert_eq!(bearer.as_deref(), Some(newest.as_str()));
    let kept = ai.key(&p).expect("readable").expect("a session");
    let refresh = format!("ma-gia-han-{}", renewals.len() + 1);
    assert!(
        kept.expose().contains(&refresh),
        "the newest session is kept"
    );
    assert!(!kept.expose().contains("ma-gia-han-1\""));
}

fn connected(chat: Reply) -> (Mock, vs_ai_client::Ai) {
    let mock = openai(false, chat);
    let session = sign_in(&mock, None, "khach").expect("signed in");
    let p = provider(&mock);
    let checked = check(&p, Some(session)).expect("models");
    let mut ai = open(&temp_dir(), Policy::default());
    ai.connect(&checked, "gpt-6.1-sol").expect("connected");
    ai.consent(&p, "hôm nay").expect("saved");
    (mock, ai)
}

// Scenario: Hết hạn mức gói ChatGPT
#[test]
fn the_plans_limit_is_said_with_where_to_manage_it() {
    let before = Reply::json(
        429,
        r#"{"error":{"code":"subscription_sharing_usage_limit_exceeded","message":"limit"}}"#,
    );
    let midway = {
        let pieces = [
            sse(
                "response.output_text.delta",
                r#"{"type":"response.output_text.delta","delta":"Ứng dụng "}"#,
            ),
            sse(
                "response.failed",
                r#"{"type":"response.failed","response":{"error":{"code":"subscription_sharing_usage_limit_exceeded","message":"limit"}}}"#,
            ),
        ];
        let refs: Vec<&str> = pieces.iter().map(String::as_str).collect();
        Reply::stream(&refs)
    };
    for reply in [before, midway] {
        let (mock, ai) = connected(reply);
        let prepared = ai.prepare(request("Chào bạn."), DAY).expect("ready");
        let error = prepared
            .send(&Cancel::default(), &mut |_| {})
            .expect_err("over the limit");
        assert!(matches!(error, AiError::Billing(_)), "{error:?}");
        assert!(
            error.message_vi().contains("chatgpt.com/settings/usage"),
            "{error}"
        );
        let asked = mock
            .got()
            .iter()
            .filter(|g| g.line.starts_with("POST /responses"))
            .count();
        assert_eq!(asked, 1, "not sent again another way");
    }
}

/// A person whose plan cannot be used by other apps is told what plan it takes.
#[test]
fn an_account_that_is_not_eligible_is_told_why() {
    let (_mock, ai) = connected(Reply::json(
        403,
        r#"{"error":{"code":"subscription_sharing_user_not_eligible","message":"no"}}"#,
    ));
    let prepared = ai.prepare(request("Chào bạn."), DAY).expect("ready");
    let error = prepared
        .send(&Cancel::default(), &mut |_| {})
        .expect_err("no");
    assert_eq!(error, AiError::NotEligible(Kind::ChatGpt));
    assert!(error.message_vi().contains("Plus"), "{error}");
}

/// A stream that stops before it says it is complete is not a whole answer.
#[test]
fn an_answer_without_its_end_is_marked_cut() {
    let piece = sse(
        "response.output_text.delta",
        r#"{"type":"response.output_text.delta","delta":"Ứng dụng "}"#,
    );
    let (_mock, ai) = connected(Reply::stream(&[piece.as_str()]));
    let prepared = ai.prepare(request("Chào bạn."), DAY).expect("ready");
    let answer = prepared
        .send(&Cancel::default(), &mut |_| {})
        .expect("a part");
    assert_eq!(answer.stop, Stop::Cut);
}

// Scenario: Đăng nhập lại dùng mã đã cấp
#[test]
fn signing_in_again_uses_the_issued_client_and_refuses_another() {
    let mock = openai(false, answer_stream());
    let first = sign_in(&mock, None, "khach-da-cap").expect("signed in");
    let again = SignIn::chatgpt(provider(&mock), &mock.url, HOST, Some(&first)).expect("started");
    let q = query(again.url());
    assert_eq!(q["client_id"], "khach-da-cap");
    assert!(!q.contains_key("agent_name_hint"));
    assert_eq!(q["ext_agent_host_id"], HOST);
    drop(again);

    let before = mock.got().len();
    let error = sign_in(&mock, Some(&first), "khach-khac").expect_err("another client");
    assert!(matches!(error, AiError::SignIn(_)), "{error:?}");
    assert_eq!(mock.got().len(), before, "no code was exchanged");
}

/// One opaque, lasting name for this computer: the same after the app opens again, and
/// nothing about the person in it.
#[test]
fn this_computer_keeps_one_opaque_host_id() {
    let dir = temp_dir();
    let mut ai = open(&dir, Policy::default());
    let id = ai.host_id().expect("made");
    assert_eq!(ai.host_id().expect("kept"), id);
    let mut again = open(&dir, Policy::default());
    assert_eq!(again.host_id().expect("kept"), id);
    let uuid = id.strip_prefix("urn:uuid:").expect("a uuid");
    assert_eq!(uuid.len(), 36);
    assert_eq!(uuid.as_bytes()[14], b'4', "version 4");
    assert!(uuid.chars().all(|c| c.is_ascii_hexdigit() || c == '-'));
    let other = open(&temp_dir(), Policy::default())
        .host_id()
        .expect("made");
    assert_ne!(other, id);
}

/// The plan is not paid by the token: a daily cap with no price does not stop it, while the
/// consent and the masking still apply.
#[test]
fn the_plan_asks_consent_and_masks_but_has_no_token_cost() {
    let mock = openai(false, answer_stream());
    let session = sign_in(&mock, None, "khach").expect("signed in");
    let p = provider(&mock);
    let checked = check(&p, Some(session)).expect("models");
    let mut ai = open(&temp_dir(), Policy::default());
    ai.connect(&checked, "gpt-6.1-sol").expect("connected");
    ai.update(|s| s.daily_cap = Some(20_000.0)).expect("saved");
    let asked = ai
        .prepare(request("Chào bạn."), DAY)
        .expect_err("needs consent");
    assert!(matches!(asked, AiError::NeedsConsent(_)), "{asked:?}");
    ai.consent(&p, "hôm nay").expect("saved");
    let prepared = ai
        .prepare(request("Gọi chị Lan số 0912 345 678 nhé."), DAY)
        .expect("no price needed");
    assert!(prepared.masked > 0);
    assert_eq!(prepared.estimate.cost, None);
}
