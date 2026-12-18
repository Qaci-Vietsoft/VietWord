//! Checking parameters against a command's schema, with Vietnamese messages.

use serde_json::{Map, Value};
use vw_doc::BlockId;

use crate::{CmdError, ParamKind, ParamSpec};

/// Checks `params` against `spec`: an object, no unknown names (with a "did you mean"),
/// required ones present, each of the right type.
pub(crate) fn check<'a>(
    params: &'a Value,
    spec: &[ParamSpec],
) -> Result<&'a Map<String, Value>, CmdError> {
    let Some(obj) = params.as_object() else {
        return Err(CmdError::InvalidParams(
            "Tham số phải là một đối tượng JSON.".into(),
        ));
    };
    for name in obj.keys() {
        if !spec.iter().any(|p| p.name == name) {
            let mut msg = format!("Không có tham số '{name}'.");
            if let Some(near) = nearest(name, spec) {
                msg.push_str(&format!(" Có phải '{near}'?"));
            }
            return Err(CmdError::InvalidParams(msg));
        }
    }
    for p in spec {
        match obj.get(p.name) {
            None if p.required => {
                return Err(CmdError::InvalidParams(format!(
                    "Thiếu tham số '{}'.",
                    p.name
                )));
            }
            None => {}
            Some(v) if !fits(v, p.kind) => {
                return Err(CmdError::InvalidParams(format!(
                    "Tham số '{}' phải là {}.",
                    p.name,
                    kind_vi(p.kind)
                )));
            }
            Some(_) => {}
        }
    }
    Ok(obj)
}

pub(crate) fn target(obj: &Map<String, Value>, name: &str) -> Result<BlockId, CmdError> {
    let s = obj.get(name).and_then(Value::as_str).unwrap_or_default();
    Ok(BlockId::parse_reference(s)?)
}

fn fits(v: &Value, kind: ParamKind) -> bool {
    match kind {
        ParamKind::Target | ParamKind::String => v.is_string(),
        ParamKind::OptionalString => v.is_string() || v.is_null(),
        ParamKind::Integer => v.is_u64(),
        ParamKind::Bool => v.is_boolean(),
        ParamKind::Number => v.is_number(),
        ParamKind::Object => v.is_object(),
        ParamKind::Array => v.is_array(),
    }
}

fn kind_vi(kind: ParamKind) -> &'static str {
    match kind {
        ParamKind::Target => "mã đối tượng dạng chuỗi, ví dụ \"p:3F2A10B7\"",
        ParamKind::String => "chuỗi",
        ParamKind::OptionalString => "chuỗi hoặc null",
        ParamKind::Integer => "số nguyên không âm",
        ParamKind::Bool => "true hoặc false",
        ParamKind::Number => "số",
        ParamKind::Object => "đối tượng JSON",
        ParamKind::Array => "mảng JSON",
    }
}

/// The parameter name closest to `name`, if it is at most 2 edits away.
fn nearest(name: &str, spec: &[ParamSpec]) -> Option<&'static str> {
    spec.iter()
        .map(|p| (edit_distance(name, p.name), p.name))
        .filter(|(d, _)| *d <= 2)
        .min_by_key(|(d, _)| *d)
        .map(|(_, n)| n)
}

/// Levenshtein distance, counting a swap of neighbours as one edit ("styel" → "style").
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}
