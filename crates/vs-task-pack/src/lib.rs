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

use std::fmt;
use std::fs;
use std::io::{Cursor, ErrorKind, Read, Write};
use std::path::Path;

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
        if bytes.len() as u64 > MAX_BYTES {
            return Err(PackError::TooBig);
        }
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| PackError::NotAPack)?;
        if zip.len() > MAX_FILES {
            return Err(PackError::TooBig);
        }
        let mut left = MAX_BYTES;
        let mut files = Vec::new();
        for i in 0..zip.len() {
            let unreadable = |e: zip::result::ZipError| PackError::Invalid(e.to_string());
            let file = zip.by_index(i).map_err(unreadable)?;
            let name = file.name().map_err(unreadable)?.into_owned();
            check_path(&name)?;
            if file.is_dir() {
                continue;
            }
            if file.is_symlink() || !(name == MANIFEST || name.ends_with(".md")) {
                return Err(PackError::NotText(name));
            }
            // Read one byte past the limit at most, whatever size the file claims to have.
            let mut raw = Vec::new();
            let read = file.take(left + 1).read_to_end(&mut raw);
            read.map_err(|e| PackError::Invalid(format!("{name}: {e}")))?;
            left = left
                .checked_sub(raw.len() as u64)
                .ok_or(PackError::TooBig)?;
            let text = plain_text(raw).ok_or_else(|| PackError::NotText(name.clone()))?;
            files.push((name, text));
        }
        Pack::from_files(&files)
    }

    fn from_files(files: &[(String, String)]) -> Result<Pack, PackError> {
        let manifest = files.iter().find(|(n, _)| n == MANIFEST);
        let (_, manifest) = manifest.ok_or(PackError::NotAPack)?;
        let m: Manifest = toml::from_str(manifest)
            .map_err(|e| PackError::Invalid(format!("pack.toml: {}", e.message())))?;
        let one_line = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let name = one_line(&m.name);
        if name.is_empty() {
            return Err(PackError::Invalid("gói chưa có tên".into()));
        }
        let tasks = files.iter().filter(|(n, _)| n != MANIFEST);
        let tasks: Vec<Task> = tasks
            .map(|(n, text)| task(n, text))
            .collect::<Result<_, _>>()?;
        if tasks.is_empty() {
            return Err(PackError::Invalid("gói không có tác vụ nào".into()));
        }
        Ok(Pack {
            name,
            description: one_line(&m.description),
            version: one_line(&m.version),
            publisher: one_line(&m.publisher),
            tasks,
        })
    }

    /// The pack that comes with the app.
    pub fn sample() -> Result<Pack, PackError> {
        let files = [
            (MANIFEST, include_str!("../samples/vietsoft/pack.toml")),
            (
                "loi-cam-on.md",
                include_str!("../samples/vietsoft/loi-cam-on.md"),
            ),
            (
                "giong-hanh-chinh.md",
                include_str!("../samples/vietsoft/giong-hanh-chinh.md"),
            ),
            (
                "kiem-tra-lap-luan.md",
                include_str!("../samples/vietsoft/kiem-tra-lap-luan.md"),
            ),
        ];
        Pack::open(&build(&files)?)
    }

    /// The name of the installed file: a new version replaces the old one.
    fn file_name(&self) -> String {
        // Letters and digits without marks, so it is a good file name everywhere.
        let plain = |s: &str| -> String {
            let folded = vs_text_vi::fold(s);
            let words = folded.text().split(|c: char| !c.is_ascii_alphanumeric());
            let words: Vec<&str> = words.filter(|w| !w.is_empty()).collect();
            words.join("-").chars().take(60).collect()
        };
        // Names that differ only in marks or signs stay apart by a number made of their letters.
        let sum = format!("{}\n{}", self.publisher, self.name)
            .chars()
            .fold(0u32, |n, c| n.wrapping_mul(31).wrapping_add(u32::from(c)));
        let (publisher, name) = (plain(&self.publisher), plain(&self.name));
        format!("goi-{publisher}-{name}-{sum:08x}.{EXTENSION}")
    }
}

