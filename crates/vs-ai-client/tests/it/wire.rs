//! The three protocols, against a server on this computer.

use std::time::Duration;

use crate::mock::{Mock, Reply};
use crate::{DAY, connect, request};
use vs_ai_client::{AiError, Cancel, Kind, Provider, Secret, Stop, check};

const KEY: &str = "sk-thu-nghiem-0123456789";

fn key() -> Option<Secret> {
    Some(Secret::new(KEY))
}

const CLAUDE_MODELS: &str = r#"{"data":[{"id":"claude-thu","display_name":"Thử","max_input_tokens":200000,"max_tokens":64000}],"has_more":false}"#;

/// An Anthropic provider at the mock's address.
fn anthropic(answer: Reply) -> (Mock, Provider) {
    let mock = Mock::new(move |r| {
        if r.line.contains("/v1/models") {
            Reply::json(200, CLAUDE_MODELS)
        } else {
            answer.clone()
        }
    });
    let provider = Provider::at(Kind::Anthropic, &mock.url).expect("a local address");
    (mock, provider)
}

const CLAUDE_STREAM: [&str; 6] = [
    "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":42}}}\n\n",
    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"nghĩ ngợi\"}}\n\n",
    "event: ping\ndata: {\"type\":\"ping\"}\n\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Xin \"}}\n",
    "\nevent: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"del",
    "ta\":{\"type\":\"text_delta\",\"text\":\"chào\"}}\n\n",
    "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":7}}\n\ndata: {\"type\":\"message_stop\"}\n\n",
];

/// AI-F01: Anthropic's own protocol, with the text as it comes and no reasoning in it.
#[test]
fn anthropic_answers_are_read_as_they_stream() {
    let (mock, provider) = anthropic(Reply::stream(&CLAUDE_STREAM));
    let ai = connect(&provider, key(), "claude-thu");
    let prepared = ai.prepare(request("Chào bạn"), DAY).expect("ready");
    let mut seen = Vec::new();
    let answer = prepared
        .send(&Cancel::default(), &mut |t| seen.push(t.to_owned()))
        .expect("an answer");
    assert_eq!(answer.text, "Xin chào");
    assert_eq!(seen, ["Xin ", "chào"]);
    assert_eq!(answer.stop, Stop::Done);
    assert_eq!(
        (answer.input_tokens, answer.output_tokens),
        (Some(42), Some(7))
    );

    let sent = mock.got().pop().expect("a request");
    assert_eq!(sent.line, "POST /v1/messages");
    assert_eq!(sent.header("x-api-key"), Some(KEY));
    assert!(sent.header("anthropic-version").is_some());
    let body = sent.json();
    assert_eq!(body["model"], "claude-thu");
    assert_eq!(body["messages"][0]["content"], "Chào bạn");
    assert!(body["max_tokens"].as_u64().expect("a limit") <= 64_000);
    // The API refuses these now.
    assert!(body.get("temperature").is_none() && body.get("thinking").is_none());
}

/// AI-F01: how an answer ends is told apart, so a half answer is not shown as a whole one.
#[test]
fn an_answer_that_stops_early_says_so() {
    let end = |reason: &str| {
        format!(
            "data: {{\"type\":\"message_delta\",\"delta\":{{\"stop_reason\":\"{reason}\"}}}}\n\ndata: {{\"type\":\"message_stop\"}}\n\n"
        )
    };
    for (last, stop) in [
        (end("end_turn"), Stop::Done),
        (end("max_tokens"), Stop::Length),
        (end("refusal"), Stop::Refused),
        (String::new(), Stop::Cut),
    ] {
        let (_mock, provider) = anthropic(Reply::stream(&[CLAUDE_STREAM[2], "\n", &last]));
        let ai = connect(&provider, key(), "claude-thu");
        let prepared = ai.prepare(request("Chào"), DAY).expect("ready");
        let answer = prepared
            .send(&Cancel::default(), &mut |_| {})
            .expect("text");
        assert_eq!(answer.stop, stop);
        assert_eq!(answer.text, "Xin ");
    }
}

/// AI-F01: an error in the middle of a stream is an error, not the end of the text.
#[test]
fn an_error_in_the_stream_is_reported() {
    let busy = "data: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\n\n";
    let (_mock, provider) = anthropic(Reply::stream(&[CLAUDE_STREAM[0], busy]));
    let ai = connect(&provider, key(), "claude-thu");
    let prepared = ai.prepare(request("Chào"), DAY).expect("ready");
    let result = prepared.send(&Cancel::default(), &mut |_| {});
    assert_eq!(result, Err(AiError::Busy));
}

