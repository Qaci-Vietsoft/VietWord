//! The person's ChatGPT plan, through OpenAI's "ChatGPT plan usage" (ADR-0012, decision 10).
//!
//! The person signs in and agrees on OpenAI's page; the app gets a session of their own account
//! (an access token for an hour, a refresh token for thirty days), keeps it in the operating
//! system's key store, renews it by itself, and asks the Responses API with `store: false` and
//! `stream: true`. Only `response.completed` ends an answer. When the plan's limit is reached
//! the request stops there: it never goes another way that costs money.

use std::io::{BufRead, BufReader, Read};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::provider::{Kind, Model, Provider};
use crate::wire::{self, Answer, Cancel, Chat, Role, Send, Stop};
use crate::{AiError, CHATGPT_USAGE, Secret};

/// The API the session is for.
pub(crate) const RESOURCE: &str = "https://api.openai.com/v1";
/// Who the person is, kept signed in, and leave to use their plan.
pub(crate) const SCOPES: &str =
    "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct";
/// Without this one the session cannot use the plan.
const PLAN_SCOPE: &str = "chatgpt.tokens.use.direct";
/// The client to ask for on the first sign-in from this computer; OpenAI issues the real one.
pub(crate) const FIRST_CLIENT: &str = "dynamic_agent_client";
/// The name OpenAI shows the person when they agree.
pub(crate) const APP_NAME: &str = "VietWord";
/// A session this close to its end is renewed first, in seconds.
const EARLY: u64 = 60;

pub(crate) const NO_PLAN: &str = "Bạn chưa cho phép VietWord dùng gói ChatGPT của mình, nên chưa dùng được. Bấm Tiếp tục với ChatGPT và đồng ý ở trang của OpenAI.";

/// What is kept in the key store for the ChatGPT plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Session {
    /// Where it was signed in, and is renewed.
    pub auth: String,
    /// The client OpenAI issued for this computer.
    pub client_id: String,
    pub access_token: String,
    pub refresh_token: String,
    /// Seconds since 1970.
    pub expires_at: u64,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Session {
    pub(crate) fn read(secret: &Secret) -> Option<Session> {
        serde_json::from_str(secret.expose()).ok()
    }

    pub(crate) fn secret(&self) -> Secret {
        Secret::new(&serde_json::to_string(self).unwrap_or_default())
    }

    fn fresh(&self) -> bool {
        now() + EARLY < self.expires_at
    }

    /// A session from OpenAI's token answer; refused without leave to use the plan.
    pub(crate) fn from_tokens(
        auth: &str,
        client_id: &str,
        tokens: &Value,
        old_refresh: Option<&str>,
    ) -> Result<Session, AiError> {
        let text = |name: &str| tokens[name].as_str().filter(|t| !t.is_empty());
        let access = text("access_token");
        let refresh = text("refresh_token").or(old_refresh);
        let (Some(access), Some(refresh)) = (access, refresh) else {
            return Err(AiError::SignIn(
                "OpenAI không trả về phiên đăng nhập. Hãy thử lại.".into(),
            ));
        };
        if let Some(scope) = text("scope")
            && !scope.split(' ').any(|s| s == PLAN_SCOPE)
        {
            return Err(AiError::SignIn(NO_PLAN.into()));
        }
        Ok(Session {
            auth: auth.to_owned(),
            client_id: client_id.to_owned(),
            access_token: access.to_owned(),
            refresh_token: refresh.to_owned(),
            expires_at: now() + tokens["expires_in"].as_u64().unwrap_or(3600),
        })
    }
}

/// The client OpenAI issued in an earlier session, to sign in again with.
pub(crate) fn issued_client(previous: Option<&Secret>) -> Option<String> {
    previous
        .and_then(Session::read)
        .map(|s| s.client_id)
        .filter(|c| !c.is_empty() && c != FIRST_CLIENT)
}

