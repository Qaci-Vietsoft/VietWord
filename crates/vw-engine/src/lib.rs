//! VietWord engine (L3): the one door every change goes through.
//!
//! The UI, shortcuts, CLI and MCP all call [`Session::run`] or [`Session::run_batch`], so an
//! agent can do whatever a person can (AR-01). Each call carries an [`Origin`]: changes from an
//! agent are always tracked, under "AI (<agent>)" (WRD-F14.6, AR-05), and text an agent or the
//! assistant writes is labelled with its name (WRD-F12.1, PLT-LEG-20).

mod base64;
pub use base64::{decode_base64, encode_base64};
mod commands;
mod format;
pub use format::{FormatPatch, valid_link};
mod params;
mod tabs;
pub use tabs::TOC_TITLE_STYLE;

use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use vw_doc::{DocError, Document};

use crate::commands::Track;

/// Who asked for a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// The person using the app.
    User,
    /// An agent, by its name, in an agent session.
    Agent { name: String, session: u64 },
    /// The AI assistant in the app, after the person accepted what `model` wrote.
    Assistant { model: String },
}

/// What positions in a call's parameters (`at`, `start`, `end`) count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Positions {
    /// Bytes of the UTF-8 text, as the app itself counts.
    #[default]
    Bytes,
    /// Characters, as agents see them in search results (WRD-F14.3).
    Chars,
}

/// One command call.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub command: String,
    pub params: Value,
}

/// One property a command changed (or would change, in a dry run).
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// The block, as a reference like `p:3F2A10B7`.
    pub target: String,
    pub property: String,
    pub old: Value,
    pub new: Value,
}

impl Change {
    fn to_json(&self) -> Value {
        json!({"target": self.target, "property": self.property, "old": self.old, "new": self.new})
    }
}

/// Every command, with its parameters and descriptions.
pub fn command_list() -> Vec<CommandInfo> {
    commands::all()
}

/// What a batch did.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BatchOutcome {
    pub changes: Vec<Change>,
}

/// A batch that failed: nothing from it was applied.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchError {
    /// Index of the failing command in the batch.
    pub index: usize,
    pub error: CmdError,
}

/// Why a command failed.
#[derive(Debug, Clone, PartialEq)]
pub enum CmdError {
    Doc(DocError),
    /// Parameters don't match the command's schema; the message is in Vietnamese.
    InvalidParams(String),
    UnknownCommand(String),
    NotBatchable(String),
    /// The command exists but can't yet do this (said plainly instead of pretending).
    Unsupported(String),
    /// Only the person may run this command (an agent's changes are proposals).
    UserOnly(String),
}

impl From<DocError> for CmdError {
    fn from(e: DocError) -> Self {
        CmdError::Doc(e)
    }
}

impl CmdError {
    /// Stable error code for agents and logs.
    pub fn code(&self) -> &'static str {
        match self {
            CmdError::Doc(e) => e.code(),
            CmdError::InvalidParams(_) => "invalid_params",
            CmdError::UnknownCommand(_) => "unknown_command",
            CmdError::NotBatchable(_) => "not_batchable",
            CmdError::Unsupported(_) => "unsupported",
            CmdError::UserOnly(_) => "user_only",
        }
    }

    /// Message for the user, in Vietnamese.
    pub fn message_vi(&self) -> String {
        match self {
            CmdError::Doc(e) => e.message_vi().to_owned(),
            CmdError::InvalidParams(m) | CmdError::Unsupported(m) => m.clone(),
            CmdError::UnknownCommand(c) => format!("Không có lệnh '{c}'."),
            CmdError::NotBatchable(c) => format!("Lệnh '{c}' không chạy được trong lô lệnh."),
            CmdError::UserOnly(c) => format!("Chỉ người dùng mới chạy được lệnh '{c}'."),
        }
    }
}

/// The type of a parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    /// A block reference such as `p:3F2A10B7`.
    Target,
    String,
    /// A string, or null for "none".
    OptionalString,
    Integer,
    Bool,
    Number,
    /// A JSON object, such as a character format.
    Object,
    /// A JSON array, such as the stretches of a paragraph.
    Array,
}

/// One parameter of a command.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamSpec {
    pub name: &'static str,
    pub kind: ParamKind,
    pub required: bool,
}

/// A command as agents and the UI discover it.
#[derive(Debug, Clone)]
pub struct CommandInfo {
    pub id: &'static str,
    pub description_vi: &'static str,
    pub description_en: &'static str,
    pub params: Vec<ParamSpec>,
    pub batchable: bool,
}

/// One agent call, as the "Hoạt động của agent" pane shows it. Ids and names only: never
/// document text (WRD-F14.8).
#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    /// Unix time in milliseconds.
    pub at_ms: u64,
    pub agent: String,
    pub session: u64,
    /// The MCP tool, such as `word.batch.apply`.
    pub tool: String,
    /// The commands the call ran, in order.
    pub commands: Vec<String>,
    /// The blocks changed (or that would change, in a dry run), each once.
    pub targets: Vec<String>,
    pub dry_run: bool,
    /// `ok`, or the error code.
    pub outcome: String,
}

