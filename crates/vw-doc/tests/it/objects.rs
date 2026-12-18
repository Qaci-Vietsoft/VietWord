//! Tables, images, page setup, tracked deletions, comments and footnotes in the model, from
//! openspec/changes/vietword-add-core-authoring (WRD-F3.1 Bảng, WRD-F3.2 Hình ảnh, WRD-F4.1 Khổ
//! giấy, WRD-F4.3 Đầu trang và chân trang) and vietword-add-collab-versioning (WRD-F6.1 Theo dõi
//! thay đổi, WRD-F6.2 Bình luận), and openspec/specs/vietword WRD-F7.1 Chú thích cuối trang.

use std::sync::Arc;

use vw_doc::{
    Block, BlockId, BorderPages, DocError, Document, Image, ImageKind, NumberPlace, PageBorder,
    Revision, RevisionKind, Settings, sniff_image,
};

fn texts(doc: &Document) -> Vec<String> {
    doc.paragraphs().map(|p| p.text().to_owned()).collect()
}

fn table_of(doc: &Document) -> &vw_doc::Table {
    doc.blocks()
        .iter()
        .find_map(|b| match b {
            Block::Table(t) => Some(t),
            Block::Para(_) => None,
        })
        .expect("the document has a table")
}

fn cell(doc: &Document, r: usize, c: usize) -> BlockId {
    table_of(doc).rows()[r][c].paragraphs()[0].id()
}

// WRD-F3.1, Scenario "Sắp xếp họ tên tiếng Việt" needs cells that are paragraphs with ids.
#[test]
fn a_table_is_a_block_of_cells_each_with_its_own_paragraph_and_id() {
    let mut doc = Document::with_seed(3);
    let intro = doc.push_paragraph("Danh sách lớp", None);
    let after = doc.push_paragraph("Hết danh sách", None);
    let t = doc.insert_table_after(intro, 2, 3).expect("inserts");

    assert_eq!(doc.blocks().len(), 3);
    assert_eq!(table_of(&doc).id(), t);
    assert_eq!(table_of(&doc).cols(), 3);
    assert_eq!(doc.table_reference(t), Ok(format!("t:{t}")));
    let ids: Vec<BlockId> = doc.block_ids().collect();
    assert_eq!(
        ids.len(),
        2 + 6,
        "cells read in order between the paragraphs"
    );
    assert_eq!(ids.first(), Some(&intro));
    assert_eq!(ids.last(), Some(&after));
    let unique: std::collections::HashSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len());

    let c = cell(&doc, 1, 2);
    doc.insert_text(c, 0, "Ân Văn Tú")
        .expect("a cell takes text");
    assert_eq!(
        doc.paragraph(c).map(|p| p.text().to_owned()),
        Ok("Ân Văn Tú".into())
    );
    assert_eq!(doc.cell_of(c), Some((t, 1, 2)));
    assert_eq!(doc.cell_of(intro), None);
}

#[test]
fn a_table_at_the_end_is_followed_by_an_empty_paragraph() {
    let mut doc = Document::with_seed(3);
    let only = doc.push_paragraph("Bảng điểm", None);
    doc.insert_table_after(only, 1, 1).expect("inserts");
    assert!(matches!(doc.blocks().last(), Some(Block::Para(p)) if p.text().is_empty()));
}

#[test]
fn rows_and_columns_come_and_go_and_cells_keep_their_ids() {
    let mut doc = Document::with_seed(4);
    let p = doc.push_paragraph("", None);
    let t = doc.insert_table_after(p, 2, 2).expect("inserts");
    let kept = cell(&doc, 1, 1);
    doc.insert_row(t, 0).expect("row on top");
    doc.insert_col(t, 2).expect("column at the right");
    assert_eq!(table_of(&doc).rows().len(), 3);
    assert_eq!(table_of(&doc).cols(), 3);
    assert_eq!(cell(&doc, 2, 1), kept);

    doc.delete_row(t, 0).expect("deletes");
    doc.delete_col(t, 0).expect("deletes");
    assert_eq!(cell(&doc, 1, 0), kept);
    assert_eq!(doc.delete_row(t, 9), Err(DocError::BadTableShape));

    doc.delete_table(t).expect("deletes the table");
    assert!(doc.paragraph(kept).is_err());
    assert_eq!(doc.blocks().len(), 2);
}

#[test]
fn splitting_in_a_cell_stays_in_the_cell_and_merging_never_crosses_a_table_edge() {
    let mut doc = Document::with_seed(5);
    let before = doc.push_paragraph("Trước bảng", None);
    let t = doc.insert_table_after(before, 1, 2).expect("inserts");
    let c = cell(&doc, 0, 0);
    doc.insert_text(c, 0, "Dòng một").expect("types");
    let second = doc.split_paragraph(c, "Dòng".len()).expect("splits");
    assert_eq!(doc.cell_of(second), Some((t, 0, 0)));
    assert_eq!(table_of(&doc).rows()[0][0].paragraphs().len(), 2);

    assert_eq!(doc.merge_with_next(before), Err(DocError::NothingToMerge));
    let right = cell(&doc, 0, 1);
    assert_eq!(doc.merge_with_next(second), Err(DocError::NothingToMerge));
    assert_eq!(doc.remove(right), Err(DocError::LastInCell));
    doc.merge_with_next(c).expect("merges inside the cell");
    assert_eq!(
        doc.paragraph(c).map(|p| p.text().to_owned()),
        Ok("Dòng một".into())
    );
}