/// Posts a form to OpenAI's sign-in and reads the JSON answer, or the error code it gives.
pub(crate) fn post_form(
    provider: &Provider,
    url: &str,
    fields: &[(&str, &str)],
) -> Result<Result<Value, String>, AiError> {
    let response = wire::exchange(provider, None, url, Send::Form(fields), true)?;
    let ok = response.status().is_success();
    let body: Value = serde_json::from_str(&wire::body_text(response)).unwrap_or(Value::Null);
    if ok {
        return Ok(Ok(body));
    }
    let code = body["error"]
        .as_str()
        .or_else(|| body["error"]["code"].as_str())
        .unwrap_or("unknown");
    Ok(Err(code.to_owned()))
}

/// A new session for an old one: OpenAI replaces the refresh token each time.
fn renew(provider: &Provider, old: &Session) -> Result<Session, AiError> {
    let url = format!("{}/api/accounts/oauth/token", old.auth);
    let answer = post_form(
        provider,
        &url,
        &[
            ("grant_type", "refresh_token"),
            ("client_id", &old.client_id),
            ("refresh_token", &old.refresh_token),
            ("resource", RESOURCE),
        ],
    )?;
    // Any refusal means the session is over: sign in again with the same client.
    let tokens = answer.map_err(|_| AiError::SignedOut(Kind::ChatGpt))?;
    Session::from_tokens(&old.auth, &old.client_id, &tokens, Some(&old.refresh_token))
        .map_err(|_| AiError::SignedOut(Kind::ChatGpt))
}

/// The session to use now, renewed first when it is about to end; with the new one to keep.
fn usable(provider: &Provider, key: Option<&Secret>) -> Result<(Session, Option<Secret>), AiError> {
    let session = key
        .and_then(Session::read)
        .ok_or(AiError::SignedOut(Kind::ChatGpt))?;
    if session.fresh() {
        return Ok((session, None));
    }
    let renewed = renew(provider, &session)?;
    let keep = renewed.secret();
    Ok((renewed, Some(keep)))
}

/// What an error from the API means for the person.
fn plan_error(status: Option<u16>, code: &str, message: &str, model: &str) -> AiError {
    let has = |w: &str| code.contains(w);
    if has("usage_limit_exceeded") {
        AiError::Billing(format!(
            "Đã dùng hết hạn mức gói ChatGPT cho lúc này. Xem và chỉnh hạn mức tại {CHATGPT_USAGE}."
        ))
    } else if has("not_eligible")
        || has("route_not_supported")
        || has("scope_not_authorized")
        || has("invalid_authorization_context")
    {
        AiError::NotEligible(Kind::ChatGpt)
    } else if has("invalid_user") || status == Some(401) {
        AiError::SignedOut(Kind::ChatGpt)
    } else if has("unavailable") || status == Some(503) {
        AiError::Busy
    } else if has("model_not_found") || status == Some(404) {
        AiError::NoSuchModel(model.to_owned())
    } else {
        let message: String = message.chars().take(300).collect();
        AiError::Server {
            status: status.unwrap_or(0),
            message,
        }
    }
}

/// The code and message of an error, in the forms OpenAI uses.
fn error_of(error: &Value) -> (String, String) {
    let code = error["code"].as_str().or_else(|| error["type"].as_str());
    let message = error["message"]
        .as_str()
        .or_else(|| error.as_str())
        .unwrap_or_default();
    (code.unwrap_or_default().to_owned(), message.to_owned())
}

