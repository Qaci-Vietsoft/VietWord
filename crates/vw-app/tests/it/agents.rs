//! The switch for outside agents: openspec/changes/vietword-add-ai-plugin, AI-F10 "Cổng MCP cho
//! agent bên ngoài", and platform-mcp "Cổng MCP an toàn theo mặc định".

use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use serde_json::json;
use vs_ai_client::{KeyStore, MemoryKeys, Secret};
use vw_app::agents::Agents;
use vw_mcp::stdio::{self, Door};
use vw_mcp::{Headless, KEY_ACCOUNT, ToolCall, announced, tools};

use crate::temp_dir;

/// Keys that outlive one window, as the system's key store does.
#[derive(Clone, Default)]
pub struct Shared(Arc<MemoryKeys>);

impl KeyStore for Shared {
    fn get(&self, account: &str) -> Result<Option<Secret>, String> {
        self.0.get(account)
    }

    fn set(&self, account: &str, secret: &Secret) -> Result<(), String> {
        self.0.set(account, secret)
    }

    fn remove(&self, account: &str) -> Result<(), String> {
        self.0.remove(account)
    }
}

fn open(dir: &Path, keys: &Shared, allowed: bool) -> Agents {
    Agents::open(dir, Box::new(keys.clone()), allowed, Arc::new(|| {}))
}

/// The gate as the bridge finds it.
fn door(dir: &Path, keys: &Shared) -> Option<Door> {
    let token = keys.get(KEY_ACCOUNT).expect("readable")?;
    Some(Door {
        port: announced(dir)?,
        token: token.expose().to_owned(),
    })
}

/// How a call from "Claude Desktop" ends while the app runs.
fn call(agents: &mut Agents, door: Option<Door>) -> String {
    let outline = ToolCall {
        agent: "Claude Desktop".into(),
        tool: tools::COMMANDS.into(),
        args: json!({}).as_object().expect("an object").clone(),
    };
    let client = thread::spawn(move || stdio::forward(&outline, door));
    let mut host = Headless::default();
    while !client.is_finished() {
        agents.serve(&mut host);
        thread::sleep(Duration::from_millis(1));
    }
    match client.join().expect("an answer") {
        Ok(_) => "ok".into(),
        Err(e) => e.code,
    }
}

// AI-F10, Scenario: Cổng tắt mặc định và chỉ nhận kết nối trên máy
#[test]
fn the_gate_is_closed_until_the_person_opens_it() {
    let (dir, keys) = (temp_dir(), Shared::default());
    let mut agents = open(&dir, &keys, true);
    assert!(!agents.is_on());
    assert_eq!(announced(&dir), None);
    assert!(keys.get(KEY_ACCOUNT).expect("readable").is_none());
    assert_eq!(call(&mut agents, door(&dir, &keys)), "app_not_running");

    agents.turn_on().expect("opens");
    assert!(agents.is_on());
    assert_eq!(call(&mut agents, door(&dir, &keys)), "ok");
    assert_eq!(agents.gate().agents()[0].name, "Claude Desktop");

    let before = door(&dir, &keys);
    agents.turn_off().expect("closes");
    assert_eq!(call(&mut agents, before), "app_not_running");
    assert_eq!(announced(&dir), None);
    assert!(agents.gate().agents().is_empty());
}

/// The choice and the folders are kept for the next start; the door is not left announced.
#[test]
fn the_choice_is_remembered() {
    let (dir, keys) = (temp_dir(), Shared::default());
    let folder = dir.join("Đồ án");
    std::fs::create_dir_all(&folder).expect("a folder");
    let mut agents = open(&dir, &keys, true);
    agents.turn_on().expect("opens");
    agents.add_folder(&folder).expect("saved");
    agents.add_folder(&folder).expect("already there");
    drop(agents);
    assert_eq!(announced(&dir), None);

    let mut agents = open(&dir, &keys, true);
    assert!(agents.is_on());
    assert_eq!(agents.folders(), std::slice::from_ref(&folder));
    assert_eq!(call(&mut agents, door(&dir, &keys)), "ok");
    agents.remove_folder(&folder).expect("saved");
    agents.turn_off().expect("closes");
    drop(agents);
    let agents = open(&dir, &keys, true);
    assert!(!agents.is_on() && agents.folders().is_empty());
}

