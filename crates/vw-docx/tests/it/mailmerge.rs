//! Merge fields in .docx: `vietword-add-files-templates-mailmerge`, requirements "Trộn thư từ
//! danh sách" (WRD-F8.1) and "Trường đọc số thành chữ trong trộn thư" (WRD-F8.2), and threat
//! WRD-SEC-08 (a data source named in the file).

use std::io::Read as _;

use vw_doc::{Document, TextFormat};

use super::{docx, docx_with};

fn field(name: &str) -> TextFormat {
    TextFormat {
        merge: Some(name.to_owned()),
        ..TextFormat::default()
    }
}

/// The merge fields of the first paragraph, with the text each shows.
fn fields_of(doc: &Document) -> Vec<(String, String)> {
    let p = doc.paragraphs().next().expect("a paragraph");
    p.spans()
        .into_iter()
        .filter_map(|(r, f)| f.merge.clone().map(|m| (m, p.text()[r].to_owned())))
        .collect()
}

fn document_xml(bytes: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a zip");
    let mut s = String::new();
    zip.by_name("word/document.xml")
        .expect("the main part")
        .read_to_string(&mut s)
        .expect("text");
    s
}

// WRD-F8.2 "Mở mẫu trộn bằng Word": the fields VietWord writes are Word's own MERGEFIELD, so
// Word merges them; they come back as fields, Vietnamese text around them unchanged.
#[test]
fn merge_fields_are_written_as_word_fields_and_read_back() {
    let mut doc = Document::with_seed(5);
    let p = doc.push_paragraph("Kính gửi ông/bà ", None);
    doc.append_run(p, "«HoTen»", field("HoTen"))
        .expect("a paragraph");
    doc.append_run(p, ", số tiền: ", TextFormat::default())
        .expect("a paragraph");
    doc.append_run(p, "«SoTien_BangChu»", field("SoTien_BangChu"))
        .expect("a paragraph");
    doc.append_run(p, "«Đơn vị»", field("Đơn vị"))
        .expect("a paragraph");
    let bytes = vw_docx::write(&doc).expect("a docx");
    let xml = document_xml(&bytes);
    assert!(xml.contains("MERGEFIELD HoTen"));
    assert!(xml.contains("MERGEFIELD SoTien_BangChu"));
    assert!(
        xml.contains("MERGEFIELD \"Đơn vị\""),
        "a name with a space is quoted"
    );
    let back = vw_docx::read(&bytes).expect("reads").doc;
    assert_eq!(
        back.paragraphs().next().map(|p| p.text().to_owned()),
        doc.paragraphs().next().map(|p| p.text().to_owned())
    );
    assert_eq!(fields_of(&back), fields_of(&doc));
}

// WRD-F8.1: fields Word wrote, simple or in parts, quoted or with switches, are fields.
#[test]
fn merge_fields_word_wrote_are_read_as_fields() {
    let body = r#"<w:p><w:r><w:t xml:space="preserve">Kính mời </w:t></w:r><w:fldSimple w:instr=" MERGEFIELD  &quot;Họ tên&quot;  \* MERGEFORMAT "><w:r><w:t>«Họ tên»</w:t></w:r></w:fldSimple><w:r><w:t xml:space="preserve">, </w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> MERGEFIELD </w:instrText></w:r><w:r><w:instrText xml:space="preserve">ChucVu </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>«ChucVu»</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;
    let doc = vw_docx::read(&docx(body)).expect("reads").doc;
    assert_eq!(
        doc.paragraphs().next().map(vw_doc::Paragraph::text),
        Some("Kính mời «Họ tên», «ChucVu»")
    );
    assert_eq!(
        fields_of(&doc),
        [
            ("Họ tên".to_owned(), "«Họ tên»".to_owned()),
            ("ChucVu".to_owned(), "«ChucVu»".to_owned())
        ]
    );
}

const SETTINGS_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings";
const SOURCE_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/mailMergeSource";

// WRD-F8.1 "Nguồn dữ liệu trỏ tới ổ mạng" (WRD-SEC-08): reading names the source in full and
// opens nothing.
#[test]
fn a_network_data_source_is_named_in_full_and_not_opened() {
    let rels = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId9" Type="{SETTINGS_TYPE}" Target="settings.xml"/></Relationships>"#
    );
    let settings = r#"<?xml version="1.0" encoding="UTF-8"?><w:settings xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:mailMerge><w:mainDocumentType w:val="formLetters"/><w:linkToQuery/><w:dataType w:val="native"/><w:connectString w:val="Provider=Microsoft.ACE.OLEDB.12.0;User ID=Admin;Data Source=\\maychu\chung\danhsach.xlsx;Mode=Read"/><w:query w:val="SELECT * FROM `Sheet1$`"/><w:dataSource r:id="rId1"/></w:mailMerge></w:settings>"#;
    let settings_rels = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{SOURCE_TYPE}" Target="file:///\\maychu\chung\danhsach.xlsx" TargetMode="External"/></Relationships>"#
    );
    let body = r#"<w:p><w:r><w:t>Kính mời</w:t></w:r></w:p>"#;
    let bytes = docx_with(
        body,
        &[
            ("word/_rels/document.xml.rels", rels.as_str()),
            ("word/settings.xml", settings),
            ("word/_rels/settings.xml.rels", settings_rels.as_str()),
        ],
    );
    let loaded = vw_docx::read(&bytes).expect("reads");
    assert_eq!(
        loaded.merge_source.as_deref(),
        Some(r"\\maychu\chung\danhsach.xlsx")
    );
    // Without the relationship, the connection string names it.
    let bytes = docx_with(
        body,
        &[
            ("word/_rels/document.xml.rels", rels.as_str()),
            ("word/settings.xml", settings),
        ],
    );
    let loaded = vw_docx::read(&bytes).expect("reads");
    assert_eq!(
        loaded.merge_source.as_deref(),
        Some(r"\\maychu\chung\danhsach.xlsx")
    );
    // A document without mail merge names none.
    assert_eq!(
        vw_docx::read(&docx(body)).expect("reads").merge_source,
        None
    );
}