/// The models the account offers to people, and the session to keep if it was renewed.
pub(crate) fn models(
    provider: &Provider,
    key: Option<&Secret>,
) -> Result<(Vec<Model>, Option<Secret>), AiError> {
    let (session, renewed) = usable(provider, key)?;
    let bearer = Secret::new(&session.access_token);
    let url = format!("{}/models", provider.url());
    let response = wire::exchange(provider, Some(&bearer), &url, Send::Get, true)?;
    let status = response.status().as_u16();
    let body: Value = serde_json::from_str(&wire::body_text(response)).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        let (code, message) = error_of(&body["error"]);
        let message = body["detail"].as_str().map_or(message, str::to_owned);
        return Err(plan_error(Some(status), &code, &message, ""));
    }
    let list = body["models"]
        .as_array()
        .or_else(|| body["data"].as_array());
    let list = list.cloned().unwrap_or_default();
    let listed = list.iter().any(|m| m["visibility"].is_string());
    let context = Kind::ChatGpt.usual_context();
    let models = list
        .iter()
        .filter(|m| !listed || m["visibility"] == "list")
        .filter_map(|m| m["slug"].as_str().or_else(|| m["id"].as_str()))
        .map(|id| Model {
            id: id.to_owned(),
            context,
            max_output: None,
        })
        .collect();
    Ok((models, renewed))
}

/// Asks the plan, the answer read as it is written. A renewed session goes into `renewed`, to
/// be kept even when the request then fails.
pub(crate) fn chat(
    chat: &Chat<'_>,
    cancel: &Cancel,
    on_text: &mut dyn FnMut(&str),
    renewed: &Mutex<Option<Secret>>,
) -> Result<Answer, AiError> {
    let (session, fresh) = usable(chat.provider, chat.key)?;
    if let (Some(keep), Ok(mut slot)) = (fresh, renewed.lock()) {
        *slot = Some(keep);
    }
    let input: Vec<Value> = chat
        .messages
        .iter()
        .map(|m| {
            let role = match m.role {
                Role::Person => "user",
                Role::Model => "assistant",
            };
            json!({ "role": role, "content": m.text })
        })
        .collect();
    let body = json!({
        "model": chat.model.id,
        "instructions": chat.system,
        "input": input,
        "store": false,
        "stream": true,
    });
    let bearer = Secret::new(&session.access_token);
    let url = format!("{}/responses", chat.provider.url());
    let response = wire::exchange(chat.provider, Some(&bearer), &url, Send::Json(&body), false)?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        let body: Value = serde_json::from_str(&wire::body_text(response)).unwrap_or(Value::Null);
        let (code, message) = error_of(&body["error"]);
        let message = body["detail"].as_str().map_or(message, str::to_owned);
        return Err(plan_error(Some(status), &code, &message, &chat.model.id));
    }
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
        match reader
            .by_ref()
            .take(wire::MAX_LINE)
            .read_until(b'\n', &mut line)
        {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let text = String::from_utf8_lossy(&line);
        let data = text.strip_prefix("data:").unwrap_or_default().trim();
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        let event: Value =
            serde_json::from_str(data).map_err(|e| AiError::BadAnswer(e.to_string()))?;
        match event["type"].as_str().unwrap_or_default() {
            "response.output_text.delta" => {
                if let Some(piece) = event["delta"].as_str() {
                    answer.text.push_str(piece);
                    on_text(piece);
                }
            }
            "response.completed" => {
                let usage = &event["response"]["usage"];
                answer.input_tokens = usage["input_tokens"].as_u64();
                answer.output_tokens = usage["output_tokens"].as_u64();
                answer.stop = Stop::Done;
                break;
            }
            "response.incomplete" => {
                answer.stop = Stop::Length;
                break;
            }
            "response.failed" => {
                let (code, message) = error_of(&event["response"]["error"]);
                return Err(plan_error(None, &code, &message, &chat.model.id));
            }
            "error" => {
                let inner = if event["error"].is_object() {
                    &event["error"]
                } else {
                    &event
                };
                let (code, message) = error_of(inner);
                return Err(plan_error(None, &code, &message, &chat.model.id));
            }
            _ => {}
        }
    }
    if answer.stop == Stop::Cut && answer.text.is_empty() {
        return Err(AiError::BadAnswer("luồng trả lời kết thúc sớm".into()));
    }
    Ok(answer)
}