// platform-ai-gateway, "Chính sách tổ chức": the policy wins over the person's choice.
#[test]
fn the_organization_can_keep_agents_out() {
    let (dir, keys) = (temp_dir(), Shared::default());
    open(&dir, &keys, true).turn_on().expect("opens");
    let mut agents = open(&dir, &keys, false);
    assert!(!agents.is_on() && !agents.is_allowed());
    let why = agents.turn_on().expect_err("not allowed");
    assert!(why.contains("Tổ chức"));
    assert!(!agents.is_on());
}

// AI-F10: "mã truy cập sinh ngẫu nhiên, đổi được" (design D5).
#[test]
fn a_new_token_shuts_out_the_old_one() {
    let (dir, keys) = (temp_dir(), Shared::default());
    let mut agents = open(&dir, &keys, true);
    agents.turn_on().expect("opens");
    let old = door(&dir, &keys).expect("open");
    agents.change_token().expect("changed");
    let new = door(&dir, &keys).expect("open");
    assert_ne!(old.token, new.token);
    let old = Door {
        port: new.port,
        ..old
    };
    assert_eq!(call(&mut agents, Some(old)), "bad_token");
    assert_eq!(call(&mut agents, Some(new)), "ok");
    // The token is in the key store only.
    for f in std::fs::read_dir(&dir).expect("a folder").flatten() {
        let text = std::fs::read_to_string(f.path()).expect("text");
        assert!(!text.contains(&door(&dir, &keys).expect("open").token));
    }
}

/// What the person pastes into an AI app: the bridge's path, and no token.
#[test]
fn the_setup_text_has_the_bridge_and_no_token() {
    let (dir, keys) = (temp_dir(), Shared::default());
    let mut agents = open(&dir, &keys, true);
    agents.turn_on().expect("opens");
    let bridge = dir.join("vietsoft-mcp.exe");
    let text = vw_app::agents::setup_text(&bridge);
    let setup: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let command = &setup["mcpServers"]["VietSoft"]["command"];
    assert_eq!(command.as_str(), bridge.to_str());
    assert!(!text.contains(&door(&dir, &keys).expect("open").token));
}

fn settings_of(path: &Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("written")).expect("JSON")
}

/// platform-mcp, "Thêm vào Claude Desktop giữ cài đặt cũ": VietSoft is added, the person's
/// other servers and settings stay, the old file is kept, and a second click adds nothing.
#[test]
fn adding_to_claude_desktop_keeps_its_other_settings() {
    let dir = temp_dir().join("Cấu hình Claude");
    std::fs::create_dir_all(&dir).expect("a folder");
    let config = dir.join("claude_desktop_config.json");
    let old =
        r#"{"globalShortcut":"Ctrl+Space","mcpServers":{"Thư viện":{"command":"thu-vien.exe"}}}"#;
    std::fs::write(&config, old).expect("written");
    let bridge = dir.join("vietsoft-mcp.exe");

    vw_app::agents::add_to_app(&config, &bridge).expect("added");
    let once = settings_of(&config);
    assert_eq!(
        once["mcpServers"]["VietSoft"]["command"].as_str(),
        bridge.to_str()
    );
    assert_eq!(once["mcpServers"]["Thư viện"]["command"], "thu-vien.exe");
    assert_eq!(once["globalShortcut"], "Ctrl+Space");
    let kept = std::fs::read_dir(&dir)
        .expect("a folder")
        .flatten()
        .filter(|f| f.path() != config)
        .any(|f| std::fs::read_to_string(f.path()).is_ok_and(|t| t == old));
    assert!(kept, "a copy of the old file");

    vw_app::agents::add_to_app(&config, &bridge).expect("added again");
    let twice = settings_of(&config);
    assert_eq!(twice, once);
    let servers = twice["mcpServers"].as_object().expect("servers");
    assert_eq!(servers.len(), 2);
}

/// platform-mcp, "Thêm vào Claude Desktop giữ cài đặt cũ": with no settings file yet, one is made.
#[test]
fn adding_to_claude_desktop_makes_its_settings_file() {
    let dir = temp_dir().join("Claude");
    std::fs::create_dir_all(&dir).expect("a folder");
    let config = dir.join("claude_desktop_config.json");
    let bridge = dir.join("vietsoft-mcp.exe");
    vw_app::agents::add_to_app(&config, &bridge).expect("added");
    let made = settings_of(&config);
    assert_eq!(
        made["mcpServers"]["VietSoft"]["command"].as_str(),
        bridge.to_str()
    );
}

