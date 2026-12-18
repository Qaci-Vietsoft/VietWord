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
pub mod theme;

use std::borrow::Cow;
use std::ops::Range;

use serde::Serialize;
use vs_text_vi::Marks;
use vw_doc::{BlockId, Document, Paragraph, RevisionKind};

use crate::hidden::hidden_ranges;

pub use check::{CheckKind, CheckResult, Issue, PageFacts, check};
pub use hidden::is_hidden;

/// How an agent should work with VietWord, in Vietnamese and English (WRD-F14.4).
pub const GUIDE_VI: &str = include_str!("guide.vi.md");
pub const GUIDE_EN: &str = include_str!("guide.en.md");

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
        .filter_map(|p| {
            let level = p.heading_level()?;
            let hidden = hidden_ranges(p);
            (!covers(&hidden, p)).then(|| Heading {
                id: reference(p.id()),
                level,
                text: covered(p, &hidden).into_owned(),
            })
        })
        .collect();
    Outline { headings }
}

/// What stands in for each character of a hidden stretch inside visible text, so positions in
/// what an agent reads are positions in the document.
const COVER: &str = "█";

/// Whether the whole text of a paragraph is hidden.
fn covers(hidden: &[Range<usize>], p: &Paragraph) -> bool {
    matches!(hidden, [r] if *r == (0..p.text().len()))
}

/// The text with hidden stretches covered.
fn covered<'a>(p: &'a Paragraph, hidden: &[Range<usize>]) -> Cow<'a, str> {
    if hidden.is_empty() {
        return Cow::Borrowed(p.text());
    }
    let mut out = String::new();
    let mut at = 0;
    for r in hidden {
        out.push_str(&p.text()[at..r.start]);
        out.push_str(&COVER.repeat(p.text()[r.clone()].chars().count()));
        at = r.end;
    }
    out.push_str(&p.text()[at..]);
    Cow::Owned(out)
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

    let asked: Vec<BlockId> = req
        .ids
        .iter()
        .map(|r| parse_ref(r))
        .collect::<Result<_, _>>()?;
    let paras: Vec<&Paragraph> = if asked.is_empty() {
        doc.paragraphs()
            .skip(start)
            .take(end.saturating_sub(start))
            .collect()
    } else {
        offset = 0;
        asked
            .iter()
            .map(|id| doc.paragraph(*id).map_err(AgentError::Doc))
            .collect::<Result<_, _>>()?
    };

    let mut blocks = Vec::new();
    let mut hidden_blocks = Vec::new();
    let mut annotations = Vec::new();
    let mut used = 0;
    let mut next = None;
    let mut not_read = Vec::new();
    for (k, p) in paras.iter().enumerate() {
        let hidden = hidden_ranges(p);
        let all_hidden = covers(&hidden, p);
        if !hidden.is_empty() && !req.include_hidden {
            hidden_blocks.push(reference(p.id()));
            if all_hidden {
                offset = 0;
                continue;
            }
        }
        let text = if req.include_hidden {
            Cow::Borrowed(p.text())
        } else {
            covered(p, &hidden)
        };
        let rest = chars_from(&text, offset);
        let n = rest.chars().count();
        if used + n <= budget {
            used += n;
            blocks.push(view(doc, p, rest.to_owned(), offset > 0, all_hidden));
            annotate(doc, p, &mut annotations);
            offset = 0;
            continue;
        }
        let stop = if blocks.is_empty() {
            // A block longer than the whole budget: return its first part.
            let take = budget - used;
            let part: String = rest.chars().take(take).collect();
            blocks.push(view(doc, p, part, true, all_hidden));
            annotate(doc, p, &mut annotations);
            offset + take
        } else {
            offset
        };
        if asked.is_empty() {
            next = Some(ReadCursor::new(p.id(), stop, to).encode());
        } else {
            // With a block cut short, the rest of it is still to read.
            not_read = paras[k..].iter().map(|p| reference(p.id())).collect();
        }
        break;
    }
    let text = blocks
        .iter()
        .map(|b| match (b.level, &b.cell) {
            (Some(l), _) => format!("[{}] {} {}", b.id, "#".repeat(usize::from(l)), b.text),
            (None, Some(c)) => format!(
                "[{}] ({} hàng {} cột {}) {}",
                b.id, c.table, c.row, c.col, b.text
            ),
            (None, None) => format!("[{}] {}", b.id, b.text),
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok(ReadResult {
        trust: TRUST,
        blocks,
        text,
        hidden_blocks,
        next,
        not_read,
        annotations,
    })
}

/// The comments and tracked changes on a block.
fn annotate(doc: &Document, p: &Paragraph, out: &mut Vec<Annotation>) {
    let chars = |byte: usize| p.text().get(..byte).map(|s| s.chars().count());
    let comments = doc.comments().iter().filter(|c| c.para == p.id());
    out.extend(comments.map(|c| Annotation {
        id: reference(p.id()),
        kind: "comment",
        author: c.author.clone(),
        start: chars(c.start),
        end: chars(c.end),
        text: Some(c.text.clone()),
    }));
    out.extend(p.revisions().iter().map(|r| {
        let range = r.kind.range();
        Annotation {
            id: reference(p.id()),
            kind: match r.kind {
                RevisionKind::Insert { .. } => "insert",
                RevisionKind::Delete { .. } => "delete",
                RevisionKind::Format { .. } => "format",
                RevisionKind::Style { .. } => "style",
                RevisionKind::Props { .. } => "properties",
                RevisionKind::Created => "new_paragraph",
            },
            author: r.author.clone(),
            start: range.as_ref().and_then(|r| chars(r.start)),
            end: range.as_ref().and_then(|r| chars(r.end)),
            text: None,
        }
    }));
}

fn view(doc: &Document, p: &Paragraph, text: String, partial: bool, hidden: bool) -> BlockView {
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
        cell: doc.cell_of(p.id()).map(|(t, r, c)| CellView {
            table: format!("t:{t}"),
            row: r + 1,
            col: c + 1,
        }),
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
    let seen: Vec<(&Paragraph, Cow<'_, str>)> = doc
        .paragraphs()
        .map(|p| (p, hidden_ranges(p)))
        .filter(|(p, hidden)| !covers(hidden, p) || p.text().is_empty())
        .map(|(p, hidden)| (p, covered(p, &hidden)))
        .collect();
    for (p, text) in &seen {
        let text: &str = text;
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
