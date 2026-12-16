//! The list of AI accounts: pick a provider, sign in on its own page for a key, keep several
//! connected and move between them (AI-F01, AI-F02).

use crate::mock::{Mock, Reply};
use crate::{DAY, open, request, temp_dir};
use vs_ai_client::{AiError, Allowed, Kind, Policy, Provider, Secret, Status, check};

fn models(id: &'static str) -> Mock {
    Mock::new(move |r| {
        if r.line.starts_with("GET") {
            return Reply::json(200, &format!(r#"{{"data":[{{"id":"{id}"}}]}}"#));
        }
        Reply::json(404, "{}")
    })
}

fn at(kind: Kind, mock: &Mock) -> Provider {
    Provider::at(kind, &mock.url).expect("an address")
}

/// AI-F01, "Chuyển tài khoản": Claude and a model on this computer are both connected; the
/// person moves between them and is never asked for the Claude key again.
#[test]
fn every_connected_account_is_kept_and_can_be_used_again_without_its_key() {
    let claude = models("mo-hinh-claude");
    let here = models("qwen-tieng-viet");
    let (claude_p, here_p) = (at(Kind::Anthropic, &claude), at(Kind::LmStudio, &here));
    let mut ai = open(&temp_dir(), Policy::default());
    let key = Some(Secret::new("sk-ant-khoa-thu-0123456789"));
    let checked = check(&claude_p, key).expect("models");
    ai.connect(&checked, "mo-hinh-claude").expect("connected");
    let checked = check(&here_p, None).expect("models");
    ai.connect(&checked, "qwen-tieng-viet").expect("connected");

    let accounts = ai.accounts();
    assert!(accounts.contains(&claude_p) && accounts.contains(&here_p));
    let ready = |ai: &vs_ai_client::Ai| match ai.status() {
        Status::Ready { provider, .. } => Some(provider),
        _ => None,
    };
    assert_eq!(ready(&ai), Some(here_p.clone()));

    ai.use_account(&claude_p).expect("switched");
    assert_eq!(ready(&ai), Some(claude_p.clone()));
    assert!(ai.key(&claude_p).expect("read").is_some());
    ai.consent(&claude_p, "hôm nay").expect("saved");
    let p = ai.prepare(request("Viết lại câu này"), DAY).expect("ready");
    assert!(p.outgoing().contains("Viết lại"));
}

/// AI-F01, "Chuyển tài khoản": the list survives closing the app.
#[test]
fn the_accounts_are_remembered_after_the_app_closes() {
    let one = models("mot");
    let two = models("hai");
    let dir = temp_dir();
    let (p1, p2) = (at(Kind::Custom, &one), at(Kind::LmStudio, &two));
    {
        let mut ai = open(&dir, Policy::default());
        for (p, m) in [(&p1, "mot"), (&p2, "hai")] {
            let checked = check(p, None).expect("models");
            ai.connect(&checked, m).expect("connected");
        }
    }
    let ai = open(&dir, Policy::default());
    assert_eq!(ai.accounts(), vec![p1, p2]);
}

/// AI-F02, "Gỡ một tài khoản": removing one forgets its key and leaves the others usable.
#[test]
fn removing_one_account_leaves_the_others() {
    let a = models("mo-hinh-a");
    let b = models("mo-hinh-b");
    let (pa, pb) = (at(Kind::OpenAi, &a), at(Kind::Anthropic, &b));
    let mut ai = open(&temp_dir(), Policy::default());
    for (p, m, k) in [
        (&pa, "mo-hinh-a", "sk-khoa-a-0123456789"),
        (&pb, "mo-hinh-b", "sk-ant-b-0123456789"),
    ] {
        let checked = check(p, Some(Secret::new(k))).expect("models");
        ai.connect(&checked, m).expect("connected");
    }
    ai.disconnect(&pa).expect("removed");
    assert!(!ai.accounts().contains(&pa));
    assert!(ai.key(&pa).expect("read").is_none());
    ai.use_account(&pb).expect("still there");
    assert!(ai.key(&pb).expect("read").is_some());
}

/// AI-F01: only an account connected before can be picked, and only if the organization
/// allows it (AI-F12).
#[test]
fn an_unknown_or_forbidden_account_cannot_be_picked() {
    let a = models("mo-hinh-a");
    let pa = at(Kind::OpenAi, &a);
    let dir = temp_dir();
    {
        let mut ai = open(&dir, Policy::default());
        assert_eq!(ai.use_account(&pa), Err(AiError::NotConnected));
        let checked = check(&pa, Some(Secret::new("sk-khoa-a-0123456789"))).expect("models");
        ai.connect(&checked, "mo-hinh-a").expect("connected");
    }
    let only_local = Policy {
        allowed: Allowed::LocalOnly,
        ..Policy::default()
    };
    let mut ai = open(&dir, only_local);
    assert_eq!(ai.use_account(&pa), Err(AiError::NotAllowed(Kind::OpenAi)));
}

/// AI-F01, "Chọn nhà cung cấp từ danh sách": each named provider has a page of its own where
/// the person signs in to their account and makes a key; programs have a download page.
#[test]
fn each_provider_says_where_to_sign_in_for_a_key() {
    for kind in [
        Kind::Anthropic,
        Kind::OpenAi,
        Kind::Gemini,
        Kind::OpenRouter,
    ] {
        let url = kind.sign_in_url().expect("a page");
        assert!(url.starts_with("https://"), "{url}");
    }
    for kind in [Kind::Ollama, Kind::LmStudio] {
        assert!(
            kind.sign_in_url()
                .is_some_and(|u| u.starts_with("https://"))
        );
    }
    assert_eq!(Kind::Custom.sign_in_url(), None);
    // Never the chat product's sign-in: that is not allowed for other apps (ADR-0012).
    for kind in Kind::ALL {
        let url = kind.sign_in_url().unwrap_or_default();
        assert!(
            !url.contains("claude.ai") && !url.contains("chatgpt.com"),
            "{url}"
        );
    }
}

/// AI-F01, "Nhận ra khóa": a pasted key tells which provider made it, so a key pasted under
/// the wrong provider is caught before it is sent anywhere.
#[test]
fn a_pasted_key_tells_its_provider() {
    assert_eq!(Kind::from_key("sk-ant-api03-abcDEF"), Some(Kind::Anthropic));
    assert_eq!(Kind::from_key("  sk-or-v1-0123  "), Some(Kind::OpenRouter));
    assert_eq!(Kind::from_key("AIzaSyA-0123"), Some(Kind::Gemini));
    assert_eq!(Kind::from_key("sk-proj-0123"), Some(Kind::OpenAi));
    assert_eq!(Kind::from_key("Khóa của tôi"), None);
    assert_eq!(Kind::from_key(""), None);
}
