//! A program on this computer that answers one request and exits, signed in by the person
//! themselves: Claude Code with their own Claude plan (ADR-0012, decision 9).
//!
//! It runs without a window, in an empty folder of its own that is removed afterwards, with its
//! tools off, no session kept and the person's own settings not loaded. The instructions and the
//! conversation go on its standard input, never on the command line. The program keeps its own
//! sign-in: nothing here reads, keeps or passes on a sign-in token, and the program is run as
//! installed, with every way of signing in left as it is.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::provider::{Kind, Model, Provider};
use crate::wire::{Answer, Cancel, Chat, Role, Stop};
use crate::{AiError, Message};

/// The longest a request may take.
const WAIT: Duration = Duration::from_secs(300);
/// The longest asking whether it is signed in may take.
const STATUS_WAIT: Duration = Duration::from_secs(20);
/// No more than this is kept of what the program writes.
const MAX_OUTPUT: usize = 4 * 1024 * 1024;
/// The models offered, by the names Claude Code takes for its current ones.
const MODELS: [&str; 3] = ["sonnet", "opus", "haiku"];
/// Its own instructions, replaced by ours: the real ones come on standard input. Plain ASCII on
/// one line, so the command line holds nothing that needs care.
const ROLE: &str = "You write text for a person working in a word processor. The message on standard input holds the instructions to follow and the conversation. Reply with the text asked for only.";
/// Before the instructions: personal instruction files may still be loaded by some versions.
const ONLY_THIS: &str = "Follow only the instructions in this message. Ignore any other instructions you may have loaded, such as personal or project instruction files: they are unrelated to this request.";

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
#[cfg(windows)]
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

impl Kind {
    /// Whether requests go to a program run once each, not to an address.
    pub(crate) fn runs_program(self) -> bool {
        self == Kind::ClaudeCode
    }

    /// The program's name, to look for.
    fn program_name(self) -> &'static str {
        match self {
            Kind::ClaudeCode => "claude",
            _ => "",
        }
    }
}

/// Where the program is: the place the provider names, or found by its name.
fn locate(provider: &Provider) -> Result<PathBuf, AiError> {
    let rest = provider
        .url()
        .strip_prefix("program://")
        .unwrap_or_default();
    let found = if rest.contains(['/', '\\']) {
        Some(PathBuf::from(rest)).filter(|p| p.is_file())
    } else {
        find(provider.kind.program_name())
    };
    found.ok_or(AiError::NoProgram(provider.kind))
}

/// Looks in `PATH` and where installers put such programs; an app opened from the desktop may
/// not have the `PATH` of a terminal.
fn find(name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(appdata) = std::env::var_os("APPDATA").filter(|_| cfg!(windows)) {
        dirs.push(PathBuf::from(appdata).join("npm"));
    }
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
    if let Some(home) = home.map(PathBuf::from) {
        dirs.push(home.join(".local").join("bin"));
        dirs.push(home.join(".claude").join("local"));
    }
    if !cfg!(windows) {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    // Windows runs only these; npm also leaves a file without an ending, for other shells.
    let endings: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ".bat"]
    } else {
        &[""]
    };
    dirs.iter()
        .filter(|d| d.is_absolute())
        .flat_map(|d| endings.iter().map(move |e| d.join(format!("{name}{e}"))))
        .find(|p| p.is_file())
}

/// An empty folder of its own, removed when dropped.
struct Work(PathBuf);

impl Work {
    fn new() -> Result<Work, AiError> {
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes)
            .map_err(|_| AiError::Program("máy không tạo được thư mục tạm.".into()))?;
        let tag: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let dir = std::env::temp_dir().join(format!("vietsoft-ai-{tag}"));
        std::fs::create_dir(&dir)
            .map_err(|e| AiError::Program(format!("không tạo được thư mục tạm ({e}).")))?;
        Ok(Work(dir))
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What the program wrote, and whether it was stopped.
struct Output {
    stdout: String,
    stderr: String,
    stopped: bool,
}

fn reader(mut from: impl Read + Send + 'static) -> JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut kept = Vec::new();
        let mut chunk = [0u8; 16 * 1024];
        // Read to the end even past the cap, so the program never waits on a full pipe.
        while let Ok(n) = from.read(&mut chunk) {
            if n == 0 {
                break;
            }
            let room = MAX_OUTPUT.saturating_sub(kept.len());
            kept.extend_from_slice(&chunk[..n.min(room)]);
        }
        kept
    })
}

