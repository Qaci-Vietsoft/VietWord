//! The AI log on this computer: what was sent, to whom, when, how many tokens (AI-F13). It is
//! never sent anywhere, and the person can read and clear it.

use serde::{Deserialize, Serialize};

/// The log keeps the most recent requests only.
pub const LOG_CAP: usize = 500;
/// How much of what was sent is kept, in characters.
pub const EXCERPT_CHARS: usize = 2_000;

/// One request to a model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: u64,
    /// Local time, as the app gave it.
    pub at: String,
    pub task: String,
    pub provider: String,
    pub host: String,
    pub model: String,
    /// The text stayed on this computer.
    pub local: bool,
    /// The start of what was sent, with personal data masked even when it was sent unmasked:
    /// the log is a plain file.
    pub excerpt: String,
    pub sent_chars: usize,
    /// How many personal details were masked in the request.
    pub masked: usize,
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// The tokens are an estimate: the provider did not say.
    pub estimated: bool,
    /// In đồng, when the person entered a price.
    pub cost: Option<f64>,
    /// `đang gửi`, `xong`, or what went wrong.
    pub outcome: String,
}
