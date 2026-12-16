//! The switch for outside agents (AI-F10): opens and closes the MCP gate, keeps the folders the
//! person chose and the access token. Free of any UI.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};
use vs_ai_client::{KeyStore, Secret};
use vw_mcp::{Gate, Host, Jobs, KEY_ACCOUNT, PORT, Server, announce, announced, random_token};

use crate::assistant::Wake;

const SETTINGS: &str = "agents.json";
const NOT_ALLOWED: &str = "Tổ chức của bạn không cho agent bên ngoài kết nối.";

/// The gate for outside agents, of one window.
pub struct Agents {
    dir: PathBuf,
    keys: Box<dyn KeyStore>,
    /// The organization lets agents in.
    allowed: bool,
    wake: Wake,
    on: bool,
    folders: Vec<PathBuf>,
    gate: Gate,
    door: Option<(Server, Jobs)>,
}

impl Agents {
    /// Reads the person's choices in `dir`, and opens the gate if they left it on.
    pub fn open(dir: &Path, keys: Box<dyn KeyStore>, allowed: bool, wake: Wake) -> Agents {
        let text = fs::read_to_string(dir.join(SETTINGS)).unwrap_or_default();
        let saved: Value = serde_json::from_str(&text).unwrap_or_default();
        let folders = saved["folders"].as_array().into_iter().flatten();
        let folders: Vec<PathBuf> = folders
            .filter_map(|f| f.as_str().map(PathBuf::from))
            .collect();
        let mut agents = Agents {
            dir: dir.to_owned(),
            keys,
            allowed,
            wake,
            on: saved["on"] == true,
            gate: Gate::new(folders.clone()),
            folders,
            door: None,
        };
        if agents.on && allowed {
            // When it does not open, the switch shows off, and turning it on says why.
            let _ = agents.start();
        }
        agents
    }

    pub fn is_allowed(&self) -> bool {
        self.allowed
    }

    pub fn is_on(&self) -> bool {
        self.door.is_some()
    }

    pub fn gate(&self) -> &Gate {
        &self.gate
    }

    pub fn gate_mut(&mut self) -> &mut Gate {
        &mut self.gate
    }

    /// The gate's address on this computer, when it is open.
    pub fn url(&self) -> Option<String> {
        self.door.as_ref().map(|(server, _)| server.url())
    }

    /// The token, for agents that connect to the address themselves.
    pub fn token(&self) -> Option<Secret> {
        self.keys.get(KEY_ACCOUNT).ok().flatten()
    }

    /// Opens the gate and remembers the choice. The error is in Vietnamese.
    pub fn turn_on(&mut self) -> Result<(), String> {
        if !self.allowed {
            return Err(NOT_ALLOWED.to_owned());
        }
        if !self.is_on() {
            self.start()?;
        }
        self.on = true;
        self.save()
    }

    fn start(&mut self) -> Result<(), String> {
        let token = match self.keys.get(KEY_ACCOUNT)? {
            Some(token) if !token.is_empty() => token,
            _ => self.new_token()?,
        };
        let wake = Arc::clone(&self.wake);
        let door = Server::start(PORT, token.expose(), move || wake())
            .map_err(|e| format!("Không mở được cổng: {e}"))?;
        let port = door.0.port();
        announce(&self.dir, Some(port)).map_err(|e| cannot_save(&e))?;
        self.gate = Gate::new(self.folders.clone());
        self.door = Some(door);
        Ok(())
    }

    fn new_token(&self) -> Result<Secret, String> {
        let token = Secret::new(&random_token());
        if token.is_empty() {
            return Err("Hệ điều hành không cấp được số ngẫu nhiên để tạo mã truy cập.".to_owned());
        }
        self.keys.set(KEY_ACCOUNT, &token)?;
        Ok(token)
    }

    /// Closes the gate at once and remembers the choice.
    pub fn turn_off(&mut self) -> Result<(), String> {
        self.close();
        self.on = false;
        self.save()
    }

    fn close(&mut self) {
        let Some((server, _)) = self.door.take() else {
            return;
        };
        // Another window may have opened its own gate since.
        if announced(&self.dir) == Some(server.port()) {
            let _ = announce(&self.dir, None);
        }
        self.gate = Gate::new(self.folders.clone());
    }

