//! How the page marks tracked changes and text written by AI: WRD-F12.1 "AI viết lại có gắn
//! nhãn", AI-F08, and AR-05 for outside agents.

use serde_json::json;
use vw_app::editor::{Mark, ai_spans, mark_at};
use vw_doc::{BlockId, Document};
use vw_engine::{Call, Origin, Session};

const TEXT: &str = "Kết quả khảo sát";

fn session() -> (Session, BlockId) {
    let mut doc = Document::with_seed(5);
    let id = doc.push_paragraph(TEXT, None);
    (Session::new(doc), id)
}

fn agent() -> Origin {
    Origin::Agent {
        name: "Claude Desktop".into(),
        session: 7,
    }
}

fn run(s: &mut Session, id: BlockId, command: &str, mut params: serde_json::Value) {
    params["target"] = json!(s.doc().reference(id).expect("known"));
    let call = Call {
        command: command.into(),
        params,
    };
    s.run_batch(&[call], &agent(), false).expect("applies");
}

/// An agent that only makes a word bold did not write that word.
#[test]
fn a_format_change_does_not_look_like_new_text() {
    let (mut s, id) = session();
    let word = 0.."Kết".len();
    let format = json!({"start": word.start, "end": word.end, "format": {"bold": true}});
    run(&mut s, id, "text.format", format);
    let p = s.doc().paragraph(id).expect("known");
    assert_eq!(
        mark_at(p, &word),
        Some((Mark::Restyled, "AI (Claude Desktop)"))
    );
    assert_eq!(mark_at(p, &(word.end..TEXT.len())), None);
    assert_eq!(ai_spans(p), []);
}

/// Text that was added and then marked for deletion shows as deleted.
#[test]
fn text_added_then_removed_shows_as_removed() {
    let (mut s, id) = session();
    run(&mut s, id, "text.insert", json!({"text": "Ồ! ", "at": 0}));
    let added = 0.."Ồ! ".len();
    let p = s.doc().paragraph(id).expect("known");
    assert_eq!(mark_at(p, &added).map(|m| m.0), Some(Mark::Added));
    s.set_tracking(true);
    let target = s.doc().reference(id).expect("known");
    let params = json!({"target": target, "start": 0, "end": TEXT.len() + added.end});
    s.run("text.delete", &params, &Origin::User)
        .expect("deletes");
    let p = s.doc().paragraph(id).expect("known");
    let last = p.text().len();
    assert_eq!(
        mark_at(p, &(last - 1..last)).map(|m| m.0),
        Some(Mark::Removed)
    );
}

/// One label for one stretch, though part of it is bold.
#[test]
fn text_by_ai_is_one_stretch_whatever_its_format() {
    let (mut s, id) = session();
    let by_model = Origin::Assistant {
        model: "qwen2.5:7b".into(),
    };
    let added = "Nhận xét: ";
    let target = s.doc().reference(id).expect("known");
    let params = json!({"target": target, "text": added, "at": 0});
    s.run("text.insert", &params, &by_model).expect("inserts");
    let bold = json!({"target": target, "start": 0, "end": "Nhận".len(), "format": {"bold": true}});
    s.run("text.format", &bold, &Origin::User).expect("formats");
    let p = s.doc().paragraph(id).expect("known");
    assert!(p.spans().len() > 2, "the bold word is its own span");
    assert_eq!(ai_spans(p), [(0..added.len(), "qwen2.5:7b".to_owned())]);
}
