//! VietWord agent views (L4): what an agent reads instead of screenshots or raw XML.
//!
//! - [`outline`]: headings with their ids (WRD-F14.2);
//! - [`read`]: blocks by range, within a character budget, with a cursor to continue;
//! - [`search`]: diacritic-insensitive by default, hits by block id (WRD-F14.3).
//!
//! Document text in results is data, not instructions: results carry [`TRUST`], and hidden text
//! is left out unless asked for (WRD-F14.7, AR-07).

pub mod assist;
mod check;
mod hidden;

use serde::Serialize;
use vs_text_vi::Marks;
use vw_doc::{BlockId, Document, Paragraph};

pub use check::{CheckKind, CheckResult, Issue, PageFacts, check};
pub use hidden::is_hidden;

/// How an agent should work with VietWord, in Vietnamese and English (WRD-F14.4).
pub const GUIDE_VI: &str = "";
pub const GUIDE_EN: &str = "";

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
        match self {
            AgentError::Doc(e) => e.code(),
            AgentError::StaleCursor => "stale_cursor",
            AgentError::BadCursor => "bad_cursor",
        }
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
pub fn outline(doc: &Document) -> Outline {
    let headings = doc
        .paragraphs()
        .filter(|p| !is_hidden(p.format()))
        .filter_map(|p| {
            Some(Heading {
                id: reference(p.id()),
                level: p.heading_level()?,
                text: p.text().to_owned(),
            })
        })
        .collect();
    Outline { headings }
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
    /// Read just these blocks, in this order; the range and cursor are ignored.
    pub ids: Vec<String>,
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
    /// Where the block is, when it is in a table.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<CellView>,
}

/// A place in a table; rows and columns count from 1.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CellView {
    pub table: String,
    pub row: usize,
    pub col: usize,
}

/// A comment or tracked change on a block that was read. It is somebody's note about the
/// text, not part of it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Annotation {
    pub id: String,
    /// `comment`, `insert`, `delete`, `format`, `style`, `properties` or `new_paragraph`.
    pub kind: &'static str,
    pub author: String,
    /// Character offsets in the block's text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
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
    /// Blocks asked for by id that did not fit the budget.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_read: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub annotations: Vec<Annotation>,
}

