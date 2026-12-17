//! Talking to providers: three protocols over HTTP, answers read as they are written.
//!
//! Requests go straight from this computer to the provider. Redirects are not followed (they
//! would take the key and the text to another address), and a model on this computer is never
//! reached through a proxy.

use std::io::{BufRead, BufReader, Read};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::AiError;
use crate::keys::Secret;
use crate::provider::{Kind, Model, Protocol, Provider};

/// The Messages API version this was written against.
const ANTHROPIC_VERSION: &str = "2026-10-21";
/// What to let a model write when the provider does not say how much it can.
const MAX_OUTPUT: u32 = 16_000;
/// No line of a stream and no other answer is read past this size.
pub(crate) const MAX_LINE: u64 = 4 * 1024 * 1024;
/// Ollama is asked for at least this much context, and for more in steps that double.
const MIN_OLLAMA_CONTEXT: u32 = 4_096;

/// Stops a request from another thread.
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Who wrote a message of the conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Person,
    Model,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub role: Role,
    pub text: String,
}

/// How an answer ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Done,
    /// It reached the most the model writes: the end is missing.
    Length,
    /// The model declined.
    Refused,
    Cancelled,
    /// The connection broke: the end is missing.
    Cut,
}

impl Stop {
    /// For the log.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Stop::Done => "xong",
            Stop::Length => "câu trả lời bị ngắt vì quá dài",
            Stop::Refused => "mô hình từ chối",
            Stop::Cancelled => "người dùng dừng",
            Stop::Cut => "mất kết nối giữa chừng",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub text: String,
    pub stop: Stop,
    /// As the provider counted, when it says.
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
}

/// One chat request, ready to send.
pub(crate) struct Chat<'a> {
    pub provider: &'a Provider,
    pub key: Option<&'a Secret>,
    pub model: &'a Model,
    pub system: &'a str,
    pub messages: &'a [Message],
    /// Tokens the request needs in all, for Ollama's context.
    pub tokens: u64,
}

fn agent(provider: &Provider, quick: bool) -> ureq::Agent {
    let seconds = |s| Some(Duration::from_secs(s));
    let mut config = ureq::Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_connect(seconds(if provider.is_local() { 2 } else { 15 }))
        // A model on this computer may have to be loaded first.
        .timeout_recv_response(seconds(if quick { 20 } else { 300 }));
    if provider.is_local() {
        config = config.proxy(None);
    }
    config.build().into()
}

pub(crate) type Response = ureq::http::Response<ureq::Body>;

fn headers(kind: Kind, key: Option<&Secret>) -> Vec<(&'static str, String)> {
    let mut out = vec![("accept", "application/json, text/event-stream".to_owned())];
    if kind.protocol() == Protocol::Messages {
        out.push(("anthropic-version", ANTHROPIC_VERSION.to_owned()));
    }
    if let Some(key) = key.filter(|k| !k.is_empty()) {
        out.push(match kind.protocol() {
            Protocol::Messages => ("x-api-key", key.expose().to_owned()),
            _ => ("authorization", format!("Bearer {}", key.expose())),
        });
    }
    out
}

fn unreachable(provider: &Provider) -> AiError {
    if provider.kind.is_program() && provider.is_local() {
        AiError::NoLocalModel(provider.kind)
    } else {
        AiError::Offline(provider.host().to_owned())
    }
}

