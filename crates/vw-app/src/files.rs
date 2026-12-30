//! Files of this computer as the window needs them: asking the person for one, and the list of
//! those opened lately (WRD-F10.8).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use unicode_normalization::UnicodeNormalization;

/// Asks the person for a file.
pub trait Choose {
    /// A document to open.
    fn open(&self) -> Option<PathBuf>;
    /// Where to save the document, with a name proposed.
    fn save(&self, folder: Option<&Path>, name: &str) -> Option<PathBuf>;
    /// Where to write a PDF.
    fn export(&self, folder: Option<&Path>, name: &str) -> Option<PathBuf>;
}

/// The system's own file dialogs.
pub struct SystemDialogs;

fn dialog(title: &str, folder: Option<&Path>) -> rfd::FileDialog {
    let dialog = rfd::FileDialog::new().set_title(title);
    match folder {
        Some(f) => dialog.set_directory(f),
        None => dialog,
    }
}

const DOCX: (&str, &[&str]) = ("Tài liệu DOCX (*.docx)", &["docx"]);
const PDF: (&str, &[&str]) = ("PDF (*.pdf)", &["pdf"]);

impl Choose for SystemDialogs {
    fn open(&self) -> Option<PathBuf> {
        dialog("Mở tài liệu", None)
            .add_filter(
                "Tài liệu (*.docx, *.doc, *.pdf)",
                &["docx", "doc", "pdf", "DOCX", "DOC", "PDF"],
            )
            .add_filter(DOCX.0, DOCX.1)
            .add_filter("Tài liệu kiểu cũ (*.doc)", &["doc"])
            .add_filter(PDF.0, PDF.1)
            .pick_file()
    }

    fn save(&self, folder: Option<&Path>, name: &str) -> Option<PathBuf> {
        dialog("Lưu thành", folder)
            .add_filter(DOCX.0, DOCX.1)
            .add_filter(PDF.0, PDF.1)
            .set_file_name(name)
            .save_file()
    }

    fn export(&self, folder: Option<&Path>, name: &str) -> Option<PathBuf> {
        dialog("Xuất PDF", folder)
            .add_filter(PDF.0, PDF.1)
            .set_file_name(name)
            .save_file()
    }
}

/// Whether a file's name ends in `.ending`, in capitals or not.
pub fn ends_in(p: &Path, ending: &str) -> bool {
    p.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ending))
}

/// `p` with `.ending` after its name, unless there. A dot in a name such as "Bản 1.2" does not
/// start an ending.
pub fn with_ending(p: &Path, ending: &str) -> PathBuf {
    if ends_in(p, ending) {
        return p.to_owned();
    }
    let mut name = p.as_os_str().to_owned();
    name.push(".");
    name.push(ending);
    PathBuf::from(name)
}

const RECENT: &str = "recent.json";
/// As many as fit in one menu.
const KEPT: usize = 10;

/// The files opened or saved lately, the latest first, kept in the settings folder.
pub struct Recent {
    dir: PathBuf,
    files: Vec<PathBuf>,
}

impl Recent {
    pub fn open(dir: &Path) -> Recent {
        let mut recent = Recent {
            dir: dir.to_owned(),
            files: Vec::new(),
        };
        recent.reload();
        recent
    }

    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    /// Reads the list again: another window may have changed it.
    pub fn reload(&mut self) {
        let raw = std::fs::read(self.dir.join(RECENT)).unwrap_or_default();
        let names: Vec<String> = serde_json::from_slice(&raw).unwrap_or_default();
        self.files = names.into_iter().map(PathBuf::from).take(KEPT).collect();
    }

    /// Puts a file first. A list that cannot be written is no reason to trouble anyone.
    pub fn add(&mut self, file: &Path) {
        let file = std::path::absolute(file).unwrap_or_else(|_| file.to_owned());
        self.reload();
        self.files.retain(|f| !same(f, &file));
        self.files.insert(0, file);
        self.files.truncate(KEPT);
        let _ = self.write();
    }

    pub fn remove(&mut self, file: &Path) {
        self.reload();
        self.files.retain(|f| !same(f, file));
        let _ = self.write();
    }

    pub fn clear(&mut self) {
        self.files.clear();
        let _ = self.write();
    }

    fn write(&self) -> std::io::Result<()> {
        let path = self.dir.join(RECENT);
        if self.files.is_empty() {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        let names: Vec<_> = self.files.iter().filter_map(|f| f.to_str()).collect();
        std::fs::create_dir_all(&self.dir)?;
        let part = self.dir.join(format!("{RECENT}.part"));
        std::fs::write(&part, serde_json::to_vec_pretty(&names)?)?;
        std::fs::rename(&part, path)
    }
}

/// Whether two paths name one file for the person: letters composed or not (PLT-NFR-VI-02),
/// and in capitals or not where the system does not tell them apart.
fn same(a: &Path, b: &Path) -> bool {
    let key = |p: &Path| {
        let name: String = p.to_string_lossy().nfc().collect();
        if cfg!(any(windows, target_os = "macos")) {
            name.to_lowercase()
        } else {
            name
        }
    };
    key(a) == key(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dot_in_a_name_is_not_its_ending() {
        let docx = |name: &str| with_ending(Path::new(name), "docx");
        assert_eq!(docx("Bản 1.2"), Path::new("Bản 1.2.docx"));
        assert_eq!(docx("Bản 1.2.DOCX"), Path::new("Bản 1.2.DOCX"));
        assert!(ends_in(Path::new("a.PDF"), "pdf") && !ends_in(Path::new("pdf"), "pdf"));
    }

    // WRD-F10.8; PLT-NFR-VI-02, Scenario: Tên tệp tạo trên macOS
    #[test]
    fn one_file_named_in_nfc_and_nfd_is_listed_once() {
        let nfd: String = "/Tài liệu/Báo cáo.docx".nfd().collect();
        assert!(same(Path::new("/Tài liệu/Báo cáo.docx"), Path::new(&nfd)));
        assert!(!same(
            Path::new("/Báo cáo.docx"),
            Path::new("/Bao cao.docx")
        ));
    }
}
