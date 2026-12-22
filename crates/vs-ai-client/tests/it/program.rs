//! Claude Code on this computer, signed in with the person's own Claude plan: found, asked
//! whether it is signed in, run without a window in an empty folder with the text on stdin
//! (requirement "Dùng Claude Code đã đăng nhập trên máy", AI-F01, AI-F02).
//!
//! The program here is a stand-in that writes down how it was run, so no test reaches anyone's
//! account.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::{DAY, open, request, temp_dir};
use vs_ai_client::{AiError, Cancel, Kind, Policy, Provider, Status, Stop, check};

const SIGNED_IN: &str = r#"{"loggedIn":true,"authMethod":"claude.ai"}"#;
const SIGNED_OUT: &str = r#"{"loggedIn":false}"#;
const REPLY: &str = r#"{"type":"result","subtype":"success","is_error":false,"result":"Hà Nội là thủ đô của Việt Nam.","stop_reason":"end_turn","usage":{"input_tokens":12,"cache_creation_input_tokens":0,"cache_read_input_tokens":100,"output_tokens":9}}"#;

/// A stand-in `claude`: it writes its arguments, its folder, the files in it and what came on
/// stdin next to itself, and answers with `auth.json` or `reply.json`. With a file `slow` it
/// first waits a minute.
struct Fake {
    dir: PathBuf,
    program: PathBuf,
}

impl Fake {
    fn new(auth: &str, reply: &str) -> Fake {
        let dir = temp_dir();
        let program = write_program(&dir);
        std::fs::write(dir.join("auth.json"), auth).expect("written");
        std::fs::write(dir.join("reply.json"), reply).expect("written");
        Fake { dir, program }
    }

    fn provider(&self) -> Provider {
        Provider::program(Kind::ClaudeCode, &self.program)
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.join(name)).unwrap_or_default()
    }
}

#[cfg(windows)]
fn write_program(dir: &Path) -> PathBuf {
    let d = dir.display();
    let script = format!(
        "@echo off\r\n\
         echo(%*>\"{d}\\args.txt\"\r\n\
         cd>\"{d}\\cwd.txt\"\r\n\
         dir /b /a>\"{d}\\files.txt\" 2>nul\r\n\
         if \"%1\"==\"auth\" goto auth\r\n\
         findstr \"^\" >\"{d}\\stdin.txt\"\r\n\
         if exist \"{d}\\slow\" ping -n 60 127.0.0.1 >nul\r\n\
         type \"{d}\\reply.json\"\r\n\
         exit /b 0\r\n\
         :auth\r\n\
         type \"{d}\\auth.json\"\r\n"
    );
    let program = dir.join("claude.cmd");
    std::fs::write(&program, script).expect("written");
    program
}

#[cfg(not(windows))]
fn write_program(dir: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let d = dir.display();
    let script = format!(
        "#!/bin/sh\n\
         for a in \"$@\"; do printf '%s ' \"$a\"; done >'{d}/args.txt'\n\
         pwd >'{d}/cwd.txt'\n\
         ls -A >'{d}/files.txt'\n\
         if [ \"$1\" = auth ]; then cat '{d}/auth.json'; exit 0; fi\n\
         cat >'{d}/stdin.txt'\n\
         if [ -e '{d}/slow' ]; then sleep 60; fi\n\
         cat '{d}/reply.json'\n"
    );
    let program = dir.join("claude");
    std::fs::write(&program, script).expect("written");
    let mut perms = std::fs::metadata(&program).expect("there").permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&program, perms).expect("set");
    program
}

/// Connected to the stand-in with the consent given, ready to send.
fn ready(fake: &Fake) -> vs_ai_client::Ai {
    let provider = fake.provider();
    let mut ai = open(&temp_dir(), Policy::default());
    let checked = check(&provider, None).expect("signed in");
    ai.connect(&checked, "sonnet").expect("connected");
    ai.consent(&provider, "hôm nay").expect("saved");
    ai
}

