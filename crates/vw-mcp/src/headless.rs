//! A document without a window, for running the gate where there is no person: scripts, tests.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use vw_agent::PageFacts;
use vw_doc::Document;
use vw_engine::Session;

use crate::gate::Host;

/// One open document. Starts with an empty one.
pub struct Headless {
    session: Session,
    file: Option<PathBuf>,
    opened: u64,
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

    /// Nothing lays out the pages here.
    fn pages(&mut self) -> Option<PageFacts> {
        None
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
