//! Editing behaviour of the page editor: caret, selection and the commands each key or button
//! sends to the session. Vietnamese text with diacritics throughout, NFD where it matters.

mod agents;
mod assistant;
mod files;
mod mailings;
mod marks;
mod model;
mod window;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::json;
use vs_text_vi::Marks;
use vw_app::editor::{Editor, Move, Pos, word_count};
use vw_doc::{Document, ListKind};
use vw_engine::Session;

fn temp_dir() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("vw-app-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    dir
}

fn session(paras: &[&str]) -> Session {
    let mut doc = Document::with_seed(7);
    for p in paras {
        doc.push_paragraph(p, None);
    }
    Session::new(doc)
}

fn texts(s: &Session) -> Vec<String> {
    s.doc().paragraphs().map(|p| p.text().to_owned()).collect()
}

fn id(s: &Session, i: usize) -> vw_doc::BlockId {
    s.doc().block_ids().nth(i).expect("paragraph exists")
}

fn at(s: &Session, i: usize, offset: usize) -> Pos {
    Pos {
        para: id(s, i),
        offset,
    }
}

// Typing: a word typed letter by letter is one undo step.
#[test]
fn typed_letters_join_into_one_undo_step() {
    let mut s = session(&[""]);
    let mut e = Editor::new(s.doc());
    for ch in ["Đ", "ạ", "i"] {
        e.type_text(&mut s, ch).expect("type");
    }
    assert_eq!(texts(&s), ["Đại"]);
    assert_eq!(e.sel.head, at(&s, 0, "Đại".len()));
    assert!(s.undo());
    assert_eq!(texts(&s), [""]);
    assert!(!s.can_undo());
}

