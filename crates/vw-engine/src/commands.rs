//! The command registry. Each command checks its parameters before touching the document,
//! records a tracked change when asked to, and reports what it changed.

use serde_json::{Map, Value, json};
use vw_doc::{Align, Document, ListKind, ParaProps, Revision, RevisionKind, TextFormat};

use crate::format::FormatPatch;

use crate::params::{check, target};
use crate::{Change, CmdError, CommandInfo, Origin, ParamKind, ParamSpec};

/// How to record a change as tracked: under whom, and in which agent session.
pub(crate) struct Track {
    pub author: String,
    pub agent_session: Option<u64>,
}

const fn param(name: &'static str, kind: ParamKind, required: bool) -> ParamSpec {
    ParamSpec {
        name,
        kind,
        required,
    }
}

pub(crate) fn all() -> Vec<CommandInfo> {
    vec![
        CommandInfo {
            id: "para.set_style",
            description_vi: "Đặt kiểu đoạn (ví dụ Heading1); null là kiểu mặc định.",
            description_en: "Set a paragraph's style (for example Heading1); null for the default style.",
            params: vec![
                param("target", ParamKind::Target, true),
                param("style", ParamKind::OptionalString, true),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "text.insert",
            description_vi: "Chèn chữ vào đoạn, tại vị trí byte `at` (mặc định: cuối đoạn).",
            description_en: "Insert text into a paragraph at byte `at` (default: the end).",
            params: vec![
                param("target", ParamKind::Target, true),
                param("text", ParamKind::String, true),
                param("at", ParamKind::Integer, false),
                param("format", ParamKind::Object, false),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "text.delete",
            description_vi: "Xóa chữ trong đoạn, từ byte `start` tới `end`.",
            description_en: "Delete text in a paragraph from byte `start` to `end`.",
            params: vec![
                param("target", ParamKind::Target, true),
                param("start", ParamKind::Integer, true),
                param("end", ParamKind::Integer, true),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "text.format",
            description_vi: "Định dạng chữ từ byte `start` tới `end`: bold, italic, underline, strike, size, font, color, highlight, vert; null là bỏ. `clear` xóa mọi định dạng trước.",
            description_en: "Format text from byte `start` to `end`: bold, italic, underline, strike, size, font, color, highlight, vert; null removes one. `clear` removes all first.",
            params: vec![
                param("target", ParamKind::Target, true),
                param("start", ParamKind::Integer, true),
                param("end", ParamKind::Integer, true),
                param("format", ParamKind::Object, false),
                param("clear", ParamKind::Bool, false),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "para.split",
            description_vi: "Tách đoạn tại byte `at` (phím Enter).",
            description_en: "Split a paragraph at byte `at` (the Enter key).",
            params: vec![
                param("target", ParamKind::Target, true),
                param("at", ParamKind::Integer, true),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "para.merge_next",
            description_vi: "Gộp đoạn sau vào đoạn này.",
            description_en: "Merge the next paragraph into this one.",
            params: vec![param("target", ParamKind::Target, true)],
            batchable: true,
        },
        CommandInfo {
            id: "para.set_props",
            description_vi: "Đặt thuộc tính đoạn: align (left, center, right, justify), list (bullet, number, null), indent (0–8), line_spacing (0,5–5).",
            description_en: "Set paragraph properties: align (left, center, right, justify), list (bullet, number, null), indent (0–8), line_spacing (0.5–5).",
            params: vec![
                param("target", ParamKind::Target, true),
                param("align", ParamKind::String, false),
                param("list", ParamKind::OptionalString, false),
                param("indent", ParamKind::Integer, false),
                param("line_spacing", ParamKind::Number, false),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "para.delete",
            description_vi: "Xóa một đoạn. Agent chưa dùng được vì chưa ghi được thành thay đổi được theo dõi.",
            description_en: "Delete a paragraph. Not yet available to agents: it can't be recorded as a tracked change yet.",
            params: vec![param("target", ParamKind::Target, true)],
            batchable: true,
        },
        CommandInfo {
            id: "agent.session.reject",
            description_vi: "Bỏ mọi thay đổi của một phiên agent; chữ người dùng gõ xen giữa vẫn giữ. Chỉ người dùng chạy được.",
            description_en: "Reject every change of one agent session; text the person typed in between stays. The person only.",
            params: vec![param("session", ParamKind::Integer, true)],
            batchable: false,
        },
        CommandInfo {
            id: "agent.session.accept",
            description_vi: "Chấp nhận mọi thay đổi của một phiên agent. Chỉ người dùng chạy được.",
            description_en: "Accept every change of one agent session. The person only.",
            params: vec![param("session", ParamKind::Integer, true)],
            batchable: false,
        },
    ]
}

fn info(command: &str) -> Result<CommandInfo, CmdError> {
    all()
        .into_iter()
        .find(|c| c.id == command)
        .ok_or_else(|| CmdError::UnknownCommand(command.to_owned()))
}

pub(crate) fn check_batchable(command: &str) -> Result<(), CmdError> {
    if info(command)?.batchable {
        Ok(())
    } else {
        Err(CmdError::NotBatchable(command.to_owned()))
    }
}

pub(crate) fn execute(
    doc: &mut Document,
    command: &str,
    params: &Value,
    track: Option<&Track>,
    origin: &Origin,
) -> Result<Vec<Change>, CmdError> {
    let spec = info(command)?;
    let p = check(params, &spec.params)?;
    if let "agent.session.reject" | "agent.session.accept" = command {
        return review_session(doc, command, p, origin);
    }
    let id = target(p, "target")?;
    let reference = doc.reference(id)?;
    let record = |doc: &mut Document, kind: RevisionKind| -> Result<(), CmdError> {
        if let Some(t) = track {
            doc.add_revision(
                id,
                Revision {
                    kind,
                    author: t.author.clone(),
                    agent_session: t.agent_session,
                },
            )?;
        }
        Ok(())
    };
    match command {
        "para.set_style" => {
            let style = p.get("style").and_then(Value::as_str);
            let old = doc.set_style(id, style)?;
            if old.as_deref() == style {
                return Ok(Vec::new());
            }
            record(doc, RevisionKind::Style { old: old.clone() })?;
            Ok(vec![Change {
                target: reference,
                property: "style".into(),
                old: json!(old),
                new: json!(style),
            }])
        }
        "text.insert" => {
            let text = p.get("text").and_then(Value::as_str).unwrap_or_default();
            let old = doc.paragraph(id)?.text().to_owned();
            let at = match p.get("at").and_then(Value::as_u64) {
                Some(at) => usize::try_from(at).map_err(|_| vw_doc::DocError::NotACharBoundary)?,
                None => old.len(),
            };
            match p.get("format") {
                Some(f) => {
                    let mut format = doc.paragraph(id)?.format_at(at);
                    FormatPatch::parse(f)?.apply(&mut format);
                    doc.insert_text_with(id, at, text, format)?;
                }
                None => doc.insert_text(id, at, text)?,
            }
            record(
                doc,
                RevisionKind::Insert {
                    start: at,
                    end: at + text.len(),
                },
            )?;
            Ok(vec![Change {
                target: reference,
                property: "text".into(),
                old: json!(old),
                new: json!(doc.paragraph(id)?.text()),
            }])
        }
        "para.delete" => {
            if matches!(origin, Origin::Agent { .. }) {
                return Err(CmdError::Unsupported(
                    "Agent chưa xóa đoạn được: xóa đoạn chưa ghi được thành thay đổi được theo dõi."
                        .into(),
                ));
            }
            if track.is_some() {
                return Err(CmdError::Unsupported(
                    "Chưa xóa đoạn được khi đang theo dõi thay đổi.".into(),
                ));
            }
            doc.remove(id)?;
            Ok(vec![Change {
                target: reference,
                property: "deleted".into(),
                old: json!(false),
                new: json!(true),
            }])
        }
        "text.delete" => {
            untracked_only(command, origin, track)?;
            let (start, end) = (index(p, "start")?, index(p, "end")?);
            let old = doc.paragraph(id)?.text().to_owned();
            doc.delete_text(id, start, end)?;
            Ok(text_change(doc, reference, old)?)
        }
        "text.format" => {
            untracked_only(command, origin, track)?;
            let (start, end) = (index(p, "start")?, index(p, "end")?);
            let patch = match p.get("format") {
                Some(f) => FormatPatch::parse(f)?,
                None => FormatPatch::default(),
            };
            let clear = p.get("clear").and_then(Value::as_bool).unwrap_or(false);
            doc.format_text(id, start, end, |f| {
                if clear {
                    *f = TextFormat::default();
                }
                patch.apply(f);
            })?;
            Ok(vec![Change {
                target: reference,
                property: "format".into(),
                old: Value::Null,
                new: json!({"start": start, "end": end, "format": p.get("format"), "clear": clear}),
            }])
        }
        "para.split" => {
            untracked_only(command, origin, track)?;
            let new = doc.split_paragraph(id, index(p, "at")?)?;
            Ok(vec![Change {
                target: doc.reference(new)?,
                property: "created".into(),
                old: json!(false),
                new: json!(true),
            }])
        }
        "para.merge_next" => {
            untracked_only(command, origin, track)?;
            let old = doc.paragraph(id)?.text().to_owned();
            doc.merge_with_next(id)?;
            Ok(text_change(doc, reference, old)?)
        }
        "para.set_props" => {
            untracked_only(command, origin, track)?;
            let mut props = doc.paragraph(id)?.props().clone();
            apply_props(&mut props, p)?;
            let old = doc.set_props(id, props.clone())?;
            if old == props {
                return Ok(Vec::new());
            }
            Ok(vec![Change {
                target: reference,
                property: "props".into(),
                old: props_json(&old),
                new: props_json(&props),
            }])
        }
        other => Err(CmdError::UnknownCommand(other.to_owned())),
    }
}

/// Refuses an edit that cannot be recorded as a tracked change yet: to agents always, to the
/// person while tracking is on.
fn untracked_only(command: &str, origin: &Origin, track: Option<&Track>) -> Result<(), CmdError> {
    if matches!(origin, Origin::Agent { .. }) {
        return Err(CmdError::Unsupported(format!(
            "Agent chưa dùng được lệnh '{command}': thay đổi này chưa ghi được thành thay đổi được theo dõi."
        )));
    }
    if track.is_some() {
        return Err(CmdError::Unsupported(format!(
            "Chưa chạy được lệnh '{command}' khi đang theo dõi thay đổi."
        )));
    }
    Ok(())
}

fn index(p: &Map<String, Value>, name: &str) -> Result<usize, CmdError> {
    p.get(name)
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| CmdError::InvalidParams(format!("Thiếu tham số '{name}'.")))
}

fn text_change(doc: &Document, reference: String, old: String) -> Result<Vec<Change>, CmdError> {
    let id = vw_doc::BlockId::parse_reference(&reference)?;
    Ok(vec![Change {
        target: reference,
        property: "text".into(),
        old: json!(old),
        new: json!(doc.paragraph(id)?.text()),
    }])
}

fn apply_props(props: &mut ParaProps, p: &Map<String, Value>) -> Result<(), CmdError> {
    let bad = |m: &str| CmdError::InvalidParams(m.to_owned());
    if let Some(a) = p.get("align").and_then(Value::as_str) {
        props.align = match a {
            "left" => Align::Left,
            "center" => Align::Center,
            "right" => Align::Right,
            "justify" => Align::Justify,
            _ => {
                return Err(bad(
                    "Tham số 'align' phải là left, center, right hoặc justify.",
                ));
            }
        };
    }
    if let Some(l) = p.get("list") {
        props.list = match l.as_str() {
            None => None,
            Some("bullet") => Some(ListKind::Bullet),
            Some("number") => Some(ListKind::Number),
            Some(_) => return Err(bad("Tham số 'list' phải là bullet, number hoặc null.")),
        };
    }
    if let Some(n) = p.get("indent").and_then(Value::as_u64) {
        props.indent = u8::try_from(n)
            .ok()
            .filter(|n| *n <= 8)
            .ok_or_else(|| bad("Tham số 'indent' phải từ 0 đến 8."))?;
    }
    if let Some(s) = p.get("line_spacing").and_then(Value::as_f64) {
        if !(0.5..=5.0).contains(&s) {
            return Err(bad("Tham số 'line_spacing' phải từ 0,5 đến 5."));
        }
        props.line_spacing = Some(s as f32);
    }
    Ok(())
}

fn props_json(p: &ParaProps) -> Value {
    let align = match p.align {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
        Align::Justify => "justify",
    };
    let list = p.list.map(|l| match l {
        ListKind::Bullet => "bullet",
        ListKind::Number => "number",
    });
    json!({"align": align, "list": list, "indent": p.indent, "line_spacing": p.line_spacing})
}

/// Accepts or rejects every tracked change of one agent session, as the person decides
/// (WRD-F14.8). Reports one change per paragraph whose marks changed.
fn review_session(
    doc: &mut Document,
    command: &str,
    p: &Map<String, Value>,
    origin: &Origin,
) -> Result<Vec<Change>, CmdError> {
    if matches!(origin, Origin::Agent { .. }) {
        return Err(CmdError::UserOnly(command.to_owned()));
    }
    let session = p.get("session").and_then(Value::as_u64).ok_or_else(|| {
        CmdError::InvalidParams("Tham số 'session' phải là số nguyên không âm.".into())
    })?;
    let before = doc.clone();
    let pick = |r: &Revision| r.agent_session == Some(session);
    if command == "agent.session.reject" {
        doc.reject_revisions(pick);
    } else {
        doc.accept_revisions(pick);
    }
    let mut changes = Vec::new();
    for now in doc.paragraphs() {
        let old = before.paragraph(now.id())?.revisions().len();
        if old != now.revisions().len() {
            changes.push(Change {
                target: doc.reference(now.id())?,
                property: "tracked_changes".into(),
                old: json!(old),
                new: json!(now.revisions().len()),
            });
        }
    }
    Ok(changes)
}