impl LogEntry {
    fn to_json(&self) -> Value {
        json!({
            "at_ms": self.at_ms,
            "agent": self.agent,
            "session": self.session,
            "tool": self.tool,
            "commands": self.commands,
            "targets": self.targets,
            "dry_run": self.dry_run,
            "outcome": self.outcome,
        })
    }
}

/// The log keeps the most recent entries only (design D8).
pub const AGENT_LOG_CAP: usize = 1_000;

/// An editing session over one document.
#[derive(Debug, Clone)]
pub struct Session {
    doc: Document,
    tracking: bool,
    dirty: bool,
    undo: Vec<Document>,
    redo: Vec<Document>,
    /// The undo group the last step belongs to (typing), if any.
    group: Option<String>,
    user_name: String,
    log: Vec<LogEntry>,
    version: u64,
}

impl Session {
    pub fn new(doc: Document) -> Self {
        Session {
            doc,
            tracking: false,
            dirty: false,
            undo: Vec::new(),
            redo: Vec::new(),
            group: None,
            user_name: "Tác giả".into(),
            log: Vec::new(),
            version: 0,
        }
    }

    pub fn doc(&self) -> &Document {
        &self.doc
    }

    /// Whether the person's own edits are recorded as tracked changes.
    pub fn tracking(&self) -> bool {
        self.tracking
    }

    pub fn set_tracking(&mut self, on: bool) {
        self.tracking = on;
    }

    /// The name the person's tracked changes and comments carry.
    pub fn user_name(&self) -> &str {
        &self.user_name
    }

    pub fn set_user_name(&mut self, name: &str) {
        let name = name.trim();
        if !name.is_empty() {
            self.user_name = name.to_owned();
        }
    }

    /// A number that is another one after every change to the document, undo and redo too.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Whether the document changed since it was opened.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Redoes the last undone step. False when there is none.
    pub fn redo(&mut self) -> bool {
        match self.redo.pop() {
            Some(next) => {
                let now = std::mem::replace(&mut self.doc, next);
                self.undo.push(now);
                self.dirty = true;
                self.version += 1;
                self.group = None;
                true
            }
            None => false,
        }
    }

