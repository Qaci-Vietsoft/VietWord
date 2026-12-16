//! A document without a window, for running the gate where there is no person: scripts, tests.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use vw_agent::PageFacts;
use vw_doc::Document;
use vw_engine::Session;
use vw_layout::Paginator;

use crate::gate::Host;

/// One open document. Starts with an empty one.
pub struct Headless {
    session: Session,
    file: Option<PathBuf>,
    opened: u64,
    /// Made on the first question about pages: it reads the fonts of this computer.
    layout: Option<Paginator>,
    /// The pages of the document at this version.
    pages: Option<(u64, PageFacts)>,
}

impl Default for Headless {
    fn default() -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let seed = now.map_or(1, |d| d.as_nanos() as u64);
        let mut doc = Document::with_seed(seed);
        doc.push_paragraph("", None);
        Headless {
            session: Session::new(doc),
            file: None,
            opened: 0,
            layout: None,
            pages: None,
        }
    }
}

impl Host for Headless {
    fn session(&mut self) -> &mut Session {
        &mut self.session
    }

    fn file(&self) -> Option<PathBuf> {
        self.file.clone()
    }

    fn document(&self) -> u64 {
        self.opened
    }

    /// Laid out by `vw-layout` as the window would, without a window.
    fn pages(&mut self) -> Option<PageFacts> {
        let version = (self.opened << 32) ^ self.session.version();
        if let Some((at, facts)) = &self.pages
            && *at == version
        {
            return Some(facts.clone());
        }
        let layout = self.layout.get_or_insert_with(Paginator::new);
        let pages = layout.paginate(self.session.doc());
        let facts = PageFacts {
            pages: pages.count,
            page_of: pages.page_of,
        };
        self.pages = Some((version, facts.clone()));
        Some(facts)
    }

    fn open(&mut self, path: &Path) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("Không đọc được tệp: {e}"))?;
        let mut doc = vw_docx::read(&bytes).map_err(|e| e.message_vi())?.doc;
        if doc.paragraphs().next().is_none() {
            doc.push_paragraph("", None);
        }
        self.session = Session::new(doc);
        self.file = Some(path.to_owned());
        self.opened += 1;
        Ok(())
    }

    fn save(&mut self, path: &Path) -> Result<(), String> {
        let bytes = vw_docx::write(self.session.doc()).map_err(|e| e.message_vi())?;
        std::fs::write(path, bytes).map_err(|e| format!("Không ghi được tệp: {e}"))?;
        self.session.mark_saved();
        self.file = Some(path.to_owned());
        Ok(())
    }
}
