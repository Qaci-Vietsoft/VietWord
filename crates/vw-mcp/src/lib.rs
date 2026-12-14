//! The VietSoft MCP gate (L5): how agents outside VietWord read and change the open document.
//!
//! - [`Gate`] decides what an agent may do and runs the tools on a [`Host`], the program with
//!   the document open. Changes go through `vw-engine` as tracked changes under the agent's
//!   name;
//! - [`Server`] is the door on this computer, which the app opens only when the person turns it
//!   on;
//! - [`stdio`] is for agents that start a program and talk to its input and output.
//!
//! Off by default, this computer only, a token on every request, nothing from web pages, and
//! sensitive matters answered by the person in VietWord's own window (AI-F10, AR-06).

pub mod folders;
mod gate;
mod headless;
mod http;
pub mod rpc;
pub mod stdio;
pub mod tools;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub use gate::{AgentInfo, Ask, Gate, Host, MAX_BATCHES, MAX_COMMANDS, Question, ToolError};
pub use headless::Headless;
pub use http::{Jobs, PATH, Server};
pub use tools::ToolCall;

/// The port the gate asks for first.
pub const PORT: u16 = 17_650;
/// Where the token is in the operating system's key store.
pub const KEY_SERVICE: &str = "VietSoft";
pub const KEY_ACCOUNT: &str = "mcp-gate-token";

/// 256 random bits in hexadecimal; empty, which the gate never accepts, when the system has no
/// random numbers to give.
pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    if getrandom::fill(&mut bytes).is_err() {
        return String::new();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The folder for VietWord's settings, for this person on this computer.
pub fn settings_dir() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let absolute = |p: &PathBuf| p.is_absolute();
    let base = if cfg!(windows) {
        var("APPDATA").filter(absolute)?
    } else if cfg!(target_os = "macos") {
        var("HOME")
            .filter(absolute)?
            .join("Library/Application Support")
    } else {
        var("XDG_CONFIG_HOME")
            .filter(absolute)
            .or_else(|| Some(var("HOME").filter(absolute)?.join(".config")))?
    };
    Some(base.join("VietSoft").join("VietWord"))
}

const DOOR: &str = "mcp-port";

/// Tells the stdio bridge where the gate is; None when it closes.
pub fn announce(dir: &Path, port: Option<u16>) -> io::Result<()> {
    let file = dir.join(DOOR);
    match port {
        Some(port) => {
            fs::create_dir_all(dir)?;
            fs::write(file, port.to_string())
        }
        None => match fs::remove_file(file) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
    }
}

/// The port the app announced, if its gate is open.
pub fn announced(dir: &Path) -> Option<u16> {
    let text = fs::read_to_string(dir.join(DOOR)).ok()?;
    text.trim().parse().ok()
}
