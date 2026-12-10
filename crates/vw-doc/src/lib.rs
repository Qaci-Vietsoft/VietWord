//! VietWord document model (L1).
//!
//! Every block has a stable [`BlockId`] given when the block is made, so agents and the UI can
//! name "paragraph p:3F2A10B7" instead of "the third line on screen" (WRD-F14.1, AR-02).

use std::collections::HashSet;
use std::fmt;
use std::ops::Range;

/// Ids stay below this bound: the range Word accepts for paragraph ids (`w14:paraId`).
const ID_LIMIT: u32 = 0x8000_0000;

/// A block's stable id: a number in `1..0x8000_0000`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(u32);

impl BlockId {
    /// The number behind the id.
    pub fn raw(self) -> u32 {
        self.0
    }

    /// Parses a reference such as `p:3F2A10B7` (paragraph) or `t:0000A010` (table).
    pub fn parse_reference(s: &str) -> Result<BlockId, DocError> {
        let hex = s
            .strip_prefix("p:")
            .or_else(|| s.strip_prefix("t:"))
            .ok_or(DocError::BadReference)?;
        if hex.len() != 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(DocError::BadReference);
        }
        match u32::from_str_radix(hex, 16) {
            Ok(n) if n != 0 && n < ID_LIMIT => Ok(BlockId(n)),
            _ => Err(DocError::BadReference),
        }
    }
}

impl fmt::Display for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08X}", self.0)
    }
}

/// Why a document operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocError {
    /// The id names no block in the document (any more).
    StaleId(BlockId),
    /// The block exists but is not a paragraph.
    NotAParagraph(BlockId),
    /// A position falls inside a character's UTF-8 bytes or past the end of the text.
    NotACharBoundary,
    /// A reference string is not `p:`/`t:` followed by 8 hex digits.
    BadReference,
    /// The paragraph has no next paragraph to merge with.
    NothingToMerge,
}

impl DocError {
    /// Stable error code for agents and logs.
    pub fn code(&self) -> &'static str {
        match self {
            DocError::StaleId(_) => "stale_id",
            DocError::NotAParagraph(_) => "not_a_paragraph",
            DocError::NotACharBoundary => "not_a_char_boundary",
            DocError::BadReference => "bad_reference",
            DocError::NothingToMerge => "nothing_to_merge",
        }
    }

    /// Message for the user, in Vietnamese.
    pub fn message_vi(&self) -> &'static str {
        match self {
            DocError::StaleId(_) => "Đoạn không còn trong tài liệu",
            DocError::NotAParagraph(_) => "Đối tượng này không phải là đoạn văn",
            DocError::NotACharBoundary => "Vị trí nằm giữa một ký tự",
            DocError::BadReference => "Mã đối tượng không hợp lệ",
            DocError::NothingToMerge => "Không có đoạn phía sau để gộp",
        }
    }
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for DocError {}

/// A tracked change on a paragraph, shown for review and accepted or rejected later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub kind: RevisionKind,
    /// Who made it: the person's name, or "AI (<agent>)" for an agent.
    pub author: String,
    /// The agent session that made it, so a whole session can be undone (WRD-F14.8).
    pub agent_session: Option<u64>,
}

/// What a tracked change did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevisionKind {
    /// The paragraph style changed from `old` (None: the default style).
    Style { old: Option<String> },
    /// Text was inserted at this byte range.
    Insert { start: usize, end: usize },
}

/// Raised or lowered text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VertAlign {
    #[default]
    Baseline,
    Super,
    Sub,
}

/// Character formatting. `None` means "as the paragraph style says".
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextFormat {
    /// Hidden text (Word's "vanish").
    pub hidden: bool,
    /// Font size in points; None for the style's size.
    pub size_pt: Option<f32>,
    /// Text colour, RGB; None for automatic.
    pub color: Option<[u8; 3]>,
    /// Background shading, RGB; None for none (the page, white).
    pub shading: Option<[u8; 3]>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strike: Option<bool>,
    pub vert: Option<VertAlign>,
    /// Font family name; None for the style's font.
    pub font: Option<String>,
    /// Highlight colour behind the text, RGB.
    pub highlight: Option<[u8; 3]>,
}