/// AI-F01: OpenAI-compatible providers, with the usage that comes after the text.
#[test]
fn openai_compatible_answers_are_read_as_they_stream() {
    let mock = Mock::new(|r| {
        if r.line == "GET /v1/models" {
            return Reply::json(
                200,
                r#"{"data":[{"id":"gpt-thu"},{"id":"text-embedding-thu"},{"id":"whisper-1"}]}"#,
            );
        }
        Reply::stream(&[
            ": chú thích\n\ndata: {\"choices\":[{\"delta\":{\"role\":\"assistant\",\"content\":\"\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"Đoạn \"},\"finish_reason\":null}],\"usage\":null}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"mới\"},\"finish_reason\":\"stop\"}]}\n\n",
            "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":11,\"completion_tokens\":3}}\n\ndata: [DONE]\n\n",
        ])
    });
    let provider = Provider::at(Kind::OpenAi, &format!("{}/v1/", mock.url)).expect("an address");
    let checked = check(&provider, key()).expect("models");
    let names: Vec<_> = checked.models.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(names, ["gpt-thu"], "only models that write text");

    let ai = connect(&provider, key(), "gpt-thu");
    let prepared = ai.prepare(request("Viết lại"), DAY).expect("ready");
    let answer = prepared
        .send(&Cancel::default(), &mut |_| {})
        .expect("an answer");
    assert_eq!(
        (answer.text.as_str(), answer.stop),
        ("Đoạn mới", Stop::Done)
    );
    assert_eq!(
        (answer.input_tokens, answer.output_tokens),
        (Some(11), Some(3))
    );
    let sent = mock.got().pop().expect("a request");
    assert_eq!(sent.line, "POST /v1/chat/completions");
    assert_eq!(
        sent.header("authorization"),
        Some(&*format!("Bearer {KEY}"))
    );
    let body = sent.json();
    assert_eq!(body["messages"][0]["role"], "system");
    assert_eq!(body["messages"][1]["content"], "Viết lại");
}

/// AI-F03, "Dùng mô hình trên máy": Ollama is asked for enough context, or it would drop the
/// start of a long text without saying so.
#[test]
fn ollama_gets_enough_context_for_the_text() {
    let mock = Mock::new(|r| match r.line.as_str() {
        "GET /api/tags" => Reply::json(
            200,
            r#"{"models":[{"name":"qwen2.5:7b"},{"name":"nomic-embed-text"}]}"#,
        ),
        "POST /api/show" if r.body.contains("nomic") => {
            Reply::json(200, r#"{"capabilities":["embedding"]}"#)
        }
        "POST /api/show" => Reply::json(
            200,
            r#"{"capabilities":["completion"],"model_info":{"qwen2.context_length":32768}}"#,
        ),
        _ => Reply::stream(&[
            "{\"message\":{\"content\":\"Tóm \"},\"done\":false}\n",
            "{\"message\":{\"content\":\"tắt\"},\"done\":false}\n{\"message\":{\"content\":\"\"},\"done\":true,\"done_reason\":\"stop\",\"prompt_eval_count\":20,\"eval_count\":2}\n",
        ]),
    });
    let provider = Provider::at(Kind::Ollama, &mock.url).expect("an address");
    let ai = connect(&provider, None, "qwen2.5:7b");
    let context = |text: &str| {
        let prepared = ai.prepare(request(text), DAY).expect("ready");
        let answer = prepared
            .send(&Cancel::default(), &mut |_| {})
            .expect("an answer");
        assert_eq!((answer.text.as_str(), answer.stop), ("Tóm tắt", Stop::Done));
        assert_eq!(answer.output_tokens, Some(2));
        let body = mock.got().pop().expect("a request").json();
        let asked = body["options"]["num_ctx"].as_u64().expect("a context");
        assert!(asked >= prepared.estimate.input_tokens + prepared.estimate.output_tokens);
        asked
    };
    let short = context("Một câu ngắn.");
    let long = context(&"Một câu dài về tiếng Việt. ".repeat(900));
    assert!(long > short && long <= 32_768);
}

/// AI-F03, "Không tìm thấy mô hình trên máy".
#[test]
fn a_local_program_that_does_not_run_is_named() {
    let free = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        listener.local_addr().expect("an address")
    };
    let provider = Provider::at(Kind::Ollama, &format!("http://{free}")).expect("an address");
    let error = check(&provider, None).expect_err("nothing runs there");
    assert_eq!(error, AiError::NoLocalModel(Kind::Ollama));
    assert!(
        error
            .message_vi()
            .contains("Không tìm thấy mô hình trên máy")
    );
}

