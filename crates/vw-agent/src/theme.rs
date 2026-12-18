//! Formatting by theme (WRD-F12.6): the assistant answers a request to format or decorate with a
//! theme, a small set of choices (fonts, colours, page colour, border, an ornament for the
//! title), and VietWord turns it into engine commands.
//!
//! The model only proposes. What it proposes is read with care: fonts must be ones VietWord
//! lists, ornaments ones it can draw, and colours are made readable before anything goes in.

use std::fmt::Write as _;
use std::ops::Range;

use serde_json::{Map, Value, json};
use vw_doc::{Align, Document, Paragraph};
use vw_engine::Call;

use crate::assist::AssistError;

/// Fonts a theme can use: they have every Vietnamese letter.
pub const FONTS: [&str; 12] = [
    "Times New Roman",
    "Arial",
    "Calibri",
    "Cambria",
    "Tahoma",
    "Verdana",
    "Segoe UI",
    "Be Vietnam Pro",
    "Palatino Linotype",
    "Constantia",
    "Candara",
    "Corbel",
];

/// Characters a theme can put either side of the title: the system's emoji and symbol fonts
/// draw them.
pub const ORNAMENTS: &str =
    "❄★☆✦✧❦✿❀❁✽♥❤☀☘♪♫🎄🎁🔔🌸🌼🍀🎉🎓📚🏮🌙⭐🌟🎅☃⛄🍂🌺🌷💐🌻🦋🐉🎊🎈🕯✨❅❆✻✼❋";

/// The font used in place of one VietWord does not list.
const DEFAULT_FONT: &str = "Times New Roman";
/// Page border lines, by their names in `design.set`.
const LINES: [&str; 8] = [
    "single",
    "dotted",
    "dashed",
    "double",
    "triple",
    "thick_thin",
    "thin_thick",
    "wave",
];
/// What opens the block a theme is written in.
const FENCE: &str = "```dinh-dang";
/// The keys of a theme, besides its name.
const KEYS: [&str; 8] = [
    "body_font",
    "heading_font",
    "body_size",
    "heading_color",
    "title_color",
    "page_color",
    "border",
    "ornament",
];
const WHITE: [u8; 3] = [0xFF; 3];
const BLACK: [u8; 3] = [0; 3];
/// The least contrast of the title and headings with the page (WCAG AA for text).
const TEXT_CONTRAST: f64 = 4.5;
/// The least contrast of the border with the page.
const BORDER_CONTRAST: f64 = 3.0;
/// The least luminance of a page colour, so that black text stays easy to read.
const LIGHT_PAGE: f64 = 0.8;

/// A page border as a theme has it.
#[derive(Debug, Clone, PartialEq)]
pub struct Border {
    /// A line name of `design.set`: single, double, wave…
    pub line: String,
    pub color: [u8; 3],
    pub width_pt: f32,
    pub shadow: bool,
}

/// What a theme changes; `None` leaves a thing as it is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Theme {
    pub name: String,
    pub body_font: Option<String>,
    pub heading_font: Option<String>,
    pub body_size: Option<f32>,
    pub heading_color: Option<[u8; 3]>,
    pub title_color: Option<[u8; 3]>,
    /// `Some(None)`: a white page.
    pub page_color: Option<Option<[u8; 3]>>,
    /// `Some(None)`: no border.
    pub border: Option<Option<Border>>,
    /// `Some(None)`: no ornament around the title.
    pub ornament: Option<Option<char>>,
}

/// Where the theme block is in an answer: all of it, and what is inside.
fn block(answer: &str) -> Option<(Range<usize>, &str)> {
    let start = answer.find(FENCE)?;
    let inside = answer[start..]
        .find('\n')
        .map_or(answer.len(), |n| start + n + 1);
    match answer[inside..].find("```") {
        Some(n) => Some((start..inside + n + 3, &answer[inside..inside + n])),
        // Still coming, or cut short.
        None => Some((start..answer.len(), &answer[inside..])),
    }
}

