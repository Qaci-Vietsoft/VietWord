//! Integration tests for `vs-ai-client`, by requirement code of `platform-update-ai-byok-mcp`.
//! The provider is a small server on this computer; no test leaves it.

mod accounts;
mod chatgpt;
mod gate;
mod mock;
mod org;
mod program;
mod shield;
mod sign_in;
mod wire;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use vs_ai_client::{Ai, MemoryKeys, Message, Policy, Provider, Request, Role, Secret, check};

const DAY: &str = "14/12/2026";

fn request(text: &str) -> Request {
    Request {
        task: "Thử".into(),
        system: "Bạn giúp viết tiếng Việt.".into(),
        messages: vec![Message {
            role: Role::Person,
            text: text.into(),
        }],
        expect_chars: 200,
    }
}

fn temp_dir() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("vs-ai-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    dir
}

fn open(dir: &Path, policy: Policy) -> Ai {
    Ai::open(dir, policy, Box::new(MemoryKeys::default()))
}

/// An AI connected to `provider`, with the consent given.
fn connect(provider: &Provider, key: Option<Secret>, model: &str) -> Ai {
    let mut ai = open(&temp_dir(), Policy::default());
    let checked = check(provider, key).expect("the provider answers");
    ai.connect(&checked, model).expect("connected");
    ai.consent(provider, "hôm nay").expect("saved");
    ai
}
