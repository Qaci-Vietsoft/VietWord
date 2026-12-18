//! The command registry. Each command checks its parameters before touching the document,
//! records a tracked change when asked to, and reports what it changed.

use serde_json::{Map, Value, json};
use vw_doc::{Align, BlockId, Document, ListKind, ParaProps, Revision, RevisionKind, TextFormat};

use crate::format::FormatPatch;

use crate::params::{check, target};
use crate::{Change, CmdError, CommandInfo, Origin, ParamKind, ParamSpec};

/// How to record a change as tracked: under whom, and in which agent session.
pub(crate) struct Track {
    pub author: String,
    pub agent_session: Option<u64>,
}

impl Track {
    pub(crate) fn revision(&self, kind: RevisionKind) -> Revision {
        Revision {
            kind,
            author: self.author.clone(),
            agent_session: self.agent_session,
        }
    }

    /// Whether this author, in this session, made the change.
    fn made(&self, r: &Revision) -> bool {
        r.author == self.author && r.agent_session == self.agent_session
    }
}

pub(crate) const fn param(name: &'static str, kind: ParamKind, required: bool) -> ParamSpec {
    ParamSpec {
        name,
        kind,
        required,
    }
}

pub(crate) fn all() -> Vec<CommandInfo> {
    let mut all = core();
    all.extend(crate::tabs::infos());
    all
}