/// platform-mcp, "Tệp cài đặt hỏng": the file is left as it was and the message names it.
#[test]
fn a_settings_file_that_is_not_json_is_left_alone() {
    let dir = temp_dir().join("Cấu hình hỏng");
    std::fs::create_dir_all(&dir).expect("a folder");
    let config = dir.join("claude_desktop_config.json");
    let broken = "{ \"mcpServers\": { thiếu ngoặc";
    std::fs::write(&config, broken).expect("written");
    let why =
        vw_app::agents::add_to_app(&config, &dir.join("vietsoft-mcp.exe")).expect_err("refused");
    assert_eq!(std::fs::read_to_string(&config).expect("there"), broken);
    assert!(why.contains("claude_desktop_config.json"), "{why}");
}

/// platform-mcp, "Claude Desktop bản Microsoft Store": both places it may read from are found;
/// with neither, Claude Desktop is not installed.
#[test]
fn claude_desktop_is_found_where_each_version_reads() {
    let root = temp_dir();
    let (roaming, local) = (root.join("Roaming"), root.join("Local"));
    std::fs::create_dir_all(&roaming).expect("a folder");
    std::fs::create_dir_all(&local).expect("a folder");
    assert!(vw_app::agents::claude_desktop_configs(&roaming, &local).is_empty());

    std::fs::create_dir_all(roaming.join("Claude")).expect("a folder");
    let store = local.join("Packages").join("Claude_thu123");
    std::fs::create_dir_all(&store).expect("a folder");
    let found = vw_app::agents::claude_desktop_configs(&roaming, &local);
    let name = std::ffi::OsStr::new("claude_desktop_config.json");
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|p| p.file_name() == Some(name)));
    assert!(found.iter().any(|p| p.starts_with(&roaming)));
    assert!(found.iter().any(|p| p.starts_with(&store)));
}

/// Two windows: the one used last is the one agents reach, and closing the other leaves it so.
#[test]
fn the_window_used_last_is_the_one_agents_reach() {
    let (dir, keys) = (temp_dir(), Shared::default());
    let mut first = open(&dir, &keys, true);
    first.turn_on().expect("opens");
    let one = announced(&dir);
    let second = open(&dir, &keys, true);
    let two = announced(&dir);
    assert!(one.is_some() && two.is_some() && one != two);
    first.come_to_front();
    assert_eq!(announced(&dir), one);
    drop(second);
    assert_eq!(announced(&dir), one);
    assert_eq!(call(&mut first, door(&dir, &keys)), "ok");
}

/// WRD-F14.8: every reason an agent can get for a call that did not go through, the person gets
/// too, in plain words.
#[test]
fn every_error_code_has_words_for_the_person() {
    let rows = vw_agent::GUIDE_VI.lines().filter(|l| l.starts_with("| `"));
    let cells = rows.filter_map(|l| l.split('|').nth(1));
    let codes: Vec<&str> = cells
        .flat_map(|c| c.split(','))
        .map(|c| c.trim().trim_matches('`'))
        .filter(|c| c.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))
        .collect();
    assert!(codes.contains(&"user_only"), "{codes:?}");
    let unknown = vw_app::agents::refusal_vi("no_such_code");
    for code in codes {
        let words = vw_app::agents::refusal_vi(code);
        assert!(!words.contains(code) && words != unknown, "{code}: {words}");
    }
}

/// platform-mcp, "Gỡ VietSoft khỏi Claude Desktop": only VietSoft goes; the person's other
/// servers and settings stay, and a file without it is not touched.
#[test]
fn removing_from_claude_desktop_keeps_its_other_settings() {
    let dir = temp_dir().join("Gỡ khỏi Claude");
    std::fs::create_dir_all(&dir).expect("a folder");
    let config = dir.join("claude_desktop_config.json");
    let old =
        r#"{"globalShortcut":"Ctrl+Space","mcpServers":{"Thư viện":{"command":"thu-vien.exe"}}}"#;
    std::fs::write(&config, old).expect("written");
    let bridge = dir.join("vietsoft-mcp.exe");
    vw_app::agents::add_to_app(&config, &bridge).expect("added");
    assert!(vw_app::agents::is_in_app(&config));

    vw_app::agents::remove_from_app(&config).expect("removed");
    let after = settings_of(&config);
    assert!(after["mcpServers"].get("VietSoft").is_none());
    assert_eq!(after["mcpServers"]["Thư viện"]["command"], "thu-vien.exe");
    assert_eq!(after["globalShortcut"], "Ctrl+Space");
    assert!(!vw_app::agents::is_in_app(&config));

    let written = std::fs::read_to_string(&config).expect("there");
    vw_app::agents::remove_from_app(&config).expect("nothing to remove");
    assert_eq!(std::fs::read_to_string(&config).expect("there"), written);
}