/// What a request carries.
pub(crate) enum Send<'a> {
    Get,
    Json(&'a Value),
    /// `application/x-www-form-urlencoded`, as OAuth takes it.
    Form(&'a [(&'a str, &'a str)]),
}

/// Sends a request and returns the answer whatever its status.
pub(crate) fn exchange(
    provider: &Provider,
    key: Option<&Secret>,
    url: &str,
    send: Send<'_>,
    quick: bool,
) -> Result<Response, AiError> {
    let agent = agent(provider, quick);
    let sent = match send {
        Send::Json(body) => {
            let mut req = agent.post(url).header("content-type", "application/json");
            for (name, value) in headers(provider.kind, key) {
                req = req.header(name, value);
            }
            req.send(body.to_string())
        }
        Send::Form(fields) => {
            let text: Vec<String> = fields
                .iter()
                .map(|(k, v)| format!("{}={}", encode(k), encode(v)))
                .collect();
            let mut req = agent
                .post(url)
                .header("content-type", "application/x-www-form-urlencoded");
            for (name, value) in headers(provider.kind, key) {
                req = req.header(name, value);
            }
            req.send(text.join("&"))
        }
        Send::Get => {
            let mut req = agent.get(url);
            for (name, value) in headers(provider.kind, key) {
                req = req.header(name, value);
            }
            req.call()
        }
    };
    sent.map_err(|e| match e {
        // A key with a line break or an accent in it cannot be a header, nor a key.
        ureq::Error::Http(_) if key.is_some() => AiError::BadKey,
        _ => unreachable(provider),
    })
}

/// Percent-encodes a value for a query string or a form.
pub(crate) fn encode(value: &str) -> String {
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

fn call(
    provider: &Provider,
    key: Option<&Secret>,
    url: &str,
    body: Option<&Value>,
    quick: bool,
) -> Result<Response, AiError> {
    let send = body.map_or(Send::Get, Send::Json);
    let response = exchange(provider, key, url, send, quick)?;
    if response.status().is_success() {
        Ok(response)
    } else {
        Err(refused(response, key))
    }
}

pub(crate) fn body_text(response: Response) -> String {
    let mut raw = Vec::new();
    let reader = response.into_body().into_reader();
    let _ = reader.take(MAX_LINE).read_to_end(&mut raw);
    String::from_utf8_lossy(&raw).into_owned()
}

/// The message of an error body, with the key covered and not too long to show.
fn message_of(body: &Value, key: Option<&Secret>) -> String {
    let error = &body["error"];
    let text = error["message"]
        .as_str()
        .or_else(|| error.as_str())
        .or_else(|| body["message"].as_str())
        .unwrap_or_default();
    let text = key.map_or_else(|| text.to_owned(), |k| k.scrub(text));
    text.chars().take(300).collect()
}

fn refused(response: Response, key: Option<&Secret>) -> AiError {
    let status = response.status().as_u16();
    let text = body_text(response);
    // Gemini wraps its error in a list.
    let body = match serde_json::from_str::<Value>(&text) {
        Ok(Value::Array(mut list)) if !list.is_empty() => list.remove(0),
        Ok(v) => v,
        Err(_) => Value::Null,
    };
    let message = message_of(&body, key);
    let code = [&body["error"]["code"], &body["error"]["type"]]
        .iter()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    match status {
        401 => AiError::BadKey,
        // Gemini answers 400 to a bad key, in one form or the other.
        400 | 403 if text.contains("API_KEY_INVALID") || text.contains("valid API key") => {
            AiError::BadKey
        }
        402 => AiError::Billing(message),
        404 => AiError::NoSuchModel(message),
        429 if code.contains("quota") || code.contains("spend_limit") => AiError::Billing(message),
        429 | 503 | 529 => AiError::Busy,
        _ => AiError::Server { status, message },
    }
}

fn json_of(response: Response) -> Result<Value, AiError> {
    serde_json::from_str(&body_text(response)).map_err(|e| AiError::BadAnswer(e.to_string()))
}

/// Posts JSON without a key and reads the JSON answer.
pub(crate) fn post_json(provider: &Provider, url: &str, body: &Value) -> Result<Value, AiError> {
    call(provider, None, url, Some(body), true).and_then(json_of)
}

// ---- models

fn tokens(v: &Value) -> Option<u32> {
    v.as_u64()
        .filter(|n| *n > 0)
        .and_then(|n| u32::try_from(n).ok())
}

/// The models a provider offers with this key. Also how a key is tested.
pub(crate) fn models(provider: &Provider, key: Option<&Secret>) -> Result<Vec<Model>, AiError> {
    if provider.kind.runs_program() {
        return crate::program::models(provider);
    }
    let base = provider.url();
    let usual = provider.kind.usual_context();
    let get = |url: &str| call(provider, key, url, None, true).and_then(json_of);
    let mut out: Vec<Model> = match provider.kind.protocol() {
        Protocol::Messages => list(&get(&format!("{base}/v1/models?limit=1000"))?, "data")
            .filter_map(|m| {
                Some(Model {
                    id: m["id"].as_str()?.to_owned(),
                    context: tokens(&m["max_input_tokens"]).unwrap_or(usual),
                    max_output: tokens(&m["max_tokens"]),
                })
            })
            .collect(),
        Protocol::Ollama => {
            let show = |id: &str| {
                let body = json!({"model": id});
                call(
                    provider,
                    key,
                    &format!("{base}/api/show"),
                    Some(&body),
                    true,
                )
                .and_then(json_of)
                .unwrap_or_default()
            };
            list(&get(&format!("{base}/api/tags"))?, "models")
                .filter_map(|m| m["name"].as_str().map(str::to_owned))
                .filter_map(|id| ollama_model(&show(&id), id, usual))
                .collect()
        }
        Protocol::Chat => {
            if provider.kind == Kind::OpenRouter {
                // Its model list is open to all; this is where a key is checked.
                get(&format!("{base}/key"))?;
            }
            let loaded = lm_studio_contexts(provider);
            list(&get(&format!("{base}/models"))?, "data")
                .filter_map(|m| {
                    let id = m["id"].as_str()?;
                    let id = id.strip_prefix("models/").unwrap_or(id).to_owned();
                    let context = tokens(&m["context_length"])
                        .or_else(|| loaded.iter().find(|(l, _)| *l == id).map(|(_, c)| *c))
                        .unwrap_or(usual);
                    writes_text(&id).then_some(Model {
                        id,
                        context,
                        max_output: None,
                    })
                })
                .collect()
        }
    };
    out.sort_by(|a, b| a.id.cmp(&b.id));
    if out.is_empty() && provider.is_local() {
        return Err(AiError::NoLocalModel(provider.kind));
    }
    Ok(out)
}

fn list(v: &Value, name: &str) -> impl Iterator<Item = Value> + use<> {
    v[name].as_array().cloned().unwrap_or_default().into_iter()
}

/// A model from what Ollama shows of it; None for one that does not chat.
fn ollama_model(show: &Value, id: String, usual: u32) -> Option<Model> {
    let abilities = show["capabilities"].as_array();
    let chats = abilities.is_none_or(|a| a.iter().any(|c| c == "completion"));
    let context = show["model_info"]
        .as_object()
        .and_then(|i| i.iter().find(|(k, _)| k.ends_with(".context_length")))
        .and_then(|(_, v)| tokens(v))
        .unwrap_or(usual);
    chats.then_some(Model {
        id,
        context,
        max_output: None,
    })
}

/// Providers list models for pictures, speech and search together with the ones that write.
fn writes_text(id: &str) -> bool {
    const OTHER: [&str; 11] = [
        "embed",
        "whisper",
        "tts",
        "dall-e",
        "moderation",
        "image",
        "realtime",
        "audio",
        "transcribe",
        "sora",
        "veo",
    ];
    !OTHER.iter().any(|o| id.contains(o))
}

/// LM Studio says how much context each model was loaded with on an address of its own.
fn lm_studio_contexts(provider: &Provider) -> Vec<(String, u32)> {
    if provider.kind != Kind::LmStudio {
        return Vec::new();
    }
    let root = provider.url().trim_end_matches("/v1");
    let url = format!("{root}/api/v0/models");
    let found = call(provider, None, &url, None, true).and_then(json_of);
    list(&found.unwrap_or_default(), "data")
        .filter_map(|m| {
            let loaded = tokens(&m["loaded_context_length"]);
            let context = loaded.or_else(|| tokens(&m["max_context_length"]));
            Some((m["id"].as_str()?.to_owned(), context?))
        })
        .collect()
}

// ---- chat

fn request_body(chat: &Chat<'_>) -> Value {
    let turns = chat.messages.iter().map(|m| {
        let role = match m.role {
            Role::Person => "user",
            Role::Model => "assistant",
        };
        json!({"role": role, "content": m.text})
    });
    let model = &chat.model.id;
    if chat.provider.kind.protocol() == Protocol::Messages {
        return json!({
            "model": model,
            "max_tokens": chat.model.max_output.unwrap_or(MAX_OUTPUT).min(MAX_OUTPUT * 2),
            "system": chat.system,
            "messages": turns.collect::<Vec<_>>(),
            "stream": true,
        });
    }
    let system = json!({"role": "system", "content": chat.system});
    let messages: Vec<Value> = std::iter::once(system).chain(turns).collect();
    if chat.provider.kind.protocol() == Protocol::Ollama {
        let needed = u32::try_from(chat.tokens).unwrap_or(u32::MAX);
        let context = needed
            .max(MIN_OLLAMA_CONTEXT)
            .checked_next_power_of_two()
            .unwrap_or(u32::MAX)
            .min(chat.model.context);
        return json!({
            "model": model,
            "messages": messages,
            "stream": true,
            "options": {"num_ctx": context},
        });
    }
    json!({
        "model": model,
        "messages": messages,
        "stream": true,
        "stream_options": {"include_usage": true},
    })
}

/// Sends a request and reads the answer, handing on each piece of text as it comes.
pub(crate) fn chat(
    chat: &Chat<'_>,
    cancel: &Cancel,
    on_text: &mut dyn FnMut(&str),
) -> Result<Answer, AiError> {
    if chat.provider.kind.runs_program() {
        return crate::program::chat(chat, cancel, on_text);
    }
    let protocol = chat.provider.kind.protocol();
    let path = match protocol {
        Protocol::Messages => "/v1/messages",
        Protocol::Chat => "/chat/completions",
        Protocol::Ollama => "/api/chat",
    };
    let url = format!("{}{path}", chat.provider.url());
    let body = request_body(chat);
    let response =
        call(chat.provider, chat.key, &url, Some(&body), false).map_err(|e| match e {
            AiError::NoSuchModel(_) => AiError::NoSuchModel(chat.model.id.clone()),
            e => e,
        })?;
    let mut answer = Answer {
        text: String::new(),
        stop: Stop::Cut,
        input_tokens: None,
        output_tokens: None,
    };
    let mut reader = BufReader::new(response.into_body().into_reader());
    let mut line = Vec::new();
    loop {
        if cancel.is_cancelled() {
            answer.stop = Stop::Cancelled;
            break;
        }
        line.clear();
        match reader.by_ref().take(MAX_LINE).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let text = String::from_utf8_lossy(&line);
        let data = match protocol {
            Protocol::Ollama => text.trim(),
            // Other lines are event names, comments and blank ones.
            _ => text.strip_prefix("data:").unwrap_or_default().trim(),
        };
        if data.is_empty() {
            continue;
        }
        if data == "[DONE]" {
            break;
        }
        let event: Value =
            serde_json::from_str(data).map_err(|e| AiError::BadAnswer(e.to_string()))?;
        if !event["error"].is_null() {
            return Err(stream_error(&event, chat.key));
        }
        let (piece, over) = match protocol {
            Protocol::Messages => messages_event(&event, &mut answer),
            Protocol::Chat => chat_event(&event, &mut answer),
            Protocol::Ollama => ollama_event(&event, &mut answer),
        };
        if let Some(piece) = piece.filter(|p| !p.is_empty()) {
            answer.text.push_str(&piece);
            on_text(&piece);
        }
        if over {
            break;
        }
    }
    Ok(answer)
}

fn stream_error(event: &Value, key: Option<&Secret>) -> AiError {
    match event["error"]["type"].as_str() {
        Some("overloaded_error" | "rate_limit_error") => AiError::Busy,
        _ => AiError::Server {
            status: 200,
            message: message_of(event, key),
        },
    }
}

/// Text to show, and whether the answer is over.
type Step = (Option<String>, bool);

fn messages_event(event: &Value, answer: &mut Answer) -> Step {
    match event["type"].as_str() {
        Some("message_start") => {
            let usage = &event["message"]["usage"];
            let parts = [
                "input_tokens",
                "cache_creation_input_tokens",
                "cache_read_input_tokens",
            ];
            let sum: u64 = parts.iter().filter_map(|n| usage[*n].as_u64()).sum();
            answer.input_tokens = (sum > 0).then_some(sum);
            (None, false)
        }
        // Thinking blocks stream as other kinds of delta and are not part of the answer.
        Some("content_block_delta") if event["delta"]["type"] == "text_delta" => {
            (event["delta"]["text"].as_str().map(str::to_owned), false)
        }
        Some("message_delta") => {
            if let Some(n) = event["usage"]["output_tokens"].as_u64() {
                answer.output_tokens = Some(n);
            }
            answer.stop = match event["delta"]["stop_reason"].as_str() {
                Some("max_tokens" | "model_context_window_exceeded") => Stop::Length,
                Some("refusal") => Stop::Refused,
                Some(_) => Stop::Done,
                None => answer.stop,
            };
            (None, false)
        }
        Some("message_stop") => (None, true),
        _ => (None, false),
    }
}

fn chat_event(event: &Value, answer: &mut Answer) -> Step {
    let usage = &event["usage"];
    if let Some(n) = usage["prompt_tokens"].as_u64() {
        answer.input_tokens = Some(n);
    }
    if let Some(n) = usage["completion_tokens"].as_u64() {
        answer.output_tokens = Some(n);
    }
    let choice = &event["choices"][0];
    answer.stop = match choice["finish_reason"].as_str() {
        Some("length") => Stop::Length,
        Some("content_filter") => Stop::Refused,
        Some(_) => Stop::Done,
        None => answer.stop,
    };
    // The usage comes after the last text, so "[DONE]" or the end of the stream ends it.
    let text = choice["delta"]["content"].as_str().map(str::to_owned);
    (text, false)
}

fn ollama_event(event: &Value, answer: &mut Answer) -> Step {
    let over = event["done"].as_bool() == Some(true);
    if over {
        answer.input_tokens = event["prompt_eval_count"].as_u64();
        answer.output_tokens = event["eval_count"].as_u64();
        answer.stop = match event["done_reason"].as_str() {
            Some("length") => Stop::Length,
            _ => Stop::Done,
        };
    }
    let text = event["message"]["content"].as_str().map(str::to_owned);
    (text, over)
}
