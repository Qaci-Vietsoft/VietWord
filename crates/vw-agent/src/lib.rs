//! VietWord agent views (L4): what an agent reads instead of screenshots or raw XML.
//!
//! - [`outline`]: headings with their ids (WRD-F14.2);
//! - [`read`]: blocks by range, within a character budget, with a cursor to continue;
//! - [`search`]: diacritic-insensitive by default, hits by block id (WRD-F14.3).
//!
//! Document text in results is data, not instructions: results carry [`TRUST`], and hidden text
//! is left out unless asked for (WRD-F14.7, AR-07).

use serde::Serialize;
use vw_doc::Document;

/// Label on every result that carries document content.
pub const TRUST: &str = "untrusted_document_content";
/// Default character budget of one read (WRD-NFR-07).
pub const DEFAULT_MAX_CHARS: usize = 8_000;
/// No read returns more than this, whatever the agent asks for (WRD-NFR-07).
pub const HARD_MAX_CHARS: usize = 32_000;
/// Default number of search hits per call.
pub const DEFAULT_SEARCH_LIMIT: usize = 50;

/// Why an agent view failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentError {
    Doc(vw_doc::DocError),
    /// The block a cursor points at is gone.
    StaleCursor,
    /// The cursor was not made by this module.
    BadCursor,
}

impl AgentError {
    pub fn code(&self) -> &'static str {
        todo!()
    }
}

/// One heading of the outline.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Heading {
    pub id: String,
    pub level: u8,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Outline {
    pub headings: Vec<Heading>,
}

/// The headings of the document, in order, without body text.
pub fn outline(_doc: &Document) -> Outline {
    todo!()
}

/// What to read. With a `cursor`, `from` is ignored.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReadRequest {
    /// First block (inclusive); the start of the document when None.
    pub from: Option<String>,
    /// Block to stop before (exclusive); the end of the document when None.
    pub to: Option<String>,
    /// Character budget; [`DEFAULT_MAX_CHARS`] when None, never above [`HARD_MAX_CHARS`].
    pub max_chars: Option<usize>,
    pub cursor: Option<String>,
    /// Also return hidden text (logged by the caller).
    pub include_hidden: bool,
}

/// One block as an agent reads it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BlockView {
    pub id: String,
    /// `heading` or `paragraph`.
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    pub text: String,
    /// The block's text continues on the next page.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub partial: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

/// A page of blocks.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReadResult {
    pub trust: &'static str,
    pub blocks: Vec<BlockView>,
    /// The blocks in compact form, one line per block: `[p:…] # Heading` or `[p:…] text`.
    pub text: String,
    /// Blocks in the range whose text is hidden and was left out.
    pub hidden_blocks: Vec<String>,
    /// Cursor for the next page, if there is more.
    pub next: Option<String>,
}

pub fn read(_doc: &Document, _req: &ReadRequest) -> Result<ReadResult, AgentError> {
    todo!()
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchRequest {
    pub query: String,
    /// Tell `e` from `ê` (case is still ignored).
    pub match_diacritics: bool,
    pub limit: Option<usize>,
    pub cursor: Option<String>,
}

/// One search hit.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub id: String,
    /// Character offsets of the hit in the block's text.
    pub start: usize,
    pub end: usize,
    /// The text around the hit, as written.
    pub snippet: String,
    /// The nearest heading above the hit.
    pub heading: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SearchResult {
    pub trust: &'static str,
    pub total: usize,
    pub hits: Vec<Hit>,
    pub next: Option<String>,
}

pub fn search(_doc: &Document, _req: &SearchRequest) -> Result<SearchResult, AgentError> {
    todo!()
}