#[test]
fn a_table_read_from_a_file_keeps_cell_ids_and_squares_ragged_rows() {
    let mut doc = Document::with_seed(6);
    let (t, placed) = doc.push_table_with_ids(&[
        vec![vec![Some(0x10)], vec![Some(0x11), Some(0x12)]],
        vec![vec![Some(0x10)]],
    ]);
    assert_eq!(placed.len(), 4);
    assert!(placed[3].remapped, "0x10 was taken by the first cell");
    assert_eq!(table_of(&doc).id(), t);
    assert_eq!(table_of(&doc).cols(), 2);
    assert_eq!(
        table_of(&doc).rows()[1].len(),
        2,
        "the short row got an empty cell"
    );
    assert_eq!(placed[0].id.raw(), 0x10);
}

// --- WRD-F4.1 Khổ giấy, hướng giấy và lề; WRD-F4.3 Đầu trang và chân trang ---

// Scenario: Tài liệu mới
#[test]
fn a_new_document_is_a4_portrait_with_decree_30_margins() {
    let doc = Document::with_seed(1);
    let s = doc.settings();
    assert_eq!((s.page.width_mm, s.page.height_mm), (210.0, 297.0));
    assert!(!s.page.landscape());
    assert_eq!(
        (
            s.page.top_mm,
            s.page.bottom_mm,
            s.page.left_mm,
            s.page.right_mm
        ),
        (20.0, 20.0, 30.0, 20.0)
    );
    assert_eq!(s.numbers, NumberPlace::None);
}

#[test]
fn settings_change_as_one_value_and_the_old_ones_come_back() {
    let mut doc = Document::with_seed(1);
    let mut s = doc.settings().clone();
    s.page.width_mm = 297.0;
    s.page.height_mm = 210.0;
    s.footer = "Trường Đại học FPT".into();
    s.numbers = NumberPlace::Footer;
    let old = doc.set_settings(s.clone());
    assert_eq!(old, Settings::default());
    assert!(doc.settings().page.landscape());
    assert_eq!(doc.settings().footer, "Trường Đại học FPT");
}

// --- WRD-F3.2 Hình ảnh ---

const PNG_2X3: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0, 0,
    2, 0, 0, 0, 3, 8, 6, 0, 0, 0,
];

#[test]
fn image_headers_give_their_kind_and_pixel_size() {
    assert_eq!(sniff_image(PNG_2X3), Some((ImageKind::Png, 2, 3)));
    let jpeg = [
        0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 0, 0, 0xFF, 0xC0, 0, 11, 8, 0, 40, 0, 30, 3, 0, 0, 0,
    ];
    assert_eq!(sniff_image(&jpeg), Some((ImageKind::Jpeg, 30, 40)));
    assert_eq!(sniff_image(b"GIF89a"), None);
}

#[test]
fn an_image_lives_in_its_own_paragraph_and_merging_never_drops_it() {
    let mut doc = Document::with_seed(2);
    let p = doc.push_paragraph("Hình dưới đây:", None);
    let pic = doc.insert_paragraph_after(p, "", None).expect("inserts");
    let img = Image::new(Arc::from(PNG_2X3), ImageKind::Png, 120.0, 180.0);
    assert_eq!(doc.set_image(pic, Some(img.clone())), Ok(None));
    assert_eq!(
        doc.paragraph(pic).map(|q| q.image().cloned()),
        Ok(Some(img))
    );
    assert_eq!(doc.merge_with_next(p), Err(DocError::ImageInTheWay));
}

// --- WRD-F6.1 Theo dõi thay đổi: deletions ---

fn tracked_delete(doc: &mut Document, id: BlockId, start: usize, end: usize) {
    doc.add_revision(
        id,
        Revision {
            kind: RevisionKind::Delete { start, end },
            author: "Giảng viên".into(),
            agent_session: None,
        },
    )
    .expect("records");
}

#[test]
fn a_tracked_deletion_keeps_the_text_until_it_is_accepted() {
    let mut doc = Document::with_seed(8);
    let id = doc.push_paragraph("Kết quả rất tốt.", None);
    let (a, b) = ("Kết quả ".len(), "Kết quả rất ".len());
    tracked_delete(&mut doc, id, a, b);
    assert_eq!(texts(&doc), ["Kết quả rất tốt."]);
    doc.insert_text(id, 0, "Nhìn chung, ")
        .expect("typing before moves the mark");
    assert_eq!(doc.accept_revisions(|_| true), 1);
    assert_eq!(texts(&doc), ["Nhìn chung, Kết quả tốt."]);
}

