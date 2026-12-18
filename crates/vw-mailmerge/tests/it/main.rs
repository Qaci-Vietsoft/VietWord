//! Integration tests for vw-mailmerge: `vietword-add-files-templates-mailmerge`, requirements
//! "Trộn thư từ danh sách" (WRD-F8.1) and "Trường đọc số thành chữ trong trộn thư" (WRD-F8.2).
//! The names and units are made up (no real student data).

use std::io::Write as _;
use std::time::{Duration, Instant};

use unicode_normalization::UnicodeNormalization as _;
use vs_text_vi::Region;
use vw_doc::{Block, Document, TextFormat};
use vw_mailmerge::{
    Encoding, List, Options, check, chosen, fields, file_names, find, merge, merge_each, preview,
    read_csv, read_list, read_xlsx, sort, unmatched, write_csv,
};

/// "Trần Thị Hằng" with the marks typed after the letters (NFD), as macOS may store it.
fn nfd(s: &str) -> String {
    s.nfd().collect()
}

fn field(name: &str) -> TextFormat {
    TextFormat {
        merge: Some(name.to_owned()),
        ..TextFormat::default()
    }
}

/// An invitation: "Kính mời «HoTen», «ChucVu» «DonVi»" and a closing line.
fn invitation() -> Document {
    let mut doc = Document::with_seed(7);
    doc.push_paragraph("GIẤY MỜI", Some("Title"));
    let p = doc.push_paragraph("Kính mời ", None);
    for (text, format) in [
        ("«HoTen»", field("HoTen")),
        (", ", TextFormat::default()),
        ("«ChucVu»", field("ChucVu")),
        (" ", TextFormat::default()),
        ("«DonVi»", field("DonVi")),
    ] {
        doc.append_run(p, text, format).expect("a paragraph");
    }
    doc.push_paragraph("tới dự lễ khai giảng năm học mới.", None);
    doc
}

/// A tuition notice with the amount in figures and in words.
fn notice() -> Document {
    let mut doc = Document::with_seed(9);
    let p = doc.push_paragraph("Học phí: ", None);
    doc.append_run(p, "«SoTien»", field("SoTien"))
        .expect("a paragraph");
    doc.append_run(p, " (", TextFormat::default())
        .expect("a paragraph");
    doc.append_run(p, "«SoTien_BangChu»", field("SoTien_BangChu"))
        .expect("a paragraph");
    doc.append_run(p, ")", TextFormat::default())
        .expect("a paragraph");
    doc
}

fn list(columns: &[&str], rows: &[&[&str]]) -> List {
    List {
        columns: columns.iter().map(|c| (*c).to_owned()).collect(),
        rows: rows
            .iter()
            .map(|r| r.iter().map(|v| (*v).to_owned()).collect())
            .collect(),
        encoding: None,
    }
}

