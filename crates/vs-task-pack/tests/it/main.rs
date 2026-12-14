//! Integration tests for `vs-task-pack` (AI-F11, `vietword-add-ai-plugin`).

use std::fs;
use std::io::{Cursor, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use vs_task_pack::{Pack, PackError, build, install, installed, remove};
use zip::write::SimpleFileOptions;

const MANIFEST: &str = "name = \"Viết báo cáo CNTT\"\ndescription = \"Của khoa\"\nversion = \"1.0\"\npublisher = \"Khoa CNTT\"\n";
const THANKS: &str = "# Viết lời cảm ơn khóa luận\n\n> Một trang.\n> Điền chỗ trống.\n\nViết lời cảm ơn cho [tên thầy cô].\n\n- Giọng chân thành.\n";

/// A ZIP of anything, as someone else might make it.
fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in files {
        w.start_file(*name, SimpleFileOptions::default())
            .expect("a file");
        w.write_all(data).expect("written");
    }
    w.finish().expect("a zip").into_inner()
}

fn with(name: &str, data: &[u8]) -> Vec<u8> {
    zip_of(&[
        ("pack.toml", MANIFEST.as_bytes()),
        ("loi-cam-on.md", THANKS.as_bytes()),
        (name, data),
    ])
}

fn temp_dir() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("vs-pack-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// AI-F11, "Cài gói của khoa": the whole prompt of a task is there to see.
#[test]
fn a_pack_shows_its_tasks_in_full() {
    let pack = Pack::open(&with("thu-muc/khac.md", "Chỉ có câu lệnh.".as_bytes())).expect("a pack");
    assert_eq!(
        (pack.name.as_str(), pack.publisher.as_str()),
        ("Viết báo cáo CNTT", "Khoa CNTT")
    );
    let task = pack
        .tasks
        .iter()
        .find(|t| t.name == "Viết lời cảm ơn khóa luận");
    let task = task.expect("the task");
    assert_eq!(task.description, "Một trang. Điền chỗ trống.");
    assert_eq!(
        task.prompt,
        "Viết lời cảm ơn cho [tên thầy cô].\n\n- Giọng chân thành."
    );
    // Without a heading the file name stands for the name.
    let other = pack
        .tasks
        .iter()
        .find(|t| t.name == "khac")
        .expect("the task");
    assert_eq!(other.prompt, "Chỉ có câu lệnh.");
}

/// AI-F11: names in the combining form are read as they are.
#[test]
fn decomposed_names_are_kept() {
    let name = "Tie\u{302}\u{301}ng Vie\u{323}\u{302}t";
    let manifest = format!("name = \"{name}\"");
    let bytes = build(&[("pack.toml", &manifest), ("a.md", THANKS)]).expect("a pack file");
    assert_eq!(Pack::open(&bytes).expect("a pack").name, name);
}

/// AI-F11, "Gói chứa mã": refused, with the reason, and nothing is written.
#[test]
fn a_pack_with_code_is_refused() {
    let program: &[u8] = b"MZ\x90\x00\x03\x00\x00\x00";
    for (name, data) in [
        ("cai-dat.dll", program),
        ("chay.ps1", b"Remove-Item x"),
        ("macro.js", b"alert(1)"),
        ("anh.png", b"\x89PNG"),
        ("khong-duoi", b"chu"),
        ("khac.toml", b"a = 1"),
        // A program that calls itself text.
        ("huong-dan.md", program),
    ] {
        let dir = temp_dir();
        let error = install(&with(name, data), &dir).expect_err(name);
        assert_eq!(error, PackError::NotText(name.to_owned()));
        assert!(error.message_vi().contains("Gói tác vụ chỉ được chứa chữ"));
        assert!(!dir.exists(), "nothing was written for {name}");
    }
}

/// AIP-T6: names that lead out of the pack are refused.
#[test]
fn paths_cannot_leave_the_pack() {
    for name in [
        "../ngoai.md",
        "a/../../ngoai.md",
        "/etc/ngoai.md",
        "C:/ngoai.md",
        "a\\..\\ngoai.md",
        "./a.md",
        "a//b.md",
    ] {
        let error = Pack::open(&with(name, b"# A\n\nB")).expect_err(name);
        assert_eq!(error, PackError::BadPath(name.to_owned()));
    }
}

/// AIP-T6: neither a large file nor one that unpacks into a large one is read.
#[test]
fn large_packs_are_refused() {
    let noise: Vec<u8> = (0..2_000_000u32)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 25) as u8 | 1)
        .collect();
    assert_eq!(Pack::open(&with("a.md", &noise)), Err(PackError::TooBig));
    let bomb = with("a.md", &vec![b'a'; 3_000_000]);
    assert!(bomb.len() < 100_000);
    assert_eq!(Pack::open(&bomb), Err(PackError::TooBig));
}