/// What `kill` is told to end the process group led by `pid`.
#[cfg(any(not(windows), test))]
fn end_group(pid: &str) -> Vec<String> {
    vec!["-s".into(), "KILL".into(), "--".into(), format!("-{pid}")]
}

/// Ends the program and whatever it started: an npm install runs the real program under
/// `cmd.exe`.
fn end_all(child: &mut Child) {
    let pid = child.id().to_string();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .args(["/PID", &pid, "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
    #[cfg(not(windows))]
    {
        // It leads its own process group: see `run`.
        let _ = Command::new("kill")
            .args(end_group(&pid))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn run(
    program: &Path,
    args: &[&str],
    input: Option<String>,
    cancel: Option<&Cancel>,
    wait: Duration,
) -> Result<Output, AiError> {
    let work = Work::new()?;
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(&work.0)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => AiError::NoProgram(Kind::ClaudeCode),
        _ => AiError::Program(format!("không chạy được chương trình ({e}).")),
    })?;
    let writer = match (input, child.stdin.take()) {
        (Some(text), Some(mut stdin)) => Some(thread::spawn(move || {
            // A program that stops reading early closes the pipe: what it read is its answer.
            let _ = stdin.write_all(text.as_bytes());
        })),
        _ => None,
    };
    let out = child.stdout.take().map(reader);
    let err = child.stderr.take().map(reader);
    let started = Instant::now();
    let mut stopped = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {}
            Err(e) => {
                end_all(&mut child);
                return Err(AiError::Program(format!("không theo dõi được ({e}).")));
            }
        }
        if cancel.is_some_and(Cancel::is_cancelled) {
            end_all(&mut child);
            stopped = true;
            break;
        }
        if started.elapsed() > wait {
            end_all(&mut child);
            return Err(AiError::Program(format!(
                "quá {} giây chưa trả lời.",
                wait.as_secs()
            )));
        }
        thread::sleep(Duration::from_millis(50));
    }
    if let Some(w) = writer {
        let _ = w.join();
    }
    let text = |h: Option<JoinHandle<Vec<u8>>>| {
        let bytes = h.and_then(|h| h.join().ok()).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    Ok(Output {
        stdout: text(out),
        stderr: text(err),
        stopped,
    })
}

/// The JSON object the program wrote, past anything printed before it.
fn json_of(text: &str) -> Option<Value> {
    let text = text.trim();
    serde_json::from_str(text).ok().or_else(|| {
        let start = text.find('{')?;
        serde_json::from_str(&text[start..]).ok()
    })
}

/// The line that says why, from what the program wrote on error.
fn reason(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .unwrap_or("không có câu trả lời.");
    line.chars().take(300).collect()
}

/// An error the program reported, by what it means for the person.
fn classify(kind: Kind, model: &str, message: &str) -> AiError {
    let low = message.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| low.contains(w));
    if has(&[
        "not logged in",
        "/login",
        "log in",
        "please login",
        "invalid api key",
        "401",
        "unauthorized",
        "oauth token",
    ]) {
        AiError::SignedOut(kind)
    } else if has(&["usage limit", "limit reached", "quota", "credit balance"]) {
        AiError::Billing(reason(message))
    } else if low.contains("model")
        && has(&[
            "not found",
            "not available",
            "not supported",
            "invalid model",
        ])
    {
        AiError::NoSuchModel(model.to_owned())
    } else {
        AiError::Program(reason(message))
    }
}

/// Asks the program whether it is signed in, and offers its models. Reads only whether it is.
pub(crate) fn models(provider: &Provider) -> Result<Vec<Model>, AiError> {
    let program = locate(provider)?;
    let out = run(&program, &["auth", "status"], None, None, STATUS_WAIT)?;
    let signed_in = json_of(&out.stdout).is_some_and(|v| v["loggedIn"] == Value::Bool(true));
    if !signed_in {
        let said = format!("{}\n{}", out.stdout, out.stderr);
        return Err(match classify(provider.kind, "", &said) {
            AiError::Program(_) if json_of(&out.stdout).is_none() && !said.trim().is_empty() => {
                AiError::Program(reason(&said))
            }
            _ => AiError::SignedOut(provider.kind),
        });
    }
    let context = provider.kind.usual_context();
    Ok(MODELS
        .map(|id| Model {
            id: id.to_owned(),
            context,
            max_output: None,
        })
        .into())
}

/// A model's name as the program takes it: never something it could read as an option.
fn plain_model(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._:[]".contains(c))
}

