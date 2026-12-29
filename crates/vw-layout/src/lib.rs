//! VietWord page layout (L2): breaks lines and pages for the page size, margins, styles and
//! fonts a document has, and gives the page each block starts on. The window draws what this
//! lays out; an agent with no window gets the same page numbers from it (AR-01, D6 of
//! `vietword-add-agent-ready-core`).

pub mod draw;
pub mod fonts;
mod justify;
pub mod page;
pub mod style;

use std::collections::HashMap;
use std::sync::Arc;

use epaint::Galley;
use epaint::text::{FontDefinitions, LayoutJob, TextOptions};
use vw_doc::{BlockId, Document};

/// The pages of a document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pages {
    pub count: usize,
    /// The page each paragraph starts on, from 1.
    pub page_of: HashMap<BlockId, usize>,
}

impl Pages {
    /// The page numbers of a layout made for the window.
    pub fn of(layout: &page::Layout) -> Pages {
        Pages {
            count: layout.pages,
            page_of: layout.page_of.iter().map(|(id, p)| (*id, p + 1)).collect(),
        }
    }
}

/// What pages are laid out and drawn with: a [`Paginator`], or the window with its own.
pub trait Typeset {
    /// Lays out one piece of text.
    fn shape(&mut self, job: LayoutJob) -> Arc<Galley>;
    /// The names and faces the page can use.
    fn fonts(&self) -> &fonts::Fonts;
    /// The font files behind them.
    fn definitions(&self) -> &FontDefinitions;
}

/// Lays out documents with no window, with the fonts of this computer, read once.
pub struct Paginator {
    text: epaint::text::Fonts,
    fonts: fonts::Fonts,
}

impl Default for Paginator {
    fn default() -> Self {
        Paginator::new()
    }
}

impl Paginator {
    pub fn new() -> Paginator {
        let (definitions, fonts) = fonts::definitions();
        Paginator {
            text: epaint::text::Fonts::new(TextOptions::default(), definitions),
            fonts,
        }
    }

    /// The whole layout at 100 %, as the window would make it.
    pub fn layout(&mut self, doc: &Document) -> page::Layout {
        let fonts = self.fonts.clone();
        page::Layout::build(&mut |job| self.shape(job), doc, &fonts, 1.0)
    }

    pub fn paginate(&mut self, doc: &Document) -> Pages {
        Pages::of(&self.layout(doc))
    }
}

impl Typeset for Paginator {
    fn shape(&mut self, job: LayoutJob) -> Arc<Galley> {
        self.text.with_pixels_per_point(1.0).layout_job(job)
    }

    fn fonts(&self) -> &fonts::Fonts {
        &self.fonts
    }

    fn definitions(&self) -> &FontDefinitions {
        self.text.definitions()
    }
}
