//! The small JSON files of the AI settings.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::AiError;

/// Reads a file, or gives the default when it is missing or damaged.
pub(crate) fn load<T: Default + DeserializeOwned>(dir: &Path, name: &str) -> T {
    let raw = fs::read(dir.join(name)).unwrap_or_default();
    serde_json::from_slice(&raw).unwrap_or_default()
}

/// Writes through a file next to it, so a crash never leaves half a file.
pub(crate) fn save<T: Serialize>(dir: &Path, name: &str, value: &T) -> Result<(), AiError> {
    let write = || {
        let text = serde_json::to_vec_pretty(value)?;
        fs::create_dir_all(dir)?;
        let part = dir.join(format!("{name}.part"));
        fs::write(&part, text)?;
        fs::rename(&part, dir.join(name))
    };
    write().map_err(|e| failed(&e))
}

pub(crate) fn remove(dir: &Path, name: &str) -> Result<(), AiError> {
    for path in [dir.join(name), dir.join(format!("{name}.part"))] {
        match fs::remove_file(&path) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(failed(&e)),
            _ => {}
        }
    }
    Ok(())
}

fn failed(e: &std::io::Error) -> AiError {
    AiError::Storage(format!("Không ghi được cài đặt AI ({e})."))
}
