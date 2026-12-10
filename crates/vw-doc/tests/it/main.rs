//! vw-doc behaviour, from openspec/changes/vietword-add-agent-ready-core
//! (capability `vietword-agent`, requirement WRD-F14.1 "ID ổn định cho đối tượng trong tài liệu").

use proptest::prelude::*;
use vw_doc::{BlockId, DocError, Document};

fn report() -> (Document, BlockId) {
    let mut doc = Document::with_seed(7);
    doc.push_paragraph("Chương 1. Tổng quan", Some("Heading1"));
    doc.push_paragraph("Chương 2. Cơ sở lý thuyết", Some("Heading1"));
    let section = doc.push_paragraph("2.1 Cơ sở lý thuyết", Some("Heading2"));
    doc.push_paragraph("Nội dung mục 2.1.", None);
    (doc, section)
}

// Scenario: Chèn đoạn phía trước không làm đổi ID
#[test]
fn inserting_paragraphs_before_does_not_change_an_id() {
    let (mut doc, section) = report();
    for k in 0..3 {
        doc.insert_paragraph(0, &format!("Đoạn mới {k}"), None);
    }
    let p = doc
        .paragraph(section)
        .expect("the id still names a paragraph");
    assert_eq!(p.text(), "2.1 Cơ sở lý thuyết");
    assert_eq!(p.id(), section);
}

// Scenario: ID đã bị xóa
#[test]
fn a_deleted_paragraphs_id_is_stale() {
    let (mut doc, section) = report();
    doc.remove(section).expect("removes");
    let err = doc.paragraph(section).expect_err("the id is gone");
    assert_eq!(err, DocError::StaleId(section));
    assert_eq!(err.code(), "stale_id");
    assert_eq!(err.message_vi(), "Đoạn không còn trong tài liệu");
}

// Design D1: splitting keeps the id on the first half, merging keeps the first paragraph's id.
#[test]
fn splitting_keeps_the_id_on_the_first_half_and_gives_the_second_a_new_one() {
    let (mut doc, _) = report();
    let body = doc.push_paragraph("Câu một. Câu hai.", None);
    let second = doc
        .split_paragraph(body, "Câu một. ".len())
        .expect("splits");
    assert_ne!(second, body);
    assert_eq!(
        doc.paragraph(body).map(|p| p.text().to_owned()),
        Ok("Câu một. ".into())
    );
    assert_eq!(
        doc.paragraph(second).map(|p| p.text().to_owned()),
        Ok("Câu hai.".into())
    );
}

#[test]
fn splitting_inside_a_letter_is_refused() {
    let (mut doc, _) = report();
    let body = doc.push_paragraph("Việt", None);
    let inside_e = "Vi".len() + 1; // "ệ" takes 3 bytes in UTF-8; this is its second byte
    assert_eq!(
        doc.split_paragraph(body, inside_e),
        Err(DocError::NotACharBoundary)
    );
}

#[test]
fn merging_keeps_the_first_paragraphs_id_and_retires_the_second() {
    let (mut doc, _) = report();
    let first = doc.push_paragraph("Phần đầu, ", None);
    let second = doc.push_paragraph("phần sau.", None);
    doc.merge_with_next(first).expect("merges");
    assert_eq!(
        doc.paragraph(first).map(|p| p.text().to_owned()),
        Ok("Phần đầu, phần sau.".into())
    );
    assert_eq!(doc.paragraph(second).err(), Some(DocError::StaleId(second)));
}

// Design D1: ids print like Word's paragraph ids and stay in the range Word accepts.
#[test]
fn ids_print_and_parse_as_paragraph_references() {
    let (doc, section) = report();
    let shown = doc.reference(section).expect("known id");
    assert!(shown.starts_with("p:"), "{shown}");
    assert_eq!(shown.len(), 2 + 8);
    assert_eq!(BlockId::parse_reference(&shown), Ok(section));
    assert!(section.raw() < 0x8000_0000);
    assert_eq!(
        BlockId::parse_reference("x:12"),
        Err(DocError::BadReference)
    );
    assert_eq!(
        BlockId::parse_reference("p:zz"),
        Err(DocError::BadReference)
    );
}

// Threat AGR-T5: a file that repeats an id gets a fresh one for the later paragraph.
#[test]
fn a_duplicate_id_from_a_file_is_replaced_and_reported() {
    let mut doc = Document::with_seed(1);
    let a = doc.push_paragraph_with_id("Một", None, 0x1A2B_3C4D);
    let b = doc.push_paragraph_with_id("Hai", None, 0x1A2B_3C4D);
    assert_eq!(a.id.raw(), 0x1A2B_3C4D);
    assert!(!a.remapped);
    assert!(b.remapped);
    assert_ne!(b.id, a.id);
    // An id outside Word's range is replaced too.
    let c = doc.push_paragraph_with_id("Ba", None, 0x9000_0000);
    assert!(c.remapped && c.id.raw() < 0x8000_0000);
}

#[derive(Debug, Clone)]
enum Op {
    Insert(usize),
    Split(usize, usize),
    Merge(usize),
    Remove(usize),
}

