//! The command that puts a merge field in a template: `vietword-add-files-templates-mailmerge`,
//! requirement "Trộn thư từ danh sách" (WRD-F8.1), the same for the person and for agents
//! (AR-01).

use serde_json::json;
use vw_doc::Document;
use vw_engine::{Origin, Session};

fn invitation() -> (Session, String) {
    let mut doc = Document::with_seed(31);
    let id = doc.push_paragraph("Kính mời ông/bà tới dự.", None);
    let r = doc.reference(id).expect("known");
    (Session::new(doc), r)
}

fn fields(s: &Session) -> Vec<(String, String)> {
    let p = s.doc().paragraphs().next().expect("a paragraph");
    p.spans()
        .into_iter()
        .filter_map(|(r, f)| f.merge.clone().map(|m| (m, p.text()[r].to_owned())))
        .collect()
}

// WRD-F8.1 "Giấy mời từ danh sách Excel": the person puts the fields in the template, as one
// undo step each, and text typed next to a field is not part of it.
#[test]
fn a_merge_field_goes_in_at_a_place_and_typing_beside_it_stays_text() {
    let (mut s, target) = invitation();
    let at = "Kính mời ".len();
    s.run(
        "merge.insert_field",
        &json!({"target": target, "at": at, "name": "HoTen"}),
        &Origin::User,
    )
    .expect("inserted");
    assert_eq!(
        s.doc().paragraphs().next().map(vw_doc::Paragraph::text),
        Some("Kính mời «HoTen»ông/bà tới dự.")
    );
    let after = at + "«HoTen»".len();
    s.run(
        "text.insert",
        &json!({"target": target, "at": after, "text": " (Phòng Đào tạo) "}),
        &Origin::User,
    )
    .expect("typed");
    assert_eq!(fields(&s), [("HoTen".to_owned(), "«HoTen»".to_owned())]);
    assert!(s.undo() && s.undo());
    assert!(fields(&s).is_empty());
}

// WRD-F8.1, AR-01 and AR-05: an agent puts a field in too, as a tracked change of its own.
#[test]
fn an_agent_puts_a_merge_field_in_as_a_tracked_change() {
    let (mut s, target) = invitation();
    let agent = Origin::Agent {
        name: "Claude Desktop".into(),
        session: 3,
    };
    s.run(
        "merge.insert_field",
        &json!({"target": target, "name": "SoTien_BangChu"}),
        &agent,
    )
    .expect("inserted");
    assert_eq!(
        fields(&s),
        [("SoTien_BangChu".to_owned(), "«SoTien_BangChu»".to_owned())]
    );
    let p = s.doc().paragraphs().next().expect("a paragraph");
    assert!(
        p.text().ends_with("«SoTien_BangChu»"),
        "at the end by default"
    );
    assert!(!p.revisions().is_empty());
}

// WRD-F8.1: a field needs a name a list column can have.
#[test]
fn a_merge_field_without_a_usable_name_is_refused_in_vietnamese() {
    let (mut s, target) = invitation();
    for name in ["", "   ", "Họ\u{bb}tên", "a\"b"] {
        let err = s
            .run(
                "merge.insert_field",
                &json!({"target": target, "name": name}),
                &Origin::User,
            )
            .expect_err("refused");
        assert!(err.message_vi().contains("Tên trường"), "{name:?}");
    }
    assert!(fields(&s).is_empty());
    assert!(!s.can_undo());
}