/// Refuses names that could lead out of the pack: the same on every system.
fn check_path(name: &str) -> Result<(), PackError> {
    let parts = name.strip_suffix('/').unwrap_or(name).split('/');
    let good = |p: &str| !p.is_empty() && p != "." && p != ".." && shows(p);
    if name.contains(['\\', ':']) || !parts.into_iter().all(good) {
        return Err(PackError::BadPath(name.to_owned()));
    }
    Ok(())
}

/// The text of a file, or None when it is not text a person could read in full.
fn plain_text(raw: Vec<u8>) -> Option<String> {
    let text = String::from_utf8(raw).ok()?;
    let text = match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_owned(), // the mark some editors put at the start
        None => text,
    };
    let text = text.replace("\r\n", "\n");
    let readable = |c: char| matches!(c, '\n' | '\t') || !is_hidden(c);
    text.chars().all(readable).then_some(text)
}

fn shows(s: &str) -> bool {
    !s.chars().any(is_hidden)
}

/// Characters that do not show, or that change the order of those that do.
fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(c,
            '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}'
            | '\u{e0000}'..='\u{e0fff}')
}

/// A task from its Markdown file.
fn task(file: &str, text: &str) -> Result<Task, PackError> {
    let mut lines = text.trim_start().lines().peekable();
    let heading = lines.peek().and_then(|l| l.strip_prefix("# "));
    let name = match heading.map(str::trim).filter(|n| !n.is_empty()) {
        Some(name) => {
            let name = name.to_owned();
            lines.next();
            name
        }
        None => {
            let last = file.rsplit('/').next().unwrap_or(file);
            last.trim_end_matches(".md").to_owned()
        }
    };
    while lines.next_if(|l| l.trim().is_empty()).is_some() {}
    let mut description = Vec::new();
    while let Some(line) = lines.next_if(|l| l.starts_with('>')) {
        description.push(line.trim_start_matches('>').trim());
    }
    let prompt = lines.collect::<Vec<_>>().join("\n").trim().to_owned();
    if prompt.is_empty() {
        return Err(PackError::Invalid(format!("{file} không có câu lệnh")));
    }
    Ok(Task {
        name,
        description: description.join(" "),
        prompt,
    })
}

fn failed(e: &std::io::Error) -> PackError {
    PackError::Storage(e.to_string())
}

/// Checks a pack and keeps it in `dir`. A pack of the same name and publisher is replaced.
pub fn install(bytes: &[u8], dir: &Path) -> Result<Pack, PackError> {
    let pack = Pack::open(bytes)?;
    let path = dir.join(pack.file_name());
    let write = || {
        fs::create_dir_all(dir)?;
        let part = path.with_extension("part");
        fs::write(&part, bytes)?;
        fs::rename(&part, &path)
    };
    write().map_err(|e| failed(&e))?;
    Ok(pack)
}

/// The packs in `dir`, by name. Files that are no longer a good pack are left out.
pub fn installed(dir: &Path) -> Vec<Pack> {
    let files = fs::read_dir(dir).into_iter().flatten().flatten();
    let mut packs: Vec<Pack> = files
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|p| read(&p).ok())
        .filter_map(|bytes| Pack::open(&bytes).ok())
        .collect();
    packs.sort_by(|a, b| vs_text_vi::collate(&a.name, &b.name));
    packs
}

/// Reads a file that may be a pack, and no more of it than a pack can have.
pub fn read(path: &Path) -> Result<Vec<u8>, PackError> {
    let mut bytes = Vec::new();
    let file = fs::File::open(path).map_err(|e| failed(&e))?;
    let read = file.take(MAX_BYTES + 1).read_to_end(&mut bytes);
    read.map_err(|e| failed(&e))?;
    Ok(bytes)
}

/// Forgets an installed pack.
pub fn remove(pack: &Pack, dir: &Path) -> Result<(), PackError> {
    match fs::remove_file(dir.join(pack.file_name())) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(failed(&e)),
        _ => Ok(()),
    }
}

/// Makes a pack file of names and texts, for those who publish one.
pub fn build(files: &[(&str, &str)]) -> Result<Vec<u8>, PackError> {
    let wrong = |e: &dyn fmt::Display| PackError::Invalid(e.to_string());
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in files {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(*name, options).map_err(|e| wrong(&e))?;
        zip.write_all(text.as_bytes()).map_err(|e| wrong(&e))?;
    }
    Ok(zip.finish().map_err(|e| wrong(&e))?.into_inner())
}
