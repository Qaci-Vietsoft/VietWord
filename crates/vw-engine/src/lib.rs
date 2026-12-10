//! VietWord engine (L3): the one door every change goes through.
//!
//! The UI, shortcuts, CLI and MCP all call [`Session::run`] or [`Session::run_batch`], so an
//! agent can do whatever a person can (AR-01). Each call carries an [`Origin`]: changes from an
//! agent are always tracked, under "AI (<agent>)" (WRD-F14.6, AR-05).

use serde_json::Value;
use vw_doc::{DocError, Document};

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
}

impl CmdError {
    pub fn code(&self) -> &'static str {
        todo!()
    }
    pub fn message_vi(&self) -> String {
        todo!()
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

/// An editing session over one document.
#[derive(Debug, Clone)]
pub struct Session {
    doc: Document,
}

impl Session {
    pub fn new(doc: Document) -> Self {
        Session { doc }
    }
    pub fn doc(&self) -> &Document {
        &self.doc
    }
    pub fn tracking(&self) -> bool {
        todo!()
    }
    pub fn set_tracking(&mut self, _on: bool) {
        todo!()
    }
    pub fn is_dirty(&self) -> bool {
        todo!()
    }
    pub fn undo_depth(&self) -> usize {
        todo!()
    }
    pub fn undo(&mut self) -> bool {
        todo!()
    }
    pub fn commands(&self) -> Vec<CommandInfo> {
        todo!()
    }
    pub fn run(&mut self, _command: &str, _params: &Value, _origin: &Origin) -> Result<Value, CmdError> {
        todo!()
    }
    pub fn run_batch(
        &mut self,
        _calls: &[Call],
        _origin: &Origin,
        _dry_run: bool,
    ) -> Result<BatchOutcome, BatchError> {
        todo!()
    }
}