/// A stretch of a paragraph's text with one format; `len` is in bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub len: usize,
    pub format: TextFormat,
}

/// Horizontal alignment of a paragraph.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
    Justify,
}

/// A paragraph in a bulleted or numbered list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Bullet,
    Number,
}

/// Paragraph properties.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParaProps {
    pub align: Align,
    pub list: Option<ListKind>,
    /// Indent level, 0 for none; each level is 1.27 cm.
    pub indent: u8,
    /// Line spacing as a multiple of single; None for the style's.
    pub line_spacing: Option<f32>,
}

/// A paragraph: its text, paragraph style, formatting and tracked changes.
#[derive(Debug, Clone, PartialEq)]
pub struct Paragraph {
    id: BlockId,
    text: String,
    style: Option<String>,
    format: TextFormat,
    revisions: Vec<Revision>,
    /// Cover `text` exactly, in order; empty when the text is.
    runs: Vec<Run>,
    props: ParaProps,
}

impl Paragraph {
    pub fn runs(&self) -> &[Run] {
        &self.runs
    }
    pub fn props(&self) -> &ParaProps {
        &self.props
    }
    /// Byte ranges of the text with their formats.
    pub fn spans(&self) -> Vec<(Range<usize>, &TextFormat)> {
        let mut at = 0;
        self.runs
            .iter()
            .map(|r| {
                let start = at;
                at += r.len;
                (start..at, &r.format)
            })
            .collect()
    }
    /// The format text typed at byte `at` gets: the character before's, else the first
    /// character's, else the paragraph's.
    pub fn format_at(&self, at: usize) -> TextFormat {
        let probe = at.saturating_sub(1);
        let spans = self.spans();
        spans
            .iter()
            .find(|(r, _)| r.contains(&probe))
            .or_else(|| spans.first())
            .map_or_else(|| self.format.clone(), |(_, f)| (*f).clone())
    }
    pub fn id(&self) -> BlockId {
        self.id
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn style(&self) -> Option<&str> {
        self.style.as_deref()
    }
    pub fn revisions(&self) -> &[Revision] {
        &self.revisions
    }
    pub fn format(&self) -> &TextFormat {
        &self.format
    }
    /// The heading level (1–9) the style gives, from the built-in style ids `Heading1`…`Heading9`.
    pub fn heading_level(&self) -> Option<u8> {
        let n: u8 = self
            .style
            .as_deref()?
            .strip_prefix("Heading")?
            .parse()
            .ok()?;
        (1..=9).contains(&n).then_some(n)
    }
}

/// Where a paragraph read from a file was placed, and whether its id had to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub id: BlockId,
    /// The id from the file was taken or out of range, so the paragraph got a new one.
    pub remapped: bool,
}

/// A document: blocks in reading order.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    blocks: Vec<Paragraph>,
    used: HashSet<u32>,
    rng: u64,
}

impl Document {
    /// An empty document whose new ids come from `seed` (tests use fixed seeds).
    pub fn with_seed(seed: u64) -> Self {
        Document {
            blocks: Vec::new(),
            used: HashSet::new(),
            // xorshift must not start at 0
            rng: seed | 1,
        }
    }

    pub fn push_paragraph(&mut self, text: &str, style: Option<&str>) -> BlockId {
        let at = self.blocks.len();
        self.insert_paragraph(at, text, style)
    }

    /// Appends a paragraph that brings an id from a file. A taken or out-of-range id is
    /// replaced by a new one, and [`Placed::remapped`] says so.
    pub fn push_paragraph_with_id(&mut self, text: &str, style: Option<&str>, id: u32) -> Placed {
        let usable = id != 0 && id < ID_LIMIT && !self.used.contains(&id);
        let id = if usable {
            self.used.insert(id);
            BlockId(id)
        } else {
            self.new_id()
        };
        self.blocks.push(Paragraph {
            id,
            text: text.to_owned(),
            style: style.map(str::to_owned),
            format: TextFormat::default(),
            revisions: Vec::new(),
            runs: initial_runs(text),
            props: ParaProps::default(),
        });
        Placed {
            id,
            remapped: !usable,
        }
    }

