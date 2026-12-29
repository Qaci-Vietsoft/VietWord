//! The "Tệp" tab, driven as a person does: opening .doc and .pdf files, writing a PDF, printing
//! with a preview, and the files opened lately. The system's file dialogs and printers are
//! stand-ins, so nothing here shows a dialog or prints.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eframe::egui;
use egui_kittest::kittest::Queryable;
use unicode_normalization::UnicodeNormalization;
use vw_app::files::Choose;
use vw_app::printing::{Job, Printer, Printing, Sides};
use vw_doc::{Document, ParaProps};

use crate::window::{Desk, Window};

const OLD_DOC: &[u8] = include_bytes!("../../../vw-import/tests/fixtures/bao-cao.doc");
const OLD_PDF: &[u8] = include_bytes!("../../../vw-import/tests/fixtures/bao-cao.pdf");

/// What the person picks in the next dialog, and what the dialogs proposed.
#[derive(Clone, Default)]
pub(crate) struct Hand(Arc<Mutex<Picks>>);

#[derive(Default)]
struct Picks {
    next: Option<PathBuf>,
    asked: Vec<(Option<PathBuf>, String)>,
}

impl Hand {
    fn picks(&self, path: &Path) {
        self.0.lock().expect("one thread").next = Some(path.to_owned());
    }

    /// The folder and name the last dialog proposed.
    fn proposed(&self) -> (Option<PathBuf>, String) {
        let picks = self.0.lock().expect("one thread");
        picks.asked.last().cloned().expect("a dialog was shown")
    }

    fn answer(&self, folder: Option<&Path>, name: &str) -> Option<PathBuf> {
        let mut picks = self.0.lock().expect("one thread");
        picks
            .asked
            .push((folder.map(Path::to_owned), name.to_owned()));
        picks.next.take()
    }
}

impl Choose for Hand {
    fn open(&self) -> Option<PathBuf> {
        self.answer(None, "")
    }

    fn save(&self, folder: Option<&Path>, name: &str) -> Option<PathBuf> {
        self.answer(folder, name)
    }

    fn export(&self, folder: Option<&Path>, name: &str) -> Option<PathBuf> {
        self.answer(folder, name)
    }
}

/// Printers that keep what they are sent.
#[derive(Clone, Default)]
pub(crate) struct Printers(Arc<Mutex<Room>>);

#[derive(Default)]
struct Room {
    printers: Vec<Printer>,
    jobs: Vec<Job>,
    broken: Option<String>,
}

impl Printers {
    fn with(names: &[&str]) -> Printers {
        let printers = Printers::default();
        printers.0.lock().expect("no panic").printers = names
            .iter()
            .enumerate()
            .map(|(i, name)| Printer {
                name: (*name).to_owned(),
                default: i + 1 == names.len(),
            })
            .collect();
        printers
    }

    fn jobs(&self) -> Vec<Job> {
        self.0.lock().expect("no panic").jobs.clone()
    }
}

impl Printing for Printers {
    fn printers(&self) -> Result<Vec<Printer>, String> {
        Ok(self.0.lock().expect("no panic").printers.clone())
    }

    fn print(&self, job: &Job) -> Result<(), String> {
        let mut room = self.0.lock().expect("no panic");
        if let Some(why) = &room.broken {
            return Err(why.clone());
        }
        room.jobs.push(job.clone());
        Ok(())
    }
}

fn paged(pages: usize) -> Document {
    let mut doc = Document::with_seed(21);
    for n in 1..=pages {
        let id = doc.push_paragraph(&format!("Nội dung trang số {n}."), None);
        let props = ParaProps {
            page_break_before: n > 1,
            ..Default::default()
        };
        doc.set_props(id, props).expect("a new page");
    }
    doc
}

/// The words of each page of a PDF, as another program reads them.
fn pdf_pages(bytes: &[u8]) -> Vec<String> {
    let pages = vw_import::pdf_lines(bytes).expect("a PDF with text");
    pages
        .iter()
        .map(|p| {
            let lines: Vec<&str> = p.lines.iter().map(|l| l.text.as_str()).collect();
            lines.join(" ").nfc().collect()
        })
        .collect()
}

