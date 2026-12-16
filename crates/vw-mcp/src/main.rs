//! `vietsoft-mcp`: what an agent such as a desktop AI app starts to reach VietWord.
//!
//! Without arguments it passes tool calls on to the running app. With `--root <folder>` it
//! works on its own, without a window, on the `.docx` files in that folder.

use std::io::{self, BufReader};
use std::path::PathBuf;
use std::process::ExitCode;

use vs_ai_client::{KeyStore, OsKeys};
use vw_mcp::stdio::{self, Door};
use vw_mcp::{Gate, Headless};

const HELP: &str = "vietsoft-mcp — cổng MCP của VietSoft, cho ứng dụng AI bên ngoài.

  vietsoft-mcp                  nối tới VietWord đang mở (bật cổng trong Cài đặt AI)
  vietsoft-mcp --root <thư mục> chạy không cửa sổ, chỉ trên tệp .docx trong thư mục đó;
                                dùng được nhiều lần --root";

fn main() -> ExitCode {
    let mut roots = Vec::new();
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let root = (arg == "--root").then(|| args.next()).flatten();
        let Some(root) = root.map(PathBuf::from) else {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        };
        if !root.is_dir() {
            eprintln!("Không có thư mục {}", root.display());
            return ExitCode::from(2);
        }
        roots.push(root);
    }
    let (input, output) = (BufReader::new(io::stdin()), io::stdout());
    let served = if roots.is_empty() {
        stdio::serve(input, output, |call| stdio::forward(call, door()))
    } else {
        stdio::serve_unattended(input, output, Gate::unattended(roots), Headless::default())
    };
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// The running app's gate, if it is open.
fn door() -> Option<Door> {
    let port = vw_mcp::announced(&vw_mcp::settings_dir()?)?;
    let token = OsKeys::new(vw_mcp::KEY_SERVICE)
        .get(vw_mcp::KEY_ACCOUNT)
        .ok()??;
    Some(Door {
        port,
        token: token.expose().to_owned(),
    })
}
