//! Integration tests for `vietword-cli`: `vietword-add-agent-ready-core`, requirement "Dòng
//! lệnh dùng cùng cửa lệnh" (WRD-F14.9). Each test runs the program as a person would.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};
use vw_doc::Document;

/// The heading, and body text with the second sentence in combining marks (NFD).
const HEADING: &str = "Chương 1. Mở đầu";
const BODY: &str = "Đề tài xây dựng thư viện số cho trường. Sinh viên tra cứu sách ở mọi nơi.";

fn temp_dir() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("vw-cli-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let dir = dir.join("Đồ án");
    fs::create_dir_all(&dir).expect("a folder");
    dir
}

/// A report on disk, and the id of its heading as the agent and the CLI name it.
fn report(dir: &Path) -> (PathBuf, String) {
    let mut doc = Document::with_seed(4);
    let heading = doc.push_paragraph(HEADING, None);
    for _ in 0..3 {
        doc.push_paragraph(BODY, None);
    }
    let id = doc.reference(heading).expect("known");
    let path = dir.join("bao-cao.docx");
    fs::write(&path, vw_docx::write(&doc).expect("a docx")).expect("written");
    (path, id)
}

fn cli(args: &[&dyn AsRef<std::ffi::OsStr>]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vietword-cli"));
    for a in args {
        c.arg(a);
    }
    c.output().expect("the program runs")
}

fn stdout_json(out: &Output) -> Value {
    let text = String::from_utf8_lossy(&out.stdout);
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("JSON on stdout ({e}): {text}"))
}

fn batch(dir: &Path, commands: Value) -> PathBuf {
    let path = dir.join("lô lệnh.json");
    fs::write(&path, commands.to_string()).expect("written");
    path
}

/// WRD-F14.9, "Áp dụng lô từ dòng lệnh".
#[test]
fn a_batch_is_applied_to_a_new_file_and_the_original_stays() {
    let dir = temp_dir();
    let (input, id) = report(&dir);
    let before = fs::read(&input).expect("readable");
    let lo = batch(
        &dir,
        json!([{"command": "para.set_style", "params": {"target": id, "style": "Heading1"}}]),
    );
    let output = dir.join("bao-cao-moi.docx");
    let out = cli(&[&"apply", &input, &lo, &"--out", &output]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout_json(&out)["applied"], true);

    let doc = vw_docx::read(&fs::read(&output).expect("written"))
        .expect("a docx")
        .doc;
    let heading = doc
        .paragraphs()
        .find(|p| doc.reference(p.id()).ok().as_deref() == Some(id.as_str()))
        .expect("the same id");
    assert_eq!(heading.style(), Some("Heading1"));
    assert_eq!(heading.text(), HEADING);
    assert_eq!(fs::read(&input).expect("readable"), before);
}

/// WRD-F14.9, "Lô có lệnh sai": nothing is written, and the message says the right name.
#[test]
fn a_wrong_batch_writes_nothing_and_says_why_in_vietnamese() {
    let dir = temp_dir();
    let (input, id) = report(&dir);
    let lo = batch(
        &dir,
        json!([
            {"command": "para.set_style", "params": {"target": id, "style": "Heading1"}},
            {"command": "para.set_style", "params": {"target": id, "styel": "Heading2"}},
        ]),
    );
    let output = dir.join("ket-qua.docx");
    let out = cli(&[&"apply", &input, &lo, &"--out", &output]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("'style'") && err.contains("lệnh"), "{err}");
    assert!(!output.exists());

    // No output named: the original is never written over.
    let before = fs::read(&input).expect("readable");
    let out = cli(&[&"apply", &input, &lo]);
    assert!(!out.status.success());
    assert_eq!(fs::read(&input).expect("readable"), before);
}