/// The theme in an answer: `None` when the answer has none, an error when its theme block
/// cannot be read.
pub fn read(answer: &str) -> Option<Result<Theme, AssistError>> {
    let (_, inside) = block(answer)?;
    Some(parse(inside).ok_or(AssistError::NoTheme))
}

/// The answer without its theme block: what the model says about it.
pub fn prose(answer: &str) -> String {
    match block(answer) {
        Some((range, _)) => {
            let mut out = answer[..range.start].trim_end().to_owned();
            let rest = answer[range.end..].trim();
            if !rest.is_empty() {
                out.push('\n');
                out.push_str(rest);
            }
            out.trim().to_owned()
        }
        None => answer.trim().to_owned(),
    }
}

/// What of an answer goes into the document: the answer without its theme block, or nothing
/// when that is only a line about the theme.
pub fn body(answer: &str) -> Option<String> {
    let prose = prose(answer);
    let lines = prose.lines().filter(|l| !l.trim().is_empty()).count();
    let content = if block(answer).is_some() {
        lines >= 2 || prose.trim_start().starts_with('#')
    } else {
        lines >= 1
    };
    content.then_some(prose)
}

fn parse(inside: &str) -> Option<Theme> {
    let v: Value = serde_json::from_str(inside.trim()).ok()?;
    let o = v.as_object()?;
    if !KEYS.iter().any(|k| o.contains_key(*k)) {
        return None;
    }
    let name = o
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.chars().count() <= 40)
        .unwrap_or("Bộ định dạng");
    let font = |key: &str| o.get(key).and_then(Value::as_str).map(font_named);
    let heading_color = color_of(o, "heading_color");
    Some(Theme {
        name: name.to_owned(),
        body_font: font("body_font"),
        heading_font: font("heading_font"),
        body_size: o
            .get("body_size")
            .and_then(Value::as_f64)
            .map(|s| ((s.clamp(10.0, 16.0) * 2.0).round() / 2.0) as f32),
        heading_color,
        title_color: color_of(o, "title_color"),
        page_color: match o.get("page_color") {
            None => None,
            Some(Value::Null) => Some(None),
            Some(v) => v
                .as_str()
                .and_then(color)
                .map(|c| (c != WHITE).then_some(c)),
        },
        border: o
            .get("border")
            .map(|b| border_of(b, heading_color.unwrap_or(BLACK))),
        ornament: o.get("ornament").map(|v| v.as_str().and_then(ornament_of)),
    })
}

/// A font VietWord lists, by its name in any case; the default font for any other.
fn font_named(name: &str) -> String {
    let name = name.trim();
    FONTS
        .iter()
        .find(|f| f.eq_ignore_ascii_case(name))
        .unwrap_or(&DEFAULT_FONT)
        .to_string()
}

