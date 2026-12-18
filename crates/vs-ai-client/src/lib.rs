//! VietSoft AI client, shared by the VietSoft apps (ADR-0012): the person's own key, or a model
//! on their computer.
//!
//! An app describes a task ([`Request`]) and asks [`Ai::prepare`]; that is the one door. It
//! checks, in order: the organization's policy, that AI is on, that a model is chosen, that the
//! person agreed to this provider, that the text fits the model, that the day's cost cap holds;
//! and it masks personal data. Only a [`Prepared`] request can be sent, so nothing leaves the
//! computer past those checks.
//!
//! Keys live in the operating system's key store, never in a file.

mod chatgpt;
mod error;
mod files;
mod keys;
mod log;
mod policy;
mod program;
mod provider;
mod settings;
mod shield;
mod sign_in;
mod wire;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

pub use error::{AiError, group};
pub use keys::{KeyStore, MemoryKeys, OsKeys, Secret};
pub use log::{EXCERPT_CHARS, LOG_CAP, LogEntry};
pub use policy::{Allowed, OrgGateway, Policy};
pub use program::open_sign_in;
pub use provider::{Kind, Model, Provider};
pub use settings::{Consent, Price, Settings};
pub use shield::{Restorer, Shield};
pub use sign_in::{Family, SignIn, featured};
pub use wire::{Answer, Cancel, Message, Role, Stop};

/// Where OpenAI's sign-in for the ChatGPT plan is.
pub const CHATGPT_AUTH: &str = "https://auth.openai.com";
/// Where the person sees and sets how much of their ChatGPT plan apps may use.
pub const CHATGPT_USAGE: &str = "https://chatgpt.com/settings/usage";

/// A task for a model, as the app describes it.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// The task's name, for the log.
    pub task: String,
    pub system: String,
    pub messages: Vec<Message>,
    /// About how long the answer will be, in characters.
    pub expect_chars: usize,
}

/// What a request will use, before it is sent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// In đồng, when the person entered a price.
    pub cost: Option<f64>,
}

/// Where AI stands, for the app to show.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    OffByPolicy,
    Off,
    NotConnected,
    Ready { provider: Provider, model: Model },
}

/// A request that passed every check, with personal data masked.
#[derive(Debug, Clone)]
pub struct Prepared {
    pub provider: Provider,
    pub model: Model,
    pub estimate: Estimate,
    /// How many personal details were masked.
    pub masked: usize,
    key: Option<Secret>,
    system: String,
    messages: Vec<Message>,
    shield: Shield,
    task: String,
    price: Option<Price>,
    /// A session renewed while sending, for [`Ai::keep_session`].
    renewed: Arc<Mutex<Option<Secret>>>,
}

impl Prepared {
    /// Sends the request and waits for the answer; call it off the UI thread. `on_text` gets
    /// each piece as it comes, with the personal data back in place.
    pub fn send(&self, cancel: &Cancel, on_text: &mut dyn FnMut(&str)) -> Result<Answer, AiError> {
        let chat = wire::Chat {
            provider: &self.provider,
            key: self.key.as_ref(),
            model: &self.model,
            system: &self.system,
            messages: &self.messages,
            tokens: self.estimate.input_tokens + self.estimate.output_tokens,
        };
        let mut restorer = self.shield.stream();
        let mut show = |piece: &str| {
            let ready = restorer.push(piece);
            if !ready.is_empty() {
                on_text(&ready);
            }
        };
        let mut answer = if self.provider.kind == Kind::ChatGpt {
            chatgpt::chat(&chat, cancel, &mut show, &self.renewed)?
        } else {
            wire::chat(&chat, cancel, &mut show)?
        };
        let rest = restorer.finish();
        if !rest.is_empty() {
            on_text(&rest);
        }
        answer.text = self.shield.restore(&answer.text);
        Ok(answer)
    }

    /// The messages that leave this program, as they will be sent.
    pub fn outgoing(&self) -> String {
        let turns: Vec<&str> = self.messages.iter().map(|m| m.text.as_str()).collect();
        turns.join("\n\n")
    }
}

/// A provider that answered, with its models: what [`Ai::connect`] takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    pub provider: Provider,
    pub models: Vec<Model>,
    key: Option<Secret>,
}

/// Asks a provider for its models, which also tests the key. Uses the network: call it off the
/// UI thread. Nothing is saved.
pub fn check(provider: &Provider, key: Option<Secret>) -> Result<Checked, AiError> {
    let key = key.filter(|k| !k.is_empty());
    if provider.kind == Kind::ChatGpt {
        let (models, renewed) = chatgpt::models(provider, key.as_ref())?;
        return Ok(Checked {
            models,
            provider: provider.clone(),
            key: renewed.or(key),
        });
    }
    if key.is_none() && !provider.works_without_key() {
        return Err(AiError::NoKey(provider.kind));
    }
    Ok(Checked {
        models: wire::models(provider, key.as_ref())?,
        provider: provider.clone(),
        key,
    })
}

