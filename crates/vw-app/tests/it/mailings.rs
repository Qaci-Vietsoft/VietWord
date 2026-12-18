//! The "Gửi thư" tab, driven by the names on its buttons: `vietword-add-files-templates-mailmerge`,
//! requirements "Trộn thư từ danh sách" (WRD-F8.1) and "Trường đọc số thành chữ trong trộn thư"
//! (WRD-F8.2). The names and units are made up.

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};

use eframe::egui;
use vw_doc::{Document, TextFormat};

use crate::window::{Desk, Window};

fn field(name: &str) -> TextFormat {
    TextFormat {
        merge: Some(name.to_owned()),
        ..TextFormat::default()
    }
}

/// A template whose one paragraph is `parts`: plain text, or a field named after `«…»`.
fn template(desk: &Desk, parts: &[&str]) -> PathBuf {
    let mut doc = Document::with_seed(13);
    let p = doc.push_paragraph("", None);
    for part in parts {
        let format = match part.strip_prefix('«').and_then(|r| r.strip_suffix('»')) {
            Some(name) => field(name),
            None => TextFormat::default(),
        };
        doc.append_run(p, part, format).expect("a paragraph");
    }
    desk.save(&doc)
}

fn list(desk: &Desk, name: &str, bytes: &[u8]) -> PathBuf {
    let path = desk.dir.join(name);
    std::fs::write(&path, bytes).expect("written");
    path
}

/// A file dragged from the file manager.
#[derive(Debug)]
struct Dragged(PathBuf);

impl egui::DroppedFile for Dragged {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

impl Window<'_> {
    /// Drops a file from the file manager onto the window.
    fn drop_file(&mut self, path: &Path) {
        self.0
            .input_mut()
            .dropped_files
            .push(std::sync::Arc::new(Dragged(path.to_owned())));
        self.0.run_ok();
    }

    /// Whether the page shows the invitation to `name`: the merged line, not the ribbon's
    /// look at the list's first row.
    fn page_invites(&self, name: &str) -> bool {
        let line = format!("{name}Kính mời");
        self.painted().iter().any(|t| t.contains(&line))
    }
}

// WRD-F8.1 "Giấy mời từ danh sách Excel": a list dropped on the window, a field put in at the
// caret, each invitation previewed in place, then merged one a page; the template comes back.
#[test]
fn invitations_are_merged_from_a_dropped_list_one_a_page() {
    let desk = Desk::new();
    let file = desk.file(&["Kính mời tới dự lễ khai giảng."]);
    let people = list(
        &desk,
        "khách mời.csv",
        "HoTen,DonVi\nTrần Thị Hằng,Phòng Đào tạo\nLê Văn Đức,Khoa Công nghệ\n".as_bytes(),
    );
    let mut w = desk.open(Some(&file));
    w.click("Gửi thư");
    assert!(w.shows("Chưa chọn danh sách"));
    assert!(w.disabled("Chèn trường"));
    w.drop_file(&people);
    assert!(w.shows("2 người nhận"));
    w.click("Chèn trường");
    w.click("HoTen");
    assert_eq!(w.texts(), ["«HoTen»Kính mời tới dự lễ khai giảng."]);
    w.click("Xem kết quả");
    assert!(w.page_invites("Trần Thị Hằng"));
    assert!(w.shows("Bản 1/2"));
    w.click("Bản sau");
    assert!(w.page_invites("Lê Văn Đức") && !w.page_invites("Trần Thị Hằng"));
    assert_eq!(
        w.texts(),
        ["«HoTen»Kính mời tới dự lễ khai giảng."],
        "a preview leaves the template as it is"
    );
    w.click("Trộn ra tài liệu mới");
    assert_eq!(
        w.texts(),
        [
            "Trần Thị HằngKính mời tới dự lễ khai giảng.",
            "Lê Văn ĐứcKính mời tới dự lễ khai giảng."
        ]
    );
    let doc = w.app().session().doc();
    let second = doc.paragraphs().nth(1).expect("the second invitation");
    assert!(
        second.props().page_break_before,
        "each invitation on a page"
    );
    assert!(w.shows("Đã trộn 2 bản"));
    w.click("Quay lại mẫu");
    assert_eq!(w.texts(), ["«HoTen»Kính mời tới dự lễ khai giảng."]);
}

// WRD-F8.1 "CSV lưu bằng Windows-1258": the tab suggests the encoding and shows the first row
// right.
#[test]
fn a_list_saved_in_windows_1258_suggests_it_and_reads_right() {
    let desk = Desk::new();
    let old = list(
        &desk,
        "danh sách cũ.csv",
        b"HoTen;DonVi\r\nTr\xE2\xCCn Thi\xF2 H\xE3\xCCng;Pho\xCCng \xD0a\xCCo ta\xF2o\r\n",
    );
    let mut w = desk.open(None);
    w.click("Gửi thư");
    w.drop_file(&old);
    assert!(w.shows("Windows-1258 (đề xuất)"));
    assert!(w.shows("Trần Thị Hằng"));
    assert!(w.shows("Phòng Đào tạo"));
}