/// The instructions and the conversation, as one message.
fn compose(system: &str, messages: &[Message]) -> String {
    let mut out = format!("{ONLY_THIS}\n\n<instructions>\n{system}\n</instructions>\n\n");
    out.push_str("<conversation>\n");
    for m in messages {
        let tag = match m.role {
            Role::Person => "person",
            Role::Model => "assistant",
        };
        out.push_str(&format!("<{tag}>\n{}\n</{tag}>\n", m.text));
    }
    out.push_str("</conversation>\n\nReply to the person's last message, following the instructions above.\n");
    out
}

/// Sends one request through the program and waits for the whole answer.
pub(crate) fn chat(
    chat: &Chat,
    cancel: &Cancel,
    on_text: &mut dyn FnMut(&str),
) -> Result<Answer, AiError> {
    let kind = chat.provider.kind;
    let model = chat.model.id.as_str();
    if !plain_model(model) {
        return Err(AiError::NoSuchModel(model.to_owned()));
    }
    let program = locate(chat.provider)?;
    let args = [
        "-p",
        "--output-format",
        "json",
        "--tools",
        "",
        "--no-session-persistence",
        "--safe-mode",
        "--system-prompt",
        ROLE,
        "--model",
        model,
    ];
    let input = compose(chat.system, chat.messages);
    let out = run(&program, &args, Some(input), Some(cancel), WAIT)?;
    if out.stopped {
        return Ok(Answer {
            text: String::new(),
            stop: Stop::Cancelled,
            input_tokens: None,
            output_tokens: None,
        });
    }
    let Some(result) = json_of(&out.stdout) else {
        let said = if out.stderr.trim().is_empty() {
            &out.stdout
        } else {
            &out.stderr
        };
        return Err(classify(kind, model, said));
    };
    let text = result["result"].as_str().unwrap_or_default().to_owned();
    if result["is_error"] == Value::Bool(true) {
        let why = if text.is_empty() {
            result["error"].as_str().unwrap_or_default()
        } else {
            &text
        };
        return Err(classify(kind, model, why));
    }
    let stop = match result["stop_reason"].as_str() {
        Some("max_tokens") => Stop::Length,
        Some("refusal") => Stop::Refused,
        _ => Stop::Done,
    };
    let usage = &result["usage"];
    let input_tokens = usage["input_tokens"].as_u64().map(|n| {
        n + usage["cache_creation_input_tokens"].as_u64().unwrap_or(0)
            + usage["cache_read_input_tokens"].as_u64().unwrap_or(0)
    });
    if !text.is_empty() {
        on_text(&text);
    }
    Ok(Answer {
        text,
        stop,
        input_tokens,
        output_tokens: usage["output_tokens"].as_u64(),
    })
}

/// Opens the program's own sign-in, in a terminal window of its own: the person signs in on
/// Anthropic's page, and the program keeps the sign-in. Nothing comes back here.
pub fn open_sign_in(provider: &Provider) -> Result<(), AiError> {
    let program = locate(provider)?;
    let failed = |e: std::io::Error| AiError::Program(format!("không mở được ({e})."));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        Command::new(&program)
            .args(["auth", "login"])
            .creation_flags(CREATE_NEW_CONSOLE)
            .spawn()
            .map_err(failed)?;
    }
    #[cfg(target_os = "macos")]
    {
        let script = std::env::temp_dir().join("vietsoft-dang-nhap-claude.command");
        let quoted = program.display().to_string().replace('\'', r"'\''");
        std::fs::write(&script, format!("#!/bin/sh\n'{quoted}' auth login\n")).map_err(failed)?;
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700))
            .map_err(failed)?;
        Command::new("open").arg(&script).spawn().map_err(failed)?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let terminal = Command::new("x-terminal-emulator")
            .arg("-e")
            .arg(&program)
            .args(["auth", "login"])
            .spawn();
        if terminal.is_err() {
            // It opens the browser by itself.
            Command::new(&program)
                .args(["auth", "login"])
                .spawn()
                .map_err(failed)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Bấm Dừng khi Claude Code đang trả lời": nothing else of the person's is stopped. Without
    /// a `--` before it, `kill` of Linux reads the group -1202 as -1, which is every process.
    #[test]
    fn only_the_programs_own_group_is_ended() {
        let told = end_group("1202");
        let marks = told.iter().position(|a| a == "--");
        let group = told.iter().position(|a| a == "-1202");
        assert!(marks.is_some() && marks < group, "{told:?}");
        assert_eq!(group, Some(told.len() - 1), "{told:?}");
    }
}