fn color(s: &str) -> Option<[u8; 3]> {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

fn color_of(o: &Map<String, Value>, key: &str) -> Option<[u8; 3]> {
    o.get(key).and_then(Value::as_str).and_then(color)
}

fn border_of(v: &Value, ink: [u8; 3]) -> Option<Border> {
    let o = v.as_object()?;
    let style = o.get("style").and_then(Value::as_str).unwrap_or("single");
    if style == "none" {
        return None;
    }
    let line = LINES.iter().find(|l| **l == style).unwrap_or(&"single");
    Some(Border {
        line: (*line).to_owned(),
        color: color_of(o, "color").unwrap_or(ink),
        width_pt: o
            .get("width")
            .and_then(Value::as_f64)
            .map_or(1.5, |w| w.clamp(0.25, 6.0) as f32),
        shadow: o.get("shadow").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// One ornament VietWord can draw; a presentation selector after it does not count.
fn ornament_of(s: &str) -> Option<char> {
    let mut chars = s
        .trim()
        .chars()
        .filter(|c| !matches!(c, '\u{FE0E}' | '\u{FE0F}'));
    match (chars.next(), chars.next()) {
        (Some(c), None) if ORNAMENTS.contains(c) => Some(c),
        _ => None,
    }
}

// ---- readable colours

fn luminance(c: [u8; 3]) -> f64 {
    let linear = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2])
}

/// The contrast ratio of two colours, from 1 to 21 (WCAG 2).
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `c` moved a step of `k` (0 to 1) towards `to`.
fn mix(c: [u8; 3], to: [u8; 3], k: f64) -> [u8; 3] {
    let one = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * k).round() as u8;
    [one(c[0], to[0]), one(c[1], to[1]), one(c[2], to[2])]
}

/// A page colour light enough for black text.
fn lighten(mut c: [u8; 3]) -> [u8; 3] {
    for _ in 0..40 {
        if luminance(c) >= LIGHT_PAGE {
            break;
        }
        c = mix(c, WHITE, 0.1);
    }
    c
}

/// A colour dark enough to read on `page`.
fn darken(mut c: [u8; 3], page: [u8; 3], least: f64) -> [u8; 3] {
    for _ in 0..40 {
        if contrast(c, page) >= least {
            break;
        }
        c = mix(c, BLACK, 0.1);
    }
    c
}

impl Theme {
    /// The theme as it will go into `doc`: a light page, and colours readable on it.
    pub fn fitted(&self, doc: &Document) -> Theme {
        let mut t = self.clone();
        if let Some(Some(c)) = t.page_color {
            t.page_color = Some(Some(lighten(c)));
        }
        let page = match t.page_color {
            Some(c) => c.unwrap_or(WHITE),
            None => doc.settings().design.page_color.unwrap_or(WHITE),
        };
        t.heading_color = t.heading_color.map(|c| darken(c, page, TEXT_CONTRAST));
        t.title_color = t.title_color.map(|c| darken(c, page, TEXT_CONTRAST));
        if let Some(Some(b)) = &mut t.border {
            b.color = darken(b.color, page, BORDER_CONTRAST);
        }
        t
    }

    /// Whether the theme changes how the title looks.
    fn touches_title(&self) -> bool {
        self.ornament.is_some() || self.title_color.is_some() || self.heading_color.is_some()
    }
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn call(command: &str, params: Value) -> Call {
    Call {
        command: command.to_owned(),
        params,
    }
}

/// The document's title: the first paragraph in the style Title, or else a first line that is a
/// Heading 1 or centred. Paragraphs in tables are not titles.
fn title(doc: &Document) -> Option<&Paragraph> {
    let outside = |p: &&Paragraph| doc.cell_of(p.id()).is_none();
    if let Some(p) = doc
        .paragraphs()
        .filter(outside)
        .find(|p| p.style() == Some("Title"))
    {
        return Some(p);
    }
    let first = doc
        .paragraphs()
        .filter(outside)
        .find(|p| !p.text().trim().is_empty())?;
    (first.style() == Some("Heading1") || first.props().align == Align::Center).then_some(first)
}

/// How many bytes an ornament takes at the start (`at_end` false) or end of `text`, with the
/// space that parts it from the title.
fn ornament_len(text: &str, at_end: bool) -> usize {
    let is_ornament = |s: &str| {
        let mut chars = s.chars().filter(|c| !matches!(c, '\u{FE0E}' | '\u{FE0F}'));
        matches!((chars.next(), chars.next()), (Some(c), None) if ORNAMENTS.contains(c))
    };
    if at_end {
        text.rfind(' ')
            .filter(|i| *i > 0 && is_ornament(&text[i + 1..]))
            .map_or(0, |i| text.len() - i)
    } else {
        text.find(' ')
            .filter(|i| *i < text.len() - 1 && is_ornament(&text[..*i]))
            .map_or(0, |i| i + 1)
    }
}

/// The commands that put a theme into a document, in order, for one batch.
pub fn calls(doc: &Document, theme: &Theme) -> Result<Vec<Call>, AssistError> {
    let t = theme.fitted(doc);
    let mut calls = Vec::new();
    let mut design = Map::new();
    let mut set = |key: &str, v: Value| {
        design.insert(key.to_owned(), v);
    };
    if let Some(f) = &t.body_font {
        set("font", json!(f));
    }
    if let Some(f) = &t.heading_font {
        set("heading_font", json!(f));
    }
    if let Some(s) = t.body_size {
        set("size", json!(s));
    }
    if let Some(c) = t.heading_color {
        set("heading_color", json!(hex(c)));
    }
    if let Some(c) = t.page_color {
        set("page_color", json!(c.map(hex)));
    }
    match &t.border {
        Some(Some(b)) => {
            set("border", json!(b.line));
            set("border_color", json!(hex(b.color)));
            set("border_width", json!(b.width_pt));
            set("border_shadow", json!(b.shadow));
        }
        Some(None) => set("border", json!("none")),
        None => {}
    }
    if !design.is_empty() {
        calls.push(call("design.set", Value::Object(design)));
    }

    let Some(p) = title(doc).filter(|_| t.touches_title()) else {
        return Ok(calls);
    };
    let target = format!("p:{}", p.id());
    let text = p.text();
    let mut len = text.len();
    if let Some(ornament) = t.ornament {
        // A theme's ornament is the same either side; one emoji at an end is the title's own.
        let end = ornament_len(text, true);
        let start = ornament_len(&text[..len - end], false);
        let paired = end > 0 && start > 0 && text[..start].trim() == text[len - end..].trim();
        if paired {
            calls.push(call(
                "text.delete",
                json!({"target": target, "start": len - end, "end": len}),
            ));
            calls.push(call(
                "text.delete",
                json!({"target": target, "start": 0, "end": start}),
            ));
            len -= end + start;
        }
        if let Some(c) = ornament.filter(|_| len > 0) {
            // The title's own emoji like the ornament counts as the ornament on its side.
            let from = if paired { start } else { 0 };
            let left = &text[from..from + len];
            let has = |at_end: bool| {
                let n = ornament_len(left, at_end);
                let part = if at_end {
                    &left[left.len() - n..]
                } else {
                    &left[..n]
                };
                n > 0 && part.trim().trim_end_matches(['\u{FE0E}', '\u{FE0F}']) == c.to_string()
            };
            let (before, after) = (format!("{c} "), format!(" {c}"));
            let (at_end, at_start) = (has(true), has(false));
            if !at_end {
                calls.push(call(
                    "text.insert",
                    json!({"target": target, "at": len, "text": after}),
                ));
                len += after.len();
            }
            if !at_start {
                calls.push(call(
                    "text.insert",
                    json!({"target": target, "at": 0, "text": before}),
                ));
                len += before.len();
            }
        }
    }
    if len > 0 && (t.title_color.is_some() || t.heading_color.is_some()) {
        calls.push(call(
            "text.format",
            json!({"target": target, "start": 0, "end": len,
                   "format": {"color": t.title_color.map(hex)}}),
        ));
    }
    if matches!(t.ornament, Some(Some(_))) || t.title_color.is_some() {
        calls.push(call(
            "para.set_props",
            json!({"target": target, "align": "center"}),
        ));
    }
    Ok(calls)
}

/// What the model is told about answering with a theme, with the document's design now.
pub(crate) fn guide(doc: &Document) -> String {
    let mut g = String::from(
        "Khi người dùng nhờ định dạng, trang trí, làm đẹp, đổi phông chữ, màu sắc, viền trang hay chủ đề của tài liệu, đừng viết lại nội dung. Hãy trả về một bộ định dạng; VietWord cho người dùng xem trước rồi áp dụng. Có thể viết một câu ngắn giới thiệu bộ định dạng, rồi đúng một khối:\n\
```dinh-dang\n\
{\"name\": \"Tên bộ\", \"body_font\": \"…\", \"heading_font\": \"…\", \"body_size\": 13, \"heading_color\": \"#RRGGBB\", \"title_color\": \"#RRGGBB\", \"page_color\": \"#RRGGBB\", \"border\": {\"style\": \"double\", \"color\": \"#RRGGBB\", \"width\": 1.5, \"shadow\": false}, \"ornament\": \"❄\"}\n\
```\n\
- Chỉ ghi những mục cần đổi theo yêu cầu. Khi được nhờ định dạng cả tài liệu theo một chủ đề, ghi đủ mọi mục.\n\
- Chọn có gu: bảng màu hợp chủ đề, hài hòa, không chói. Màu trang thật nhạt, gần trắng (\"page_color\": null là trang trắng). Màu tiêu đề và đề mục đậm, đọc rõ trên màu trang; title_color có thể là màu nhấn thứ hai.\n\
- Phông chỉ chọn trong: ",
    );
    g.push_str(&FONTS.join(", "));
    g.push_str(
        ". Phông đề mục khác phông thân bài nhưng hợp nhau. body_size từ 11 đến 14.\n\
- border.style là một trong: single, dotted, dashed, double, triple, thick_thin, thin_thick, wave; width từ 0.5 đến 3; \"border\": \"none\" để bỏ viền.\n\
- ornament là một ký tự đặt hai bên dòng tiêu đề, chỉ chọn trong: ",
    );
    g.push_str(ORNAMENTS);
    g.push_str(
        "; null để bỏ.\n\
- Văn bản hành chính, luận văn, báo cáo nghiêm túc: trang trắng, không hoa văn, màu đề mục trầm.\n\
Định dạng hiện tại của tài liệu: ",
    );
    let s = doc.settings();
    let font = |f: &Option<String>| f.clone().unwrap_or_else(|| DEFAULT_FONT.to_owned());
    let _ = write!(
        g,
        "phông thân bài {} cỡ {}, phông đề mục {}, màu đề mục {}, màu trang {}, viền trang {}.",
        font(&s.base.font),
        s.base.size_pt.unwrap_or(13.0),
        s.base
            .heading_font
            .clone()
            .unwrap_or_else(|| "như thân bài".to_owned()),
        s.base.heading_color.map_or_else(|| "đen".to_owned(), hex),
        s.design.page_color.map_or_else(|| "trắng".to_owned(), hex),
        if s.design.border.is_some() {
            "có"
        } else {
            "không có"
        },
    );
    g.push_str(LAYOUT);
    g
}

/// How the model lays out what it writes (WRD-F12.6); VietWord reads these marks into styles and
/// character formats.
const LAYOUT: &str = "\n\nKhi soạn nội dung (thư, thiệp, thông báo, lời mời, báo cáo…), luôn trình bày sẵn, đừng trả chữ trơn. VietWord đọc các dấu sau thành định dạng thật:\n\
- \"# \" đầu dòng: tiêu đề của tài liệu; \"## \" đề mục; \"### \" đề mục nhỏ; \"- \" một ý trong danh sách.\n\
- **chữ đậm**, *chữ nghiêng*, [chữ màu]{color=#RRGGBB}.\n\
- {.center} hoặc {.right} ở cuối dòng để canh giữa hoặc canh phải dòng đó.\n\
- Thư, thiệp mừng: dòng tiêu đề \"# \"; lời chào in đậm, tên người nhận tô màu nhấn; tô đậm hoặc nghiêng vài cụm quan trọng; lời chúc chính canh giữa; ký tên canh phải; điểm xuyết vài emoji hợp dịp (🎄🎁⭐🌸🧧…) ở tiêu đề và lời chúc, đừng lạm dụng.\n\
- Nội dung cho một dịp hay chủ đề (Giáng sinh, Tết, sinh nhật, khai trương…) thì sau nội dung thêm đúng một khối dinh-dang hợp với nó, màu nhấn trong nội dung cùng bảng màu với khối.\n\
- Khi chỉ được nhờ định dạng tài liệu có sẵn, chỉ viết một câu giới thiệu rồi khối dinh-dang.\n\
Ví dụ cách trình bày một tấm thiệp:\n\
# Thiệp mừng năm mới 🌸\n\
**Kính gửi** [Quý đối tác]{color=#C62828},\n\
Năm qua, sự đồng hành của Quý đối tác là *món quà quý giá nhất* với chúng tôi.\n\
**Chúc Quý đối tác năm mới an khang, thịnh vượng!** 🧧 {.center}\n\
Trân trọng, {.right}\n\
**Công ty Hoa Mai** {.right}";