fn ops() -> impl Strategy<Value = Vec<Op>> {
    let op = prop_oneof![
        (0usize..50).prop_map(Op::Insert),
        (0usize..50, 0usize..20).prop_map(|(i, at)| Op::Split(i, at)),
        (0usize..50).prop_map(Op::Merge),
        (0usize..50).prop_map(Op::Remove),
    ];
    prop::collection::vec(op, 0..80)
}

proptest! {
    // Whatever edits happen, no two blocks share an id and every id stays in Word's range.
    #[test]
    fn ids_stay_unique_under_any_edits(seed in any::<u64>(), ops in ops()) {
        let mut doc = Document::with_seed(seed);
        doc.push_paragraph("Bắt đầu tài liệu", None);
        for op in ops {
            let ids: Vec<BlockId> = doc.block_ids().collect();
            let pick = |i: usize| ids[i % ids.len()];
            match op {
                Op::Insert(i) => { doc.insert_paragraph(i % (ids.len() + 1), "Đoạn chèn", None); }
                Op::Split(i, at) => {
                    let id = pick(i);
                    let len = doc.paragraph(id).map(|p| p.text().len()).unwrap_or(0);
                    let _ = doc.split_paragraph(id, at.min(len));
                }
                Op::Merge(i) => { let _ = doc.merge_with_next(pick(i)); }
                Op::Remove(i) => if ids.len() > 1 { let _ = doc.remove(pick(i)); },
            }
            let mut seen: Vec<u32> = doc.block_ids().map(BlockId::raw).collect();
            prop_assert!(seen.iter().all(|r| *r < 0x8000_0000));
            let n = seen.len();
            seen.sort_unstable();
            seen.dedup();
            prop_assert_eq!(seen.len(), n);
        }
    }
}

// --- WRD-F14.8 "Nhật ký hoạt động agent và hoàn tác cả phiên" (support in the model) ---

use vw_doc::{Revision, RevisionKind};

fn agent_insert(doc: &mut Document, id: BlockId, at: usize, text: &str, session: u64) {
    doc.insert_text(id, at, text).expect("inserts");
    doc.add_revision(
        id,
        Revision {
            kind: RevisionKind::Insert {
                start: at,
                end: at + text.len(),
            },
            author: "AI (Claude Desktop)".into(),
            agent_session: Some(session),
        },
    )
    .expect("records");
}

fn of_session(s: u64) -> impl Fn(&Revision) -> bool {
    move |r| r.agent_session == Some(s)
}

// Scenario: Hoàn tác cả phiên agent, giữ chữ của người dùng (typing after the agent's text)
#[test]
fn rejecting_an_agents_insert_keeps_text_typed_after_it() {
    let (mut doc, section) = report();
    let end = doc.paragraph(section).expect("known").text().len();
    agent_insert(&mut doc, section, end, " (bản nháp của AI)", 9);
    let end = doc.paragraph(section).expect("known").text().len();
    doc.insert_text(section, end, " Câu người dùng gõ.")
        .expect("the person types");

    let n = doc.reject_revisions(of_session(9));
    assert_eq!(n, 1);
    let p = doc.paragraph(section).expect("known");
    assert_eq!(p.text(), "2.1 Cơ sở lý thuyết Câu người dùng gõ.");
    assert!(p.revisions().is_empty());
}

// Typing before an agent's insert moves the insert; typing inside it splits it. Either way the
// person's text survives a reject.
#[test]
fn rejecting_keeps_text_typed_before_or_inside_the_agents_insert() {
    let mut doc = Document::with_seed(5);
    let id = doc.push_paragraph("Kết luận.", None);
    agent_insert(&mut doc, id, 0, "Tóm lại, ", 9);
    doc.insert_text(id, 0, "Như vậy: ").expect("before");
    let inside = "Như vậy: Tóm".len();
    doc.insert_text(id, inside, "[người dùng]").expect("inside");

    doc.reject_revisions(of_session(9));
    assert_eq!(
        doc.paragraph(id).expect("known").text(),
        "Như vậy: [người dùng]Kết luận."
    );
}

#[test]
fn rejecting_a_style_change_restores_the_old_style_and_leaves_other_sessions() {
    let (mut doc, section) = report();
    let body = doc.block_ids().last().expect("has paragraphs");
    for (id, session) in [(section, 9), (body, 4)] {
        let old = doc.set_style(id, Some("Heading3")).expect("sets");
        doc.add_revision(
            id,
            Revision {
                kind: RevisionKind::Style { old },
                author: "AI (Claude Desktop)".into(),
                agent_session: Some(session),
            },
        )
        .expect("records");
    }

    assert_eq!(doc.reject_revisions(of_session(9)), 1);
    assert_eq!(
        doc.paragraph(section).expect("known").style(),
        Some("Heading2")
    );
    let other = doc.paragraph(body).expect("known");
    assert_eq!(other.style(), Some("Heading3"), "session 4 is untouched");
    assert_eq!(other.revisions().len(), 1);
}

#[test]
fn accepting_keeps_the_change_and_drops_the_mark() {
    let (mut doc, section) = report();
    agent_insert(&mut doc, section, 0, "Mục ", 9);
    assert_eq!(doc.accept_revisions(of_session(9)), 1);
    let p = doc.paragraph(section).expect("known");
    assert_eq!(p.text(), "Mục 2.1 Cơ sở lý thuyết");
    assert!(p.revisions().is_empty());
}
