//! The command registry. Each command checks its parameters before touching the document,
//! records a tracked change when asked to, and reports what it changed.

use serde_json::{Value, json};
use vw_doc::{Document, Revision, RevisionKind};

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
            doc.insert_text(id, at, text)?;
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
        other => Err(CmdError::UnknownCommand(other.to_owned())),
    }
}
