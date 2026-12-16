//! The one door to a model: policy, consent, masking, limits, log.

use std::fs;
use std::sync::Arc;

use crate::mock::{Mock, Reply};
use crate::{DAY, connect, open, request, temp_dir};
use vs_ai_client::{
    Ai, AiError, Allowed, Answer, Cancel, KeyStore, Kind, LOG_CAP, MemoryKeys, Policy, Prepared,
    Price, Provider, Secret, Status, Stop, check,
};

const KEY: &str = "sk-thu-nghiem-0123456789";
const AT: &str = "14/12/2026 09:30";

/// A provider that repeats what it was asked, as an OpenAI-compatible one does.
fn echo() -> Mock {
    Mock::new(|r| {
        if r.line.starts_with("GET") {
            return Reply::json(200, r#"{"data":[{"id":"mau","context_length":20000}]}"#);
        }
        let asked = r.json()["messages"][1]["content"].clone();
        let event = serde_json::json!({
            "choices": [{"delta": {"content": asked}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 1000, "completion_tokens": 500},
        });
        Reply::stream(&[&format!("data: {event}\n\n"), "data: [DONE]\n\n"])
    })
}

/// A named provider counts as remote even at a local address.
fn remote(mock: &Mock) -> Provider {
    Provider::at(Kind::OpenAi, &mock.url).expect("an address")
}

fn local(mock: &Mock) -> Provider {
    Provider::at(Kind::LmStudio, &mock.url).expect("an address")
}

fn key() -> Option<Secret> {
    Some(Secret::new(KEY))
}

fn send(ai: &mut Ai, p: &Prepared) -> Answer {
    let id = ai.started(p, AT).expect("logged");
    let result = p.send(&Cancel::default(), &mut |_| {});
    ai.finished(id, p, &result, DAY).expect("logged");
    result.expect("an answer")
}

/// AI-F07, "Mở app lần đầu": nothing is on, and nothing is sent.
#[test]
fn ai_is_off_until_the_person_turns_it_on() {
    let dir = temp_dir();
    let ai = open(&dir, Policy::default());
    assert_eq!(ai.status(), Status::Off);
    assert_eq!(
        ai.prepare(request("Chào"), DAY).expect_err("off"),
        AiError::Off
    );

    // Turned off again after use: nothing leaves either.
    let mock = echo();
    let mut ai = connect(&remote(&mock), key(), "mau");
    let before = mock.got().len();
    ai.update(|s| s.enabled = false).expect("saved");
    assert_eq!(
        ai.prepare(request("Chào"), DAY).expect_err("off"),
        AiError::Off
    );
    assert_eq!(mock.got().len(), before);
}

/// AI-F12, "Trường cấm AI khi thi": the organization wins over the person.
#[test]
fn the_organization_can_turn_ai_off() {
    let mock = echo();
    let dir = temp_dir();
    let mut ai = open(&dir, Policy::default());
    let checked = check(&remote(&mock), key()).expect("models");
    ai.connect(&checked, "mau").expect("connected");

    let mut ai = open(&dir, Policy::off());
    assert!(ai.settings().enabled);
    assert_eq!(ai.status(), Status::OffByPolicy);
    let error = ai.prepare(request("Chào"), DAY).expect_err("off");
    assert!(
        error
            .message_vi()
            .contains("Tổ chức của bạn đã tắt tính năng AI")
    );
    assert_eq!(ai.connect(&checked, "mau"), Err(AiError::OffByPolicy));
}

/// AI-F12, "Chỉ cho mô hình trên máy": the local model is used, and the log says so.
#[test]
fn a_local_only_policy_uses_the_local_model() {
    let (cloud, here) = (echo(), echo());
    let dir = temp_dir();
    let mut ai = open(&dir, Policy::default());
    ai.connect(&check(&local(&here), None).expect("models"), "mau")
        .expect("connected");
    ai.connect(&check(&remote(&cloud), key()).expect("models"), "mau")
        .expect("connected");
    ai.consent(&remote(&cloud), AT).expect("saved");

    let policy = Policy::from_values("local", "", false, true);
    assert_eq!(policy.allowed, Allowed::LocalOnly);
    let mut ai = open(&dir, policy);
    let before = cloud.got().len();
    let prepared = ai.prepare(request("Chào"), DAY).expect("ready");
    assert!(prepared.provider.is_local());
    send(&mut ai, &prepared);
    assert_eq!(cloud.got().len(), before);
    let entry = ai.log().last().expect("an entry");
    assert!(entry.local && entry.provider.contains("LM Studio") && entry.model == "mau");
}

/// AI-F12: the values an administrator can set. A typo must not lift the limit.
#[test]
fn policies_are_read_safely() {
    let mock = echo();
    let allows = |p: &Policy, provider: &Provider| p.allows(provider);
    let only = Policy::from_json(r#"{"mode":"only","providers":"open_ai, gemini"}"#);
    assert!(allows(&only, &remote(&mock)) && !allows(&only, &Provider::new(Kind::Anthropic)));
    assert_eq!(Policy::from_json("{}"), Policy::default());
    for broken in ["", "[]", "{", r#"{"mode":"lcoal"}"#] {
        assert_eq!(Policy::from_json(broken), Policy::off(), "{broken}");
    }
    let dir = temp_dir();
    let mut ai = open(&dir, only);
    let here = check(&local(&mock), None).expect("models");
    assert_eq!(
        ai.connect(&here, "mau"),
        Err(AiError::NotAllowed(Kind::LmStudio))
    );
}

/// AI-F05, "Lần đầu dùng nhà cung cấp": asked before the first request, then remembered;
/// another address is another question.
#[test]
fn consent_comes_before_the_first_request() {
    let (mock, elsewhere) = (echo(), echo());
    let dir = temp_dir();
    let mut ai = open(&dir, Policy::default());
    let provider = remote(&mock);
    ai.connect(&check(&provider, key()).expect("models"), "mau")
        .expect("connected");
    let error = ai
        .prepare(request("Chào"), DAY)
        .expect_err("no consent yet");
    assert_eq!(error, AiError::NeedsConsent(Box::new(provider.clone())));
    assert!(mock.got().iter().all(|r| !r.line.starts_with("POST")));

    ai.consent(&provider, AT).expect("saved");
    let ai = open(&dir, Policy::default());
    assert_eq!(ai.settings().consents.len(), 1);

    let mut ai = connect(&provider, key(), "mau");
    assert!(ai.prepare(request("Chào"), DAY).is_ok());
    ai.connect(&check(&remote(&elsewhere), key()).expect("models"), "mau")
        .expect("connected");
    let error = ai
        .prepare(request("Chào"), DAY)
        .expect_err("another address");
    assert_eq!(error.code(), "needs_consent");
}

/// AI-F06, "Che số CCCD": the provider sees a placeholder, the person sees the number.
#[test]
fn personal_data_does_not_reach_the_provider() {
    let mock = echo();
    let mut ai = connect(&remote(&mock), key(), "mau");
    let text = "Anh Nguyễn Văn An, CCCD 001203004567, điện thoại 0912 345 678.";
    let prepared = ai.prepare(request(text), DAY).expect("ready");
    assert_eq!(prepared.masked, 2);
    assert_eq!(send(&mut ai, &prepared).text, text);
    let sent = mock.got().pop().expect("a request").body;
    assert!(sent.contains("[CCCD_1]") && sent.contains("[SDT_1]"));
    assert!(!sent.contains("001203004567") && !sent.contains("0912"));

    // The person may turn it off, unless the organization insists.
    ai.update(|s| s.mask = false).expect("saved");
    assert_eq!(ai.prepare(request(text), DAY).expect("ready").masked, 0);
}

/// AI-F12 and AI-F06: the organization can insist on masking.
#[test]
fn the_organization_can_insist_on_masking() {
    let mock = echo();
    let dir = temp_dir();
    let mut ai = open(&dir, Policy::from_values("any", "", true, true));
    ai.connect(&check(&remote(&mock), key()).expect("models"), "mau")
        .expect("connected");
    ai.consent(&remote(&mock), AT).expect("saved");
    ai.update(|s| s.mask = false).expect("saved");
    let prepared = ai
        .prepare(request("CCCD 001203004567"), DAY)
        .expect("ready");
    assert!(!prepared.outgoing().contains("001203004567"));
}

/// AI-F03, "Dùng mô hình trên máy": no consent to give, no text leaves, so nothing is masked
/// unless the person asks.
#[test]
fn a_local_model_needs_no_consent() {
    let mock = echo();
    let dir = temp_dir();
    let mut ai = open(&dir, Policy::default());
    ai.connect(&check(&local(&mock), None).expect("models"), "mau")
        .expect("connected");
    let text = "CCCD 001203004567";
    assert_eq!(
        ai.prepare(request(text), DAY).expect("ready").outgoing(),
        text
    );
    ai.update(|s| s.mask_local = true).expect("saved");
    assert_eq!(ai.prepare(request(text), DAY).expect("ready").masked, 1);
}

/// AIP-05, "Tài liệu quá dài": the person is told; nothing is cut in silence.
#[test]
fn a_text_that_does_not_fit_is_not_cut() {
    let mock = echo();
    let ai = connect(&remote(&mock), key(), "mau");
    let long = "Một câu dài về tiếng Việt có dấu. ".repeat(3_000);
    let before = mock.got().len();
    let error = ai.prepare(request(&long), DAY).expect_err("too long");
    assert!(matches!(&error, AiError::TooLong { tokens, limit, .. } if tokens > limit));
    assert!(error.message_vi().contains("từng chương"));
    assert_eq!(mock.got().len(), before);
}

/// AI-F14, "Vượt trần": the day's cap holds, and starts again the next day.
#[test]
fn the_daily_cap_holds() {
    let mock = echo();
    let provider = remote(&mock);
    let mut ai = connect(&provider, key(), "mau");
    ai.update(|s| s.daily_cap = Some(20_000.0)).expect("saved");
    let error = ai.prepare(request("Chào"), DAY).expect_err("no price yet");
    assert_eq!(error.code(), "no_price");

    let price = Price {
        input: 10_000_000.0,
        output: 10_000_000.0,
    };
    ai.update(|s| s.set_price(&provider, "mau", Some(price)))
        .expect("saved");
    let prepared = ai.prepare(request("Chào"), DAY).expect("under the cap");
    assert!(prepared.estimate.cost.expect("a cost") > 0.0);
    send(&mut ai, &prepared); // 1 500 tokens, 15 000 đồng
    let spent = ai.spent_on(DAY);
    assert_eq!(ai.log().last().and_then(|e| e.cost), Some(spent));
    let big = request(&"Một câu dài. ".repeat(200));
    let error = ai.prepare(big.clone(), DAY).expect_err("over the cap");
    assert!(matches!(error, AiError::OverCap { spent: s, .. } if s == spent));
    assert!(error.message_vi().contains("Vượt trần chi phí"));
    assert!(ai.prepare(big.clone(), "15/12/2026").is_ok());

    // Clearing the log does not give the money back.
    ai.clear_log().expect("cleared");
    assert!(ai.prepare(big, DAY).is_err());
}

/// AI-F13, "Xem nhật ký": what, to whom, when, how much; masked, and only on this computer.
#[test]
fn every_request_is_in_the_log() {
    let mock = echo();
    let dir = temp_dir();
    let mut ai = open(&dir, Policy::default());
    ai.connect(&check(&local(&mock), None).expect("models"), "mau")
        .expect("connected");
    let prepared = ai
        .prepare(request("CCCD 001203004567 của chị Hằng"), DAY)
        .expect("ready");
    send(&mut ai, &prepared);

    let ai = open(&dir, Policy::default());
    let entry = ai.log().last().expect("an entry").clone();
    assert_eq!((entry.at.as_str(), entry.model.as_str()), (AT, "mau"));
    assert_eq!((entry.input_tokens, entry.output_tokens), (1000, 500));
    assert_eq!(entry.outcome, "xong");
    assert!(entry.excerpt.contains("chị Hằng"));
    assert!(
        !entry.excerpt.contains("001203004567"),
        "the log is a plain file"
    );
}

/// AI-F13, "Xóa nhật ký AI": gone from the disk too.
#[test]
fn the_log_can_be_cleared_and_does_not_grow_forever() {
    let mock = echo();
    let dir = temp_dir();
    let mut ai = open(&dir, Policy::default());
    ai.connect(&check(&local(&mock), None).expect("models"), "mau")
        .expect("connected");
    let prepared = ai.prepare(request("Câu bí mật"), DAY).expect("ready");
    let mut last = 0;
    for _ in 0..LOG_CAP + 3 {
        let id = ai.started(&prepared, AT).expect("logged");
        assert!(id > last);
        last = id;
    }
    assert_eq!(ai.log().len(), LOG_CAP);
    ai.clear_log().expect("cleared");
    assert!(ai.log().is_empty() && !files_contain(&dir, "bí mật"));
}

/// AI-F02, "Khóa không lộ": the key is in the key store and in no file.
#[test]
fn the_key_is_only_in_the_key_store() {
    let mock = echo();
    let dir = temp_dir();
    let keys = Arc::new(MemoryKeys::default());
    let mut ai = Ai::open(&dir, Policy::default(), Box::new(Shared(Arc::clone(&keys))));
    let provider = remote(&mock);
    ai.connect(&check(&provider, key()).expect("models"), "mau")
        .expect("connected");
    ai.consent(&provider, AT).expect("saved");
    let prepared = ai.prepare(request("Chào"), DAY).expect("ready");
    send(&mut ai, &prepared);
    assert!(files_contain(&dir, "mau"));
    assert!(!files_contain(&dir, KEY));
    assert!(!format!("{prepared:?}").contains(KEY));
    assert_eq!(ai.key(&provider).expect("a store"), key());

    ai.disconnect(&provider).expect("forgotten");
    assert_eq!(ai.key(&provider).expect("a store"), None);
    assert_eq!(ai.status(), Status::NotConnected);
    assert!(!ai.settings().consented(&provider));
}

/// AI-F01, "Khóa sai": a key that does not work is not saved. Without a key nothing is asked.
#[test]
fn a_bad_key_is_not_saved() {
    let mock = Mock::new(|_| Reply::json(401, "{}"));
    assert!(check(&remote(&mock), key()).is_err());
    let before = mock.got().len();
    assert_eq!(
        check(&remote(&mock), Some(Secret::new("  "))),
        Err(AiError::NoKey(Kind::OpenAi))
    );
    assert_eq!(mock.got().len(), before);
}

/// AI-F13: a request that failed is in the log, with the reason, and cost nothing.
#[test]
fn a_failed_request_is_in_the_log() {
    let mock = echo();
    let mut ai = connect(&local(&mock), None, "mau");
    let prepared = ai.prepare(request("Chào"), DAY).expect("ready");
    let id = ai.started(&prepared, AT).expect("logged");
    ai.finished(id, &prepared, &Err(AiError::Busy), DAY)
        .expect("logged");
    assert!(ai.log()[0].outcome.contains("busy"));
    let id = ai.started(&prepared, AT).expect("logged");
    let half = Answer {
        text: "Một nửa".into(),
        stop: Stop::Cut,
        input_tokens: None,
        output_tokens: None,
    };
    ai.finished(id, &prepared, &Ok(half), DAY).expect("logged");
    let entry = ai.log().last().expect("an entry");
    assert!(entry.estimated && entry.output_tokens > 0);
    assert_ne!(entry.outcome, "xong");
}

struct Shared(Arc<MemoryKeys>);

impl KeyStore for Shared {
    fn get(&self, account: &str) -> Result<Option<Secret>, String> {
        self.0.get(account)
    }

    fn set(&self, account: &str, secret: &Secret) -> Result<(), String> {
        self.0.set(account, secret)
    }

    fn remove(&self, account: &str) -> Result<(), String> {
        self.0.remove(account)
    }
}

fn files_contain(dir: &std::path::Path, text: &str) -> bool {
    let files = fs::read_dir(dir).expect("the folder");
    files.map(|f| f.expect("a file").path()).any(|f| {
        let raw = fs::read(f).expect("readable");
        String::from_utf8_lossy(&raw).contains(text)
    })
}
