//! The assistant behind its panel (WRD-F12.1, WRD-F12.2, AI-F07, AI-F11), free of any UI: one
//! request at a time, its proposal, and what happens when the person takes it.
//!
//! Nothing a model writes reaches the document before [`Assistant::accept`], and then only
//! through engine commands, as one undo step.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use vs_ai_client::{
    Ai, AiError, Answer, Cancel, Checked, Estimate, Kind, Message, Prepared, Provider, Request,
    Role, Secret, SignIn, Stop,
};
use vs_task_pack::Pack;
use vw_agent::assist::{self, AssistError, Scope, Selection, Task};
use vw_agent::theme::{self, Theme};
use vw_doc::{BlockId, Document};
use vw_engine::{Origin, Session};

/// Called from another thread when there is something new to show.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// What the person asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    /// The name of a task from a pack; None for the assistant's own.
    pub title: Option<String>,
    pub task: Task,
    pub scope: Scope,
    /// What they typed: a topic, a question, a pack's prompt as they changed it.
    pub request: String,
    /// The paragraph an answer is inserted after.
    pub after: BlockId,
}

/// Where an accepted proposal goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Over the text it was made from.
    Replace,
    /// After the paragraph with the caret.
    Insert,
}

/// How far a request is.
#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    /// It costs money: the estimate shows, and the person sends it.
    Ready,
    Working,
    Done(Stop),
    /// Why it was not sent, or failed, in Vietnamese.
    Failed(String),
    /// It is in the document.
    Placed,
}

/// A request and its proposal, as the panel shows them.
#[derive(Debug, Clone)]
pub struct Card {
    pub ask: Ask,
    pub title: String,
    /// The model that answers; empty when the request was never ready.
    pub model: String,
    pub local: bool,
    pub estimate: Option<Estimate>,
    /// How many personal details are masked in what is sent.
    pub masked: usize,
    /// Paragraphs with hidden text, which was left out.
    pub hidden: Vec<BlockId>,
    /// Chapters to do instead, when the document is too long for the model.
    pub chapters: Vec<(BlockId, String)>,
    /// The selected text, for a task on a selection.
    pub original: String,
    /// The proposal, as it comes in.
    pub text: String,
    /// The theme the proposal is, when the person asked for formatting (WRD-F12.6).
    pub theme: Option<Theme>,
    pub stage: Stage,
}

enum Event {
    Text(String),
    End(Result<Answer, AiError>),
}

struct Run {
    prepared: Prepared,
    cancel: Cancel,
    events: Receiver<Event>,
    /// The entry in the AI log.
    entry: Option<u64>,
}

/// The assistant of one window.
pub struct Assistant {
    ai: Ai,
    packs_dir: PathBuf,
    packs: Vec<Pack>,
    wake: Wake,
    card: Option<Card>,
    /// Waiting for the person to send it.
    ready: Option<Prepared>,
    run: Option<Run>,
    /// Runs that were replaced: their cost is still counted when they end.
    old: Vec<Run>,
    consent: Option<(Provider, Ask)>,
    probe: Option<Receiver<Result<Checked, AiError>>>,
    found: Option<Result<Checked, String>>,
    /// A one-step connection waiting for the browser: its stop, and the page it opened.
    sign_in: Option<(Cancel, String)>,
    /// The gateway for one-step connections, when not OpenRouter's own.
    gateway: Option<(Provider, String)>,
    /// Where Claude Code is looked for.
    claude_code: Provider,
    /// Claude Code's own check, for its row in the AI setup: apart from `found`.
    claude_check: Option<Receiver<Result<Checked, AiError>>>,
    claude_state: Option<Result<Checked, AiError>>,
    /// One-touch setup waiting for Claude Code's check; then why it found nothing, if so.
    auto: bool,
    auto_failed: Option<String>,
    /// OpenAI's API and sign-in for the ChatGPT plan.
    chatgpt: (Provider, String),
    /// The conversation so far, oldest first: what was asked and what came back.
    earlier: Vec<(String, String)>,
}