fn open_file(w: &mut Window, desk: &Desk, path: &Path) {
    desk.hand.picks(path);
    w.click("Tệp");
    w.click("Mở…");
}

// WRD-F10.5, Scenario: Mở tệp .doc cũ
#[test]
fn an_old_doc_opens_and_is_saved_as_a_docx_next_to_it() {
    let desk = Desk::new();
    let old = desk.dir.join("Báo cáo cũ.doc");
    std::fs::write(&old, OLD_DOC).expect("written");
    let mut w = desk.open(None);
    open_file(&mut w, &desk, &old);
    assert!(w.texts().len() > 5, "{}", w.everything());
    assert!(w.shows("Báo cáo cũ"), "the document keeps the file's name");
    assert!(w.shows(".docx"), "said that saving makes a .docx");

    let new = desk.dir.join("Báo cáo cũ.docx");
    desk.hand.picks(&new);
    w.click("Lưu");
    let (folder, name) = desk.hand.proposed();
    assert_eq!(folder.as_deref(), Some(desk.dir.as_path()));
    assert_eq!(name, "Báo cáo cũ.docx");
    assert_eq!(std::fs::read(&old).expect("still there"), OLD_DOC);
    let saved = vw_docx::read(&std::fs::read(&new).expect("saved")).expect("a docx");
    let texts: Vec<_> = saved
        .doc
        .paragraphs()
        .map(|p| p.text().to_owned())
        .collect();
    assert_eq!(texts, w.texts());
}

// WRD-F10.5, Scenario: Mở PDF để sửa chữ
#[test]
fn a_pdf_opens_as_text_to_edit_and_stays_as_it_is() {
    let desk = Desk::new();
    let pdf = desk.dir.join("Đề cương.pdf");
    std::fs::write(&pdf, OLD_PDF).expect("written");
    let mut w = desk.open(None);
    open_file(&mut w, &desk, &pdf);
    let known = vw_import::read(OLD_PDF).expect("text").doc;
    let known: Vec<_> = known.paragraphs().map(|p| p.text().to_owned()).collect();
    assert_eq!(w.texts(), known);
    assert!(w.shows("Đề cương"));

    // Never back over the PDF without being asked.
    w.click("Xuất PDF");
    let (_, name) = desk.hand.proposed();
    assert!(name.ends_with(".pdf") && name != "Đề cương.pdf", "{name}");
    assert_eq!(std::fs::read(&pdf).expect("still there"), OLD_PDF);
}

// WRD-F10.5, Scenario: PDF là ảnh quét — said plainly, and the open document stays
#[test]
fn a_file_that_cannot_be_read_leaves_the_document_alone() {
    let desk = Desk::new();
    let mine = desk.file(&["Bài đang viết dở."]);
    let mut w = desk.open(Some(&mine));
    let bad = desk.dir.join("hỏng.doc");
    std::fs::write(&bad, &OLD_DOC[..2000]).expect("written");
    open_file(&mut w, &desk, &bad);
    assert!(w.shows("Tệp bị hỏng"), "{}", w.everything());
    assert_eq!(w.texts(), ["Bài đang viết dở."]);
}

// WRD-F10.3, Scenario: Giữ nguyên bố cục — whatever the zoom
#[test]
fn the_pdf_has_the_pages_and_the_words_on_screen() {
    let desk = Desk::new();
    let mut doc = paged(3);
    let nfd: String = "Phương pháp nghiên cứu".nfd().collect();
    doc.push_paragraph(&nfd, None);
    let file = desk.save(&doc);
    let mut w = desk.open(Some(&file));
    w.click("Xem");
    w.click("Một trang");
    let out = desk.dir.join("ra.pdf");
    desk.hand.picks(&out);
    w.click("Tệp");
    w.click("Xuất PDF");
    let (folder, name) = desk.hand.proposed();
    assert_eq!(folder.as_deref(), Some(desk.dir.as_path()));
    assert_eq!(name, "Báo cáo.pdf");
    assert!(w.shows("Trang 1 / 3"), "{}", w.everything());
    let pages = pdf_pages(&std::fs::read(&out).expect("written"));
    assert_eq!(pages.len(), 3);
    assert!(pages[0].contains("Nội dung trang số 1."));
    assert!(pages[2].contains("Phương pháp nghiên cứu"), "{pages:?}");
    assert!(w.shows("Đã xuất PDF"));
}