    /// Inserts a paragraph before block `index` (or at the end when `index` is past it).
    pub fn insert_paragraph(&mut self, index: usize, text: &str, style: Option<&str>) -> BlockId {
        let id = self.new_id();
        let index = index.min(self.blocks.len());
        self.blocks.insert(
            index,
            Paragraph {
                id,
                text: text.to_owned(),
                style: style.map(str::to_owned),
                format: TextFormat::default(),
                revisions: Vec::new(),
                runs: initial_runs(text),
                props: ParaProps::default(),
            },
        );
        id
    }

    /// Position of a block in reading order.
    pub fn index_of(&self, id: BlockId) -> Result<usize, DocError> {
        self.blocks
            .iter()
            .position(|p| p.id == id)
            .ok_or(DocError::StaleId(id))
    }

    pub fn paragraph(&self, id: BlockId) -> Result<&Paragraph, DocError> {
        Ok(&self.blocks[self.index_of(id)?])
    }

    pub fn remove(&mut self, id: BlockId) -> Result<(), DocError> {
        let i = self.index_of(id)?;
        self.blocks.remove(i);
        self.used.remove(&id.0);
        Ok(())
    }

    /// Splits a paragraph at byte `at`: the first half keeps the id, the second half is a new
    /// paragraph with a new id and the same style. Returns the new id.
    pub fn split_paragraph(&mut self, id: BlockId, at: usize) -> Result<BlockId, DocError> {
        let i = self.index_of(id)?;
        if !self.blocks[i].text.is_char_boundary(at) {
            return Err(DocError::NotACharBoundary);
        }
        let first = &mut self.blocks[i];
        let format = first.format_at(at);
        let k = split_runs(&mut first.runs, at);
        let tail_runs = first.runs.split_off(k);
        let tail = first.text.split_off(at);
        let style = first.style.clone();
        let props = first.props.clone();
        let new = self.new_id();
        self.blocks.insert(
            i + 1,
            Paragraph {
                id: new,
                text: tail,
                style,
                format,
                revisions: Vec::new(),
                runs: tail_runs,
                props,
            },
        );
        Ok(new)
    }

    /// Appends the next paragraph's text to this one; the next paragraph and its id go.
    pub fn merge_with_next(&mut self, id: BlockId) -> Result<(), DocError> {
        let i = self.index_of(id)?;
        if i + 1 >= self.blocks.len() {
            return Err(DocError::NothingToMerge);
        }
        let next = self.blocks.remove(i + 1);
        self.used.remove(&next.id.0);
        let p = &mut self.blocks[i];
        p.text.push_str(&next.text);
        p.runs.extend(next.runs);
        normalize(&mut p.runs);
        Ok(())
    }

    /// The reference agents use for a block, such as `p:3F2A10B7`.
    pub fn reference(&self, id: BlockId) -> Result<String, DocError> {
        self.index_of(id)?;
        Ok(format!("p:{id}"))
    }

    /// Sets a paragraph's style (None: the default style); returns the previous one.
    pub fn set_style(
        &mut self,
        id: BlockId,
        style: Option<&str>,
    ) -> Result<Option<String>, DocError> {
        let i = self.index_of(id)?;
        Ok(std::mem::replace(
            &mut self.blocks[i].style,
            style.map(str::to_owned),
        ))
    }

    /// Inserts `text` at byte `at` of a paragraph.
    pub fn insert_text(&mut self, id: BlockId, at: usize, text: &str) -> Result<(), DocError> {
        let format = self.paragraph(id)?.format_at(at);
        self.insert_text_with(id, at, text, format)
    }

