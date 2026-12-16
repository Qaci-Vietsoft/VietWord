//! What the Insert, Layout, References and Review tabs do through the editor: page breaks,
//! tables, images, links, footnotes, comments, the table of contents, captions, tracked
//! changes and the word count (WRD-F2.2, WRD-F2.3, WRD-F3.1, WRD-F3.2, WRD-F4.2, WRD-F5.6,
//! WRD-F6.1, WRD-F6.2, WRD-F7.1, WRD-F7.5).

use vw_app::editor::{Editor, Pos, word_stats};
use vw_doc::{Block, RevisionKind};
use vw_engine::Session;

use super::{at, id, session, texts};

fn table_cells(s: &Session) -> Vec<Vec<vw_doc::BlockId>> {
    s.doc()
        .blocks()
        .iter()
        .find_map(|b| match b {
            Block::Table(t) => Some(
                t.rows()
                    .iter()
                    .map(|r| r.iter().map(|c| c.paragraphs()[0].id()).collect())
                    .collect(),
            ),
            Block::Para(_) => None,
        })
        .expect("a table")
}

// WRD-F4.2: Ctrl+Enter starts what follows the caret on a new page, as one undo step.
#[test]
fn a_page_break_splits_at_the_caret_and_starts_a_new_page() {
    let mut s = session(&["Chương 1 hết. Chương 2"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Chương 1 hết. ".len()), false);
    e.page_break(&mut s).expect("breaks");
    assert_eq!(texts(&s), ["Chương 1 hết. ", "Chương 2"]);
    let p = s.doc().paragraph(id(&s, 1)).expect("known");
    assert!(p.props().page_break_before);
    assert_eq!(e.sel.head, at(&s, 1, 0));
    assert!(s.undo());
    assert_eq!(texts(&s), ["Chương 1 hết. Chương 2"]);
}

// WRD-F3.1: a new table comes after the caret's paragraph, with the caret in its first cell;
// Tab moves cell to cell and adds a row past the last one.
#[test]
fn a_new_table_takes_the_caret_and_tab_walks_its_cells() {
    let mut s = session(&["Danh sách nhóm", "Hết"]);
    let mut e = Editor::new(s.doc());
    e.insert_table(&mut s, 2, 2).expect("inserts");
    let cells = table_cells(&s);
    assert_eq!(e.sel.head.para, cells[0][0]);
    e.type_text(&mut s, "Họ tên").expect("types");
    e.next_cell(&mut s, false).expect("moves");
    assert_eq!(e.sel.head.para, cells[0][1]);
    e.next_cell(&mut s, false).expect("moves");
    e.next_cell(&mut s, false).expect("moves");
    assert_eq!(e.sel.head.para, cells[1][1]);
    e.next_cell(&mut s, false).expect("adds a row");
    assert_eq!(table_cells(&s).len(), 3);
    assert_eq!(e.sel.head.para, table_cells(&s)[2][0]);
    e.next_cell(&mut s, true).expect("moves back");
    assert_eq!(e.sel.head.para, cells[1][1]);
}

// A selection from the body into a table only clears text: cells keep their place.
#[test]
fn deleting_a_selection_that_reaches_into_a_table_keeps_the_table() {
    let mut s = session(&["Trước bảng", "Sau"]);
    let mut e = Editor::new(s.doc());
    e.insert_table(&mut s, 1, 2).expect("inserts");
    e.type_text(&mut s, "Ô một").expect("types");
    let cells = table_cells(&s);
    let first = id(&s, 0);
    e.move_to(
        s.doc(),
        Pos {
            para: first,
            offset: "Trước".len(),
        },
        false,
    );
    e.move_to(
        s.doc(),
        Pos {
            para: cells[0][0],
            offset: "Ô".len(),
        },
        true,
    );
    e.delete_selection(&mut s).expect("deletes");
    assert_eq!(table_cells(&s), cells);
    assert_eq!(s.doc().paragraph(first).expect("known").text(), "Trước");
    assert_eq!(
        s.doc().paragraph(cells[0][0]).expect("known").text(),
        " một"
    );
}

// WRD-F6.1: with tracking on, Delete marks the next character and moves past it.
#[test]
fn deleting_forward_while_tracking_moves_past_the_marked_text() {
    let mut s = session(&["Bản nháp"]);
    s.set_tracking(true);
    let mut e = Editor::new(s.doc());
    e.delete(&mut s, false).expect("marks");
    e.delete(&mut s, false).expect("marks");
    assert_eq!(texts(&s), ["Bản nháp"]);
    assert_eq!(e.sel.head, at(&s, 0, "Bả".len()));
    let marked: Vec<_> = s
        .doc()
        .paragraph(id(&s, 0))
        .expect("known")
        .revisions()
        .iter()
        .map(|r| r.kind.clone())
        .collect();
    assert!(
        marked
            .iter()
            .all(|k| matches!(k, RevisionKind::Delete { .. }))
    );
    e.accept_all(&mut s).expect("accepts");
    assert_eq!(texts(&s), ["n nháp"]);
}

// WRD-F3.2: an image goes in a paragraph of its own after the caret.
#[test]
fn an_image_is_inserted_after_the_caret_paragraph() {
    const PNG: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0,
        0, 40, 0, 0, 0, 20, 8, 6, 0, 0, 0,
    ];
    let mut s = session(&["Sơ đồ:", "Sau"]);
    let mut e = Editor::new(s.doc());
    e.insert_image(&mut s, PNG).expect("inserts");
    let pic = s.doc().paragraph(id(&s, 1)).expect("known");
    assert!(pic.image().is_some());
    assert_eq!(e.sel.head, at(&s, 1, 0));
    assert!(e.insert_image(&mut s, b"not a picture").is_err());
}

// WRD-F7.5: a link on the selection, or the address typed as linked text.
#[test]
fn a_link_goes_on_the_selection_or_is_typed_with_its_text() {
    let mut s = session(&["Xem trang trường"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Xem ".len()), false);
    e.move_to(s.doc(), at(&s, 0, "Xem trang trường".len()), true);
    e.set_link(&mut s, "https://fpt.edu.vn", "").expect("links");
    let p = s.doc().paragraph(id(&s, 0)).expect("known");
    assert_eq!(
        p.format_at("Xem trang".len()).link.as_deref(),
        Some("https://fpt.edu.vn")
    );
    e.move_to(s.doc(), at(&s, 0, 0), false);
    e.set_link(&mut s, "mailto:a@fpt.edu.vn", "Thư")
        .expect("types");
    assert_eq!(texts(&s), ["ThưXem trang trường"]);
    assert_eq!(e.link_at(s.doc()).as_deref(), Some("mailto:a@fpt.edu.vn"));
    assert!(e.set_link(&mut s, "javascript:x", "x").is_err());
}

// WRD-F7.1 and WRD-F6.2: a footnote at the caret, a comment on the selection or the word.
#[test]
fn footnotes_and_comments_go_where_the_caret_is() {
    let mut s = session(&["Theo Nguyễn (2020) thì đúng."]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Theo Nguyễn (2020)".len()), false);
    e.insert_note(&mut s, "Nguyễn, 2020, tr. 3.")
        .expect("notes");
    let n = &s.doc().notes()[0];
    assert_eq!(n.at, "Theo Nguyễn (2020)".len());
    e.move_to(s.doc(), at(&s, 0, "Theo Ngu".len()), false);
    e.add_comment(&mut s, "Ghi rõ tên đầy đủ")
        .expect("comments");
    let c = &s.doc().comments()[0];
    assert_eq!((c.start, c.end), ("Theo ".len(), "Theo Nguyễn".len()));
    assert_eq!(e.comment_at(s.doc()), Some(c.id));
    e.delete_comment(&mut s).expect("deletes");
    assert!(s.doc().comments().is_empty());
}

// WRD-F2.2 and WRD-F2.3: the table of contents and a caption go after the caret's
// paragraph.
#[test]
fn a_table_of_contents_and_a_caption_are_inserted_from_the_caret() {
    let mut s = session(&["Lời mở đầu", "Chương 1"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 1, 0), false);
    e.set_style(&mut s, Some("Heading1")).expect("styles");
    e.move_to(s.doc(), at(&s, 0, 0), false);
    e.insert_toc(&mut s).expect("inserts");
    assert!(texts(&s).contains(&"Mục lục".to_owned()));
    e.insert_toc(&mut s).expect("a second time updates");
    let entries = s
        .doc()
        .paragraphs()
        .filter(|p| p.props().toc.is_some())
        .count();
    assert_eq!(entries, 1);
    e.move_to(s.doc(), at(&s, 0, 0), false);
    e.insert_caption(&mut s, "Bảng", "Kết quả khảo sát")
        .expect("captions");
    let cap = s
        .doc()
        .paragraphs()
        .find(|p| p.style() == Some("Caption"))
        .expect("a caption");
    assert_eq!(cap.text(), "Kết quả khảo sát");
}

// WRD-F2.2, Scenario: Con trỏ ở đầu đề mục. The caret at the start of a heading
// puts the table of contents before that heading; mid-paragraph it still goes after.
#[test]
fn a_table_of_contents_goes_before_the_heading_the_caret_starts() {
    let mut s = session(&["Lời mở đầu", "Chương 1. Tổng quan"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 1, 0), false);
    e.set_style(&mut s, Some("Heading1")).expect("styles");
    e.move_to(s.doc(), at(&s, 1, 0), false);
    e.insert_toc(&mut s).expect("inserts");
    let all = texts(&s);
    let title = all.iter().position(|t| t == "Mục lục").expect("a title");
    let intro = all.iter().position(|t| t == "Lời mở đầu").expect("intro");
    let heading = s
        .doc()
        .paragraphs()
        .position(|p| p.text() == "Chương 1. Tổng quan" && p.props().toc.is_none())
        .expect("the heading");
    assert!(intro < title && title < heading, "{all:?}");
}

// WRD-F5.6: words, characters with and without spaces, paragraphs.
#[test]
fn word_stats_count_words_characters_and_paragraphs() {
    let s = session(&["Xin chào Việt Nam", "", "Hai  từ"]);
    let st = word_stats(s.doc());
    assert_eq!(st.words, 6);
    assert_eq!(
        st.chars,
        "Xin chào Việt Nam".chars().count() + "Hai  từ".chars().count()
    );
    assert_eq!(
        st.chars_no_spaces,
        "XinchàoViệtNam".chars().count() + "Haitừ".chars().count()
    );
    assert_eq!(st.paragraphs, 2, "empty paragraphs are not counted");
}