// WRD-F10.5, Scenario: Lưu thành PDF
#[test]
fn saving_as_a_pdf_writes_one_and_keeps_the_docx_as_the_document() {
    let desk = Desk::new();
    let file = desk.file(&["Tiếng Việt có dấu."]);
    let mut w = desk.open(Some(&file));
    let out = desk.dir.join("Bản gửi thầy.PDF");
    desk.hand.picks(&out);
    w.click("Tệp");
    w.click("Lưu thành…");
    let bytes = std::fs::read(&out).expect("written");
    assert!(bytes.starts_with(b"%PDF-"));
    assert_eq!(pdf_pages(&bytes), ["Tiếng Việt có dấu."]);
    assert!(w.shows("Báo cáo") && !w.shows("Bản gửi thầy.docx"));
    let before = std::fs::read(&file).expect("still there");
    w.click("Lưu");
    assert!(w.shows("Đã lưu"));
    assert!(vw_docx::read(&std::fs::read(&file).expect("there")).is_ok());
    assert!(vw_docx::read(&before).is_ok());
}

// WRD-F10.5, Scenario: Lưu thành PDF — a name without an ending, or with a dot in it, is a .docx
#[test]
fn a_name_without_a_known_ending_is_saved_as_a_docx() {
    let desk = Desk::new();
    let file = desk.file(&["Bản thảo."]);
    let mut w = desk.open(Some(&file));
    w.click("Tệp");
    desk.hand.picks(&desk.dir.join("Bản 1.2"));
    w.click("Lưu thành…");
    assert!(desk.dir.join("Bản 1.2.docx").exists());

    // The dialog asked only about the name typed, so another file is not written over.
    let other = desk.dir.join("Khác.docx");
    std::fs::write(&other, "của người khác").expect("written");
    desk.hand.picks(&desk.dir.join("Khác"));
    w.click("Lưu thành…");
    assert_eq!(
        std::fs::read(&other).expect("there"),
        "của người khác".as_bytes()
    );
    assert!(w.shows("đã có"), "{}", w.everything());
}

fn printing(desk: &Desk, w: &mut Window) {
    w.click("Tệp");
    w.click("In");
    w.wait("the printers", |w| w.has("Máy in") && w.shows("HP tầng 2"));
    assert!(desk.printers.jobs().is_empty(), "nothing before asked");
}

fn wait_job(desk: &Desk, w: &mut Window) -> Job {
    w.wait("the job", |_| !desk.printers.jobs().is_empty());
    w.wait("the answer", |w| w.shows("Đã gửi"));
    desk.printers.jobs().remove(0)
}

// WRD-F10.7, Scenario: In khoảng trang
#[test]
fn printing_a_range_previews_and_sends_just_those_pages() {
    let mut desk = Desk::new();
    desk.printers = Printers::with(&["Máy in phòng 301", "HP tầng 2"]);
    let file = desk.save(&paged(12));
    let mut w = desk.open(Some(&file));
    printing(&desk, &mut w);
    assert!(w.shows("Tờ 1 / 12"), "{}", w.everything());
    w.type_in("Khoảng trang", "1-3, 10");
    assert!(w.shows("Tờ 1 / 4"), "{}", w.everything());
    assert!(w.has("Xem trước tờ 1"), "a picture of the first sheet");
    for _ in 0..3 {
        w.click("Tờ sau");
    }
    assert!(w.has("Xem trước tờ 4") && w.shows("Tờ 4 / 4"));
    w.click("In hai mặt, lật theo cạnh dài");
    w.type_in("Số bản", "2");
    w.click("Gửi tới máy in");
    let job = wait_job(&desk, &mut w);
    assert_eq!(job.printer, "HP tầng 2", "the default one");
    assert_eq!((job.copies, job.sides), (2, Sides::LongEdge));
    assert_eq!(job.title, "Báo cáo");
    let pages = pdf_pages(&job.pdf);
    let expected = [1, 2, 3, 10].map(|n| format!("Nội dung trang số {n}."));
    assert_eq!(pages, expected);
    assert!((job.paper_mm.0 - 210.0).abs() < 0.5 && (job.paper_mm.1 - 297.0).abs() < 0.5);
    assert!(!w.has("Gửi tới máy in"), "the dialog closed");
}