    /// Inserts `text` at byte `at` with its own format.
    pub fn insert_text_with(
        &mut self,
        id: BlockId,
        at: usize,
        text: &str,
        format: TextFormat,
    ) -> Result<(), DocError> {
        let i = self.index_of(id)?;
        let p = &mut self.blocks[i];
        if !p.text.is_char_boundary(at) {
            return Err(DocError::NotACharBoundary);
        }
        if text.is_empty() {
            return Ok(());
        }
        p.text.insert_str(at, text);
        let k = split_runs(&mut p.runs, at);
        p.runs.insert(
            k,
            Run {
                len: text.len(),
                format,
            },
        );
        normalize(&mut p.runs);
        let len = text.len();
        let revisions = std::mem::take(&mut self.blocks[i].revisions);
        self.blocks[i].revisions = revisions
            .into_iter()
            .flat_map(|r| shift_for_insert(r, at, len))
            .collect();
        Ok(())
    }

    /// Deletes bytes `start..end` of a paragraph. Tracked inserts after it move back.
    pub fn delete_text(&mut self, id: BlockId, start: usize, end: usize) -> Result<(), DocError> {
        let i = self.index_of(id)?;
        let p = &mut self.blocks[i];
        check_range(&p.text, start, end)?;
        if start == end {
            return Ok(());
        }
        if start == 0 && end == p.text.len() {
            // What the person types next keeps the format of what was there.
            p.format = p.format_at(end);
        }
        p.text.replace_range(start..end, "");
        let a = split_runs(&mut p.runs, start);
        let b = split_runs(&mut p.runs, end);
        p.runs.drain(a..b);
        normalize(&mut p.runs);
        for r in &mut p.revisions {
            if let RevisionKind::Insert { start: s, end: e } = &mut r.kind {
                *s = shift_for_remove(*s, start, end);
                *e = shift_for_remove(*e, start, end);
            }
        }
        Ok(())
    }

    /// Changes the format of bytes `start..end`; on an empty range of an empty paragraph,
    /// the format text typed there will get.
    pub fn format_text(
        &mut self,
        id: BlockId,
        start: usize,
        end: usize,
        change: impl Fn(&mut TextFormat),
    ) -> Result<(), DocError> {
        let i = self.index_of(id)?;
        let p = &mut self.blocks[i];
        check_range(&p.text, start, end)?;
        if start == end {
            if p.text.is_empty() {
                change(&mut p.format);
            }
            return Ok(());
        }
        let a = split_runs(&mut p.runs, start);
        let b = split_runs(&mut p.runs, end);
        for r in &mut p.runs[a..b] {
            change(&mut r.format);
        }
        normalize(&mut p.runs);
        Ok(())
    }

    /// Sets paragraph properties; returns the previous ones.
    pub fn set_props(&mut self, id: BlockId, props: ParaProps) -> Result<ParaProps, DocError> {
        let i = self.index_of(id)?;
        Ok(std::mem::replace(&mut self.blocks[i].props, props))
    }

    /// Appends text with a format at the end of a paragraph (building one from a file).
    pub fn append_run(
        &mut self,
        id: BlockId,
        text: &str,
        format: TextFormat,
    ) -> Result<(), DocError> {
        let i = self.index_of(id)?;
        let p = &mut self.blocks[i];
        if text.is_empty() {
            if p.text.is_empty() {
                p.format = format;
            }
            return Ok(());
        }
        p.text.push_str(text);
        p.runs.push(Run {
            len: text.len(),
            format,
        });
        normalize(&mut p.runs);
        Ok(())
    }

    /// Records a tracked change on a paragraph.
    pub fn add_revision(&mut self, id: BlockId, revision: Revision) -> Result<(), DocError> {
        let i = self.index_of(id)?;
        self.blocks[i].revisions.push(revision);
        Ok(())
    }

    /// Undoes the tracked changes `pick` selects (latest first) and drops their marks. Text
    /// others typed, even inside an inserted range, stays. Returns how many were undone.
    pub fn reject_revisions(&mut self, pick: impl Fn(&Revision) -> bool) -> usize {
        let mut n = 0;
        for p in &mut self.blocks {
            while let Some(k) = p.revisions.iter().rposition(&pick) {
                let r = p.revisions.remove(k);
                n += 1;
                match r.kind {
                    RevisionKind::Style { old } => p.style = old,
                    RevisionKind::Insert { start, end } => {
                        let whole = start <= end
                            && p.text.is_char_boundary(start)
                            && p.text.is_char_boundary(end);
                        if !whole {
                            continue;
                        }
                        p.text.replace_range(start..end, "");
                        for other in &mut p.revisions {
                            if let RevisionKind::Insert { start: s, end: e } = &mut other.kind {
                                *s = shift_for_remove(*s, start, end);
                                *e = shift_for_remove(*e, start, end);
                            }
                        }
                    }
                }
            }
        }
        n
    }