// Paste: text with line breaks becomes paragraphs, caret after the last one.
#[test]
fn pasted_lines_become_paragraphs() {
    let mut s = session(&["Đầu cuối"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Đầu ".len()), false);
    e.type_text(&mut s, "Một\r\nHai\nBa ").expect("paste");
    assert_eq!(texts(&s), ["Đầu Một", "Hai", "Ba cuối"]);
    assert_eq!(e.sel.head, at(&s, 2, "Ba ".len()));
    assert!(s.undo());
    assert_eq!(texts(&s), ["Đầu cuối"]);
}

// Backspace removes one character, multi-byte ones whole.
#[test]
fn backspace_removes_the_character_before_the_caret() {
    let mut s = session(&["Việt"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Việt".len()), false);
    e.backspace(&mut s, false).expect("backspace");
    e.backspace(&mut s, false).expect("backspace");
    assert_eq!(texts(&s), ["Vi"]);
    assert_eq!(e.sel.head.offset, "Vi".len());
}

// Backspace on a decomposed (NFD) letter keeps the text valid UTF-8 and shorter.
#[test]
fn backspace_on_decomposed_text_stays_on_char_boundaries() {
    let nfd = "Vie\u{0302}\u{0323}t";
    let mut s = session(&[nfd]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, nfd.len()), false);
    e.backspace(&mut s, false).expect("backspace");
    e.backspace(&mut s, false).expect("backspace");
    let left = &texts(&s)[0];
    assert!(nfd.starts_with(left.as_str()));
    assert!(left.len() < nfd.len());
}

// Backspace at the start of a paragraph joins it to the one before.
#[test]
fn backspace_at_paragraph_start_merges_with_previous() {
    let mut s = session(&["Hà ", "Nội"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 1, 0), false);
    e.backspace(&mut s, false).expect("backspace");
    assert_eq!(texts(&s), ["Hà Nội"]);
    assert_eq!(e.sel.head, at(&s, 0, "Hà ".len()));
}

// Delete at the end of a paragraph pulls the next one up.
#[test]
fn delete_at_paragraph_end_merges_next() {
    let mut s = session(&["Hà ", "Nội"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Hà ".len()), false);
    e.delete(&mut s, false).expect("delete");
    assert_eq!(texts(&s), ["Hà Nội"]);
}

// Enter splits the paragraph and puts the caret at the start of the new one.
#[test]
fn enter_splits_and_moves_caret_to_new_paragraph() {
    let mut s = session(&["Quốc hiệu Tiêu ngữ"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Quốc hiệu ".len()), false);
    e.enter(&mut s).expect("enter");
    assert_eq!(texts(&s), ["Quốc hiệu ", "Tiêu ngữ"]);
    assert_eq!(e.sel.head, at(&s, 1, 0));
}

// Enter at the end of a heading starts a body paragraph.
#[test]
fn enter_after_heading_starts_normal_paragraph() {
    let mut s = session(&["Chương 1"]);
    let first = id(&s, 0);
    s.run(
        "para.set_style",
        &json!({"target": s.doc().reference(first).expect("ref"), "style": "Heading1"}),
        &vw_engine::Origin::User,
    )
    .expect("style");
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Chương 1".len()), false);
    e.enter(&mut s).expect("enter");
    let styles: Vec<Option<String>> = s
        .doc()
        .paragraphs()
        .map(|p| p.style().map(str::to_owned))
        .collect();
    assert_eq!(styles, [Some("Heading1".to_owned()), None]);
}

// Enter on an empty list item ends the list instead of adding an item.
#[test]
fn enter_on_empty_list_item_ends_the_list() {
    let mut s = session(&["Mục một", ""]);
    let mut e = Editor::new(s.doc());
    e.select_all(s.doc());
    e.toggle_list(&mut s, ListKind::Bullet).expect("list");
    e.move_to(s.doc(), at(&s, 1, 0), false);
    e.enter(&mut s).expect("enter");
    assert_eq!(s.doc().paragraphs().count(), 2);
    assert_eq!(s.doc().paragraphs().nth(1).expect("p").props().list, None);
    assert_eq!(
        s.doc().paragraphs().next().expect("p").props().list,
        Some(ListKind::Bullet)
    );
}

// Typing over a selection across paragraphs replaces it, as one undo step.
#[test]
fn typing_over_multi_paragraph_selection_replaces_it_in_one_step() {
    let mut s = session(&["Trường Đại học", "Khoa Công nghệ", "Bộ môn Phần mềm"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Trường ".len()), false);
    e.move_to(s.doc(), at(&s, 2, "Bộ môn ".len()), true);
    e.type_text(&mut s, "X").expect("type");
    assert_eq!(texts(&s), ["Trường XPhần mềm"]);
    assert!(s.undo());
    assert_eq!(s.doc().paragraphs().count(), 3);
}

// Selected text spans paragraphs, joined by line breaks; a backwards selection reads the same.
#[test]
fn selected_text_joins_paragraphs_with_line_breaks() {
    let s = session(&["Một hai", "ba bốn", "năm"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 2, "nă".len()), false);
    e.move_to(s.doc(), at(&s, 0, "Một ".len()), true);
    assert_eq!(e.selected_text(s.doc()), "hai\nba bốn\nnă");
}

// Bold toggles on a selection, and off again.
#[test]
fn bold_toggles_on_selection() {
    let mut s = session(&["Đại học FPT"]);
    let mut e = Editor::new(s.doc());
    let start = "Đại học ".len();
    e.move_to(s.doc(), at(&s, 0, start), false);
    e.move_to(s.doc(), at(&s, 0, "Đại học FPT".len()), true);
    e.toggle(&mut s, "bold").expect("bold");
    let p = s.doc().paragraphs().next().expect("p");
    assert_eq!(p.format_at(start + 1).bold, Some(true));
    assert_ne!(p.format_at(1).bold, Some(true));
    assert!(e.current_format(s.doc()).bold.unwrap_or(false));
    e.toggle(&mut s, "bold").expect("bold");
    let p = s.doc().paragraphs().next().expect("p");
    assert_ne!(p.format_at(start + 1).bold, Some(true));
}

// Bold with nothing selected applies to what is typed next.
#[test]
fn format_with_empty_selection_applies_to_next_typing() {
    let mut s = session(&["Tên: "]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Tên: ".len()), false);
    e.toggle(&mut s, "italic").expect("italic");
    e.type_text(&mut s, "Ngọc").expect("type");
    let p = s.doc().paragraphs().next().expect("p");
    assert_eq!(p.format_at(p.text().len()).italic, Some(true));
    assert_ne!(p.format_at(2).italic, Some(true));
}

// A heading counts as bold, so the bold button turns it off.
#[test]
fn bold_reflects_the_paragraph_style() {
    let mut s = session(&["Chương 1"]);
    let first = id(&s, 0);
    s.run(
        "para.set_style",
        &json!({"target": s.doc().reference(first).expect("ref"), "style": "Heading1"}),
        &vw_engine::Origin::User,
    )
    .expect("style");
    let mut e = Editor::new(s.doc());
    e.select_all(s.doc());
    assert!(e.effective(s.doc()).bold);
    e.toggle(&mut s, "bold").expect("bold");
    assert!(!e.effective(s.doc()).bold);
}

// Lists and indents apply to every paragraph the selection touches.
#[test]
fn list_and_indent_apply_to_every_selected_paragraph() {
    let mut s = session(&["Một", "Hai", "Ba"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, 1), false);
    e.move_to(s.doc(), at(&s, 1, 1), true);
    e.toggle_list(&mut s, ListKind::Number).expect("list");
    e.change_indent(&mut s, 1).expect("indent");
    let props: Vec<_> = s.doc().paragraphs().map(|p| p.props().clone()).collect();
    assert_eq!(props[0].list, Some(ListKind::Number));
    assert_eq!(props[1].list, Some(ListKind::Number));
    assert_eq!(props[2].list, None);
    assert!(props[0].indent > props[2].indent);
    e.toggle_list(&mut s, ListKind::Number).expect("list off");
    assert!(s.doc().paragraphs().all(|p| p.props().list.is_none()));
}

// Word movement stops at the start of the next word, across diacritics.
#[test]
fn word_right_lands_on_next_word() {
    let s = session(&["Đại học FPT"]);
    let p = at(&s, 0, 0);
    let next = Editor::step(s.doc(), p, Move::WordRight);
    assert_eq!(next.offset, "Đại ".len());
    let back = Editor::step(s.doc(), at(&s, 0, "Đại học FPT".len()), Move::WordLeft);
    assert_eq!(back.offset, "Đại học ".len());
}

// Left at the start of a paragraph goes to the end of the previous one.
#[test]
fn left_crosses_paragraphs() {
    let s = session(&["Một", "Hai"]);
    let p = Editor::step(s.doc(), at(&s, 1, 0), Move::Left);
    assert_eq!(p, at(&s, 0, "Một".len()));
    let q = Editor::step(s.doc(), at(&s, 0, "Một".len()), Move::Right);
    assert_eq!(q, at(&s, 1, 0));
}

// Find ignores diacritics by default and walks to the next match.
#[test]
fn find_next_ignores_diacritics() {
    let s = session(&["Nguyễn Văn A", "ông nguyen"]);
    let mut e = Editor::new(s.doc());
    assert!(e.find_next(s.doc(), "nguyen", Marks::Drop));
    assert_eq!(e.selected_text(s.doc()), "Nguyễn");
    assert!(e.find_next(s.doc(), "nguyen", Marks::Drop));
    assert_eq!(e.selected_text(s.doc()), "nguyen");
    assert!(!e.find_next(s.doc(), "Hà Nội", Marks::Drop));
}

// Replace all changes every match in one undo step.
#[test]
fn replace_all_is_one_undo_step() {
    let mut s = session(&["Nguyễn nguyen", "NGUYỄN"]);
    let mut e = Editor::new(s.doc());
    let n = e
        .replace_all(&mut s, "nguyen", "Trần", Marks::Drop)
        .expect("replace");
    assert_eq!(n, 3);
    assert_eq!(texts(&s), ["Trần Trần", "Trần"]);
    assert!(s.undo());
    assert_eq!(texts(&s), ["Nguyễn nguyen", "NGUYỄN"]);
}

// After undo the caret may point past the text; it is pulled back inside.
#[test]
fn caret_is_clamped_after_undo() {
    let mut s = session(&[""]);
    let mut e = Editor::new(s.doc());
    e.type_text(&mut s, "Xin chào").expect("type");
    s.undo();
    e.fix(s.doc());
    assert_eq!(e.sel.head, at(&s, 0, 0));
    assert!(e.sel.is_empty());
}

// Format painter: the copied format replaces the target's.
#[test]
fn format_painter_copies_format() {
    let mut s = session(&["Đậm thường"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, 0), false);
    e.move_to(s.doc(), at(&s, 0, "Đậm".len()), true);
    e.toggle(&mut s, "bold").expect("bold");
    let copied = e.current_format(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Đậm ".len()), false);
    e.move_to(s.doc(), at(&s, 0, "Đậm thường".len()), true);
    e.paint_format(&mut s, &copied).expect("paint");
    let p = s.doc().paragraphs().next().expect("p");
    assert_eq!(p.format_at(p.text().len()).bold, Some(true));
}

// Grow font steps up from the style's size.
#[test]
fn grow_font_increases_size() {
    let mut s = session(&["Cỡ chữ"]);
    let mut e = Editor::new(s.doc());
    e.select_all(s.doc());
    let before = e.effective(s.doc()).size_pt;
    e.grow_font(&mut s, true).expect("grow");
    assert!(e.effective(s.doc()).size_pt > before);
    e.grow_font(&mut s, false).expect("shrink");
    e.grow_font(&mut s, false).expect("shrink");
    assert!(e.effective(s.doc()).size_pt < before);
}

// Words are runs of non-space characters, across paragraphs.
#[test]
fn word_count_counts_vietnamese_words() {
    let s = session(&["Đại học  FPT", "Hà Nội", ""]);
    assert_eq!(word_count(s.doc()), 5);
}

// Double-click selects the word under the caret, diacritics included; triple-click the paragraph.
#[test]
fn select_word_and_paragraph() {
    let s = session(&["Trường Đại học Bách khoa"]);
    let mut e = Editor::new(s.doc());
    e.move_to(s.doc(), at(&s, 0, "Trường Đ".len()), false);
    e.select_word(s.doc());
    assert_eq!(e.selected_text(s.doc()), "Đại");
    e.select_paragraph(s.doc());
    assert_eq!(e.selected_text(s.doc()), "Trường Đại học Bách khoa");
}
mod tabs;