/// Looks for a model on this computer: Ollama, then LM Studio, at their usual addresses.
pub fn find_local() -> Result<Checked, AiError> {
    check(&Provider::new(Kind::Ollama), None)
        .or_else(|first| check(&Provider::new(Kind::LmStudio), None).map_err(|_| first))
}

/// What was spent on a day.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Spent {
    day: String,
    amount: f64,
}

/// The AI settings, key store, log and spending of one person on this computer.
pub struct Ai {
    dir: PathBuf,
    policy: Policy,
    keys: Box<dyn KeyStore>,
    settings: Settings,
    log: Vec<LogEntry>,
    spent: Spent,
}

const SETTINGS: &str = "ai-settings.json";
const LOG: &str = "ai-log.json";
const SPENT: &str = "ai-spent.json";

impl Ai {
    /// Opens the settings in `dir`, or starts with the default ones.
    pub fn open(dir: &Path, policy: Policy, keys: Box<dyn KeyStore>) -> Ai {
        Ai {
            settings: files::load(dir, SETTINGS),
            log: files::load(dir, LOG),
            spent: files::load(dir, SPENT),
            dir: dir.to_owned(),
            policy,
            keys,
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    /// Changes the settings and saves them.
    pub fn update(&mut self, change: impl FnOnce(&mut Settings)) -> Result<(), AiError> {
        change(&mut self.settings);
        files::save(&self.dir, SETTINGS, &self.settings)
    }

    /// Where requests would go now. When the organization does not allow the chosen provider
    /// but allows the model on this computer, that one is used.
    fn target(&self) -> Result<(Provider, Model), AiError> {
        if self.policy.allowed == Allowed::Nothing {
            return Err(AiError::OffByPolicy);
        }
        if !self.settings.enabled {
            return Err(AiError::Off);
        }
        let chosen = self.settings.provider.as_ref();
        let chosen = chosen.ok_or(AiError::NotConnected)?;
        let provider = [Some(chosen), self.settings.local.as_ref()]
            .into_iter()
            .flatten()
            .find(|p| self.policy.allows(p))
            .ok_or(AiError::NotAllowed(chosen.kind))?;
        let model = self.settings.model(provider).ok_or(AiError::NotConnected)?;
        Ok((provider.clone(), model.clone()))
    }

    pub fn status(&self) -> Status {
        match self.target() {
            Ok((provider, model)) => Status::Ready { provider, model },
            Err(AiError::OffByPolicy) => Status::OffByPolicy,
            Err(AiError::Off) => Status::Off,
            Err(_) => Status::NotConnected,
        }
    }

    /// Saves a provider that answered, its key, and the model to use; turns AI on.
    pub fn connect(&mut self, checked: &Checked, model: &str) -> Result<(), AiError> {
        if self.policy.allowed == Allowed::Nothing {
            return Err(AiError::OffByPolicy);
        }
        if !self.policy.allows(&checked.provider) {
            return Err(AiError::NotAllowed(checked.provider.kind));
        }
        let found = checked.models.iter().find(|m| m.id == model);
        let model = found.ok_or_else(|| AiError::NoSuchModel(model.to_owned()))?;
        if let Some(key) = &checked.key {
            let account = checked.provider.account();
            self.keys.set(&account, key).map_err(AiError::Storage)?;
        }
        self.update(|s| {
            let provider = checked.provider.clone();
            s.models.insert(provider.url().to_owned(), model.clone());
            if provider.is_local() {
                s.local = Some(provider.clone());
            }
            if !s.accounts.contains(&provider) {
                s.accounts.push(provider.clone());
            }
            s.provider = Some(provider);
            s.enabled = true;
        })
    }

    /// The providers connected so far, in the order they were connected.
    pub fn accounts(&self) -> Vec<Provider> {
        let s = &self.settings;
        // Settings saved before the list existed name only the ones in use.
        let older = [s.provider.as_ref(), s.local.as_ref()]
            .into_iter()
            .flatten();
        let mut all: Vec<Provider> = Vec::new();
        for p in s.accounts.iter().chain(older) {
            if !all.contains(p) && s.model(p).is_some() {
                all.push(p.clone());
            }
        }
        all
    }

    /// Moves to a provider connected before; its key stays where it is.
    pub fn use_account(&mut self, provider: &Provider) -> Result<(), AiError> {
        if !self.accounts().contains(provider) {
            return Err(AiError::NotConnected);
        }
        if self.policy.allowed == Allowed::Nothing {
            return Err(AiError::OffByPolicy);
        }
        if !self.policy.allows(provider) {
            return Err(AiError::NotAllowed(provider.kind));
        }
        self.update(|s| {
            if provider.is_local() {
                s.local = Some(provider.clone());
            }
            s.provider = Some(provider.clone());
            s.enabled = true;
        })
    }

    /// The saved key of a provider, for testing the connection again.
    pub fn key(&self, provider: &Provider) -> Result<Option<Secret>, AiError> {
        self.keys.get(&provider.account()).map_err(AiError::Storage)
    }

    /// Forgets a provider: its key, its model, the consent. Stops using it.
    pub fn disconnect(&mut self, provider: &Provider) -> Result<(), AiError> {
        let removed = self.keys.remove(&provider.account());
        removed.map_err(AiError::Storage)?;
        self.update(|s| {
            s.models.remove(provider.url());
            s.accounts.retain(|p| p != provider);
            s.consents
                .retain(|c| c.kind != provider.kind || c.host != provider.host());
            for slot in [&mut s.provider, &mut s.local] {
                if slot.as_ref() == Some(provider) {
                    *slot = None;
                }
            }
        })
    }

    /// The person agreed to send text to this provider (AI-F05).
    pub fn consent(&mut self, provider: &Provider, at: &str) -> Result<(), AiError> {
        if self.settings.consented(provider) {
            return Ok(());
        }
        let consent = Consent {
            kind: provider.kind,
            host: provider.host().to_owned(),
            at: at.to_owned(),
        };
        self.update(|s| s.consents.push(consent))
    }

    /// Checks a request and makes it ready to send; nothing is sent yet. `day` is today's date,
    /// for the cost cap.
    pub fn prepare(&self, request: Request, day: &str) -> Result<Prepared, AiError> {
        let (provider, model) = self.target()?;
        let local = provider.is_local();
        if !local && !self.settings.consented(&provider) {
            return Err(AiError::NeedsConsent(Box::new(provider)));
        }
        let mask = if local {
            self.settings.mask_local
        } else {
            self.settings.mask || self.policy.force_mask
        };
        let mut shield = Shield::new(request.messages.iter().map(|m| m.text.as_str()));
        let mut messages = request.messages;
        if mask {
            for m in &mut messages {
                m.text = shield.mask(&m.text);
            }
        }
        let texts = messages.iter().map(|m| m.text.as_str());
        let input_tokens = texts
            .chain([request.system.as_str()])
            .map(|t| estimate_tokens(t) + 8)
            .sum();
        let output_tokens = tokens_of_chars(request.expect_chars);
        let (needed, limit) = (input_tokens + output_tokens, u64::from(model.context));
        if needed > limit {
            return Err(AiError::TooLong {
                tokens: needed,
                limit,
                model: model.id,
            });
        }
        let metered = provider.is_metered();
        let price = self
            .settings
            .price(&provider, &model.id)
            .filter(|_| metered);
        let cost = price.map(|p| cost_of(p, input_tokens, output_tokens));
        if let Some(cap) = self.settings.daily_cap.filter(|_| metered) {
            let Some(cost) = cost else {
                return Err(AiError::NoPrice { model: model.id });
            };
            let spent = self.spent_on(day);
            if spent + cost > cap {
                return Err(AiError::OverCap { spent, cost, cap });
            }
        }
        let key = self.key(&provider)?;
        if key.is_none() && provider.kind == Kind::ChatGpt {
            return Err(AiError::SignedOut(Kind::ChatGpt));
        }
        if key.is_none() && !provider.works_without_key() {
            return Err(AiError::NoKey(provider.kind));
        }
        Ok(Prepared {
            masked: shield.count(),
            estimate: Estimate {
                input_tokens,
                output_tokens,
                cost,
            },
            provider,
            model,
            key,
            system: request.system,
            messages,
            shield,
            task: request.task,
            price,
            renewed: Arc::default(),
        })
    }

    /// This computer's lasting, opaque name for OpenAI's sign-in (`urn:uuid:`), made once.
    pub fn host_id(&mut self) -> Result<String, AiError> {
        if let Some(id) = &self.settings.host_id {
            return Ok(id.clone());
        }
        let mut b = [0u8; 16];
        getrandom::fill(&mut b)
            .map_err(|_| AiError::Storage("Máy không tạo được mã ngẫu nhiên.".into()))?;
        // A random (version 4) UUID: nothing about the person or the computer in it.
        b[6] = (b[6] & 0x0f) | 0x40;
        b[8] = (b[8] & 0x3f) | 0x80;
        let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
        let id = format!(
            "urn:uuid:{}-{}-{}-{}-{}",
            &hex[..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..]
        );
        self.update(|s| s.host_id = Some(id.clone()))?;
        Ok(id)
    }

    /// Keeps a session renewed while sending, in place of the old one, which no longer works.
    pub fn keep_session(&mut self, p: &Prepared) -> Result<(), AiError> {
        let renewed = p.renewed.lock().ok().and_then(|mut slot| slot.take());
        match renewed {
            Some(session) => {
                let account = p.provider.account();
                self.keys.set(&account, &session).map_err(AiError::Storage)
            }
            None => Ok(()),
        }
    }

    /// What was spent on `day`, in đồng.
    pub fn spent_on(&self, day: &str) -> f64 {
        if self.spent.day == day {
            self.spent.amount
        } else {
            0.0
        }
    }

    /// Writes a request into the log as it is sent; returns its number for [`Ai::finished`].
    pub fn started(&mut self, p: &Prepared, at: &str) -> Result<u64, AiError> {
        let id = self.log.last().map_or(1, |e| e.id + 1);
        let sent = p.outgoing();
        // Masked before it is cut, so the cut cannot leave a part that no longer looks like one.
        let masked = Shield::new([sent.as_str()]).mask(&sent);
        let surplus = (self.log.len() + 1).saturating_sub(LOG_CAP);
        self.log.drain(..surplus);
        self.log.push(LogEntry {
            id,
            at: at.to_owned(),
            task: p.task.clone(),
            provider: p.provider.kind.label().to_owned(),
            host: p.provider.host().to_owned(),
            model: p.model.id.clone(),
            local: p.provider.is_local(),
            excerpt: masked.chars().take(EXCERPT_CHARS).collect(),
            sent_chars: sent.chars().count(),
            masked: p.masked,
            input_tokens: p.estimate.input_tokens,
            output_tokens: 0,
            estimated: true,
            cost: None,
            outcome: "đang gửi".to_owned(),
        });
        files::save(&self.dir, LOG, &self.log)?;
        Ok(id)
    }

    /// Completes a log entry and counts what the request cost on `day`.
    pub fn finished(
        &mut self,
        id: u64,
        p: &Prepared,
        result: &Result<Answer, AiError>,
        day: &str,
    ) -> Result<(), AiError> {
        self.keep_session(p)?;
        let (input, output, estimated, outcome) = match result {
            Ok(a) => (
                a.input_tokens.unwrap_or(p.estimate.input_tokens),
                a.output_tokens.unwrap_or_else(|| estimate_tokens(&a.text)),
                a.input_tokens.is_none() || a.output_tokens.is_none(),
                a.stop.label().to_owned(),
            ),
            // Refused before any answer: providers do not charge for it.
            Err(e) => (0, 0, false, format!("lỗi: {}", e.code())),
        };
        let cost = p.price.map(|price| cost_of(price, input, output));
        if let Some(e) = self.log.iter_mut().find(|e| e.id == id) {
            e.input_tokens = input;
            e.output_tokens = output;
            e.estimated = estimated;
            e.cost = cost;
            e.outcome = outcome;
            files::save(&self.dir, LOG, &self.log)?;
        }
        if let Some(cost) = cost.filter(|c| *c > 0.0) {
            self.spent = Spent {
                amount: self.spent_on(day) + cost,
                day: day.to_owned(),
            };
            files::save(&self.dir, SPENT, &self.spent)?;
        }
        Ok(())
    }

    /// Requests sent from this computer, oldest first.
    pub fn log(&self) -> &[LogEntry] {
        &self.log
    }

    /// Clears the log, on disk too. What was spent today stays, or clearing would lift the cap.
    pub fn clear_log(&mut self) -> Result<(), AiError> {
        self.log.clear();
        files::remove(&self.dir, LOG)
    }
}

fn cost_of(p: Price, input: u64, output: u64) -> f64 {
    (input as f64 * p.input + output as f64 * p.output) / 1_000_000.0
}

/// About how many tokens a text is. Vietnamese letters with marks cost more than plain ones;
/// the guess is on the high side, since it guards a limit.
pub fn estimate_tokens(text: &str) -> u64 {
    let marked = text.chars().filter(|c| !c.is_ascii()).count() as u64;
    let plain = text.chars().count() as u64 - marked;
    (plain * 2).div_ceil(7) + marked
}

/// Tokens of an answer of so many characters, about a quarter of them with marks.
fn tokens_of_chars(chars: usize) -> u64 {
    let chars = chars as u64;
    (chars * 3 / 2).div_ceil(7) + chars / 4
}
