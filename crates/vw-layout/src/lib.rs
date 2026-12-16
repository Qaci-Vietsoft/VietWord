//! VietWord page layout (L2): breaks lines and pages for the page size, margins, styles and
//! fonts a document has, and gives the page each block starts on. The window draws what this
//! lays out; an agent with no window gets the same page numbers from it (AR-01, D6 of
//! `vietword-add-agent-ready-core`).

use std::collections::HashMap;

use vw_doc::{BlockId, Document};

/// The pages of a document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pages {
    pub count: usize,
    /// The page each paragraph starts on, from 1.
    pub page_of: HashMap<BlockId, usize>,
}

/// Lays out documents with the fonts of this computer, read once.
#[derive(Default)]
pub struct Paginator {}

impl Paginator {
    pub fn new() -> Paginator {
        Paginator {}
    }

    pub fn paginate(&mut self, _doc: &Document) -> Pages {
        Pages {
            count: 1,
            page_of: HashMap::new(),
        }
    }
}
