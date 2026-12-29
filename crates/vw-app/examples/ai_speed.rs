//! How long the assistant's work takes on an 80-page report and an agent's reads on a 300-page
//! one, for PLT-NFR-02 and the tables in the design.md of openspec/changes/vietword-add-ai-plugin
//! and vietword-add-agent-ready-core:
//!
//! ```text
//! cargo run --release -p vw-app --example ai_speed
//! ```
//!
//! A frame here is everything the app does for one, without the graphics card and the screen.

use std::error::Error;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use vs_ai_client::{Ai, KeyStore, Kind, MemoryKeys, Policy, Provider, Shield, estimate_tokens};
use vw_agent::assist::{Scope, Task, prompt};
use vw_agent::{ReadRequest, SearchRequest, check, outline, read, search};
use vw_app::app::{Setup, VietWordApp};
use vw_app::assistant::Assistant;
use vw_doc::Document;

const MODEL: &str = "mo-hinh-do-toc-do";
const SENTENCE: &str = "Nhóm khảo sát sinh viên ở hai cơ sở và ghi lại thời gian chờ mượn sách trong từng ca trực của thư viện. ";
const LETTERS: usize = 200;

type Failure = Box<dyn Error>;

fn main() -> Result<(), Failure> {
    let doc = report(32);
    let words: usize = doc
        .paragraphs()
        .map(|p| p.text().split_whitespace().count())
        .sum();
    println!("Tài liệu: {} đoạn, {words} từ", doc.paragraphs().count());

    let headings = || prompt(&doc, &Task::Outline, &Scope::Document, "");
    println!("Gom ngữ cảnh dàn ý        {}", times(20, headings));
    let all = || prompt(&doc, &Task::Summarize, &Scope::Document, "");
    println!("Gom cả bài, quét chữ ẩn   {}", times(20, all));
    let hidden = all().map_err(|e| e.message_vi())?.hidden.len();
    println!("  (thấy {hidden} đoạn có chữ ẩn)");

    let contact = "Liên hệ: 0987 654 321, an.nguyen@example.edu.vn, CCCD 001203004567. ";
    let text: String = contact.chars().cycle().take(10_000).collect();
    let mask = || Shield::default().mask(&text);
    println!("Che dữ liệu, 10.000 ký tự {}", times(20, mask));
    let text: String = SENTENCE.chars().cycle().take(50_000).collect();
    let estimate = || estimate_tokens(&text);
    println!("Ước tính token, 50.000    {}", times(20, estimate));

    let long = report(120);
    println!("300 trang: {} đoạn", long.paragraphs().count());
    println!("Agent đọc dàn ý           {}", times(20, || outline(&long)));
    let start = ReadRequest::default();
    println!(
        "Agent đọc 8.000 ký tự     {}",
        times(20, || read(&long, &start))
    );
    let query = SearchRequest {
        query: "thoi gian cho".to_owned(),
        ..SearchRequest::default()
    };
    println!(
        "Agent tìm không dấu       {}",
        times(20, || search(&long, &query))
    );
    println!(
        "Agent kiểm tra 80 trang   {}",
        times(20, || check(&doc, &[], None))
    );

    let dir = std::env::temp_dir().join(format!("vietword-ai-speed-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let result = window(&dir, &doc);
    std::fs::remove_dir_all(&dir)?;
    result
}

fn window(dir: &std::path::Path, doc: &Document) -> Result<(), Failure> {
    let file = dir.join("Báo cáo 80 trang.docx");
    std::fs::write(&file, vw_docx::write(doc).map_err(|e| format!("{e:?}"))?)?;
    let keys = Arc::new(MemoryKeys::default());
    connect(dir.to_owned(), &endless()?)?;
    let setup = Setup {
        dir: dir.to_owned(),
        policy: Policy::default(),
        keys: Box::new(move || Box::new(SharedKeys(Arc::clone(&keys)))),
        gateway: None,
        claude_code: None,
        chatgpt: None,
        choose: Box::new(vw_app::files::SystemDialogs),
        printing: Arc::new(vw_app::printing::SystemPrinters),
    };
    let start = Instant::now();
    let mut w = Harness::builder()
        .with_size([1366.0, 860.0])
        .with_max_steps(6)
        .build_eframe(move |cc| VietWordApp::with(&cc.egui_ctx, Some(file), setup));
    w.run_ok();
    println!("Mở tài liệu               {:.0?}", start.elapsed());
    println!("  ({})", page_count(&w));

    println!("Gõ một chữ, chưa dùng AI  {}", typing(&mut w));
    click(&mut w, "AI")?;
    let start = Instant::now();
    click(&mut w, "Bảng trợ lý")?;
    println!("Mở bảng trợ lý            {:.1?}", start.elapsed());

    w.get_by_label("Yêu cầu cho trợ lý").click();
    w.run_ok();
    w.event(egui::Event::Text("Viết dài".to_owned()));
    w.run_ok();
    click(&mut w, "Gửi yêu cầu")?;
    let until = Instant::now() + Duration::from_secs(10);
    while w.query_by_label("Dừng").is_none() {
        if Instant::now() > until {
            return Err("the answer did not start".into());
        }
        w.run_ok();
        thread::sleep(Duration::from_millis(5));
    }
    // Back to the page, in its middle.
    let middle = egui::pos2(420.0, 500.0);
    w.hover_at(middle);
    w.drag_at(middle);
    w.drop_at(middle);
    w.run_ok();
    println!("Gõ khi AI đang trả lời    {}", typing(&mut w));
    if w.query_by_label("Dừng").is_none() {
        return Err("the answer ended too early to measure".into());
    }
    Ok(())
}

/// Types letters one by one, as a person does, and measures each one's frame.
fn typing(w: &mut Harness<'_, VietWordApp>) -> String {
    let before = letters(w);
    let mut spent = Vec::with_capacity(LETTERS);
    for i in 0..LETTERS {
        let letter = ["ă", "n", " ", "ế", "t"][i % 5];
        w.event(egui::Event::Text(letter.to_owned()));
        let start = Instant::now();
        w.step();
        spent.push(start.elapsed());
        thread::sleep(Duration::from_millis(5));
    }
    let typed = letters(w) - before;
    format!("{} ({typed} chữ vào bài)", summary(spent))
}

fn letters(w: &Harness<'_, VietWordApp>) -> usize {
    let doc = w.state().session().doc();
    doc.paragraphs().map(|p| p.text().chars().count()).sum()
}

fn page_count(w: &Harness<'_, VietWordApp>) -> String {
    let label = w.query_by_label_contains("Trang 1 /");
    label.map_or_else(String::new, |_| {
        (2..400)
            .map(|n| format!("Trang 1 / {n}"))
            .find(|t| w.query_by_label(t).is_some())
            .unwrap_or_default()
    })
}

fn click(w: &mut Harness<'_, VietWordApp>, label: &str) -> Result<(), Failure> {
    let node = w.get_all_by_label(label).last();
    node.ok_or("no such button")?.click();
    w.run_ok();
    Ok(())
}

fn times<T>(n: usize, f: impl Fn() -> T) -> String {
    let one = |_| {
        let start = Instant::now();
        std::hint::black_box(f());
        start.elapsed()
    };
    summary((0..n).map(one).collect())
}

fn summary(mut spent: Vec<Duration>) -> String {
    spent.sort();
    let at = |share: usize| spent[(spent.len() - 1) * share / 100];
    format!(
        "giữa {:.1?}, p95 {:.1?}, chậm nhất {:.1?}",
        at(50),
        at(95),
        at(100)
    )
}

/// A chapter every 7 sections; 32 sections are about 80 pages. One sentence in every twentieth paragraph is white.
fn report(sections: usize) -> Document {
    let mut doc = Document::with_seed(80);
    let mut n = 0;
    for section in 0..sections {
        if section % 7 == 0 {
            let chapter = section / 7 + 1;
            doc.push_paragraph(&format!("Chương {chapter}. Khảo sát"), Some("Heading1"));
        }
        let title = format!("{}.{}. Cơ sở", section / 7 + 1, section % 7 + 1);
        doc.push_paragraph(&title, Some("Heading2"));
        for _ in 0..14 {
            n += 1;
            let id = doc.push_paragraph(SENTENCE.repeat(5).trim_end(), None);
            if n % 20 == 0 {
                let _ = doc.format_text(id, 0, SENTENCE.len(), |f| f.color = Some([255, 255, 255]));
            }
        }
    }
    doc
}

// ---- a model that never finishes

struct SharedKeys(Arc<MemoryKeys>);

impl KeyStore for SharedKeys {
    fn get(&self, account: &str) -> Result<Option<vs_ai_client::Secret>, String> {
        self.0.get(account)
    }

    fn set(&self, account: &str, secret: &vs_ai_client::Secret) -> Result<(), String> {
        self.0.set(account, secret)
    }

    fn remove(&self, account: &str) -> Result<(), String> {
        self.0.remove(account)
    }
}

fn connect(dir: PathBuf, url: &str) -> Result<(), Failure> {
    let ai = Ai::open(&dir, Policy::default(), Box::new(MemoryKeys::default()));
    let mut a = Assistant::new(ai, dir.join("packs"), Arc::new(|| {}));
    a.probe(Provider::at(Kind::Custom, url)?, None);
    let until = Instant::now() + Duration::from_secs(10);
    while a.found().is_none() {
        a.poll();
        if Instant::now() > until {
            return Err("the stand-in model does not answer".into());
        }
        thread::sleep(Duration::from_millis(2));
    }
    a.connect(MODEL)?;
    Ok(())
}

/// Speaks the OpenAI-compatible protocol and writes a word every 10 ms, for a minute.
fn endless() -> Result<String, Failure> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/v1", listener.local_addr()?);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            thread::spawn(move || answer(stream));
        }
    });
    Ok(url)
}

fn answer(stream: std::net::TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut out = stream;
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let mut length = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        if line.trim().is_empty() {
            break;
        }
        if let Some(n) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = n.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    if first.starts_with("GET") {
        let models = format!(r#"{{"object":"list","data":[{{"id":"{MODEL}"}}]}}"#);
        return write!(
            out,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{models}",
            models.len()
        );
    }
    write!(
        out,
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n"
    )?;
    for _ in 0..6_000 {
        write!(
            out,
            "data: {{\"choices\":[{{\"index\":0,\"delta\":{{\"content\":\"chữ \"}}}}]}}\n\n"
        )?;
        out.flush()?;
        thread::sleep(Duration::from_millis(10));
    }
    write!(out, "data: [DONE]\n\n")
}