/// "Đã đăng nhập Claude Code": the models are there to pick without any key, and the key store
/// gets nothing.
#[test]
fn a_signed_in_claude_code_offers_its_models_without_a_key() {
    let fake = Fake::new(SIGNED_IN, REPLY);
    let provider = fake.provider();
    let checked = check(&provider, None).expect("signed in");
    let ids: Vec<&str> = checked.models.iter().map(|m| m.id.as_str()).collect();
    for alias in ["sonnet", "opus", "haiku"] {
        assert!(ids.contains(&alias), "{ids:?}");
    }
    assert!(fake.read("args.txt").contains("auth"));

    let ai = ready(&fake);
    assert!(matches!(ai.status(), Status::Ready { .. }));
    assert!(matches!(ai.key(&provider), Ok(None)));
    // The text goes to Anthropic: it is not a model on this computer.
    assert!(!provider.is_local());
}

/// "Chưa đăng nhập Claude Code": said in Vietnamese, as its own case, so the app can offer to
/// sign in.
#[test]
fn a_signed_out_claude_code_is_told_apart() {
    let fake = Fake::new(SIGNED_OUT, REPLY);
    let error = check(&fake.provider(), None).expect_err("signed out");
    assert_eq!(error, AiError::SignedOut(Kind::ClaudeCode));
    assert!(error.message_vi().contains("chưa đăng nhập"), "{error}");
}

/// "Chưa cài Claude Code": no program, said at once, nothing installed.
#[test]
fn a_missing_claude_code_is_reported_as_not_installed() {
    let dir = temp_dir();
    let missing = dir.join("không-có").join("claude.cmd");
    let started = Instant::now();
    let error = check(&Provider::program(Kind::ClaudeCode, &missing), None).expect_err("none");
    assert_eq!(error, AiError::NoProgram(Kind::ClaudeCode));
    assert!(error.message_vi().contains("Chưa tìm thấy"), "{error}");
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(!dir.join("không-có").exists());
    // Where to read how to install it, never the chat product's sign-in.
    let page = Kind::ClaudeCode.sign_in_url().expect("a page");
    assert!(
        page.starts_with("https://") && !page.contains("claude.ai"),
        "{page}"
    );
}

/// "Chạy cô lập": tools off, no session kept, the person's own settings not loaded, in an empty
/// folder gone afterwards; the document's text on stdin and not on the command line.
#[test]
fn a_request_runs_isolated_with_the_text_on_stdin() {
    let fake = Fake::new(SIGNED_IN, REPLY);
    let ai = ready(&fake);
    // Composed letters (NFD), as text pasted from some programs comes.
    let text = "Tóm tắt: Ha\u{300} Nô\u{323}i là thủ đô.";
    let prepared = ai.prepare(request(text), DAY).expect("ready");
    let answer = prepared
        .send(&Cancel::default(), &mut |_| {})
        .expect("an answer");

    assert_eq!(answer.text, "Hà Nội là thủ đô của Việt Nam.");
    assert_eq!(answer.stop, Stop::Done);
    assert_eq!(answer.output_tokens, Some(9));
    assert!(answer.input_tokens.is_some_and(|n| n >= 12));

    let args = fake.read("args.txt");
    for flag in [
        "-p",
        "--output-format",
        "json",
        "--tools",
        "--no-session-persistence",
        "--safe-mode",
        "--model",
        "sonnet",
    ] {
        assert!(args.split_whitespace().any(|a| a == flag), "{flag}: {args}");
    }
    #[cfg(windows)]
    assert!(args.contains("--tools \"\""), "{args}");
    assert!(!args.contains("thủ đô") && !args.contains("Nô"), "{args}");

    let stdin = fake.read("stdin.txt");
    assert!(stdin.contains(text), "{stdin}");
    assert!(stdin.contains("Bạn giúp viết tiếng Việt."), "{stdin}");

    let cwd = PathBuf::from(fake.read("cwd.txt").trim());
    // On macOS the temp folder is a link (/var -> /private/var) and `pwd`
    // reports the resolved path, so either spelling is the temp folder.
    let tmp = std::env::temp_dir();
    let in_tmp = cwd.starts_with(&tmp) || tmp.canonicalize().is_ok_and(|t| cwd.starts_with(t));
    assert!(in_tmp, "{} is not in {}", cwd.display(), tmp.display());
    assert_ne!(cwd, fake.dir);
    assert!(
        !cwd.exists(),
        "the folder is left behind: {}",
        cwd.display()
    );
    assert_eq!(fake.read("files.txt").trim(), "");
}