/// AI-F11: the person sees the whole prompt, so characters that do not show are refused.
#[test]
fn hidden_characters_are_refused() {
    for hidden in [
        '\u{200b}',
        '\u{202e}',
        '\u{2066}',
        '\u{e0041}',
        '\u{feff}',
        '\u{1b}',
    ] {
        let text = format!("# Tên\n\nCâu lệnh{hidden} bình thường.");
        let error = Pack::open(&with("a.md", text.as_bytes())).expect_err("hidden");
        assert!(
            matches!(error, PackError::NotText(_) | PackError::Invalid(_)),
            "{hidden:?}"
        );
    }
    let named = "name = \"Gói \u{202e}gpj.exe\"";
    let bytes = zip_of(&[("pack.toml", named.as_bytes()), ("a.md", THANKS.as_bytes())]);
    assert!(Pack::open(&bytes).is_err());
}

/// Files that are not a pack are told apart from bad ones.
#[test]
fn other_files_are_not_packs() {
    assert_eq!(
        Pack::open("chữ thường".as_bytes()),
        Err(PackError::NotAPack)
    );
    assert_eq!(
        Pack::open(&zip_of(&[("a.md", b"# A\n\nB")])),
        Err(PackError::NotAPack)
    );
    let no_tasks = zip_of(&[("pack.toml", MANIFEST.as_bytes())]);
    assert!(matches!(Pack::open(&no_tasks), Err(PackError::Invalid(_))));
    let nameless = zip_of(&[("pack.toml", b"version = \"1\""), ("a.md", b"# A\n\nB")]);
    assert!(matches!(Pack::open(&nameless), Err(PackError::Invalid(_))));
    let empty = with("rong.md", "# Chỉ có tên\n".as_bytes());
    assert!(matches!(Pack::open(&empty), Err(PackError::Invalid(_))));
}

/// AI-F11, "Cài gói của khoa": installed once, there next time; a new version replaces the old.
#[test]
fn an_installed_pack_is_there_next_time() {
    let dir = temp_dir();
    assert!(installed(&dir).is_empty());
    let first = install(&with("b.md", b"# B\n\nC"), &dir).expect("installed");
    assert_eq!(installed(&dir), std::slice::from_ref(&first));
    let newer = MANIFEST.replace("1.0", "2.0");
    let bytes = build(&[("pack.toml", &newer), ("a.md", THANKS)]).expect("a pack file");
    let second = install(&bytes, &dir).expect("installed");
    assert_eq!(installed(&dir), std::slice::from_ref(&second));

    // A pack of another publisher with the same name does not take its place.
    let other = MANIFEST.replace("Khoa CNTT", "Khoa Kinh tế");
    let bytes = build(&[("pack.toml", &other), ("a.md", THANKS)]).expect("a pack file");
    install(&bytes, &dir).expect("installed");
    assert_eq!(installed(&dir).len(), 2);

    // One damaged on disk is left out, not run.
    for f in fs::read_dir(&dir).expect("the folder") {
        assert!(
            f.expect("a file")
                .path()
                .extension()
                .is_some_and(|e| e == "vspack")
        );
    }
    fs::write(dir.join("hong.vspack"), b"khong phai zip").expect("written");
    assert_eq!(installed(&dir).len(), 2);
    remove(&second, &dir).expect("removed");
    assert_eq!(installed(&dir).len(), 1);
}

/// Task 5.4: the pack that comes with the app passes the same checks.
#[test]
fn the_sample_pack_is_a_good_pack() {
    let pack = Pack::sample().expect("a pack");
    for name in ["lời cảm ơn khóa luận", "văn bản hành chính"] {
        assert!(pack.tasks.iter().any(|t| t.name.contains(name)), "{name}");
    }
    assert!(pack.tasks.iter().all(|t| !t.description.is_empty()));
}