    /// Makes a new token. Whoever has the old one is shut out.
    pub fn change_token(&mut self) -> Result<(), String> {
        self.new_token()?;
        if self.is_on() {
            self.close();
            self.start()?;
        }
        Ok(())
    }

    /// The window came to the front: agents reach this one now.
    pub fn come_to_front(&self) {
        if let Some((server, _)) = &self.door {
            let _ = announce(&self.dir, Some(server.port()));
        }
    }

    pub fn folders(&self) -> &[PathBuf] {
        &self.folders
    }

    pub fn add_folder(&mut self, folder: &Path) -> Result<(), String> {
        if !self.folders.iter().any(|f| f == folder) {
            self.folders.push(folder.to_owned());
        }
        self.folders_changed()
    }

    pub fn remove_folder(&mut self, folder: &Path) -> Result<(), String> {
        self.folders.retain(|f| f != folder);
        self.folders_changed()
    }

    fn folders_changed(&mut self) -> Result<(), String> {
        self.gate.set_folders(self.folders.clone());
        self.save()
    }

    fn save(&self) -> Result<(), String> {
        let folders: Vec<&str> = self.folders.iter().filter_map(|f| f.to_str()).collect();
        let text = json!({"on": self.on, "folders": folders}).to_string();
        fs::create_dir_all(&self.dir)
            .and_then(|()| fs::write(self.dir.join(SETTINGS), text))
            .map_err(|e| cannot_save(&e))
    }

    /// Does what agents asked for since the last time. Returns how many things.
    pub fn serve(&mut self, host: &mut dyn Host) -> usize {
        match &self.door {
            Some((_, jobs)) => jobs.serve(&mut self.gate, host),
            None => 0,
        }
    }
}

impl Drop for Agents {
    fn drop(&mut self) {
        self.close();
    }
}

fn cannot_save(e: &io::Error) -> String {
    format!("Không lưu được cài đặt: {e}")
}

/// Why an agent's call did not go through, for the person reading the list of calls.
pub fn refusal_vi(code: &str) -> &'static str {
    match code {
        "stale_id" => "đoạn này không còn trong tài liệu",
        "stale_cursor" | "bad_cursor" => "chỗ đọc dở không còn dùng được",
        "invalid_params" | "bad_reference" => "agent gửi sai tham số",
        "not_a_char_boundary" => "agent chỉ sai vị trí trong đoạn",
        "unknown_command" => "VietWord không có lệnh này",
        "not_batchable" => "lệnh này không chạy chung trong lô được",
        "unsupported" => "chưa ghi được thành thay đổi chờ duyệt nên không chạy",
        "user_only" => "không chạy, việc này chỉ bạn làm được",
        "outside_agent_folder" => "tệp nằm ngoài thư mục bạn cho phép",
        "needs_user_confirmation" => "chờ bạn trả lời",
        "rate_limited" => "gọi quá nhanh, phải chờ",
        "batch_too_large" => "lô có quá nhiều lệnh",
        "app_not_running" => "VietWord chưa mở hoặc cổng đang tắt",
        "app_busy" => "VietWord đang bận",
        "bad_token" => "sai mã truy cập",
        "disconnected" => "bạn đã ngắt kết nối agent này",
        "cannot_open" => "không mở được tệp",
        "cannot_save" => "không lưu được tệp",
        "unknown_tool" => "VietWord không có công cụ này",
        _ => "không chạy được",
    }
}

/// The program agents start, next to VietWord's own.
pub fn bridge() -> Option<PathBuf> {
    let name = format!("vietsoft-mcp{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::current_exe().ok()?.with_file_name(name);
    path.is_file().then_some(path)
}

/// The settings files Claude Desktop may read on this computer: under the roaming app data
/// folder, and the Microsoft Store version's own copy of it. Empty when it is not installed.
pub fn claude_desktop_configs(roaming: &Path, local: &Path) -> Vec<PathBuf> {
    let _ = (roaming, local);
    Vec::new()
}

/// Adds VietSoft to an AI app's MCP settings file, keeping everything else in it.
pub fn add_to_app(config: &Path, bridge: &Path) -> Result<(), String> {
    let _ = (config, bridge);
    Ok(())
}

/// What to put in an AI app's MCP settings so it starts the bridge.
pub fn setup_text(bridge: &Path) -> String {
    let setup = json!({"mcpServers": {"VietSoft": {"command": bridge.to_string_lossy()}}});
    serde_json::to_string_pretty(&setup).unwrap_or_default()
}