/// "Bấm Dừng khi Claude Code đang trả lời": the program and what it started end within seconds.
#[test]
fn stop_ends_claude_code_within_seconds() {
    let fake = Fake::new(SIGNED_IN, REPLY);
    std::fs::write(fake.dir.join("slow"), "").expect("written");
    let ai = ready(&fake);
    let prepared = ai
        .prepare(request("Viết lại đoạn này."), DAY)
        .expect("ready");
    let cancel = Cancel::default();
    let stop = cancel.clone();
    let stopper = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        stop.cancel();
    });
    let started = Instant::now();
    let result = prepared.send(&cancel, &mut |_| {});
    stopper.join().expect("joined");
    assert!(
        started.elapsed() < Duration::from_secs(15),
        "{:?}",
        started.elapsed()
    );
    assert!(
        matches!(result, Ok(ref a) if a.stop == Stop::Cancelled),
        "{result:?}"
    );
}

/// An error the program reports is shown as it said it, and a lost sign-in is told apart.
#[test]
fn an_error_from_claude_code_is_shown() {
    let fake = Fake::new(
        SIGNED_IN,
        r#"{"type":"result","subtype":"success","is_error":true,"result":"Not logged in · Please run /login"}"#,
    );
    let ai = ready(&fake);
    let prepared = ai.prepare(request("Chào bạn."), DAY).expect("ready");
    let error = prepared
        .send(&Cancel::default(), &mut |_| {})
        .expect_err("fails");
    assert_eq!(error, AiError::SignedOut(Kind::ClaudeCode));

    std::fs::write(
        fake.dir.join("reply.json"),
        r#"{"type":"result","is_error":true,"result":"Mô hình đang bận, thử lại sau."}"#,
    )
    .expect("written");
    let error = prepared
        .send(&Cancel::default(), &mut |_| {})
        .expect_err("fails");
    assert!(error.message_vi().contains("Mô hình đang bận"), "{error}");
}

/// The plan is not paid by the token: a daily cost cap with no price does not stop it, while
/// the consent and the masking of personal data still apply, since the text leaves the
/// computer.
#[test]
fn claude_code_asks_consent_and_masks_but_has_no_token_cost() {
    let fake = Fake::new(SIGNED_IN, REPLY);
    let provider = fake.provider();
    let mut ai = open(&temp_dir(), Policy::default());
    let checked = check(&provider, None).expect("signed in");
    ai.connect(&checked, "sonnet").expect("connected");
    ai.update(|s| s.daily_cap = Some(20_000.0)).expect("saved");
    let asked = ai
        .prepare(request("Chào bạn."), DAY)
        .expect_err("needs consent");
    assert!(matches!(asked, AiError::NeedsConsent(_)), "{asked:?}");

    ai.consent(&provider, "hôm nay").expect("saved");
    let text = "Gọi chị Lan số 0912 345 678 nhé.";
    let prepared = ai.prepare(request(text), DAY).expect("no price needed");
    assert!(prepared.masked > 0);
    assert!(!prepared.outgoing().contains("0912 345 678"));
    assert_eq!(prepared.estimate.cost, None);
}

/// The organization's policy treats it as a provider away from this computer.
#[test]
fn a_policy_of_local_models_only_refuses_claude_code() {
    let fake = Fake::new(SIGNED_IN, REPLY);
    let policy = Policy {
        allowed: vs_ai_client::Allowed::LocalOnly,
        ..Policy::default()
    };
    assert!(!policy.allows(&fake.provider()));
    let only_claude_code = Policy {
        allowed: vs_ai_client::Allowed::Only(vec![Kind::ClaudeCode]),
        ..Policy::default()
    };
    assert!(only_claude_code.allows(&fake.provider()));
}