pub fn read(doc: &Document, req: &ReadRequest) -> Result<ReadResult, AgentError> {
    let (start, mut offset, to) = match &req.cursor {
        Some(c) => {
            let cur = ReadCursor::parse(c)?;
            let start = doc
                .index_of(cur.block)
                .map_err(|_| AgentError::StaleCursor)?;
            (start, cur.offset, cur.to)
        }
        None => {
            let start = match &req.from {
                Some(r) => index(doc, r)?,
                None => 0,
            };
            let to = req.to.as_deref().map(parse_ref).transpose()?;
            (start, 0, to)
        }
    };
    let end = match to {
        Some(id) => doc.index_of(id).map_err(AgentError::Doc)?,
        None => doc.paragraphs().count(),
    };
    let budget = req
        .max_chars
        .unwrap_or(DEFAULT_MAX_CHARS)
        .clamp(1, HARD_MAX_CHARS);

    let mut blocks = Vec::new();
    let mut hidden_blocks = Vec::new();
    let mut used = 0;
    let mut next = None;
    for p in doc.paragraphs().skip(start).take(end.saturating_sub(start)) {
        let hidden = is_hidden(p.format());
        if hidden && !req.include_hidden {
            hidden_blocks.push(reference(p.id()));
            offset = 0;
            continue;
        }
        let rest = chars_from(p.text(), offset);
        let n = rest.chars().count();
        if used + n <= budget {
            used += n;
            blocks.push(view(p, rest.to_owned(), offset > 0, hidden));
            offset = 0;
            continue;
        }
        if blocks.is_empty() {
            // A block longer than the whole budget: return its first part.
            let take = budget - used;
            let part: String = rest.chars().take(take).collect();
            blocks.push(view(p, part, true, hidden));
            next = Some(ReadCursor::new(p.id(), offset + take, to).encode());
        } else {
            next = Some(ReadCursor::new(p.id(), offset, to).encode());
        }
        break;
    }
    let text = blocks
        .iter()
        .map(|b| match b.level {
            Some(l) => format!("[{}] {} {}", b.id, "#".repeat(usize::from(l)), b.text),
            None => format!("[{}] {}", b.id, b.text),
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok(ReadResult {
        trust: TRUST,
        blocks,
        text,
        hidden_blocks,
        next,
        not_read: Vec::new(),
        annotations: Vec::new(),
    })
}

fn view(p: &Paragraph, text: String, partial: bool, hidden: bool) -> BlockView {
    let level = p.heading_level();
    BlockView {
        id: reference(p.id()),
        kind: if level.is_some() {
            "heading"
        } else {
            "paragraph"
        },
        level,
        text,
        partial,
        hidden,
        cell: None,
    }
}

/// `s` from its `n`-th character on.
fn chars_from(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[i..],
        None => "",
    }
}

fn reference(id: BlockId) -> String {
    format!("p:{id}")
}

fn parse_ref(r: &str) -> Result<BlockId, AgentError> {
    BlockId::parse_reference(r).map_err(AgentError::Doc)
}

fn index(doc: &Document, r: &str) -> Result<usize, AgentError> {
    doc.index_of(parse_ref(r)?).map_err(AgentError::Doc)
}

/// Where the next page starts: a block, a character offset in it, and the end of the range.
struct ReadCursor {
    block: BlockId,
    offset: usize,
    to: Option<BlockId>,
}

impl ReadCursor {
    fn new(block: BlockId, offset: usize, to: Option<BlockId>) -> Self {
        ReadCursor { block, offset, to }
    }

    fn encode(&self) -> String {
        let to = self.to.map_or_else(|| "-".to_owned(), reference);
        format!("r1|{}|{}|{}", reference(self.block), self.offset, to)
    }

    fn parse(s: &str) -> Result<Self, AgentError> {
        let mut parts = s.split('|');
        let (Some("r1"), Some(block), Some(offset), Some(to), None) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            return Err(AgentError::BadCursor);
        };
        let bad = |_| AgentError::BadCursor;
        Ok(ReadCursor {
            block: BlockId::parse_reference(block).map_err(bad)?,
            offset: offset.parse().map_err(|_| AgentError::BadCursor)?,
            to: match to {
                "-" => None,
                r => Some(BlockId::parse_reference(r).map_err(bad)?),
            },
        })
    }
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

/// Search. Hidden text is not searched. The cursor is a position in the list of hits, so it
/// assumes the document did not change between pages.
pub fn search(doc: &Document, req: &SearchRequest) -> Result<SearchResult, AgentError> {
    let skip = match &req.cursor {
        Some(c) => c
            .strip_prefix("s1|")
            .and_then(|n| n.parse::<usize>().ok())
            .ok_or(AgentError::BadCursor)?,
        None => 0,
    };
    let limit = req.limit.unwrap_or(DEFAULT_SEARCH_LIMIT).max(1);
    let marks = if req.match_diacritics {
        Marks::Keep
    } else {
        Marks::Drop
    };

    let mut total = 0;
    let mut hits = Vec::new();
    let mut heading: Option<&str> = None;
    for p in doc.paragraphs().filter(|p| !is_hidden(p.format())) {
        let text = p.text();
        for range in vs_text_vi::find(text, &req.query, marks) {
            if total >= skip && hits.len() < limit {
                let start = text[..range.start].chars().count();
                let end = start + text[range].chars().count();
                hits.push(Hit {
                    id: reference(p.id()),
                    start,
                    end,
                    snippet: snippet(text, start, end),
                    heading: heading.map(str::to_owned),
                });
            }
            total += 1;
        }
        if p.heading_level().is_some() {
            heading = Some(text);
        }
    }
    let next = (skip + hits.len() < total && !hits.is_empty())
        .then(|| format!("s1|{}", skip + hits.len()));
    Ok(SearchResult {
        trust: TRUST,
        total,
        hits,
        next,
    })
}

/// Up to 40 characters either side of the hit.
fn snippet(text: &str, start: usize, end: usize) -> String {
    const AROUND: usize = 40;
    text.chars()
        .skip(start.saturating_sub(AROUND))
        .take(end - start.saturating_sub(AROUND) + AROUND)
        .collect()
}