    /// Keeps the tracked changes `pick` selects and drops their marks. Returns how many.
    pub fn accept_revisions(&mut self, pick: impl Fn(&Revision) -> bool) -> usize {
        let mut n = 0;
        for p in &mut self.blocks {
            let before = p.revisions.len();
            p.revisions.retain(|r| !pick(r));
            n += before - p.revisions.len();
        }
        n
    }

    /// Sets a paragraph's character formatting.
    pub fn set_format(&mut self, id: BlockId, format: TextFormat) -> Result<(), DocError> {
        let i = self.index_of(id)?;
        self.blocks[i].format = format;
        Ok(())
    }

    /// The paragraphs in reading order.
    pub fn paragraphs(&self) -> impl Iterator<Item = &Paragraph> + '_ {
        self.blocks.iter()
    }

    pub fn block_ids(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.blocks.iter().map(|p| p.id)
    }

    /// A fresh id: random (so ids from two copies of a document rarely clash when merged)
    /// and never one in use.
    fn new_id(&mut self) -> BlockId {
        loop {
            // xorshift64*
            self.rng ^= self.rng >> 12;
            self.rng ^= self.rng << 25;
            self.rng ^= self.rng >> 27;
            let n = (self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as u32;
            if n != 0 && n < ID_LIMIT && self.used.insert(n) {
                return BlockId(n);
            }
        }
    }
}

/// A tracked insert after `len` bytes were inserted at `at`. Text typed inside the insert splits
/// it, so the typed text never belongs to someone else's change.
fn shift_for_insert(r: Revision, at: usize, len: usize) -> Vec<Revision> {
    let RevisionKind::Insert { start, end } = r.kind else {
        return vec![r];
    };
    let with = |start, end| Revision {
        kind: RevisionKind::Insert { start, end },
        ..r.clone()
    };
    if at <= start {
        vec![with(start + len, end + len)]
    } else if at >= end {
        vec![r]
    } else {
        vec![with(start, at), with(at + len, end + len)]
    }
}

/// A byte position after `start..end` was removed.
fn shift_for_remove(pos: usize, start: usize, end: usize) -> usize {
    if pos <= start {
        pos
    } else if pos >= end {
        pos - (end - start)
    } else {
        start
    }
}

/// One default-format run for `text`, none when it is empty.
fn initial_runs(text: &str) -> Vec<Run> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![Run {
            len: text.len(),
            format: TextFormat::default(),
        }]
    }
}

/// Makes a run boundary at byte `at` and returns the index of the run that starts there
/// (the number of runs when `at` is the end).
fn split_runs(runs: &mut Vec<Run>, at: usize) -> usize {
    let mut pos = 0;
    for k in 0..runs.len() {
        if pos == at {
            return k;
        }
        let end = pos + runs[k].len;
        if at < end {
            let mut tail = runs[k].clone();
            tail.len = end - at;
            runs[k].len = at - pos;
            runs.insert(k + 1, tail);
            return k + 1;
        }
        pos = end;
    }
    runs.len()
}

/// Drops empty runs and joins neighbours with the same format.
fn normalize(runs: &mut Vec<Run>) {
    runs.retain(|r| r.len > 0);
    let mut k = 1;
    while k < runs.len() {
        if runs[k - 1].format == runs[k].format {
            let r = runs.remove(k);
            runs[k - 1].len += r.len;
        } else {
            k += 1;
        }
    }
}

fn check_range(text: &str, start: usize, end: usize) -> Result<(), DocError> {
    if start <= end && text.is_char_boundary(start) && text.is_char_boundary(end) {
        Ok(())
    } else {
        Err(DocError::NotACharBoundary)
    }
}