/// Said when one touch finds no account signed in.
pub const NOTHING_SIGNED_IN: &str = "Chưa tìm thấy tài khoản AI đã đăng nhập trên máy. Hãy đăng nhập ChatGPT hoặc Claude Code, hoặc chọn cách khác.";

/// How many earlier turns go with a request.
const EARLIER_TURNS: usize = 6;

/// How long a one-step connection waits for the person in the browser.
const SIGN_IN_WAIT: std::time::Duration = std::time::Duration::from_secs(10 * 60);

fn today() -> String {
    chrono::Local::now().format("%d/%m/%Y").to_string()
}

fn now() -> String {
    chrono::Local::now().format("%H:%M %d/%m/%Y").to_string()
}

/// Why a request does not go on.
enum Refusal {
    /// The person has not agreed to this provider yet.
    Consent(Provider),
    Message(String),
}

impl From<AssistError> for Refusal {
    fn from(e: AssistError) -> Self {
        Refusal::Message(e.message_vi().to_owned())
    }
}

impl From<AiError> for Refusal {
    fn from(e: AiError) -> Self {
        match e {
            AiError::NeedsConsent(p) => Refusal::Consent(*p),
            e => Refusal::Message(e.message_vi()),
        }
    }
}

/// The selected text as it is in the document, a line a paragraph; empty when it is gone.
fn original(doc: &Document, s: &Selection) -> String {
    let mut lines = Vec::new();
    for p in doc.paragraphs().skip_while(|p| p.id() != s.first) {
        let from = if p.id() == s.first { s.start } else { 0 };
        let ends = p.id() == s.last;
        let to = if ends { s.end } else { p.text().len() };
        lines.push(p.text().get(from..to).unwrap_or_default());
        if ends {
            return lines.join("\n");
        }
    }
    String::new()
}

/// What a run sent since the last time: text, and how it ended if it did.
fn drain(run: &Run) -> (String, Option<Result<Answer, AiError>>) {
    let mut text = String::new();
    loop {
        match run.events.try_recv() {
            Ok(Event::Text(t)) => text.push_str(&t),
            Ok(Event::End(result)) => return (text, Some(result)),
            Err(TryRecvError::Empty) => return (text, None),
            Err(TryRecvError::Disconnected) => {
                let gone = AiError::BadAnswer("việc gửi đã dừng giữa chừng".to_owned());
                return (text, Some(Err(gone)));
            }
        }
    }
}

impl Assistant {
    pub fn new(ai: Ai, packs_dir: PathBuf, wake: Wake) -> Assistant {
        let mut a = Assistant {
            ai,
            packs_dir,
            packs: Vec::new(),
            wake,
            card: None,
            ready: None,
            run: None,
            old: Vec::new(),
            consent: None,
            probe: None,
            found: None,
            sign_in: None,
            gateway: None,
            claude_code: Provider::new(Kind::ClaudeCode),
            claude_check: None,
            claude_state: None,
            auto: false,
            auto_failed: None,
            chatgpt: (
                Provider::new(Kind::ChatGpt),
                vs_ai_client::CHATGPT_AUTH.to_owned(),
            ),
            earlier: Vec::new(),
        };
        a.read_packs();
        a
    }

    pub fn ai(&self) -> &Ai {
        &self.ai
    }

    pub fn ai_mut(&mut self) -> &mut Ai {
        &mut self.ai
    }

    pub fn card(&self) -> Option<&Card> {
        self.card.as_ref()
    }

    /// The provider the person has to agree to before the request goes on (AI-F05).
    pub fn consent(&self) -> Option<&Provider> {
        self.consent.as_ref().map(|(p, _)| p)
    }

    pub fn is_working(&self) -> bool {
        self.run.is_some()
    }

    // ---- a request

