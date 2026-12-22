//! Which files an agent may name: full paths to `.docx` files on this computer, inside the
//! folders the person chose.

use std::path::{Component, Path, PathBuf, Prefix};

/// A path an agent gave cannot be used at all, whatever the person allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadPath {
    /// Not a full path, or not a file of this computer.
    NotLocal,
    NotDocx,
}

impl BadPath {
    pub fn message_vi(self) -> &'static str {
        match self {
            BadPath::NotLocal => {
                "Đường dẫn phải đầy đủ và nằm trên máy này, ví dụ D:\\Đồ án\\bao-cao.docx."
            }
            BadPath::NotDocx => "Chỉ mở và lưu được tệp .docx.",
        }
    }
}

/// Checks the form of a path without touching the disk: just asking for a network path
/// (`\\server\…`) would already send the person's sign-in to that server.
pub fn check(path: &str) -> Result<PathBuf, BadPath> {
    let p = PathBuf::from(path);
    let mut parts = p.components();
    let rooted = match parts.next() {
        Some(Component::Prefix(prefix)) => {
            matches!(prefix.kind(), Prefix::Disk(_)) && parts.next() == Some(Component::RootDir)
        }
        // Two leading slashes may name a network place on Unix too (`//server/share`).
        Some(Component::RootDir) => !cfg!(windows) && !path.starts_with("//"),
        _ => false,
    };
    let plain = parts.all(|c| match c {
        // A colon after the drive names a hidden stream of another file.
        Component::Normal(n) => !(cfg!(windows) && n.to_string_lossy().contains(':')),
        _ => false,
    });
    if !rooted || !plain || path.chars().any(char::is_control) {
        return Err(BadPath::NotLocal);
    }
    let docx = p
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("docx"));
    if docx { Ok(p) } else { Err(BadPath::NotDocx) }
}

/// The real place of a path, with links followed. A file that is not there yet is placed by the
/// folder it would be in.
pub fn real(path: &Path) -> PathBuf {
    if let Ok(p) = path.canonicalize() {
        return p;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) if parent != path => real(parent).join(name),
        _ => path.to_owned(),
    }
}

/// Whether a file is in one of the folders, by its real place.
pub fn inside(path: &Path, folders: &[PathBuf]) -> bool {
    let path = real(path);
    folders
        .iter()
        .filter_map(|f| f.canonicalize().ok())
        .any(|f| path.starts_with(f))
}

/// A path as the person writes it, without the `\\?\` Windows puts before a real path.
pub fn shown(path: &Path) -> String {
    let s = path.display().to_string();
    s.strip_prefix(r"\\?\").map(str::to_owned).unwrap_or(s)
}