fn core() -> Vec<CommandInfo> {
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
            description_vi: "Chèn chữ vào đoạn, tại vị trí `at` (mặc định: cuối đoạn).",
            description_en: "Insert text into a paragraph at position `at` (default: the end).",
            params: vec![
                param("target", ParamKind::Target, true),
                param("text", ParamKind::String, true),
                param("at", ParamKind::Integer, false),
                param("format", ParamKind::Object, false),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "merge.insert_field",
            description_vi: "Chèn trường trộn thư (ví dụ HoTen) vào đoạn, tại vị trí `at` (mặc định: cuối đoạn). Trường `<cột>_BangChu` đọc số tiền của cột thành chữ.",
            description_en: "Insert a mail merge field (for example HoTen) into a paragraph at position `at` (default: the end). A field `<column>_BangChu` reads the column's amount in words.",
            params: vec![
                param("target", ParamKind::Target, true),
                param("name", ParamKind::String, true),
                param("at", ParamKind::Integer, false),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "text.delete",
            description_vi: "Xóa chữ trong đoạn, từ vị trí `start` tới `end`. Khi theo dõi thay đổi, chữ được đánh dấu xóa và giữ lại tới khi duyệt.",
            description_en: "Delete text in a paragraph from position `start` to `end`. While tracking, the text is marked deleted and stays until reviewed.",
            params: vec![
                param("target", ParamKind::Target, true),
                param("start", ParamKind::Integer, true),
                param("end", ParamKind::Integer, true),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "text.format",
            description_vi: "Định dạng chữ từ vị trí `start` tới `end`: bold, italic, underline, strike, size, font, color, highlight, vert, link; null là bỏ. `clear` xóa mọi định dạng trước.",
            description_en: "Format text from position `start` to `end`: bold, italic, underline, strike, size, font, color, highlight, vert, link; null removes one. `clear` removes all first.",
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
            id: "para.insert",
            description_vi: "Chèn một đoạn mới sau đoạn đích, có chữ `text`, kiểu `style` (ví dụ Heading1), danh sách `list` (bullet, number), căn lề `align` (left, center, right, justify) và `runs`: các khúc [{text, format}] ghép lại đúng bằng `text`, mỗi khúc một định dạng chữ.",
            description_en: "Insert a new paragraph after the target, with `text`, a `style` (for example Heading1), a `list` (bullet, number), an `align` (left, center, right, justify) and `runs`: stretches [{text, format}] that together make `text`, each with its own character format.",
            params: vec![
                param("target", ParamKind::Target, true),
                param("text", ParamKind::String, true),
                param("style", ParamKind::OptionalString, false),
                param("list", ParamKind::OptionalString, false),
                param("align", ParamKind::String, false),
                param("runs", ParamKind::Array, false),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "para.split",
            description_vi: "Tách đoạn tại vị trí `at` (phím Enter).",
            description_en: "Split a paragraph at position `at` (the Enter key).",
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
            description_vi: "Đặt thuộc tính đoạn: align (left, center, right, justify), list (bullet, number, null), indent (0–8), line_spacing (0,5–5), page_break_before, space_before và space_after (0–1584 pt).",
            description_en: "Set paragraph properties: align (left, center, right, justify), list (bullet, number, null), indent (0–8), line_spacing (0.5–5), page_break_before, space_before and space_after (0–1584 pt).",
            params: vec![
                param("target", ParamKind::Target, true),
                param("align", ParamKind::String, false),
                param("list", ParamKind::OptionalString, false),
                param("indent", ParamKind::Integer, false),
                param("line_spacing", ParamKind::Number, false),
                param("page_break_before", ParamKind::Bool, false),
                param("space_before", ParamKind::Number, false),
                param("space_after", ParamKind::Number, false),
            ],
            batchable: true,
        },
        CommandInfo {
            id: "para.delete",
            description_vi: "Xóa một đoạn; khi theo dõi thay đổi, chữ của đoạn được đánh dấu xóa. Agent chưa dùng được.",
            description_en: "Delete a paragraph; while tracking, its text is marked deleted. Not yet available to agents.",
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

/// The parameters with `at`, `start` and `end`, given in characters of the target's text, in
/// bytes.
pub(crate) fn to_bytes(doc: &Document, params: &Value) -> Result<Value, CmdError> {
    let mut out = params.clone();
    let Some(text) = params
        .get("target")
        .and_then(Value::as_str)
        .and_then(|r| BlockId::parse_reference(r).ok())
        .and_then(|id| doc.paragraph(id).ok())
        .map(vw_doc::Paragraph::text)
    else {
        return Ok(out); // the command says what is wrong with the target
    };
    for name in ["at", "start", "end"] {
        if let Some(n) = params.get(name).and_then(Value::as_u64) {
            let mut ends = text.char_indices().map(|(i, _)| i).chain([text.len()]);
            let byte = usize::try_from(n).ok().and_then(|n| ends.nth(n));
            out[name] = json!(byte.ok_or(vw_doc::DocError::NotACharBoundary)?);
        }
    }
    Ok(out)
}

/// The name to label text from `origin` with: none for what the person types.
fn writer(origin: &Origin) -> Option<String> {
    match origin {
        Origin::User => None,
        Origin::Agent { name, .. } => Some(name.clone()),
        Origin::Assistant { model } => Some(model.clone()),
    }
}

pub(crate) fn execute(
    doc: &mut Document,
    command: &str,
    params: &Value,
    track: Option<&Track>,
    origin: &Origin,
    user: &str,
) -> Result<Vec<Change>, CmdError> {
    let spec = info(command)?;
    let p = check(params, &spec.params)?;
    if let "agent.session.reject" | "agent.session.accept" = command {
        return review_session(doc, command, p, origin);
    }
    if let Some(done) = crate::tabs::execute(doc, command, p, track, origin, user) {
        return done;
    }
    let id = target(p, "target")?;
    let reference = doc.reference(id)?;
    let record = |doc: &mut Document, kind: RevisionKind| -> Result<(), CmdError> {
        if let Some(t) = track {
            doc.add_revision(id, t.revision(kind))?;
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
            let mut format = doc.paragraph(id)?.format_at(at);
            if let Some(f) = p.get("format") {
                FormatPatch::parse(f)?.apply(&mut format);
            }
            format.ai = writer(origin);
            doc.insert_text_with(id, at, text, format)?;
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
        "merge.insert_field" => {
            let raw = p.get("name").and_then(Value::as_str).unwrap_or_default();
            let name = raw.trim();
            let usable = !name.is_empty()
                && name.chars().count() <= 40
                && !name
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '"' | '«' | '»' | '\\'));
            if !usable {
                return Err(CmdError::InvalidParams(format!(
                    "Tên trường trộn \"{raw}\" không dùng được: cần 1 đến 40 ký tự, không có dấu ngoặc kép hay «»."
                )));
            }
            let old = doc.paragraph(id)?.text().to_owned();
            let at = match p.get("at").and_then(Value::as_u64) {
                Some(at) => usize::try_from(at).map_err(|_| vw_doc::DocError::NotACharBoundary)?,
                None => old.len(),
            };
            let mut format = doc.paragraph(id)?.format_at(at);
            format.merge = Some(name.to_owned());
            format.ai = writer(origin);
            let text = format!("«{name}»");
            doc.insert_text_with(id, at, &text, format)?;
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
        "para.insert" => {
            let text = p.get("text").and_then(Value::as_str).unwrap_or_default();
            let style = p.get("style").and_then(Value::as_str);
            let runs = runs_of(p, text)?;
            let new = doc.insert_paragraph_after(id, "", style)?;
            let mut at = 0;
            for (piece, patch) in runs {
                let mut format = TextFormat::default();
                if let Some(patch) = patch {
                    patch.apply(&mut format);
                }
                format.ai = writer(origin);
                doc.insert_text_with(new, at, piece, format)?;
                at += piece.len();
            }
            let mut props = ParaProps::default();
            apply_props(&mut props, p)?;
            doc.set_props(new, props)?;
            if let Some(t) = track {
                let inserted = RevisionKind::Insert {
                    start: 0,
                    end: text.len(),
                };
                // Creation first: changes are rejected from the last one back.
                let kinds = [RevisionKind::Created, inserted];
                for kind in kinds.into_iter().take(1 + usize::from(!text.is_empty())) {
                    doc.add_revision(new, t.revision(kind))?;
                }
            }
            Ok(vec![Change {
                target: doc.reference(new)?,
                property: "created".into(),
                old: json!(false),
                new: json!({"text": text, "style": style}),
            }])
        }
        "para.delete" => {
            if matches!(origin, Origin::Agent { .. }) {
                return Err(CmdError::Unsupported(
                    "Agent chưa xóa đoạn được: xóa đoạn chưa ghi được thành thay đổi được theo dõi."
                        .into(),
                ));
            }
            if let Some(t) = track {
                let old = doc.paragraph(id)?.text().to_owned();
                tracked_delete(doc, id, 0, old.len(), t)?;
                return text_change(doc, reference, old);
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
            let (start, end) = (index(p, "start")?, index(p, "end")?);
            let old = doc.paragraph(id)?.text().to_owned();
            match track {
                Some(t) => tracked_delete(doc, id, start, end, t)?,
                None => doc.delete_text(id, start, end)?,
            }
            Ok(text_change(doc, reference, old)?)
        }
        "text.format" => {
            let (start, end) = (index(p, "start")?, index(p, "end")?);
            let before = doc.paragraph(id)?.clone();
            let patch = match p.get("format") {
                Some(f) => FormatPatch::parse(f)?,
                None => FormatPatch::default(),
            };
            let clear = p.get("clear").and_then(Value::as_bool).unwrap_or(false);
            doc.format_text(id, start, end, |f| {
                if clear {
                    *f = TextFormat {
                        ai: f.ai.take(),
                        ..TextFormat::default()
                    };
                }
                patch.apply(f);
            })?;
            // Text the same author inserted under tracking is under review already.
            let own_insert = track.is_some_and(|t| {
                before.revisions().iter().any(|r| {
                    t.made(r)
                        && matches!(r.kind, RevisionKind::Insert { start: s, end: e } if s <= start && end <= e)
                })
            });
            if start < end && !own_insert && doc.paragraph(id)?.runs() != before.runs() {
                let old = before.runs_in(start..end);
                record(doc, RevisionKind::Format { start, end, old })?;
            }
            Ok(vec![Change {
                target: reference,
                property: "format".into(),
                old: Value::Null,
                new: json!({"start": start, "end": end, "format": p.get("format"), "clear": clear}),
            }])
        }
        "para.split" => {
            refuse_agents(command, origin)?;
            let new = doc.split_paragraph(id, index(p, "at")?)?;
            Ok(vec![Change {
                target: doc.reference(new)?,
                property: "created".into(),
                old: json!(false),
                new: json!(true),
            }])
        }
        "para.merge_next" => {
            refuse_agents(command, origin)?;
            let old = doc.paragraph(id)?.text().to_owned();
            doc.merge_with_next(id)?;
            Ok(text_change(doc, reference, old)?)
        }
        "para.set_props" => {
            let mut props = doc.paragraph(id)?.props().clone();
            apply_props(&mut props, p)?;
            let old = doc.set_props(id, props.clone())?;
            if old == props {
                return Ok(Vec::new());
            }
            record(doc, RevisionKind::Props { old: old.clone() })?;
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

/// Refuses agents an edit that cannot be recorded as a tracked change yet (AR-05). The person
/// may run it while tracking: it applies directly.
pub(crate) fn refuse_agents(command: &str, origin: &Origin) -> Result<(), CmdError> {
    if matches!(origin, Origin::Agent { .. }) {
        return Err(CmdError::Unsupported(format!(
            "Agent chưa dùng được lệnh '{command}': thay đổi này chưa ghi được thành thay đổi được theo dõi."
        )));
    }
    Ok(())
}

/// Deletes bytes `start..end` as a tracked change: text the same author inserted under
/// tracking goes at once; the rest is marked deleted and stays until reviewed.
fn tracked_delete(
    doc: &mut Document,
    id: BlockId,
    start: usize,
    end: usize,
    t: &Track,
) -> Result<(), CmdError> {
    let p = doc.paragraph(id)?;
    let text = p.text();
    if start > end
        || end > text.len()
        || !text.is_char_boundary(start)
        || !text.is_char_boundary(end)
    {
        return Err(vw_doc::DocError::NotACharBoundary.into());
    }
    let own: Vec<(usize, usize)> = p
        .revisions()
        .iter()
        .filter(|r| t.made(r))
        .filter_map(|r| match r.kind {
            RevisionKind::Insert { start, end } => Some((start, end)),
            _ => None,
        })
        .collect();
    let marked: Vec<(usize, usize)> = p
        .revisions()
        .iter()
        .filter_map(|r| match r.kind {
            RevisionKind::Delete { start, end } => Some((start, end)),
            _ => None,
        })
        .collect();
    let mut points = vec![start, end];
    for &(a, b) in own.iter().chain(&marked) {
        points.extend([a, b].into_iter().filter(|x| start < *x && *x < end));
    }
    points.sort_unstable();
    points.dedup();
    // Right to left, so the positions still to handle do not move.
    for w in points.windows(2).rev() {
        let (a, b) = (w[0], w[1]);
        let inside = |ranges: &[(usize, usize)]| ranges.iter().any(|&(s, e)| s <= a && b <= e);
        if inside(&own) {
            doc.delete_text(id, a, b)?;
        } else if !inside(&marked) {
            doc.add_revision(id, t.revision(RevisionKind::Delete { start: a, end: b }))?;
        }
    }
    Ok(())
}

pub(crate) fn index(p: &Map<String, Value>, name: &str) -> Result<usize, CmdError> {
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

/// The stretches of a new paragraph's text with their formats: `runs` when given, which must
/// make up `text`, or else the whole text unformatted.
fn runs_of<'a>(
    p: &'a Map<String, Value>,
    text: &'a str,
) -> Result<Vec<(&'a str, Option<FormatPatch>)>, CmdError> {
    let Some(runs) = p.get("runs").and_then(Value::as_array) else {
        return Ok(vec![(text, None)]);
    };
    let mut out = Vec::new();
    for run in runs {
        let piece = run.get("text").and_then(Value::as_str).ok_or_else(|| {
            CmdError::InvalidParams("Mỗi khúc trong 'runs' cần có 'text'.".into())
        })?;
        let patch = run.get("format").map(FormatPatch::parse).transpose()?;
        out.push((piece, patch));
    }
    let joined: String = out.iter().map(|(t, _)| *t).collect();
    if joined != text {
        return Err(CmdError::InvalidParams(
            "Các khúc trong 'runs' ghép lại phải đúng bằng 'text'.".into(),
        ));
    }
    Ok(out)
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
    if let Some(b) = p.get("page_break_before").and_then(Value::as_bool) {
        props.page_break_before = b;
    }
    for (name, slot) in [
        ("space_before", &mut props.space_before),
        ("space_after", &mut props.space_after),
    ] {
        if let Some(s) = p.get(name).and_then(Value::as_f64) {
            if !(0.0..=1584.0).contains(&s) {
                return Err(bad(&format!("Tham số '{name}' phải từ 0 đến 1584 pt.")));
            }
            *slot = Some(s as f32);
        }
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
    json!({
        "align": align, "list": list, "indent": p.indent, "line_spacing": p.line_spacing,
        "page_break_before": p.page_break_before,
        "space_before": p.space_before, "space_after": p.space_after,
    })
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
    crate::tabs::revision_changes(&before, doc)
}