    /// Gets a request ready, in place of the one before. A model on this computer gets it at
    /// once; for a provider that costs money the estimate shows first.
    pub fn ask(&mut self, doc: &Document, ask: Ask) {
        self.discard();
        let original = match &ask.scope {
            Scope::Selection(s) => original(doc, s),
            _ => String::new(),
        };
        let mut card = Card {
            title: ask.title.clone().unwrap_or_default(),
            model: String::new(),
            local: false,
            estimate: None,
            masked: 0,
            hidden: Vec::new(),
            chapters: Vec::new(),
            original,
            text: String::new(),
            theme: None,
            stage: Stage::Working,
            ask,
        };
        let prepared = match self.prepare(doc, &mut card) {
            Ok(p) => p,
            Err(Refusal::Consent(provider)) => {
                self.consent = Some((provider, card.ask));
                return;
            }
            Err(Refusal::Message(why)) => {
                card.stage = Stage::Failed(why);
                self.card = Some(card);
                return;
            }
        };
        card.model.clone_from(&prepared.model.id);
        card.local = prepared.provider.is_local();
        card.estimate = Some(prepared.estimate);
        card.masked = prepared.masked;
        card.stage = Stage::Ready;
        let local = card.local;
        self.card = Some(card);
        self.ready = Some(prepared);
        if local {
            self.send();
        }
    }

    fn prepare(&self, doc: &Document, card: &mut Card) -> Result<Prepared, Refusal> {
        let ask = &card.ask;
        let prompt = assist::prompt(doc, &ask.task, &ask.scope, &ask.request)?;
        if card.title.is_empty() {
            card.title.clone_from(&prompt.name);
        }
        card.hidden = prompt.hidden.iter().map(|h| h.block).collect();
        // The last turns go first, so that "again" or "shorter" means something.
        let from = self.earlier.len().saturating_sub(EARLIER_TURNS);
        let mut messages = Vec::new();
        for (asked, answer) in &self.earlier[from..] {
            messages.push(Message {
                role: Role::Person,
                text: asked.clone(),
            });
            messages.push(Message {
                role: Role::Model,
                text: answer.clone(),
            });
        }
        messages.push(Message {
            role: Role::Person,
            text: prompt.user,
        });
        let request = Request {
            task: card.title.clone(),
            system: prompt.system,
            messages,
            expect_chars: prompt.expect_chars,
        };
        let prepared = self.ai.prepare(request, &today());
        if matches!(prepared, Err(AiError::TooLong { .. })) && ask.scope == Scope::Document {
            card.chapters = assist::chapters(doc);
        }
        Ok(prepared?)
    }

    /// The person agreed: remembers it, and goes on with the request.
    pub fn agree(&mut self, doc: &Document) {
        let Some((provider, ask)) = self.consent.take() else {
            return;
        };
        // Even if it cannot be saved it holds for now; the person is asked again next time.
        let _ = self.ai.consent(&provider, &now());
        self.ask(doc, ask);
    }

    /// The person did not agree: nothing is sent.
    pub fn decline(&mut self) {
        self.consent = None;
    }

    /// What is about to leave this computer, personal data masked: for the person to look at
    /// before sending (AI-F05, AI-F06).
    pub fn outgoing(&self) -> Option<String> {
        self.ready.as_ref().map(Prepared::outgoing)
    }

    /// Sends the request that is ready.
    pub fn send(&mut self) {
        let Some(prepared) = self.ready.take() else {
            return;
        };
        let (sender, events) = mpsc::channel();
        let cancel = Cancel::default();
        let (job, stop, wake) = (prepared.clone(), cancel.clone(), Arc::clone(&self.wake));
        let entry = self.ai.started(&prepared, &now()).ok();
        let started = thread::Builder::new().name("ai".into()).spawn(move || {
            let mut show = |piece: &str| {
                let _ = sender.send(Event::Text(piece.to_owned()));
                wake();
            };
            let result = job.send(&stop, &mut show);
            let _ = sender.send(Event::End(result));
            wake();
        });
        if let Some(card) = &mut self.card {
            card.stage = match &started {
                Ok(_) => Stage::Working,
                Err(e) => Stage::Failed(format!("Không gửi được: {e}")),
            };
        }
        if started.is_ok() {
            self.run = Some(Run {
                prepared,
                cancel,
                events,
                entry,
            });
        }
    }