// WRD-F10.7, Scenario: Khoảng trang sai
#[test]
fn a_wrong_range_is_said_and_nothing_is_sent() {
    let mut desk = Desk::new();
    desk.printers = Printers::with(&["HP tầng 2"]);
    let file = desk.save(&paged(4));
    let mut w = desk.open(Some(&file));
    printing(&desk, &mut w);
    for wrong in ["4-2", "50"] {
        w.type_in("Khoảng trang", wrong);
        assert!(w.shows("Khoảng trang không hợp lệ"), "{wrong}");
        assert!(w.disabled("Gửi tới máy in"));
        w.click("Gửi tới máy in");
    }
    assert!(desk.printers.jobs().is_empty());
    w.click("Hủy");
    assert!(!w.has("Gửi tới máy in"));
}

// WRD-F10.7, Scenario: Chọn khổ giấy và nhiều trang trên một tờ
#[test]
fn the_paper_and_pages_on_a_sheet_are_chosen_in_the_dialog() {
    let mut desk = Desk::new();
    desk.printers = Printers::with(&["HP tầng 2"]);
    let file = desk.save(&paged(3));
    let mut w = desk.open(Some(&file));
    printing(&desk, &mut w);
    w.click("Khổ giấy in");
    w.click("A5 (14,8 × 21 cm)");
    w.click("Số trang trên một tờ");
    w.click("2 trang");
    assert!(w.shows("Tờ 1 / 2"), "{}", w.everything());
    w.click("Gửi tới máy in");
    let job = wait_job(&desk, &mut w);
    let (a, b) = job.paper_mm;
    assert!((a.min(b) - 148.0).abs() < 0.5 && (a.max(b) - 210.0).abs() < 0.5);
    assert_eq!(pdf_pages(&job.pdf).len(), 2);
}

// WRD-F10.7, Scenario: Máy in báo lỗi
#[test]
fn a_printer_that_fails_or_is_missing_is_said_in_vietnamese() {
    let mut desk = Desk::new();
    desk.printers = Printers::with(&["HP tầng 2"]);
    desk.printers.0.lock().expect("no panic").broken = Some("Máy in đang tắt.".into());
    let file = desk.save(&paged(1));
    let mut w = desk.open(Some(&file));
    printing(&desk, &mut w);
    w.click("Gửi tới máy in");
    w.wait("the trouble", |w| w.shows("Máy in đang tắt."));

    let none = Desk::new();
    let file = none.save(&paged(1));
    let mut w = none.open(Some(&file));
    // Ctrl+P is the same.
    w.key(egui::Key::P);
    w.wait("no printer", |w| w.shows("Máy này chưa có máy in nào"));
    assert!(w.disabled("Gửi tới máy in"));
    assert!(w.has("Xem trước tờ 1"), "one can still look");
}

// WRD-F10.8, Scenario: Mở lại tệp gần đây
#[test]
fn a_file_opened_before_is_in_the_recent_list_next_time() {
    let desk = Desk::new();
    let first = desk.file(&["Bài thứ nhất."]);
    let second = desk.dir.join("Kế hoạch.docx");
    std::fs::copy(&first, &second).expect("copied");
    drop(desk.open(Some(&first)));
    drop(desk.open(Some(&second)));
    drop(desk.open(Some(&first)));

    let mut w = desk.open(None);
    w.click("Tệp");
    w.click("Gần đây");
    let listed = w.everything();
    let at = |name: &str| {
        listed
            .find(name)
            .unwrap_or_else(|| panic!("{name}: {listed}"))
    };
    assert!(at("Báo cáo.docx") < at("Kế hoạch.docx"), "the latest first");
    assert_eq!(w.0.query_all_by_label_contains("Báo cáo.docx").count(), 1);
    w.click("Kế hoạch.docx");
    assert_eq!(w.texts(), ["Bài thứ nhất."]);
    assert!(w.shows("Đã mở"));
}

