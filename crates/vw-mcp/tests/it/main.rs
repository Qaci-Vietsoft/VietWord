//! Integration tests for `vw-mcp`: `vietword-ai` "Cổng MCP cho agent bên ngoài" (AI-F10),
//! `platform-mcp`, and the parts of `vietword-agent` that need the gate.

mod gate;
mod http;
mod injection;
mod pages;
mod stdio;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use serde_json::{Value, json};
use vw_doc::Document;
use vw_mcp::{Gate, Headless, Host, ToolCall, ToolError};

const CLAUDE: &str = "Claude Desktop";

fn temp_dir(name: &str) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("vw-mcp-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let dir = dir.join(name);
    fs::create_dir_all(&dir).expect("a folder");
    dir
}

fn write(dir: &Path, name: &str, doc: &Document) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, vw_docx::write(doc).expect("a docx")).expect("written");
    path
}

fn one_line(text: &str) -> Document {
    let mut doc = Document::with_seed(9);
    doc.push_paragraph(text, None);
    doc
}

/// Three chapters, in Vietnamese, with a little text in each.
fn report() -> Document {
    let mut doc = Document::with_seed(1);
    for n in 1..=3 {
        doc.push_paragraph(&format!("Chương {n}. Cơ sở lý thuyết"), None);
        doc.push_paragraph(&format!("Nội dung chương {n}: dữ liệu khảo sát."), None);
        doc.push_paragraph(&format!("{n}.1 Phương pháp"), None);
        doc.push_paragraph("Đối tượng là sinh viên năm thứ ba.", None);
    }
    doc
}

/// The report, open from a folder the person allowed.
struct Desk {
    gate: Gate,
    host: Headless,
    dir: PathBuf,
}

impl Desk {
    fn new(doc: &Document) -> Desk {
        let dir = temp_dir("Đồ án");
        let path = write(&dir, "bao-cao.docx", doc);
        let mut host = Headless::default();
        host.open(&path).expect("opens");
        Desk {
            gate: Gate::new(vec![dir.clone()]),
            host,
            dir,
        }
    }

    fn at(&mut self, tool: &str, args: Value, now: Instant) -> Result<Value, ToolError> {
        self.gate.run(&call(tool, args), &mut self.host, now)
    }

    fn call(&mut self, tool: &str, args: Value) -> Result<Value, ToolError> {
        self.at(tool, args, Instant::now())
    }

    /// Ids of the paragraphs, as an agent names them.
    fn ids(&mut self) -> Vec<String> {
        let doc = self.host.session().doc();
        doc.paragraphs()
            .map(|p| doc.reference(p.id()).expect("known"))
            .collect()
    }

    fn texts(&mut self) -> Vec<String> {
        let doc = self.host.session().doc();
        doc.paragraphs().map(|p| p.text().to_owned()).collect()
    }
}

fn call(tool: &str, args: Value) -> ToolCall {
    ToolCall {
        agent: CLAUDE.into(),
        tool: tool.into(),
        args: args.as_object().expect("an object").clone(),
    }
}

fn set_style(target: &str, style: &str) -> Value {
    json!({"command": "para.set_style", "params": {"target": target, "style": style}})
}

fn code(result: Result<Value, ToolError>) -> String {
    match result {
        Ok(v) => format!("ok: {v}"),
        Err(e) => e.code,
    }
}