/// AI-F01, "Khóa sai": the person reads what went wrong in Vietnamese.
#[test]
fn a_refused_key_is_reported_as_such() {
    for (kind, status, body) in [
        (
            Kind::Anthropic,
            401,
            r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
        ),
        (
            Kind::Gemini,
            400,
            r#"[{"error":{"code":400,"message":"API key not valid","status":"INVALID_ARGUMENT","details":[{"reason":"API_KEY_INVALID"}]}}]"#,
        ),
        (
            Kind::Gemini,
            400,
            r#"[{"error":{"code":400,"message":"Please pass a valid API key","status":"INVALID_ARGUMENT"}}]"#,
        ),
    ] {
        let mock = Mock::new(move |_| Reply::json(status, body));
        let provider = Provider::at(kind, &mock.url).expect("an address");
        let error = check(&provider, key()).expect_err("a bad key");
        assert_eq!(error, AiError::BadKey);
        assert!(error.message_vi().contains("Khóa không hợp lệ"));
    }
    // OpenRouter lists its models to anyone: the key is checked where it matters.
    let mock = Mock::new(|r| match r.line.as_str() {
        "GET /models" => Reply::json(200, r#"{"data":[{"id":"x/y","context_length":8000}]}"#),
        _ => Reply::json(401, r#"{"error":{"message":"No auth","code":401}}"#),
    });
    let provider = Provider::at(Kind::OpenRouter, &mock.url).expect("an address");
    assert_eq!(check(&provider, key()), Err(AiError::BadKey));
}

/// AI-F01: other refusals are told apart too.
#[test]
fn refusals_are_told_apart() {
    let error = |status, body: &'static str| {
        let (_mock, provider) = anthropic(Reply::json(status, body));
        let ai = connect(&provider, key(), "claude-thu");
        let prepared = ai.prepare(request("Chào"), DAY).expect("ready");
        prepared
            .send(&Cancel::default(), &mut |_| {})
            .expect_err("refused")
            .code()
    };
    let quota =
        r#"{"error":{"type":"insufficient_quota","code":"insufficient_quota","message":"hết"}}"#;
    assert_eq!(error(429, quota), "billing");
    assert_eq!(error(429, "{}"), "busy");
    assert_eq!(error(529, "không phải JSON"), "busy");
    assert_eq!(error(404, "{}"), "no_such_model");
    assert_eq!(error(500, "{}"), "server_error");
}

/// AI-F02: a key a server repeats in its message is not shown, nor is it in a debug print.
#[test]
fn the_key_is_covered_in_messages() {
    let body = format!(r#"{{"error":{{"message":"Key {KEY} has no access"}}}}"#);
    let mock = Mock::new(move |_| Reply::json(403, &body));
    let provider = Provider::at(Kind::OpenAi, &mock.url).expect("an address");
    let error = check(&provider, key()).expect_err("refused");
    assert!(error.message_vi().contains("has no access"));
    assert!(!format!("{error} {error:?} {:?}", key()).contains(KEY));
}

/// AI-F04: a provider cannot send the key and the text on to another address.
#[test]
fn redirects_are_not_followed() {
    let other = Mock::new(|_| Reply::json(200, CLAUDE_MODELS));
    let target = format!("{}/v1/models", other.url);
    let mock = Mock::new(move |_| Reply {
        headers: vec![("location", target.clone())],
        ..Reply::json(307, "")
    });
    let provider = Provider::at(Kind::Anthropic, &mock.url).expect("an address");
    assert!(check(&provider, key()).is_err());
    assert!(other.got().is_empty());
}

/// AI-F01: stopping keeps the text that came and closes the connection.
#[test]
fn a_request_can_be_stopped() {
    let mut pieces = vec![CLAUDE_STREAM[0]];
    pieces.extend([CLAUDE_STREAM[2], "\n"].repeat(200));
    let (_mock, provider) = anthropic(Reply {
        pause: Duration::from_millis(5),
        ..Reply::stream(&pieces)
    });
    let ai = connect(&provider, key(), "claude-thu");
    let prepared = ai.prepare(request("Chào"), DAY).expect("ready");
    let cancel = Cancel::default();
    let button = cancel.clone();
    let answer = prepared
        .send(&cancel, &mut |_| button.cancel())
        .expect("what came so far");
    assert_eq!(answer.stop, Stop::Cancelled);
    assert_eq!(answer.text, "Xin ");
}

/// AI-F04: away from this computer an address must be secure.
#[test]
fn addresses_are_checked() {
    let ok = |url: &str| Provider::at(Kind::Custom, url).is_ok();
    assert!(ok("https://ai.truong.edu.vn/v1") && ok(" https://ai.truong.edu.vn/v1/ "));
    assert!(ok("http://localhost:8080/v1") && ok("http://127.0.0.1:8080") && ok("http://[::1]:80"));
    assert!(!ok("http://ai.truong.edu.vn/v1"));
    assert!(!ok("http://localhost.kẻ-xấu.vn/v1"));
    assert!(!ok("http://localhost@evil.example/v1"));
    assert!(!ok("ftp://ai.truong.edu.vn") && !ok("https://") && !ok("") && !ok("chữ bất kỳ"));
    let local = |url: &str| {
        Provider::at(Kind::Custom, url)
            .expect("an address")
            .is_local()
    };
    assert!(local("http://localhost:8080/v1") && !local("https://ai.truong.edu.vn/v1"));
}