// WRD-F10.8, Scenario: Tệp gần đây không còn
#[test]
fn a_recent_file_that_is_gone_is_said_and_leaves_the_list() {
    let desk = Desk::new();
    let file = desk.file(&["Sẽ bị xóa."]);
    drop(desk.open(Some(&file)));
    std::fs::remove_file(&file).expect("removed");
    let mut w = desk.open(None);
    w.click("Tệp");
    w.click("Gần đây");
    w.click("Báo cáo.docx");
    assert!(w.shows("không còn ở chỗ cũ"), "{}", w.everything());
    w.click("Gần đây");
    assert!(!w.has("Báo cáo.docx"));
    assert!(w.shows("Chưa có tệp nào"));
}

// WRD-F10.8, Scenario: Mở tệp gần đây khi có thay đổi chưa lưu
#[test]
fn unsaved_changes_are_asked_about_before_a_recent_file_opens() {
    let desk = Desk::new();
    let file = desk.file(&["Bài cũ."]);
    drop(desk.open(Some(&file)));
    let mut w = desk.open(None);
    w.0.event(egui::Event::Text("Chữ mới gõ".into()));
    w.0.run_ok();
    w.click("Tệp");
    w.click("Gần đây");
    w.click("Báo cáo.docx");
    assert!(w.shows("có thay đổi chưa lưu"), "{}", w.everything());
    w.click("Hủy");
    assert_eq!(w.texts(), ["Chữ mới gõ"]);
    w.click("Gần đây");
    w.click("Báo cáo.docx");
    w.click("Không lưu");
    assert_eq!(w.texts(), ["Bài cũ."]);
}

// WRD-F10.7, Scenario: In khoảng trang, through the system's own printing. Where the build runs,
// VIETWORD_TEST_PRINTER names a printer set up for this test, and VIETWORD_TEST_PRINTED the
// folder it leaves its sheets in as a PDF, if it does. Nothing is ever sent to a real printer.
#[test]
fn the_systems_own_printing_takes_the_job() {
    use vw_app::printing::SystemPrinters;
    let Ok(name) = std::env::var("VIETWORD_TEST_PRINTER") else {
        return;
    };
    let listed = SystemPrinters.printers().expect("the printers");
    assert!(listed.iter().any(|p| p.name == name), "{listed:?}");

    let mut paginator = vw_layout::Paginator::new();
    let doc = paged(3);
    let layout = paginator.layout(&doc);
    let options = vw_pdf::Options {
        pages: Some(vec![0, 2]),
        ..Default::default()
    };
    let pdf = vw_pdf::write(&mut paginator, &doc, &layout, &options).expect("a PDF");
    let job = Job {
        printer: name,
        title: "Báo cáo thử in".into(),
        pdf,
        copies: 1,
        sides: Sides::One,
        paper_mm: (210.0, 297.0),
    };
    SystemPrinters.print(&job).expect("printed");

    let Ok(folder) = std::env::var("VIETWORD_TEST_PRINTED") else {
        return;
    };
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let sheets = loop {
        let files = std::fs::read_dir(&folder).into_iter().flatten().flatten();
        let printed = files
            .filter_map(|f| std::fs::read(f.path()).ok())
            .find_map(|b| Some((vw_pdf::page_count(&b)?, b)));
        if let Some(p) = printed {
            break p;
        }
        assert!(std::time::Instant::now() < until, "no sheets in {folder}");
        std::thread::sleep(std::time::Duration::from_millis(500));
    };
    assert_eq!(sheets.0, 2, "the two pages asked for");
    let (w, h) = vw_pdf::page_size(&sheets.1).expect("a size");
    assert!(
        (w - 595.3).abs() < 3.0 && (h - 841.9).abs() < 3.0,
        "{w} × {h}"
    );
    let seen = vw_pdf::render(&sheets.1, 1, 600).expect("a picture");
    let dark = seen.rgba.chunks(4).filter(|p| p[0] < 128).count();
    assert!(dark > 50, "the words are on the sheet");
}
