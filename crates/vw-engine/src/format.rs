//! Character format changes given as JSON: a name that is absent stays, `null` clears,
//! a value sets.

use serde_json::{Map, Value};
use vw_doc::{TextFormat, VertAlign};

use crate::CmdError;

const NAMES: &str = "bold, italic, underline, strike, size, font, color, highlight, vert, link";

/// A change to a [`TextFormat`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FormatPatch {
    bold: Option<Option<bool>>,
    italic: Option<Option<bool>>,
    underline: Option<Option<bool>>,
    strike: Option<Option<bool>>,
    size: Option<Option<f32>>,
    font: Option<Option<String>>,
    color: Option<Option<[u8; 3]>>,
    highlight: Option<Option<[u8; 3]>>,
    vert: Option<Option<VertAlign>>,
    link: Option<Option<String>>,
}

fn invalid(msg: String) -> CmdError {
    CmdError::InvalidParams(msg)
}

/// `None` when absent, `Some(None)` for null, `Some(Some(x))` for a value `read` accepts.
fn field<T>(
    obj: &Map<String, Value>,
    name: &str,
    read: impl Fn(&Value) -> Option<T>,
    expected: &str,
) -> Result<Option<Option<T>>, CmdError> {
    match obj.get(name) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(v) => read(v)
            .map(|x| Some(Some(x)))
            .ok_or_else(|| invalid(format!("Giá trị '{name}' phải là {expected} hoặc null."))),
    }
}

/// Parses `#RRGGBB`.
/// A link address the app may open: a web page or an e-mail address, nothing that runs.
pub(crate) fn valid_link(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    let scheme = ["http://", "https://", "mailto:"]
        .iter()
        .find(|p| lower.starts_with(*p));
    scheme.is_some_and(|p| s.len() > p.len())
        && s.len() <= 2048
        && !s.chars().any(|c| c.is_whitespace() || c.is_control())
}

pub(crate) fn parse_color(s: &str) -> Option<[u8; 3]> {
    let hex = s.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

impl FormatPatch {
    pub fn parse(v: &Value) -> Result<Self, CmdError> {
        let Some(obj) = v.as_object() else {
            return Err(invalid(
                "Tham số 'format' phải là một đối tượng JSON.".into(),
            ));
        };
        if let Some(bad) = obj.keys().find(|k| !NAMES.split(", ").any(|n| n == *k)) {
            return Err(invalid(format!(
                "Không có thuộc tính định dạng '{bad}'. Các thuộc tính: {NAMES}."
            )));
        }
        let flag = |name| field(obj, name, Value::as_bool, "true, false");
        let color = |name| {
            field(
                obj,
                name,
                |v| v.as_str().and_then(parse_color),
                "màu dạng \"#RRGGBB\"",
            )
        };
        Ok(FormatPatch {
            bold: flag("bold")?,
            italic: flag("italic")?,
            underline: flag("underline")?,
            strike: flag("strike")?,
            size: field(
                obj,
                "size",
                |v| {
                    v.as_f64()
                        .filter(|s| (1.0..=1638.0).contains(s))
                        .map(|s| s as f32)
                },
                "cỡ chữ từ 1 đến 1638",
            )?,
            font: field(
                obj,
                "font",
                |v| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned),
                "tên phông",
            )?,
            color: color("color")?,
            highlight: color("highlight")?,
            vert: field(
                obj,
                "vert",
                |v| match v.as_str()? {
                    "baseline" => Some(VertAlign::Baseline),
                    "super" => Some(VertAlign::Super),
                    "sub" => Some(VertAlign::Sub),
                    _ => None,
                },
                "\"baseline\", \"super\", \"sub\"",
            )?,
            link: field(
                obj,
                "link",
                |v| v.as_str().filter(|s| valid_link(s)).map(str::to_owned),
                "địa chỉ bắt đầu bằng http://, https:// hoặc mailto:",
            )?,
        })
    }

    pub fn apply(&self, f: &mut TextFormat) {
        fn set<T: Clone>(slot: &mut Option<T>, change: &Option<Option<T>>) {
            if let Some(v) = change {
                *slot = v.clone();
            }
        }
        set(&mut f.bold, &self.bold);
        set(&mut f.italic, &self.italic);
        set(&mut f.underline, &self.underline);
        set(&mut f.strike, &self.strike);
        set(&mut f.size_pt, &self.size);
        set(&mut f.font, &self.font);
        set(&mut f.color, &self.color);
        set(&mut f.highlight, &self.highlight);
        set(&mut f.vert, &self.vert);
        set(&mut f.link, &self.link);
    }
}
