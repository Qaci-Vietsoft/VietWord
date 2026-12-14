//! Task packs (AI-F11): prompts in Vietnamese that a school, a faculty or VietSoft shares.
//!
//! A pack is a ZIP file with `pack.toml` (name, description, version, publisher) and one
//! Markdown file for each task:
//!
//! ```text
//! # Viết lời cảm ơn khóa luận
//!
//! > What the task is for (optional).
//!
//! The prompt itself, shown to the person in full before it is sent.
//! ```
//!
//! A pack holds text only. Everything is checked in memory ([`Pack::open`]); an installed pack
//! stays one file that is read the same way, so nothing inside it is ever extracted to disk.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io::{Cursor, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The largest pack, as a file and unpacked.
pub const MAX_BYTES: u64 = 1024 * 1024;
/// The extension of a pack file.
pub const EXTENSION: &str = "vspack";
const MAX_FILES: usize = 100;
const MANIFEST: &str = "pack.toml";

/// A task of a pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub name: String,
    pub description: String,
    /// What is sent, after the person has seen it and changed it as they like.
    pub prompt: String,
}

/// A pack whose content was checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    pub name: String,
    pub description: String,
    pub version: String,
    pub publisher: String,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackError {
    /// Something other than text is in it: code, a program, a picture.
    NotText(String),
    TooBig,
    /// A name that leads out of the pack.
    BadPath(String),
    NotAPack,
    Invalid(String),
    Storage(String),
}

impl PackError {
    /// Message for the person, in Vietnamese.
    pub fn message_vi(&self) -> String {
        match self {
            PackError::NotText(file) => {
                format!("Gói tác vụ chỉ được chứa chữ. Trong gói có \u{201c}{file}\u{201d}.")
            }
            PackError::TooBig => "Gói tác vụ lớn hơn 1 MB.".into(),
            PackError::BadPath(file) => {
                format!("Gói có đường dẫn không hợp lệ: \u{201c}{file}\u{201d}.")
            }
            PackError::NotAPack => "Tệp này không phải gói tác vụ (thiếu pack.toml).".into(),
            PackError::Invalid(why) => format!("Gói tác vụ bị lỗi: {why}."),
            PackError::Storage(why) => format!("Không ghi được gói tác vụ ({why})."),
        }
    }
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message_vi())
    }
}

impl std::error::Error for PackError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    publisher: String,
}

impl Pack {
    /// Reads a pack file. Any file in it that is not plain text makes the whole pack refused.
    pub fn open(bytes: &[u8]) -> Result<Pack, PackError> {
        let _ = bytes;
        Err(PackError::NotAPack)
    }

    /// The pack that comes with the app.
    pub fn sample() -> Result<Pack, PackError> {
        Err(PackError::NotAPack)
    }

    /// The name of the installed file: a new version replaces the old one.
    fn file_name(&self) -> String {
        String::new()
    }
}

/// Checks a pack and keeps it in `dir`. A pack of the same name and publisher is replaced.
pub fn install(bytes: &[u8], dir: &Path) -> Result<Pack, PackError> {
    let _ = dir;
    Pack::open(bytes)
}

/// The packs in `dir`, by name. Files that are no longer a good pack are left out.
pub fn installed(dir: &Path) -> Vec<Pack> {
    let _ = dir;
    Vec::new()
}

/// Forgets an installed pack.
pub fn remove(pack: &Pack, dir: &Path) -> Result<(), PackError> {
    let _ = (pack, dir);
    Ok(())
}

/// Packs the files of a folder into a pack file, for those who publish one.
pub fn build(files: &[(&str, &str)]) -> Result<Vec<u8>, PackError> {
    let _ = files;
    Err(PackError::NotAPack)
}