fn body_text(doc: &Document) -> String {
    doc.paragraphs()
        .map(|p| p.text().nfc().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// An .xlsx workbook with one sheet; the first row is text kept in the shared strings, the
/// others mix shared and inline strings and numbers, as spreadsheet programs write them.
fn workbook(rows: &[Vec<String>]) -> Vec<u8> {
    let col = |i: usize| char::from(b'A' + u8::try_from(i).expect("few columns"));
    let mut shared: Vec<String> = Vec::new();
    let mut sheet = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#,
    );
    for (r, row) in rows.iter().enumerate() {
        sheet.push_str(&format!(r#"<row r="{}">"#, r + 1));
        for (c, v) in row.iter().enumerate() {
            let at = format!("{}{}", col(c), r + 1);
            let esc = v.replace('&', "&amp;").replace('<', "&lt;");
            if !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()) {
                sheet.push_str(&format!(r#"<c r="{at}"><v>{v}</v></c>"#));
            } else if r % 2 == 1 {
                sheet.push_str(&format!(
                    r#"<c r="{at}" t="inlineStr"><is><t>{esc}</t></is></c>"#
                ));
            } else {
                shared.push(esc);
                sheet.push_str(&format!(
                    r#"<c r="{at}" t="s"><v>{}</v></c>"#,
                    shared.len() - 1
                ));
            }
        }
        sheet.push_str("</row>");
    }
    sheet.push_str("</sheetData></worksheet>");
    let strings = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="{n}" uniqueCount="{n}">{}</sst>"#,
        shared
            .iter()
            .map(|s| format!("<si><t>{s}</t></si>"))
            .collect::<String>(),
        n = shared.len()
    );
    let parts = [
        (
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/danhsach.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/></Types>"#.to_owned(),
        ),
        (
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#.to_owned(),
        ),
        (
            "xl/workbook.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Danh sách" sheetId="1" r:id="rId3"/></sheets></workbook>"#.to_owned(),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/danhsach.xml"/><Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#.to_owned(),
        ),
        ("xl/worksheets/danhsach.xml", sheet),
        ("xl/sharedStrings.xml", strings),
    ];
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    for (name, body) in parts {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .expect("a part");
        zip.write_all(body.as_bytes()).expect("written");
    }
    zip.finish().expect("a zip");
    out.into_inner()
}

/// 200 made-up people, some names in NFD.
fn people() -> Vec<Vec<String>> {
    let mut rows = vec![vec!["HoTen".into(), "DonVi".into(), "ChucVu".into()]];
    for i in 0..200 {
        let name = format!("Trần Thị Hằng {i}");
        rows.push(vec![
            if i % 3 == 0 { nfd(&name) } else { name },
            "Phòng Đào tạo".into(),
            "Trưởng phòng".into(),
        ]);
    }
    rows
}

// WRD-F8.1 "Giấy mời từ danh sách Excel": 200 invitations, one a page, names with every mark,
// well inside the 60 seconds the requirement allows.
#[test]
fn two_hundred_invitations_come_from_an_excel_list_one_a_page() {
    let rows = people();
    let list = read_xlsx(&workbook(&rows)).expect("a list");
    assert_eq!(list.columns, ["HoTen", "DonVi", "ChucVu"]);
    assert_eq!(list.rows.len(), 200);
    let template = invitation();
    let started = Instant::now();
    let merged = merge(&template, &list, &Options::default());
    assert!(started.elapsed() < Duration::from_secs(60));
    assert_eq!(merged.records, 200);
    let blocks = merged.doc.blocks();
    assert_eq!(blocks.len(), 200 * template.blocks().len());
    let starts: Vec<bool> = blocks
        .chunks(template.blocks().len())
        .map(|copy| match &copy[0] {
            Block::Para(p) => p.props().page_break_before,
            Block::Table(_) => false,
        })
        .collect();
    assert!(!starts[0], "the first invitation starts the document");
    assert!(
        starts[1..].iter().all(|&b| b),
        "each other one starts a page"
    );
    let text = body_text(&merged.doc);
    for i in [0, 1, 199] {
        assert!(text.contains(&format!(
            "Kính mời Trần Thị Hằng {i}, Trưởng phòng Phòng Đào tạo"
        )));
    }
    assert!(!text.contains('«'), "no field is left unfilled");
    assert_eq!(merged.doc.settings(), template.settings());
}

// WRD-F8.1: merged text is plain text, not a field any more, and the template is unchanged.
#[test]
fn merged_text_is_no_longer_a_field_and_the_template_stays() {
    let template = invitation();
    let before = template.clone();
    let list = list(
        &["HoTen", "DonVi", "ChucVu"],
        &[&["Lê Văn Đức", "Khoa Công nghệ", "Giảng viên"]],
    );
    let merged = merge(&template, &list, &Options::default());
    assert!(
        merged
            .doc
            .paragraphs()
            .flat_map(|p| p.runs())
            .all(|r| r.format.merge.is_none())
    );
    assert_eq!(template, before);
    assert_eq!(fields(&template), ["HoTen", "ChucVu", "DonVi"]);
}

// WRD-F8.1: a preview shows one row, and none past the end of the list.
#[test]
fn a_preview_shows_one_row() {
    let list = list(
        &["HoTen", "DonVi", "ChucVu"],
        &[
            &["Lê Văn Đức", "Khoa Công nghệ", "Giảng viên"],
            &["Phạm Thu Hà", "Phòng Công tác sinh viên", "Chuyên viên"],
        ],
    );
    let second = preview(&invitation(), &list, 1, &Options::default()).expect("a row");
    let text = body_text(&second);
    assert!(text.contains("Kính mời Phạm Thu Hà, Chuyên viên Phòng Công tác sinh viên"));
    assert!(!text.contains("Lê Văn Đức"));
    assert_eq!(second.blocks().len(), invitation().blocks().len());
    assert!(preview(&invitation(), &list, 2, &Options::default()).is_none());
}

// WRD-F8.1 "CSV lưu bằng Windows-1258": the encoding is suggested and the name reads right.
#[test]
fn a_csv_saved_in_windows_1258_is_suggested_as_such_and_reads_right() {
    // "HoTen;DonVi\r\nTrần Thị Hằng;Phòng Đào tạo" as Windows-1258 stores it: the letters â
    // (0xE2), ă (0xE3) and Đ (0xD0), and the tones as marks after them, 0xCC for the grave and
    // 0xF2 for the dot below.
    let bytes =
        b"HoTen;DonVi\r\nTr\xE2\xCCn Thi\xF2 H\xE3\xCCng;Pho\xCCng \xD0a\xCCo ta\xF2o\r\n".to_vec();
    let list = read_csv(&bytes, None).expect("a list");
    assert_eq!(list.encoding, Some(Encoding::Windows1258));
    assert_eq!(list.columns, ["HoTen", "DonVi"]);
    assert_eq!(
        list.rows[0]
            .iter()
            .map(|v| v.nfc().collect::<String>())
            .collect::<Vec<_>>(),
        ["Trần Thị Hằng", "Phòng Đào tạo"]
    );
    assert_eq!(
        list.rows[0][0], "Trần Thị Hằng",
        "values are kept precomposed (NFC)"
    );
    // The same list in UTF-8 is read as UTF-8, with or without a byte order mark.
    let utf8 = "HoTen;DonVi\r\nTrần Thị Hằng;Phòng Đào tạo\r\n";
    for bytes in [
        utf8.as_bytes().to_vec(),
        [b"\xEF\xBB\xBF", utf8.as_bytes()].concat(),
    ] {
        let list = read_csv(&bytes, None).expect("a list");
        assert_eq!(list.encoding, Some(Encoding::Utf8));
        assert_eq!(list.rows[0][0], "Trần Thị Hằng");
    }
    // The user may overrule the suggestion.
    let as_utf8 = read_csv(&bytes, Some(Encoding::Utf8)).expect("a list");
    assert_ne!(as_utf8.rows[0][0], "Trần Thị Hằng");
}

// WRD-F8.1: quoted values keep their commas, quotes and line breaks; blank lines are skipped.
#[test]
fn quoted_csv_values_keep_their_commas_and_line_breaks() {
    let text = "HoTen,DiaChi\n\"Nguyễn Văn \"\"Út\"\"\",\"Số 1, đường Láng\nHà Nội\"\n\nVõ Thị Sáu,Côn Đảo\n";
    let list = read_csv(text.as_bytes(), None).expect("a list");
    assert_eq!(list.columns, ["HoTen", "DiaChi"]);
    assert_eq!(
        list.rows,
        [
            vec![
                "Nguyễn Văn \"Út\"".to_owned(),
                "Số 1, đường Láng\nHà Nội".to_owned()
            ],
            vec!["Võ Thị Sáu".to_owned(), "Côn Đảo".to_owned()],
        ]
    );
}

// WRD-F8.1: a list file is read by its extension, and a kind not read says what to do.
#[test]
fn a_list_file_is_read_by_its_extension() {
    let dir = std::env::temp_dir().join(format!("vw-mailmerge-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let xlsx = dir.join("Danh sách khách mời.xlsx");
    std::fs::write(&xlsx, workbook(&people())).expect("written");
    assert_eq!(read_list(&xlsx).expect("a list").rows.len(), 200);
    let csv = dir.join("danh sách.csv");
    std::fs::write(&csv, "HoTen\nĐặng Thùy Trâm\n").expect("written");
    assert_eq!(
        read_list(&csv).expect("a list").rows,
        [vec!["Đặng Thùy Trâm".to_owned()]]
    );
    let ods = dir.join("danh sách.ods");
    std::fs::write(&ods, b"PK").expect("written");
    let err = read_list(&ods).expect_err("not read");
    assert!(err.message_vi().contains(".xlsx"));
    let _ = std::fs::remove_dir_all(&dir);
}

// WRD-F8.1 "Thiếu cột trong nguồn dữ liệu": the missing field is named and can be mapped to
// another column or left blank.
#[test]
fn a_field_the_list_lacks_is_named_and_can_be_mapped_or_left_blank() {
    let template = invitation();
    let list = list(
        &["hoten", "DonVi", "VaiTro"],
        &[&["Lê Văn Đức", "Khoa Công nghệ", "Giảng viên"]],
    );
    let mut options = Options::default();
    assert_eq!(
        unmatched(&template, &list, &options),
        ["ChucVu"],
        "names match whatever their case"
    );
    options.map.insert("ChucVu".into(), Some("VaiTro".into()));
    assert!(unmatched(&template, &list, &options).is_empty());
    let text = body_text(&merge(&template, &list, &options).doc);
    assert!(text.contains("Kính mời Lê Văn Đức, Giảng viên Khoa Công nghệ"));
    options.map.insert("ChucVu".into(), None);
    assert!(unmatched(&template, &list, &options).is_empty());
    let text = body_text(&merge(&template, &list, &options).doc);
    assert!(text.contains("Kính mời Lê Văn Đức,  Khoa Công nghệ"));
}

// WRD-F8.2 "Giấy báo học phí": the amount column read in words.
#[test]
fn the_amount_in_words_comes_from_its_column() {
    let list = list(&["SoTien"], &[&["12500000"]]);
    let merged = merge(&notice(), &list, &Options::default());
    assert_eq!(
        body_text(&merged.doc),
        "Học phí: 12500000 (Mười hai triệu năm trăm nghìn đồng)"
    );
    assert!(
        unmatched(&notice(), &list, &Options::default()).is_empty(),
        "the words column counts as there"
    );
}

// WRD-F8.2 "Cách đọc miền Nam".
#[test]
fn the_amount_in_words_reads_the_souths_way_when_asked() {
    let list = list(&["SoTien"], &[&["105.000"]]);
    let options = Options {
        region: Region::South,
        ..Options::default()
    };
    let text = body_text(&merge(&notice(), &list, &options).doc);
    assert!(text.contains("Một trăm lẻ năm ngàn đồng"));
}

// WRD-F8.2 "Ô trống": a blank amount stays blank and the report names its row.
#[test]
fn a_blank_amount_stays_blank_and_its_row_is_reported() {
    let list = list(&["SoTien"], &[&["12500000"], &[""], &["không rõ"]]);
    let merged = merge(&notice(), &list, &Options::default());
    let paras: Vec<String> = merged
        .doc
        .paragraphs()
        .map(|p| p.text().to_owned())
        .collect();
    assert_eq!(paras[1], "Học phí:  ()");
    assert_eq!(
        merged
            .blanks
            .iter()
            .map(|b| (b.row, b.field.as_str()))
            .collect::<Vec<_>>(),
        [(2, "SoTien_BangChu"), (3, "SoTien_BangChu")]
    );
}

// WRD-F8.1: a table in the template is copied for each row, with its fields filled.
#[test]
fn a_table_in_the_template_is_filled_for_each_row() {
    let mut doc = Document::with_seed(11);
    let first = doc.push_paragraph("Bảng điểm", None);
    let table = doc.insert_table_after(first, 1, 2).expect("a table");
    let cell = doc.table(table).expect("a table").rows()[0][1].paragraphs()[0].id();
    doc.append_run(cell, "«HoTen»", field("HoTen"))
        .expect("a cell");
    let list = list(&["HoTen"], &[&["Ngô Bảo Châu"], &["Hồ Xuân Hương"]]);
    let merged = merge(&doc, &list, &Options::default());
    let cells: Vec<String> = merged
        .doc
        .blocks()
        .iter()
        .filter_map(|b| match b {
            Block::Table(t) => Some(t.rows()[0][1].paragraphs()[0].text().to_owned()),
            Block::Para(_) => None,
        })
        .collect();
    assert_eq!(cells, ["Ngô Bảo Châu", "Hồ Xuân Hương"]);
    let ids: std::collections::HashSet<_> = merged.doc.block_ids().collect();
    assert_eq!(
        ids.len(),
        merged.doc.block_ids().count(),
        "every block has an id of its own"
    );
}

/// "Kính mời «HoTen»." in one paragraph.
fn named() -> Document {
    let mut doc = Document::with_seed(17);
    let p = doc.push_paragraph("Kính mời ", None);
    doc.append_run(p, "«HoTen»", field("HoTen"))
        .expect("a paragraph");
    doc.append_run(p, ".", TextFormat::default())
        .expect("a paragraph");
    doc
}

fn three_people() -> List {
    let hang = nfd("Trần Thị Hằng");
    list(
        &["HoTen", "DonVi"],
        &[
            &[hang.as_str(), "Phòng Đào tạo"],
            &["Lê Văn Đức", "Khoa Công nghệ"],
            &["Âu Thị Bích", "Thư viện"],
        ],
    )
}

// WRD-F8.1 "Chỉ trộn những người được chọn, theo thứ tự đã xếp": a row left out is not
// merged, and sorting by a column in Vietnamese order keeps who is left out.
#[test]
fn only_the_chosen_rows_are_merged_in_the_order_sorted() {
    let mut list = three_people();
    let mut options = Options::default();
    options.skip.insert(1);
    let before = merge(&named(), &list, &options);
    assert_eq!(before.records, 2);
    assert!(!body_text(&before.doc).contains("Lê Văn Đức"));

    sort(&mut list, &mut options, 0, true);
    assert_eq!(
        chosen(&list, &options).len(),
        2,
        "the one left out stays out"
    );
    let merged = merge(&named(), &list, &options);
    assert_eq!(
        body_text(&merged.doc),
        "Kính mời Âu Thị Bích.\nKính mời Trần Thị Hằng."
    );

    sort(&mut list, &mut options, 0, false);
    let back = merge(&named(), &list, &options);
    assert_eq!(
        body_text(&back.doc),
        "Kính mời Trần Thị Hằng.\nKính mời Âu Thị Bích."
    );
}

// WRD-F8.1 "Chỉ trộn những người được chọn, theo thứ tự đã xếp": amounts sort by value.
#[test]
fn amounts_sort_by_value_not_as_text() {
    let mut list = list(&["SoTien"], &[&["900000"], &["12.500.000"], &["105.000"]]);
    let mut options = Options::default();
    sort(&mut list, &mut options, 0, true);
    let order: Vec<&str> = list.rows.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(order, ["105.000", "900000", "12.500.000"]);
}

// WRD-F8.1 "Duyệt và tìm bản xem trước": a recipient is found whatever the marks and case,
// from after the one shown, and those left out are not found.
#[test]
fn a_recipient_is_found_ignoring_marks_and_case() {
    let list = three_people();
    let mut options = Options::default();
    assert_eq!(find(&list, &options, "duc", None), Some(1));
    assert_eq!(find(&list, &options, "HẰNG", None), Some(0), "an NFD name");
    assert_eq!(
        find(&list, &options, "thị", Some(0)),
        Some(2),
        "the next one"
    );
    assert_eq!(
        find(&list, &options, "thị", Some(2)),
        Some(0),
        "round again"
    );
    assert_eq!(
        find(&list, &options, "thư viện", None),
        Some(2),
        "any column"
    );
    options.skip.insert(1);
    assert_eq!(find(&list, &options, "đức", None), None);
}

// WRD-F8.1 "Kiểm tra lỗi trước khi trộn": the check names the field with no column and the
// rows whose amount is blank, and makes nothing.
#[test]
fn the_check_names_what_would_go_wrong() {
    let mut doc = notice();
    let p = doc.paragraphs().next().expect("a paragraph").id();
    doc.append_run(p, "«ChucVu»", field("ChucVu"))
        .expect("a paragraph");
    let list = list(&["SoTien"], &[&["12500000"], &[""]]);
    let found = check(&doc, &list, &Options::default());
    assert_eq!(found.unmatched, ["ChucVu"]);
    assert_eq!(found.blanks.iter().map(|b| b.row).collect::<Vec<_>>(), [2]);
    let mut options = Options::default();
    options.skip.insert(1);
    assert!(
        check(&doc, &list, &options).blanks.is_empty(),
        "a row left out is not checked"
    );
}

// WRD-F8.1 "Lưu mỗi người một tệp": one document per chosen recipient, each only theirs.
#[test]
fn each_chosen_recipient_gets_a_document_of_their_own() {
    let list = three_people();
    let mut options = Options::default();
    options.skip.insert(1);
    let each = merge_each(&named(), &list, &options);
    let rows: Vec<usize> = each.copies.iter().map(|c| c.row).collect();
    assert_eq!(rows, chosen(&list, &options));
    let texts: Vec<String> = each.copies.iter().map(|c| body_text(&c.doc)).collect();
    assert_eq!(texts, ["Kính mời Trần Thị Hằng.", "Kính mời Âu Thị Bích."]);
}

// WRD-F8.1 "Lưu mỗi người một tệp": file names come from a column, without characters a file
// name cannot hold, and the same name twice gets a number.
#[test]
fn file_names_come_from_a_column_and_are_safe_and_distinct() {
    let list = list(
        &["HoTen"],
        &[
            &["Trần Thị Hằng"],
            &["Lê/Văn: Đức?"],
            &["Trần Thị Hằng"],
            &["  "],
            &["CON"],
            &["Ngô Bảo Châu."],
        ],
    );
    let names = file_names(&list, &[0, 1, 2, 3, 4, 5], 0);
    assert_eq!(names[0], "Trần Thị Hằng");
    assert_eq!(names[2], "Trần Thị Hằng (2)");
    assert!(
        !names[1].contains(['/', ':', '?']) && names[1].contains("Đức"),
        "{}",
        names[1]
    );
    assert!(
        !names[3].trim().is_empty(),
        "a blank name still names a file"
    );
    assert_ne!(
        names[4].to_uppercase(),
        "CON",
        "a name Windows keeps for itself"
    );
    assert!(!names[5].ends_with('.'), "{}", names[5]);
    let distinct: std::collections::HashSet<_> = names.iter().map(|n| n.to_lowercase()).collect();
    assert_eq!(distinct.len(), names.len());
}

// WRD-F8.1 "Nhập danh sách mới": a list typed in is saved as CSV and reads back the same,
// commas, quotes and marks included (precomposed, as every list is read).
#[test]
fn a_typed_list_is_saved_as_csv_and_reads_back_the_same() {
    let typed = list(
        &["HoTen", "DiaChi"],
        &[
            &["Nguyễn Thị Hoà", "12 Lê Lợi, Huế"],
            &[nfd("Đỗ \"Út\" Lan").as_str(), ""],
        ],
    );
    let back = read_csv(&write_csv(&typed), None).expect("a list");
    assert_eq!(back.columns, typed.columns);
    let precomposed: Vec<Vec<String>> = typed
        .rows
        .iter()
        .map(|r| r.iter().map(|v| v.nfc().collect()).collect())
        .collect();
    assert_eq!(back.rows, precomposed);
    assert_eq!(back.encoding, Some(Encoding::Utf8));
}