    /// The document was saved: it is no longer dirty.
    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }

    /// Runs a command that joins the previous one into one undo step when both carry the same
    /// `group` (typing a word); [`Session::break_group`] or any other command ends the group.
    pub fn run_grouped(
        &mut self,
        command: &str,
        params: &Value,
        origin: &Origin,
        group: &str,
    ) -> Result<Value, CmdError> {
        self.run_in(command, params, origin, Some(group))
    }

    /// Ends the current undo group (the caret moved, a pause in typing).
    pub fn break_group(&mut self) {
        self.group = None;
    }

    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }

    /// Undoes the last step (one command, or one whole batch). False when there is none.
    pub fn undo(&mut self) -> bool {
        match self.undo.pop() {
            Some(previous) => {
                let now = std::mem::replace(&mut self.doc, previous);
                self.redo.push(now);
                self.dirty = true;
                self.version += 1;
                self.group = None;
                true
            }
            None => false,
        }
    }

    /// Agent calls in this session, oldest first. Closing the document drops it.
    pub fn agent_log(&self) -> &[LogEntry] {
        &self.log
    }

    /// The log as JSON, for export at the person's request.
    pub fn agent_log_json(&self) -> Value {
        Value::Array(self.log.iter().map(LogEntry::to_json).collect())
    }

    /// Records an agent call that does not go through [`Session::run`], such as a read of
    /// hidden text. Calls from the person are not logged.
    pub fn log_agent_call(&mut self, origin: &Origin, call: LoggedCall<'_>) {
        let Origin::Agent { name, session } = origin else {
            return;
        };
        let mut targets: Vec<String> = Vec::new();
        for t in call.targets {
            if !targets.contains(t) {
                targets.push(t.clone());
            }
        }
        if self.log.len() >= AGENT_LOG_CAP {
            self.log.remove(0);
        }
        self.log.push(LogEntry {
            at_ms: now_ms(),
            agent: name.clone(),
            session: *session,
            tool: call.tool.to_owned(),
            commands: call.commands.iter().map(|c| (*c).to_owned()).collect(),
            targets,
            dry_run: call.dry_run,
            outcome: call.outcome.to_owned(),
        });
    }

    /// Every command, with its parameters and descriptions.
    pub fn commands(&self) -> Vec<CommandInfo> {
        commands::all()
    }

    /// Runs one command as one undo step. On error the document is unchanged.
    pub fn run(
        &mut self,
        command: &str,
        params: &Value,
        origin: &Origin,
    ) -> Result<Value, CmdError> {
        self.run_in(command, params, origin, None)
    }

    fn run_in(
        &mut self,
        command: &str,
        params: &Value,
        origin: &Origin,
        group: Option<&str>,
    ) -> Result<Value, CmdError> {
        let track = self.track(origin);
        let before = self.doc.clone();
        let done = commands::execute(
            &mut self.doc,
            command,
            params,
            track.as_ref(),
            origin,
            &self.user_name,
        );
        let (changes, outcome) = match &done {
            Ok(changes) => (changes.as_slice(), "ok"),
            Err(e) => (&[][..], e.code()),
        };
        let targets: Vec<String> = changes.iter().map(|c| c.target.clone()).collect();
        self.log_agent_call(
            origin,
            LoggedCall {
                tool: "word.command.run",
                commands: &[command],
                targets: &targets,
                dry_run: false,
                outcome,
            },
        );
        match done {
            Ok(changes) => {
                self.commit(before, &changes, group);
                Ok(json!({"changes": changes.iter().map(Change::to_json).collect::<Vec<_>>()}))
            }
            Err(e) => {
                self.doc = before;
                Err(e)
            }
        }
    }

    /// Runs commands as one atomic step: all apply, as one undo step, or none do. With
    /// `dry_run`, works on a copy and only reports the changes.
    pub fn run_batch(
        &mut self,
        calls: &[Call],
        origin: &Origin,
        dry_run: bool,
    ) -> Result<BatchOutcome, BatchError> {
        self.run_batch_at(calls, origin, dry_run, Positions::Bytes)
    }

    /// [`Session::run_batch`], with positions counted the way `positions` says.
    pub fn run_batch_at(
        &mut self,
        calls: &[Call],
        origin: &Origin,
        dry_run: bool,
        positions: Positions,
    ) -> Result<BatchOutcome, BatchError> {
        let track = self.track(origin);
        let mut work = self.doc.clone();
        let mut changes = Vec::new();
        for (index, call) in calls.iter().enumerate() {
            let done = commands::check_batchable(&call.command).and_then(|()| {
                let in_bytes;
                let params = match positions {
                    Positions::Bytes => &call.params,
                    // Counted in the text the calls before this one left.
                    Positions::Chars => {
                        in_bytes = commands::to_bytes(&work, &call.params)?;
                        &in_bytes
                    }
                };
                commands::execute(
                    &mut work,
                    &call.command,
                    params,
                    track.as_ref(),
                    origin,
                    &self.user_name,
                )
            });
            match done {
                Ok(mut c) => changes.append(&mut c),
                Err(error) => {
                    self.log_batch(origin, calls, &[], dry_run, error.code());
                    return Err(BatchError { index, error });
                }
            }
        }
        self.log_batch(origin, calls, &changes, dry_run, "ok");
        if !dry_run {
            let before = std::mem::replace(&mut self.doc, work);
            self.commit(before, &changes, None);
        }
        Ok(BatchOutcome { changes })
    }

    fn log_batch(
        &mut self,
        origin: &Origin,
        calls: &[Call],
        changes: &[Change],
        dry_run: bool,
        outcome: &str,
    ) {
        let commands: Vec<&str> = calls.iter().map(|c| c.command.as_str()).collect();
        let targets: Vec<String> = changes.iter().map(|c| c.target.clone()).collect();
        self.log_agent_call(
            origin,
            LoggedCall {
                tool: "word.batch.apply",
                commands: &commands,
                targets: &targets,
                dry_run,
                outcome,
            },
        );
    }

    /// Records a step for undo. A step in the same group as the previous one joins it.
    fn commit(&mut self, before: Document, changes: &[Change], group: Option<&str>) {
        if changes.is_empty() {
            return;
        }
        let joins = group.is_some() && self.group.as_deref() == group && !self.undo.is_empty();
        if !joins {
            self.undo.push(before);
        }
        self.redo.clear();
        self.dirty = true;
        self.version += 1;
        self.group = group.map(str::to_owned);
    }

    /// How changes from `origin` are recorded: always tracked for agents, tracked for the
    /// person only when they turned tracking on.
    fn track(&self, origin: &Origin) -> Option<Track> {
        match origin {
            Origin::Agent { name, session } => Some(Track {
                author: format!("AI ({name})"),
                agent_session: Some(*session),
            }),
            Origin::User if self.tracking => Some(Track {
                author: self.user_name.clone(),
                agent_session: None,
            }),
            // The person accepted the text, so their tracking setting decides; the mark names
            // the model (AI-F08).
            Origin::Assistant { model } if self.tracking => Some(Track {
                author: format!("AI ({model})"),
                agent_session: None,
            }),
            Origin::User | Origin::Assistant { .. } => None,
        }
    }
}

/// An agent call to log: ids and names only.
#[derive(Debug, Clone, Copy)]
pub struct LoggedCall<'a> {
    /// The MCP tool, such as `word.blocks.read`.
    pub tool: &'a str,
    pub commands: &'a [&'a str],
    /// Block references the call touched.
    pub targets: &'a [String],
    pub dry_run: bool,
    /// `ok`, or the error code.
    pub outcome: &'a str,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}