// WRD-F8.1 "Thiếu cột trong nguồn dữ liệu": the field without a column is named before the
// merge, and is mapped to another column or left blank.
#[test]
fn a_field_without_a_column_is_mapped_before_merging() {
    let desk = Desk::new();
    let file = template(&desk, &["Kính mời ", "«HoTen»", ", ", "«ChucVu»", "."]);
    let people = list(
        &desk,
        "giảng viên.csv",
        "HoTen,VaiTro\nPhạm Thu Hà,Giảng viên\n".as_bytes(),
    );
    let mut w = desk.open(Some(&file));
    w.click("Gửi thư");
    w.drop_file(&people);
    w.click("Trộn ra tài liệu mới");
    assert!(w.shows("Trường chưa có cột"));
    assert!(w.shows("ChucVu"));
    assert_eq!(
        w.texts(),
        ["Kính mời «HoTen», «ChucVu»."],
        "nothing merged yet"
    );
    w.click("VaiTro");
    w.click("Trộn");
    assert_eq!(w.texts(), ["Kính mời Phạm Thu Hà, Giảng viên."]);
    w.click("Quay lại mẫu");
    w.click("Trộn ra tài liệu mới");
    w.click("Để trống");
    w.click("Trộn");
    assert_eq!(w.texts(), ["Kính mời Phạm Thu Hà, ."]);
}

// WRD-F8.2 "Cách đọc miền Nam" and "Ô trống": the amount in words is put in from the field
// list, read the South's way, and a row with no amount is named after the merge.
#[test]
fn the_amount_in_words_reads_the_souths_way_and_blank_rows_are_named() {
    let desk = Desk::new();
    let file = desk.file(&["Học phí: "]);
    let fees = list(
        &desk,
        "học phí.csv",
        "HoTen,SoTien\nVõ Thị Sáu,105000\nĐặng Thùy Trâm,\n".as_bytes(),
    );
    let mut w = desk.open(Some(&file));
    w.click("Gửi thư");
    w.drop_file(&fees);
    w.click("Chèn trường");
    w.click("SoTien bằng chữ");
    assert_eq!(w.texts(), ["«SoTien_BangChu»Học phí: "]);
    w.click("Miền Nam");
    w.click("Trộn ra tài liệu mới");
    assert_eq!(
        w.texts(),
        ["Một trăm lẻ năm ngàn đồngHọc phí: ", "Học phí: "]
    );
    assert!(w.shows("dòng 2"), "{}", w.everything());
}

/// The same package with a mail merge source written into its settings, as Word does.
fn with_source(bytes: &[u8], source: &str) -> Vec<u8> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).expect("there");
        let name = file.name().expect("a name").into_owned();
        let mut data = Vec::new();
        file.read_to_end(&mut data).expect("reads");
        if name == "word/settings.xml" {
            let text = String::from_utf8(data).expect("UTF-8");
            let merge = format!(
                r#"<w:mailMerge><w:mainDocumentType w:val="formLetters"/><w:dataType w:val="native"/><w:connectString w:val="Data Source={source};Mode=Read"/></w:mailMerge></w:settings>"#
            );
            data = text.replace("</w:settings>", &merge).into_bytes();
        }
        out.start_file(name, zip::write::SimpleFileOptions::default())
            .expect("starts");
        out.write_all(&data).expect("writes");
    }
    out.finish().expect("finishes").into_inner()
}

// WRD-F8.1 "Nguồn dữ liệu trỏ tới ổ mạng" (WRD-SEC-08): a list named inside the document is
// not read until the person says so, and its full path is shown.
#[test]
fn a_list_named_in_the_document_is_read_only_when_allowed() {
    let desk = Desk::new();
    let people = list(&desk, "danh sách.csv", "HoTen\nNgô Bảo Châu\n".as_bytes());
    let source = people.display().to_string();
    let plain = desk.file(&["Kính mời"]);
    let bytes = with_source(&std::fs::read(&plain).expect("a file"), &source);
    std::fs::write(&plain, bytes).expect("written");
    let mut w = desk.open(Some(&plain));
    assert!(w.shows("Kết nối nguồn dữ liệu này?"));
    assert!(w.shows(&source), "the full path: {}", w.everything());
    w.click("Gửi thư");
    assert!(w.shows("Chưa chọn danh sách"));
    w.click("Kết nối");
    assert!(w.shows("1 người nhận"));
    assert!(!w.shows("Kết nối nguồn dữ liệu này?"));
}