/// WRD-F14.6 through the CLI: a dry run lists the changes and writes nothing.
#[test]
fn a_dry_run_lists_the_changes_and_writes_nothing() {
    let dir = temp_dir();
    let (input, id) = report(&dir);
    let before = fs::read(&input).expect("readable");
    let lo = batch(
        &dir,
        json!([{"command": "text.insert", "params": {"target": id, "at": 0, "text": "Phần "}}]),
    );
    let out = cli(&[&"apply", &input, &lo, &"--dry-run"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = stdout_json(&out);
    assert_eq!(v["applied"], false);
    assert!(!v["changes"].as_array().expect("changes").is_empty());
    assert_eq!(fs::read(&input).expect("readable"), before);
    assert_eq!(fs::read_dir(&dir).expect("a folder").count(), 2);
}

/// WRD-F14.9, "Dàn ý và kiểm tra không cần cửa sổ".
#[test]
fn outline_and_check_have_page_numbers_without_a_window() {
    let dir = temp_dir();
    let (input, id) = report(&dir);
    let lo = batch(
        &dir,
        json!([{"command": "para.set_style", "params": {"target": id, "style": "Heading1"}}]),
    );
    let styled = dir.join("co-tieu-de.docx");
    assert!(
        cli(&[&"apply", &input, &lo, &"--out", &styled])
            .status
            .success()
    );

    let check = stdout_json(&cli(&[&"check", &styled]));
    assert!(
        check["page_count"].as_u64().is_some_and(|n| n >= 1),
        "{check}"
    );
    let outline = stdout_json(&cli(&[&"outline", &styled]));
    let headings = outline["headings"].as_array().expect("headings");
    assert_eq!(headings.len(), 1);
    assert_eq!(headings[0]["text"], HEADING);
    assert_eq!(headings[0]["page"], 1);
}

/// WRD-F14.4 through the CLI: the commands it runs are the engine's own.
#[test]
fn the_commands_are_the_engines() {
    let out = cli(&[&"commands"]);
    assert!(out.status.success());
    let v = stdout_json(&out);
    let names: Vec<&str> = v["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .filter_map(|c| c["command"].as_str())
        .collect();
    for name in ["text.insert", "para.set_style", "text.format"] {
        assert!(names.contains(&name), "{name}");
    }
    // Asked for nothing it knows: help in Vietnamese, and a failing exit.
    let out = cli(&[&"lam-gi-do"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Cách dùng"));
}

/// A tuition notice template with the name, the amount and the amount in words.
fn notice(dir: &Path) -> PathBuf {
    use vw_doc::TextFormat;
    let field = |name: &str| TextFormat {
        merge: Some(name.to_owned()),
        ..TextFormat::default()
    };
    let mut doc = Document::with_seed(8);
    let p = doc.push_paragraph("Kính gửi ", None);
    for (text, format) in [
        ("«HoTen»", field("HoTen")),
        (": học phí ", TextFormat::default()),
        ("«SoTien_BangChu»", field("SoTien_BangChu")),
        (", lớp ", TextFormat::default()),
        ("«Lop»", field("Lop")),
    ] {
        doc.append_run(p, text, format).expect("a paragraph");
    }
    let path = dir.join("giấy báo.docx");
    fs::write(&path, vw_docx::write(&doc).expect("a docx")).expect("written");
    path
}

/// `vietword-add-files-templates-mailmerge`, WRD-F8.1 and WRD-F8.2, for agents (AR-01): a
/// merge from the command line, the South's reading, a field mapped, and the report.
#[test]
fn a_merge_runs_from_the_command_line_and_reports_blank_amounts() {
    let dir = temp_dir();
    let template = notice(&dir);
    let list = dir.join("danh sách.csv");
    fs::write(
        &list,
        "HoTen;SoTien;LopHoc\r\nTrần Thị Hằng;105000;K18\r\nLê Văn Đức;;K19\r\n",
    )
    .expect("written");
    let out = dir.join("kết quả.docx");
    // A field the list lacks stops the merge and is named.
    let refused = cli(&[&"merge", &template, &list, &out]);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("Lop"));
    assert!(!out.exists());
    let done = cli(&[
        &"merge",
        &template,
        &list,
        &out,
        &"--mien-nam",
        &"--map",
        &"Lop=LopHoc",
    ]);
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    let report = stdout_json(&done);
    assert_eq!(report["records"], 2);
    assert_eq!(
        report["blanks"],
        json!([{"row": 2, "field": "SoTien_BangChu"}])
    );
    let merged = vw_docx::read(&fs::read(&out).expect("written"))
        .expect("a docx")
        .doc;
    let text: Vec<String> = merged.paragraphs().map(|p| p.text().to_owned()).collect();
    assert_eq!(
        text,
        [
            "Kính gửi Trần Thị Hằng: học phí Một trăm lẻ năm ngàn đồng, lớp K18",
            "Kính gửi Lê Văn Đức: học phí , lớp K19",
        ]
    );
}

/// `vietword-add-files-templates-mailmerge`, WRD-F8.1 "Chỉ trộn những người được chọn, theo thứ
/// tự đã xếp" and "Lưu mỗi người một tệp", for agents (AR-01): rows left out, then one file a
/// person named after a column.
#[test]
fn a_merge_from_the_command_line_leaves_rows_out_and_saves_one_file_each() {
    let dir = temp_dir();
    let template = notice(&dir);
    let list = dir.join("danh sách.csv");
    fs::write(
        &list,
        "HoTen,SoTien,Lop\nTrần Thị Hằng,105000,K18\nLê Văn Đức,200000,K19\nÂu Thị Bích,300000,K20\n",
    )
    .expect("written");
    let out = dir.join("kết quả.docx");
    let done = cli(&[&"merge", &template, &list, &out, &"--bo-dong", &"2"]);
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    assert_eq!(stdout_json(&done)["records"], 2);
    let merged = vw_docx::read(&fs::read(&out).expect("written"))
        .expect("a docx")
        .doc;
    let text: Vec<String> = merged.paragraphs().map(|p| p.text().to_owned()).collect();
    assert!(text.iter().all(|t| !t.contains("Lê Văn Đức")), "{text:?}");

    let folder = dir.join("từng người");
    let each = cli(&[
        &"merge",
        &template,
        &list,
        &folder,
        &"--bo-dong",
        &"2",
        &"--tung-nguoi",
        &"HoTen",
    ]);
    assert!(
        each.status.success(),
        "{}",
        String::from_utf8_lossy(&each.stderr)
    );
    let mut names: Vec<String> = fs::read_dir(&folder)
        .expect("a folder")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    assert_eq!(names, ["Trần Thị Hằng.docx", "Âu Thị Bích.docx"]);
    assert_eq!(stdout_json(&each)["records"], 2);
}

/// WRD-F10.3 and WRD-F10.7, "In khoảng trang", from the command line; the file read stays.
#[test]
fn a_document_is_exported_to_pdf_with_only_the_pages_asked_for() {
    let dir = temp_dir();
    let mut doc = Document::with_seed(4);
    for n in 1..=5 {
        let id = doc.push_paragraph(&format!("Nội dung của trang {n}."), None);
        let props = vw_doc::ParaProps {
            page_break_before: n > 1,
            ..Default::default()
        };
        doc.set_props(id, props).expect("a new page");
    }
    let input = dir.join("báo cáo.docx");
    fs::write(&input, vw_docx::write(&doc).expect("a docx")).expect("written");
    let output = dir.join("báo cáo.pdf");
    let out = cli(&[&"pdf", &input, &output]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout_json(&out)["pages"], 5);
    let out = cli(&[&"pdf", &input, &output, &"--trang", &"2, 4-5"]);
    assert_eq!(stdout_json(&out)["pages"], 3);
    let pdf = fs::read(&output).expect("written");
    let text: Vec<String> = vw_import::pdf_lines(&pdf)
        .expect("a PDF")
        .into_iter()
        .map(|p| p.lines[0].text.clone())
        .collect();
    assert_eq!(text, [2, 4, 5].map(|n| format!("Nội dung của trang {n}.")));

    let out = cli(&[&"pdf", &input, &output, &"--trang", &"9"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Khoảng trang không hợp lệ"));
    assert_eq!(
        fs::read(&output).expect("still there"),
        pdf,
        "nothing written"
    );
    let out = cli(&[&"pdf", &input, &input]);
    assert!(!out.status.success(), "never over the file it reads");
}

/// WRD-F10.5, "Mở PDF để sửa chữ", from the command line: a .pdf goes in as a .docx does.
#[test]
fn a_pdf_can_be_read_and_checked_like_a_docx() {
    let dir = temp_dir();
    let mut doc = Document::with_seed(4);
    for text in [
        HEADING,
        "Đề tài xây dựng thư viện số.",
        "Sinh viên tra cứu sách.",
        "Hết.",
    ] {
        doc.push_paragraph(text, None);
    }
    let input = dir.join("bao-cao.docx");
    fs::write(&input, vw_docx::write(&doc).expect("a docx")).expect("written");
    let pdf = dir.join("bao-cao.pdf");
    assert!(cli(&[&"pdf", &input, &pdf]).status.success());
    let out = cli(&[&"outline", &pdf]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout_json(&out)["document"]["paragraphs"], 4);
}