#[test]
fn rejecting_a_tracked_deletion_keeps_the_text_and_drops_the_mark() {
    let mut doc = Document::with_seed(8);
    let id = doc.push_paragraph("Kết quả rất tốt.", None);
    tracked_delete(&mut doc, id, 0, "Kết quả ".len());
    assert_eq!(doc.reject_revisions(|_| true), 1);
    assert_eq!(texts(&doc), ["Kết quả rất tốt."]);
    assert!(doc.paragraph(id).expect("known").revisions().is_empty());
}

#[test]
fn merging_carries_the_next_paragraphs_marks_along() {
    let mut doc = Document::with_seed(8);
    let a = doc.push_paragraph("Một. ", None);
    let b = doc.push_paragraph("Hai.", None);
    tracked_delete(&mut doc, b, 0, "Hai".len());
    doc.merge_with_next(a).expect("merges");
    let p = doc.paragraph(a).expect("known");
    assert_eq!(
        p.revisions().first().map(|r| r.kind.clone()),
        Some(RevisionKind::Delete {
            start: "Một. ".len(),
            end: "Một. Hai".len()
        })
    );
}

// --- WRD-F6.2 Bình luận ---

#[test]
fn a_comment_follows_its_text_through_edits() {
    let mut doc = Document::with_seed(9);
    let id = doc.push_paragraph("Phương pháp nghiên cứu định tính.", None);
    let (a, b) = ("Phương pháp ".len(), "Phương pháp nghiên cứu".len());
    let c = doc
        .add_comment(id, a, b, "Giảng viên", "Nêu rõ cỡ mẫu")
        .expect("adds");
    doc.insert_text(id, 0, "2.1 ").expect("types before");
    let k = &doc.comments()[0];
    assert_eq!((k.id, k.para), (c, id));
    assert_eq!(
        &doc.paragraph(id).expect("known").text()[k.start..k.end],
        "nghiên cứu"
    );

    let tail = doc.split_paragraph(id, "2.1 ".len()).expect("splits");
    assert_eq!(doc.comments()[0].para, tail);
    assert_eq!(
        doc.remove_comment(c).map(|k| k.text),
        Ok("Nêu rõ cỡ mẫu".into())
    );
    assert!(doc.comments().is_empty());
    assert_eq!(doc.remove_comment(c), Err(DocError::NoSuchComment(c)));
}

#[test]
fn removing_a_paragraph_removes_its_comments() {
    let mut doc = Document::with_seed(9);
    let keep = doc.push_paragraph("Giữ", None);
    let id = doc.push_paragraph("Xóa", None);
    doc.add_comment(id, 0, 3, "A", "?").expect("adds");
    doc.remove(id).expect("removes");
    assert!(doc.comments().is_empty());
    assert!(doc.paragraph(keep).is_ok());
}

// --- WRD-F7.1 Chú thích cuối trang ---

#[test]
fn footnotes_are_numbered_in_reading_order_and_move_with_their_text() {
    let mut doc = Document::with_seed(10);
    let a = doc.push_paragraph("Theo Nguyễn (2020).", None);
    let b = doc.push_paragraph("Và Trần (2021).", None);
    let second = doc
        .add_note(b, "Và Trần".len(), "Trần, 2021, tr. 5.")
        .expect("adds");
    let first = doc
        .add_note(a, "Theo Nguyễn".len(), "Nguyễn, 2020.")
        .expect("adds");
    let order: Vec<u32> = doc.notes_in_order().iter().map(|n| n.id).collect();
    assert_eq!(order, [first, second]);

    doc.insert_text(a, 0, "Như đã biết, ")
        .expect("types before");
    let n = doc.notes_in_order()[0];
    assert_eq!(n.at, "Như đã biết, Theo Nguyễn".len());

    let span = (
        "Như đã biết, Theo ".len(),
        "Như đã biết, Theo Nguyễn (".len(),
    );
    doc.delete_text(a, span.0, span.1)
        .expect("deleting across the mark");
    assert_eq!(
        doc.notes().len(),
        1,
        "the mark went with the text around it"
    );
    assert_eq!(doc.remove_note(first), Err(DocError::NoSuchNote(first)));
    doc.set_note_text(second, "Trần, 2021.").expect("edits");
    assert_eq!(doc.notes()[0].text, "Trần, 2021.");
}

// WRD-F4.4, Scenario: Viền trang tùy chỉnh: a border for the first page only is on no other,
// one for all but the first is on every other.
#[test]
fn a_page_border_is_on_the_pages_it_is_for() {
    let on = |pages| {
        let b = PageBorder {
            pages,
            ..PageBorder::default()
        };
        (0..4).map(|k| b.on_page(k)).collect::<Vec<_>>()
    };
    assert_eq!(on(BorderPages::All), [true; 4]);
    assert_eq!(on(BorderPages::FirstOnly), [true, false, false, false]);
    assert_eq!(on(BorderPages::AllButFirst), [false, true, true, true]);
}