    /// Stops the answer; what came so far stays.
    pub fn stop(&mut self) {
        if let Some(run) = &self.run {
            run.cancel.cancel();
        }
    }

    /// Takes the card away, and stops its request.
    pub fn discard(&mut self) {
        self.stop();
        self.old.extend(self.run.take());
        self.ready = None;
        self.card = None;
    }

    /// Takes in what came from other threads. Returns whether anything changed.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        if let Some(probe) = &self.probe {
            let result = match probe.try_recv() {
                Ok(result) => Some(result.map_err(|e| e.message_vi())),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(Err("Không kiểm tra được.".to_owned())),
            };
            if result.is_some() {
                (self.probe, self.found) = (None, result);
                changed = true;
            }
        }
        if let Some(rx) = &self.claude_check {
            let result = match rx.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    Some(Err(AiError::Program("không kiểm tra được.".to_owned())))
                }
            };
            if let Some(result) = result {
                (self.claude_check, self.claude_state) = (None, Some(result));
                changed = true;
                if std::mem::take(&mut self.auto) && self.use_claude_code().is_err() {
                    self.auto_failed = Some(NOTHING_SIGNED_IN.to_owned());
                }
            }
        }
        for run in std::mem::take(&mut self.old) {
            match drain(&run).1 {
                Some(result) => self.record(&run, &result),
                None => self.old.push(run),
            }
        }
        let Some(run) = self.run.take() else {
            return changed;
        };
        let (text, ended) = drain(&run);
        changed |= !text.is_empty() || ended.is_some();
        if let Some(card) = &mut self.card {
            card.text.push_str(&text);
        }
        let Some(result) = ended else {
            self.run = Some(run);
            return changed;
        };
        self.record(&run, &result);
        if let Some(card) = &mut self.card {
            card.stage = match result {
                Ok(a) if a.text.trim().is_empty() && a.stop != Stop::Cancelled => {
                    Stage::Failed(AssistError::EmptyAnswer.message_vi().to_owned())
                }
                Ok(a) => {
                    card.text = a.text;
                    match theme::read(&card.text) {
                        Some(Err(e)) => Stage::Failed(e.message_vi().to_owned()),
                        found => {
                            card.theme = found.and_then(Result::ok);
                            Stage::Done(a.stop)
                        }
                    }
                }
                Err(e) => Stage::Failed(e.message_vi()),
            };
        }
        changed
    }

    /// Completes the entry in the AI log and counts the cost.
    fn record(&mut self, run: &Run, result: &Result<Answer, AiError>) {
        // A session renewed while sending replaces the old one, logged or not.
        let _ = self.ai.keep_session(&run.prepared);
        if let Some(entry) = run.entry {
            // A log that cannot be written must not take the answer away.
            let _ = self.ai.finished(entry, &run.prepared, result, &today());
        }
    }

    /// The conversation the next request belongs to, oldest first: what was asked and what
    /// came back. Empty for a new conversation.
    pub fn set_earlier(&mut self, turns: Vec<(String, String)>) {
        self.earlier = turns;
    }

    /// Puts the proposal in place of an earlier answer that became the paragraphs `placed`,
    /// as [`Self::accept`] does.
    pub fn accept_over(&mut self, s: &mut Session, placed: &[BlockId]) -> Result<(), String> {
        self.place(s, |doc, card| {
            if card.ask.task == Task::Outline {
                assist::parse_outline(&card.text)
                    .and_then(|items| assist::outline_over_calls(doc, placed, &items))
            } else {
                assist::answer_over_calls(doc, placed, &card.text)
            }
        })
    }

    /// Puts the proposal into the document, labelled as written by the model, as one undo
    /// step. The error is in Vietnamese, and then nothing changed.
    pub fn accept(&mut self, s: &mut Session, place: Place) -> Result<(), String> {
        self.place(s, |doc, card| {
            let after = card.ask.after;
            match (place, &card.ask.scope) {
                (Place::Replace, Scope::Selection(sel)) if original(doc, sel) == card.original => {
                    assist::replace_calls(doc, sel, &card.text)
                }
                (Place::Replace, _) => Err(AssistError::Moved),
                (Place::Insert, _) if card.ask.task == Task::Outline => {
                    assist::parse_outline(&card.text)
                        .and_then(|items| assist::outline_calls(doc, after, &items))
                }
                (Place::Insert, _) => assist::insert_calls(doc, after, &card.text),
            }
        })
    }

    /// Puts the answer in after the paragraph the caret was in, laid out as written, and
    /// applies the theme that came with it, all as one undo step (WRD-F12.6).
    pub fn accept_styled(&mut self, s: &mut Session) -> Result<(), String> {
        let (tracking, user) = (s.tracking(), s.user_name().to_owned());
        self.place(s, |doc, card| {
            let t = card.theme.as_ref().ok_or(AssistError::NoTheme)?;
            let mut calls = assist::insert_calls(doc, card.ask.after, &card.text)?;
            // The theme goes on the paragraphs as they will be: a copy takes the same ids.
            let mut scratch = Session::new(doc.clone());
            scratch.set_tracking(tracking);
            scratch.set_user_name(&user);
            let origin = Origin::Assistant {
                model: card.model.clone(),
            };
            scratch
                .run_batch(&calls, &origin, false)
                .map_err(|_| AssistError::Moved)?;
            calls.extend(theme::calls(scratch.doc(), t)?);
            Ok(calls)
        })
    }

    /// Puts the proposed theme into the document, as one undo step (WRD-F12.6).
    pub fn apply_theme(&mut self, s: &mut Session) -> Result<(), String> {
        self.place(s, |doc, card| {
            let t = card.theme.as_ref().ok_or(AssistError::NoTheme)?;
            theme::calls(doc, t)
        })
    }

    fn place(
        &mut self,
        s: &mut Session,
        calls: impl FnOnce(&Document, &Card) -> Result<Vec<vw_engine::Call>, AssistError>,
    ) -> Result<(), String> {
        let done = self
            .card
            .as_mut()
            .filter(|c| matches!(c.stage, Stage::Done(_)));
        let Some(card) = done else {
            return Err("Chưa có đề xuất nào để đưa vào tài liệu.".to_owned());
        };
        let calls = calls(s.doc(), card).map_err(|e| e.message_vi().to_owned())?;
        let origin = Origin::Assistant {
            model: card.model.clone(),
        };
        s.run_batch(&calls, &origin, false)
            .map_err(|e| e.error.message_vi())?;
        card.stage = Stage::Placed;
        Ok(())
    }

    // ---- connecting

    /// Tries a provider and its key, on another thread. Nothing is saved yet.
    pub fn probe(&mut self, provider: Provider, key: Option<Secret>) {
        self.probe_with(move || vs_ai_client::check(&provider, key));
    }

    /// Looks for a model on this computer, on another thread.
    pub fn find_local(&mut self) {
        self.probe_with(vs_ai_client::find_local);
    }

    /// Looks for Claude Code and asks whether it is signed in, on another thread.
    pub fn find_claude_code(&mut self) {
        self.probe(self.claude_code.clone(), None);
    }

    /// Opens Claude Code's own sign-in in a terminal window: the person signs in on
    /// Anthropic's page, and Claude Code keeps it. The error is in Vietnamese.
    pub fn sign_in_claude_code(&self) -> Result<(), String> {
        vs_ai_client::open_sign_in(&self.claude_code).map_err(|e| e.message_vi())
    }

    /// Asks Claude Code whether it is installed and signed in, on another thread, for its row
    /// in the AI setup.
    pub fn check_claude_code(&mut self) {
        let provider = self.claude_code.clone();
        let (sender, receiver) = mpsc::channel();
        let wake = Arc::clone(&self.wake);
        let started = thread::Builder::new()
            .name("ai-claude-code".into())
            .spawn(move || {
                let _ = sender.send(vs_ai_client::check(&provider, None));
                wake();
            });
        (self.claude_check, self.claude_state) = match started {
            Ok(_) => (Some(receiver), None),
            Err(e) => (None, Some(Err(AiError::Program(e.to_string())))),
        };
    }

    /// What Claude Code said, or None while it is asked.
    pub fn claude_code_state(&self) -> Option<&Result<Checked, AiError>> {
        self.claude_state.as_ref()
    }

    /// Uses the Claude Code that was found signed in: the model chosen for it before, or its
    /// first. Returns the model.
    pub fn use_claude_code(&mut self) -> Result<String, String> {
        let Some(Ok(checked)) = &self.claude_state else {
            return Err(NOTHING_SIGNED_IN.to_owned());
        };
        let saved = self
            .ai
            .settings()
            .model(&checked.provider)
            .map(|m| m.id.clone());
        let model = saved
            .filter(|id| checked.models.iter().any(|m| &m.id == id))
            .or_else(|| checked.models.first().map(|m| m.id.clone()))
            .ok_or_else(|| NOTHING_SIGNED_IN.to_owned())?;
        self.ai
            .connect(checked, &model)
            .map_err(|e| e.message_vi())?;
        Ok(model)
    }

    /// One touch: a ChatGPT plan connected before, or else Claude Code signed in on this
    /// computer once it has answered. Whether it is done already.
    pub fn connect_auto(&mut self) -> bool {
        self.auto_failed = None;
        let plan = self
            .ai
            .accounts()
            .into_iter()
            .find(|p| p.kind == Kind::ChatGpt);
        if let Some(plan) = plan
            && self.ai.use_account(&plan).is_ok()
        {
            return true;
        }
        self.auto = true;
        self.check_claude_code();
        false
    }

    /// Whether one touch is waiting for Claude Code's answer.
    pub fn is_connecting_auto(&self) -> bool {
        self.auto
    }

    /// Why one touch found nothing, once.
    pub fn take_auto_failed(&mut self) -> Option<String> {
        self.auto_failed.take()
    }

    /// Uses OpenAI's API and sign-in at other addresses, for the ChatGPT plan.
    pub fn set_chatgpt(&mut self, at: Option<(Provider, String)>) {
        if let Some(at) = at {
            self.chatgpt = at;
        }
    }

    /// Uses Claude Code at a known place instead of looking for it by name.
    pub fn set_claude_code(&mut self, at: Option<Provider>) {
        self.claude_code = at.unwrap_or_else(|| Provider::new(Kind::ClaudeCode));
    }

    /// Uses another gateway for one-step connections, such as an organization's own.
    pub fn set_gateway(&mut self, gateway: Option<(Provider, String)>) {
        self.gateway = gateway;
    }

    /// Starts a one-step connection: returns the page to open in the browser, and waits on
    /// another thread for the key to come back, then lists the models as [`Self::probe`] does.
    pub fn sign_in(&mut self) -> Result<String, String> {
        let gateway = self.gateway.clone().or_else(|| {
            let page = Kind::OpenRouter.sign_in_page()?;
            Some((Provider::new(Kind::OpenRouter), page.to_owned()))
        });
        let (provider, page) = gateway.ok_or("Chưa có cổng kết nối một chạm.")?;
        self.sign_in_at(provider, &page)
    }

    /// Starts signing in at a page, such as the organization's: as [`Self::sign_in`].
    pub fn sign_in_at(&mut self, provider: Provider, page: &str) -> Result<String, String> {
        let sign = SignIn::start(provider.clone(), page).map_err(|e| e.message_vi())?;
        let url = sign.url().to_owned();
        let cancel = Cancel::default();
        let stop = cancel.clone();
        self.probe_with(move || {
            let key = sign.finish(&stop, SIGN_IN_WAIT)?;
            vs_ai_client::check(&provider, Some(key))
        });
        self.sign_in = Some((cancel, url.clone()));
        Ok(url)
    }

    /// Starts signing in with the person's ChatGPT plan: returns OpenAI's page to open in the
    /// browser, and waits on another thread for the session, then lists the plan's models.
    pub fn sign_in_chatgpt(&mut self) -> Result<String, String> {
        let (provider, auth) = self.chatgpt.clone();
        let host = self.ai.host_id().map_err(|e| e.message_vi())?;
        let previous = self.ai.key(&provider).ok().flatten();
        let sign = SignIn::chatgpt(provider.clone(), &auth, &host, previous.as_ref())
            .map_err(|e| e.message_vi())?;
        let url = sign.url().to_owned();
        let cancel = Cancel::default();
        let stop = cancel.clone();
        self.probe_with(move || {
            let session = sign.finish(&stop, SIGN_IN_WAIT)?;
            vs_ai_client::check(&provider, Some(session))
        });
        self.sign_in = Some((cancel, url.clone()));
        Ok(url)
    }

    fn stop_sign_in(&mut self) {
        if let Some((cancel, _)) = self.sign_in.take() {
            cancel.cancel();
        }
    }

    fn probe_with(&mut self, look: impl FnOnce() -> Result<Checked, AiError> + Send + 'static) {
        self.stop_sign_in();
        let (sender, receiver) = mpsc::channel();
        let wake = Arc::clone(&self.wake);
        let started = thread::Builder::new()
            .name("ai-check".into())
            .spawn(move || {
                let _ = sender.send(look());
                wake();
            });
        (self.probe, self.found) = match started {
            Ok(_) => (Some(receiver), None),
            Err(e) => (None, Some(Err(format!("Không kiểm tra được: {e}")))),
        };
    }

    pub fn is_probing(&self) -> bool {
        self.probe.is_some()
    }

    /// What the last look found, or why it did not.
    pub fn found(&self) -> Option<&Result<Checked, String>> {
        self.found.as_ref()
    }

    pub fn forget_found(&mut self) {
        self.stop_sign_in();
        (self.probe, self.found) = (None, None);
    }

    /// Uses a model of the provider that was found, and saves its key.
    pub fn connect(&mut self, model: &str) -> Result<(), String> {
        let Some(Ok(checked)) = &self.found else {
            return Err("Hãy kiểm tra kết nối trước.".to_owned());
        };
        self.ai.connect(checked, model).map_err(|e| e.message_vi())
    }

    /// The page of a one-step connection under way, to open again.
    pub fn sign_in_url(&self) -> Option<&str> {
        self.sign_in.as_ref().map(|(_, url)| url.as_str())
    }

    /// The saved key of a provider, with only its last four characters.
    pub fn key_hint(&self, provider: &Provider) -> Option<String> {
        // A ChatGPT session is not a key the person typed.
        if provider.kind == Kind::ChatGpt {
            return None;
        }
        let key = self.ai.key(provider).ok().flatten()?;
        Some(key.hint())
    }

    // ---- task packs

    /// VietSoft's own pack first, then the installed ones.
    pub fn packs(&self) -> &[Pack] {
        &self.packs
    }

    /// Whether a pack came with VietWord, so it cannot be removed.
    pub fn is_ours(&self, pack: &Pack) -> bool {
        Pack::sample().is_ok_and(|ours| ours == *pack)
    }

    fn read_packs(&mut self) {
        self.packs = Pack::sample().ok().into_iter().collect();
        self.packs.extend(vs_task_pack::installed(&self.packs_dir));
    }

    /// Installs a pack file. Returns the pack's name.
    pub fn install(&mut self, path: &Path) -> Result<String, String> {
        let pack = vs_task_pack::read(path)
            .and_then(|bytes| vs_task_pack::install(&bytes, &self.packs_dir))
            .map_err(|e| e.message_vi())?;
        self.read_packs();
        Ok(pack.name)
    }

    pub fn remove(&mut self, pack: &Pack) -> Result<(), String> {
        let removed = vs_task_pack::remove(pack, &self.packs_dir);
        self.read_packs();
        removed.map_err(|e| e.message_vi())
    }
}
