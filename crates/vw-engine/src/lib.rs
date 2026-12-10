//! VietWord engine (L3): the one door every change goes through.
//!
//! The UI, shortcuts, CLI and MCP all call [`Session::run`] or [`Session::run_batch`], so an
//! agent can do whatever a person can (AR-01). Each call carries an [`Origin`]: changes from an
//! agent are always tracked, under "AI (<agent>)" (WRD-F14.6, AR-05).

mod commands;
mod params;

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

/// An editing session over one document.
#[derive(Debug, Clone)]
pub struct Session {
    doc: Document,
    tracking: bool,
    dirty: bool,
    undo: Vec<Document>,
    user_name: String,
}

impl Session {
    pub fn new(doc: Document) -> Self {
        Session {
            doc,
            tracking: false,
            dirty: false,
            undo: Vec::new(),
            user_name: "Tác giả".into(),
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

    /// Whether the document changed since it was opened.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }

    /// Undoes the last step (one command, or one whole batch). False when there is none.
    pub fn undo(&mut self) -> bool {
        match self.undo.pop() {
            Some(previous) => {
                self.doc = previous;
                true
            }
            None => false,
        }
    }

    /// Agent calls in this session, oldest first. Closing the document drops it.
    pub fn agent_log(&self) -> &[LogEntry] {
        todo!()
    }

    /// The log as JSON, for export at the person's request.
    pub fn agent_log_json(&self) -> Value {
        todo!()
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
        let track = self.track(origin);
        let before = self.doc.clone();
        match commands::execute(&mut self.doc, command, params, track.as_ref(), origin) {
            Ok(changes) => {
                self.commit(before, &changes);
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
        let track = self.track(origin);
        let mut work = self.doc.clone();
        let mut changes = Vec::new();
        for (index, call) in calls.iter().enumerate() {
            let done = commands::check_batchable(&call.command).and_then(|()| {
                commands::execute(
                    &mut work,
                    &call.command,
                    &call.params,
                    track.as_ref(),
                    origin,
                )
            });
            match done {
                Ok(mut c) => changes.append(&mut c),
                Err(error) => return Err(BatchError { index, error }),
            }
        }
        if !dry_run {
            let before = std::mem::replace(&mut self.doc, work);
            self.commit(before, &changes);
        }
        Ok(BatchOutcome { changes })
    }

    fn commit(&mut self, before: Document, changes: &[Change]) {
        if !changes.is_empty() {
            self.undo.push(before);
            self.dirty = true;
        }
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
            Origin::User => None,
        }
    }
}
