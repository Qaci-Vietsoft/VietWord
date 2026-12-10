//! VietWord document model (L1).
//!
//! Every block has a stable [`BlockId`] given when the block is made, so agents and the UI can
//! name "paragraph p:3F2A10B7" instead of "the third line on screen" (WRD-F14.1, AR-02).

use std::fmt;

/// A block's stable id: a number below `0x8000_0000`, the range Word accepts for paragraph ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(u32);

impl BlockId {
    /// The number behind the id.
    pub fn raw(self) -> u32 {
        todo!()
    }

    /// Parses a reference such as `p:3F2A10B7` (paragraph) or `t:0000A010` (table).
    pub fn parse_reference(_s: &str) -> Result<BlockId, DocError> {
        todo!()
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
        todo!()
    }

    /// Message for the user, in Vietnamese.
    pub fn message_vi(&self) -> &'static str {
        todo!()
    }
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for DocError {}

/// A paragraph: its text and paragraph style.
#[derive(Debug, Clone, PartialEq)]
pub struct Paragraph {
    id: BlockId,
    text: String,
    style: Option<String>,
}

impl Paragraph {
    pub fn id(&self) -> BlockId {
        todo!()
    }
    pub fn text(&self) -> &str {
        todo!()
    }
    pub fn style(&self) -> Option<&str> {
        todo!()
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
#[derive(Debug, Clone)]
pub struct Document {
    blocks: Vec<Paragraph>,
    rng: u64,
}

impl Document {
    /// An empty document whose new ids come from `seed` (tests use fixed seeds).
    pub fn with_seed(_seed: u64) -> Self {
        todo!()
    }

    pub fn push_paragraph(&mut self, _text: &str, _style: Option<&str>) -> BlockId {
        todo!()
    }

    pub fn push_paragraph_with_id(&mut self, _text: &str, _style: Option<&str>, _id: u32) -> Placed {
        todo!()
    }

    pub fn insert_paragraph(&mut self, _index: usize, _text: &str, _style: Option<&str>) -> BlockId {
        todo!()
    }

    pub fn paragraph(&self, _id: BlockId) -> Result<&Paragraph, DocError> {
        todo!()
    }

    pub fn remove(&mut self, _id: BlockId) -> Result<(), DocError> {
        todo!()
    }

    pub fn split_paragraph(&mut self, _id: BlockId, _at: usize) -> Result<BlockId, DocError> {
        todo!()
    }

    pub fn merge_with_next(&mut self, _id: BlockId) -> Result<(), DocError> {
        todo!()
    }

    pub fn reference(&self, _id: BlockId) -> Result<String, DocError> {
        todo!()
    }

    pub fn block_ids(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.blocks.iter().map(|p| p.id)
    }
}
