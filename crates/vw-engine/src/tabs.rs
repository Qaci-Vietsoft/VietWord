//! Commands behind the Insert, Layout, References and Review tabs: page setup, header and
//! footer, tables, images, table of contents, captions, footnotes, comments and review.
//!
//! Most of them change the document's structure, which cannot be recorded as a tracked change
//! yet: agents get `unsupported` for those (AR-05). Comments are allowed to agents, under the
//! agent's name; review decisions are the person's only.

use std::sync::Arc;

use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;
use vw_doc::{
    Align, Block, BlockId, BorderLine, BorderPages, Document, FromTop, Image, NumberPlace,
    PageBorder, PageSetup, Watermark, Wrap, sniff_image,
};

use crate::commands::{Track, index, param, refuse_agents};
use crate::format::parse_color;
use crate::params::target;
use crate::{Change, CmdError, CommandInfo, Origin, ParamKind, decode_base64};

/// The target of a change to the whole document (page setup, header and footer).
pub(crate) const DOC: &str = "doc";
/// The style of a table of contents' title; its entries are `TOC1`..`TOC3`.
pub const TOC_TITLE_STYLE: &str = "TOCHeading";
const TOC_TITLE: &str = "Mục lục";
const TOC_EMPTY: &str = "Áp dụng kiểu Tiêu đề 1–3 cho các đề mục để tạo mục lục";
/// The narrowest text area a page keeps, in millimetres.
const MIN_TEXT_MM: f32 = 1.0;
const MAX_MARGIN_MM: f64 = 500.0;
const MAX_IMAGE_PT: f64 = 2000.0;
const MAX_LABEL_CHARS: usize = 30;
const MAX_ALT_CHARS: usize = 1000;

pub(crate) fn infos() -> Vec<CommandInfo> {
    use ParamKind::{Bool, Integer, Number, OptionalString, String as Str, Target};
    let info = |id, vi, en, params, batchable| CommandInfo {
        id,
        description_vi: vi,
        description_en: en,
        params,
        batchable,
    };
    vec![
        info(
            "page.setup",
            "Đặt khổ giấy (A3, A4, A5, Letter, Legal), hướng giấy (portrait, landscape) và lề trên, dưới, trái, phải (mm).",
            "Set the paper size (A3, A4, A5, Letter, Legal), orientation (portrait, landscape) and top, bottom, left, right margins (mm).",
            vec![
                param("size", Str, false),
                param("orientation", Str, false),
                param("top", Number, false),
                param("bottom", Number, false),
                param("left", Number, false),
                param("right", Number, false),
            ],
            true,
        ),
        info(
            "page.header_footer",
            "Đặt chữ đầu trang, chân trang và số trang: numbers (none, header, footer), number_align (left, center, right), number_first_page.",
            "Set the header and footer text and page numbers: numbers (none, header, footer), number_align (left, center, right), number_first_page.",
            vec![
                param("header", Str, false),
                param("footer", Str, false),
                param("numbers", Str, false),
                param("number_align", Str, false),
                param("number_first_page", Bool, false),
            ],
            true,
        ),
        info(
            "design.set",
            "Thiết kế trang cho cả tài liệu: watermark (chữ; rỗng để bỏ), watermark_layout (diagonal, horizontal), watermark_color, page_color (#RRGGBB hoặc null), border (none, single, dotted, dashed, double, triple, thick_thin, thin_thick, wave), border_color, border_width (pt), border_shadow, border_space (pt từ mép giấy, 0–31), border_pages (all, first, not_first), font và size của thân bài, heading_font (hoặc null để dùng phông thân bài) và heading_color (#RRGGBB hoặc null) của tiêu đề và đề mục.",
            "Design the pages of the whole document: watermark (text; empty to remove), watermark_layout (diagonal, horizontal), watermark_color, page_color (#RRGGBB or null), border (none, single, dotted, dashed, double, triple, thick_thin, thin_thick, wave), border_color, border_width (pt), border_shadow, border_space (pt from the paper's edge, 0–31), border_pages (all, first, not_first), body font and size, heading_font (or null for the body font) and heading_color (#RRGGBB or null) of the title and headings.",
            vec![
                param("watermark", Str, false),
                param("watermark_layout", Str, false),
                param("watermark_color", Str, false),
                param("page_color", OptionalString, false),
                param("border", Str, false),
                param("border_color", Str, false),
                param("border_width", Number, false),
                param("border_shadow", Bool, false),
                param("border_space", Number, false),
                param("border_pages", Str, false),
                param("font", OptionalString, false),
                param("size", Number, false),
                param("heading_color", OptionalString, false),
                param("heading_font", OptionalString, false),
            ],
            true,
        ),
        info(
            "table.insert",
            "Chèn bảng `rows` hàng × `cols` cột sau đoạn đích.",
            "Insert a table of `rows` × `cols` after the target paragraph.",
            vec![
                param("target", Target, true),
                param("rows", Integer, true),
                param("cols", Integer, true),
            ],
            true,
        ),
        info(
            "table.insert_row",
            "Chèn một hàng phía dưới (mặc định) hoặc phía trên ô đích.",
            "Insert a row below (default) or above the target cell.",
            vec![param("target", Target, true), param("below", Bool, false)],
            true,
        ),
        info(
            "table.insert_col",
            "Chèn một cột bên phải (mặc định) hoặc bên trái ô đích.",
            "Insert a column right (default) or left of the target cell.",
            vec![param("target", Target, true), param("right", Bool, false)],
            true,
        ),
        info(
            "table.delete_row",
            "Xóa hàng chứa ô đích; xóa hàng cuối cùng là xóa bảng.",
            "Delete the row of the target cell; deleting the last row deletes the table.",
            vec![param("target", Target, true)],
            true,
        ),
        info(
            "table.delete_col",
            "Xóa cột chứa ô đích; xóa cột cuối cùng là xóa bảng.",
            "Delete the column of the target cell; deleting the last column deletes the table.",
            vec![param("target", Target, true)],
            true,
        ),
        info(
            "table.delete",
            "Xóa bảng (đích là bảng `t:…` hoặc một ô trong bảng).",
            "Delete a table (the target is the table `t:…` or a cell in it).",
            vec![param("target", Target, true)],
            true,
        ),
        info(
            "image.insert",
            "Chèn ảnh PNG hoặc JPEG (`data` base64) vào một đoạn mới, căn giữa, sau đoạn đích; `width` (pt) giữ tỉ lệ.",
            "Insert a PNG or JPEG image (`data` in base64) in a new centred paragraph after the target; `width` (pt) keeps the aspect ratio.",
            vec![
                param("target", Target, true),
                param("data", Str, true),
                param("width", Number, false),
            ],
            true,
        ),
        info(
            "image.resize",
            "Đổi cỡ ảnh (pt): chỉ `width` hoặc chỉ `height` thì giữ tỉ lệ, cả hai thì kéo giãn.",
            "Resize a picture (pt): only `width` or only `height` keeps the aspect ratio; both stretch it.",
            vec![
                param("target", Target, true),
                param("width", Number, false),
                param("height", Number, false),
            ],
            true,
        ),
        info(
            "image.crop",
            "Cắt ảnh: phần bỏ đi ở mỗi cạnh `left`, `top`, `right`, `bottom` theo tỉ lệ 0–0,9 của cả ảnh; giữ tỉ lệ phóng nên ảnh hiện nhỏ lại.",
            "Crop a picture: the part cut away at each edge `left`, `top`, `right`, `bottom` as a fraction 0–0.9 of the whole picture; the scale is kept, so the picture shown gets smaller.",
            vec![
                param("target", Target, true),
                param("left", Number, false),
                param("top", Number, false),
                param("right", Number, false),
                param("bottom", Number, false),
            ],
            true,
        ),
        info(
            "image.set",
            "Đặt cho ảnh: `rotation` (0, 90, 180, 270 độ theo chiều kim đồng hồ), `flip_h`, `flip_v`, `alt` (văn bản thay thế), `wrap` (inline, square, top_bottom, behind, front), vị trí `x`, `y` (pt, từ mép trái vùng chữ và đầu đoạn; `from_top`: paragraph hoặc page).",
            "Set a picture's `rotation` (0, 90, 180, 270 degrees clockwise), `flip_h`, `flip_v`, `alt` (alternative text), `wrap` (inline, square, top_bottom, behind, front) and place `x`, `y` (pt, from the text's left edge and the paragraph's top; `from_top`: paragraph or page).",
            vec![
                param("target", Target, true),
                param("rotation", Integer, false),
                param("flip_h", Bool, false),
                param("flip_v", Bool, false),
                param("alt", Str, false),
                param("wrap", Str, false),
                param("x", Number, false),
                param("y", Number, false),
                param("from_top", Str, false),
            ],
            true,
        ),
        info(
            "image.reset",
            "Đặt lại ảnh như lúc chèn: bỏ cắt, xoay, lật và về cỡ gốc; giữ văn bản thay thế và kiểu bao chữ.",
            "Reset a picture as inserted: no crop, turn or flip, original size; the alternative text and wrapping stay.",
            vec![param("target", Target, true)],
            true,
        ),
        info(
            "image.delete",
            "Bỏ ảnh của đoạn; chữ của đoạn giữ nguyên.",
            "Take a paragraph's picture away; its text stays.",
            vec![param("target", Target, true)],
            true,
        ),
        info(
            "image.move",
            "Chuyển ảnh tới ngay sau đoạn `after`, thành một đoạn riêng.",
            "Move a picture to right after paragraph `after`, in a paragraph of its own.",
            vec![param("target", Target, true), param("after", Target, true)],
            true,
        ),
        info(
            "toc.insert",
            "Chèn mục lục sau đoạn đích (hoặc ngay trước nó khi `before` là true), lấy từ các đoạn kiểu Tiêu đề 1–3.",
            "Insert a table of contents after the target (or right before it when `before` is true), from the paragraphs styled Heading 1–3.",
            vec![param("target", Target, true), param("before", Bool, false)],
            true,
        ),
        info(
            "toc.update",
            "Cập nhật mục lục theo các tiêu đề hiện có.",
            "Update the table of contents from the current headings.",
            vec![],
            true,
        ),
        info(
            "caption.insert",
            "Chèn chú thích (kiểu Caption) sau đoạn đích: `label` như Hình, Bảng; số thứ tự tự đếm.",
            "Insert a caption (style Caption) after the target: `label` such as Hình or Bảng; the number is counted.",
            vec![
                param("target", Target, true),
                param("label", Str, true),
                param("text", Str, true),
            ],
            true,
        ),
        info(
            "note.insert",
            "Chèn chú thích cuối trang tại vị trí `at` của đoạn.",
            "Insert a footnote at position `at` of a paragraph.",
            vec![
                param("target", Target, true),
                param("at", Integer, true),
                param("text", Str, true),
            ],
            true,
        ),
        info(
            "note.edit",
            "Sửa nội dung chú thích cuối trang `id`.",
            "Change the text of footnote `id`.",
            vec![param("id", Integer, true), param("text", Str, true)],
            true,
        ),
        info(
            "note.delete",
            "Xóa chú thích cuối trang `id`.",
            "Delete footnote `id`.",
            vec![param("id", Integer, true)],
            true,
        ),
        info(
            "comment.add",
            "Thêm bình luận cho đoạn chữ từ vị trí `start` tới `end`, dưới tên người gửi.",
            "Add a comment on the text from position `start` to `end`, under the sender's name.",
            vec![
                param("target", Target, true),
                param("start", Integer, true),
                param("end", Integer, true),
                param("text", Str, true),
            ],
            true,
        ),
        info(
            "comment.delete",
            "Xóa bình luận `id`. Agent chỉ xóa được bình luận của chính mình.",
            "Delete comment `id`. An agent may delete its own comments only.",
            vec![param("id", Integer, true)],
            true,
        ),
        info(
            "review.accept",
            "Chấp nhận các thay đổi được theo dõi trong đoạn đích, hoặc cả tài liệu khi không có đích. Chỉ người dùng chạy được.",
            "Accept the tracked changes in the target paragraph, or in the whole document without one. The person only.",
            vec![param("target", OptionalString, false)],
            false,
        ),
        info(
            "review.reject",
            "Từ chối các thay đổi được theo dõi trong đoạn đích, hoặc cả tài liệu khi không có đích. Chỉ người dùng chạy được.",
            "Reject the tracked changes in the target paragraph, or in the whole document without one. The person only.",
            vec![param("target", OptionalString, false)],
            false,
        ),
    ]
}

struct Cx<'a> {
    doc: &'a mut Document,
    command: &'a str,
    p: &'a Map<String, Value>,
    track: Option<&'a Track>,
    origin: &'a Origin,
    user: &'a str,
}

/// Runs one of this module's commands; None when `command` is not one of them.
pub(crate) fn execute(
    doc: &mut Document,
    command: &str,
    p: &Map<String, Value>,
    track: Option<&Track>,
    origin: &Origin,
    user: &str,
) -> Option<Result<Vec<Change>, CmdError>> {
    let run: fn(&mut Cx<'_>) -> Result<Vec<Change>, CmdError> = match command {
        "page.setup" => page_setup,
        "page.header_footer" => header_footer,
        "design.set" => design_set,
        "table.insert" => table_insert,
        "table.insert_row" | "table.insert_col" | "table.delete_row" | "table.delete_col"
        | "table.delete" => table_edit,
        "image.insert" => image_insert,
        "image.resize" => image_resize,
        "image.crop" => image_crop,
        "image.set" => image_set,
        "image.reset" => image_reset,
        "image.move" => image_move,
        "image.delete" => image_delete,
        "toc.insert" => toc_insert,
        "toc.update" => toc_update,
        "caption.insert" => caption_insert,
        "note.insert" | "note.edit" | "note.delete" => note,
        "comment.add" | "comment.delete" => comment,
        "review.accept" | "review.reject" => review,
        _ => return None,
    };
    let mut cx = Cx {
        doc,
        command,
        p,
        track,
        origin,
        user,
    };
    Some(run(&mut cx))
}

fn bad(m: impl Into<String>) -> CmdError {
    CmdError::InvalidParams(m.into())
}

fn text<'a>(p: &'a Map<String, Value>, name: &str) -> &'a str {
    p.get(name).and_then(Value::as_str).unwrap_or_default()
}

fn flag(p: &Map<String, Value>, name: &str, default: bool) -> bool {
    p.get(name).and_then(Value::as_bool).unwrap_or(default)
}

/// A length in millimetres or points, shown the Vietnamese way ("109", "215,9").
fn num(x: f32) -> String {
    let r = (x * 10.0).round() / 10.0;
    format!("{r}").replace('.', ",")
}

// ---- WRD-F4.1, WRD-F4.3

/// Portrait width and height of a paper size, in millimetres.
fn paper(name: &str) -> Option<(f32, f32)> {
    Some(match name {
        "A3" => (297.0, 420.0),
        "A4" => (210.0, 297.0),
        "A5" => (148.0, 210.0),
        "Letter" => (215.9, 279.4),
        "Legal" => (215.9, 355.6),
        _ => return None,
    })
}

fn page_json(p: &PageSetup) -> Value {
    json!({
        "width": p.width_mm, "height": p.height_mm,
        "top": p.top_mm, "bottom": p.bottom_mm, "left": p.left_mm, "right": p.right_mm,
    })
}

fn page_setup(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let p = cx.p;
    let mut settings = cx.doc.settings().clone();
    let old = settings.page.clone();
    let page = &mut settings.page;
    if let Some(size) = p.get("size").and_then(Value::as_str) {
        let (w, h) = paper(size)
            .ok_or_else(|| bad("Tham số 'size' phải là A3, A4, A5, Letter hoặc Legal."))?;
        (page.width_mm, page.height_mm) = if old.landscape() { (h, w) } else { (w, h) };
    }
    if let Some(o) = p.get("orientation").and_then(Value::as_str) {
        let landscape = match o {
            "portrait" => false,
            "landscape" => true,
            _ => {
                return Err(bad(
                    "Tham số 'orientation' phải là portrait hoặc landscape.",
                ));
            }
        };
        if landscape != page.landscape() {
            std::mem::swap(&mut page.width_mm, &mut page.height_mm);
        }
    }
    for (name, slot) in [
        ("top", &mut page.top_mm),
        ("bottom", &mut page.bottom_mm),
        ("left", &mut page.left_mm),
        ("right", &mut page.right_mm),
    ] {
        if let Some(v) = p.get(name).and_then(Value::as_f64) {
            if !(0.0..=MAX_MARGIN_MM).contains(&v) {
                return Err(bad(format!("Lề '{name}' phải từ 0 đến 500 mm.")));
            }
            *slot = v as f32;
        }
    }
    if page.left_mm + page.right_mm > page.width_mm - MIN_TEXT_MM {
        return Err(bad(format!(
            "Lề trái và lề phải cộng lại ({} mm) lớn hơn bề rộng trang ({} mm). Với lề phải {} mm, lề trái lớn nhất là {} mm.",
            num(page.left_mm + page.right_mm),
            num(page.width_mm),
            num(page.right_mm),
            num((page.width_mm - page.right_mm - MIN_TEXT_MM).max(0.0)),
        )));
    }
    if page.top_mm + page.bottom_mm > page.height_mm - MIN_TEXT_MM {
        return Err(bad(format!(
            "Lề trên và lề dưới cộng lại ({} mm) lớn hơn chiều cao trang ({} mm). Với lề dưới {} mm, lề trên lớn nhất là {} mm.",
            num(page.top_mm + page.bottom_mm),
            num(page.height_mm),
            num(page.bottom_mm),
            num((page.height_mm - page.bottom_mm - MIN_TEXT_MM).max(0.0)),
        )));
    }
    if settings.page == old {
        return Ok(Vec::new());
    }
    let new = page_json(&settings.page);
    cx.doc.set_settings(settings);
    Ok(vec![Change {
        target: DOC.into(),
        property: "page".into(),
        old: page_json(&old),
        new,
    }])
}

fn header_footer(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let p = cx.p;
    let mut s = cx.doc.settings().clone();
    let old = s.clone();
    if let Some(h) = p.get("header").and_then(Value::as_str) {
        s.header = h.to_owned();
    }
    if let Some(f) = p.get("footer").and_then(Value::as_str) {
        s.footer = f.to_owned();
    }
    if let Some(n) = p.get("numbers").and_then(Value::as_str) {
        s.numbers = match n {
            "none" => NumberPlace::None,
            "header" => NumberPlace::Header,
            "footer" => NumberPlace::Footer,
            _ => return Err(bad("Tham số 'numbers' phải là none, header hoặc footer.")),
        };
    }
    if let Some(a) = p.get("number_align").and_then(Value::as_str) {
        s.number_align = match a {
            "left" => Align::Left,
            "center" => Align::Center,
            "right" => Align::Right,
            _ => {
                return Err(bad(
                    "Tham số 'number_align' phải là left, center hoặc right.",
                ));
            }
        };
    }
    s.number_first_page = flag(p, "number_first_page", s.number_first_page);
    if s == old {
        return Ok(Vec::new());
    }
    let describe = |s: &vw_doc::Settings| {
        json!({"header": s.header, "footer": s.footer, "numbers": format!("{:?}", s.numbers).to_lowercase(),
               "number_first_page": s.number_first_page})
    };
    let (o, n) = (describe(&old), describe(&s));
    cx.doc.set_settings(s);
    Ok(vec![Change {
        target: DOC.into(),
        property: "header_footer".into(),
        old: o,
        new: n,
    }])
}

// ---- WRD-F4.4 Thiết kế trang

/// The longest watermark, in characters: a few words that fit across a page.
const MAX_WATERMARK_CHARS: usize = 60;
/// The silver Word gives a text watermark.
const WATERMARK_GRAY: [u8; 3] = [0xC0, 0xC0, 0xC0];
/// Page border widths Word allows, in points.
const BORDER_WIDTHS: std::ops::RangeInclusive<f64> = 0.25..=6.0;

fn color_param(p: &Map<String, Value>, name: &str) -> Result<Option<Option<[u8; 3]>>, CmdError> {
    match p.get(name) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(v) => {
            let c = v.as_str().and_then(parse_color).ok_or_else(|| {
                bad(format!(
                    "Tham số '{name}' phải là màu dạng #RRGGBB, ví dụ #FFF2CC."
                ))
            })?;
            Ok(Some(Some(c)))
        }
    }
}

/// The page border lines by their names in `design.set`.
const LINES: [(&str, BorderLine); 8] = [
    ("single", BorderLine::Single),
    ("dotted", BorderLine::Dotted),
    ("dashed", BorderLine::Dashed),
    ("double", BorderLine::Double),
    ("triple", BorderLine::Triple),
    ("thick_thin", BorderLine::ThickThin),
    ("thin_thick", BorderLine::ThinThick),
    ("wave", BorderLine::Wave),
];

fn line_name(line: BorderLine) -> &'static str {
    LINES
        .iter()
        .find(|(_, l)| *l == line)
        .map_or("single", |(n, _)| n)
}

fn design_json(s: &vw_doc::Settings) -> Value {
    let hex = |c: [u8; 3]| format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
    let d = &s.design;
    json!({
        "watermark": d.watermark.as_ref().map(|w| json!({
            "text": w.text,
            "layout": if w.diagonal { "diagonal" } else { "horizontal" },
            "color": hex(w.color),
        })),
        "page_color": d.page_color.map(hex),
        "border": d.border.map(|b| json!({
            "line": line_name(b.line),
            "color": hex(b.color),
            "width": b.width_pt,
            "shadow": b.shadow,
            "space": b.space_pt,
            "pages": match b.pages {
                BorderPages::All => "all",
                BorderPages::FirstOnly => "first",
                BorderPages::AllButFirst => "not_first",
            },
        })),
        "font": s.base.font,
        "size": s.base.size_pt,
        "heading_color": s.base.heading_color.map(hex),
        "heading_font": s.base.heading_font,
    })
}

fn design_set(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let p = cx.p;
    let old = cx.doc.settings().clone();
    let mut s = old.clone();
    let d = &mut s.design;

    let diagonal = match p.get("watermark_layout").and_then(Value::as_str) {
        None => None,
        Some("diagonal") => Some(true),
        Some("horizontal") => Some(false),
        Some(_) => {
            return Err(bad(
                "Tham số 'watermark_layout' phải là diagonal hoặc horizontal.",
            ));
        }
    };
    let watermark_color = color_param(p, "watermark_color")?.flatten();
    if let Some(text) = p.get("watermark").and_then(Value::as_str) {
        let text: String = text.trim().nfc().collect();
        if text.chars().count() > MAX_WATERMARK_CHARS {
            return Err(bad(format!(
                "Chữ watermark dài quá {MAX_WATERMARK_CHARS} ký tự; hãy viết ngắn hơn."
            )));
        }
        d.watermark = (!text.is_empty()).then_some(Watermark {
            text,
            diagonal: true,
            color: WATERMARK_GRAY,
        });
    }
    if let Some(w) = d.watermark.as_mut() {
        if let Some(diagonal) = diagonal {
            w.diagonal = diagonal;
        }
        if let Some(c) = watermark_color {
            w.color = c;
        }
    }
    if let Some(c) = color_param(p, "page_color")? {
        d.page_color = c;
    }

    let line = match p.get("border").and_then(Value::as_str) {
        None => None,
        Some("none") => Some(None),
        Some(name) => match LINES.iter().find(|(n, _)| *n == name) {
            Some((_, line)) => Some(Some(*line)),
            None => {
                return Err(bad(
                    "Tham số 'border' phải là none, single, dotted, dashed, double, triple, thick_thin, thin_thick hoặc wave.",
                ));
            }
        },
    };
    let shadow = match p.get("border_shadow") {
        None => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(_) => return Err(bad("Tham số 'border_shadow' phải là true hoặc false.")),
    };
    let space = match p.get("border_space").and_then(Value::as_f64) {
        Some(v) if !(0.0..=31.0).contains(&v) => {
            return Err(bad("Khoảng cách viền tới mép trang phải từ 0 đến 31 pt."));
        }
        v => v.map(|v| v as f32),
    };
    if p.get("border_space").is_some_and(|v| !v.is_number()) {
        return Err(bad("Tham số 'border_space' phải là một số."));
    }
    let pages = match p.get("border_pages").and_then(Value::as_str) {
        None => None,
        Some("all") => Some(BorderPages::All),
        Some("first") => Some(BorderPages::FirstOnly),
        Some("not_first") => Some(BorderPages::AllButFirst),
        Some(_) => {
            return Err(bad(
                "Tham số 'border_pages' phải là all, first hoặc not_first.",
            ));
        }
    };
    let width = match p.get("border_width").and_then(Value::as_f64) {
        Some(w) if !BORDER_WIDTHS.contains(&w) => {
            return Err(bad("Độ dày viền trang phải từ 0,25 đến 6 pt."));
        }
        w => w.map(|w| w as f32),
    };
    let border_color = color_param(p, "border_color")?.flatten();
    match line {
        Some(None) => d.border = None,
        Some(Some(line)) => {
            let b = d.border.get_or_insert(PageBorder::default());
            b.line = line;
        }
        None => {}
    }
    if let Some(b) = d.border.as_mut() {
        if let Some(w) = width {
            b.width_pt = w;
        }
        if let Some(c) = border_color {
            b.color = c;
        }
        if let Some(on) = shadow {
            b.shadow = on;
        }
        if let Some(v) = space {
            b.space_pt = v;
        }
        if let Some(v) = pages {
            b.pages = v;
        }
    }

    for (name, font) in [
        ("font", &mut s.base.font),
        ("heading_font", &mut s.base.heading_font),
    ] {
        match p.get(name) {
            Some(Value::Null) => *font = None,
            Some(Value::String(f)) => {
                let f = f.trim();
                if f.is_empty() || f.chars().count() > 64 {
                    return Err(bad("Tên phông phải có từ 1 đến 64 ký tự."));
                }
                *font = Some(f.to_owned());
            }
            _ => {}
        }
    }
    if let Some(size) = p.get("size").and_then(Value::as_f64) {
        if !(6.0..=72.0).contains(&size) {
            return Err(bad("Cỡ chữ thân bài phải từ 6 đến 72 pt."));
        }
        s.base.size_pt = Some(size as f32);
    }
    if let Some(c) = color_param(p, "heading_color")? {
        s.base.heading_color = c;
    }

    if s == old {
        return Ok(Vec::new());
    }
    let (o, n) = (design_json(&old), design_json(&s));
    cx.doc.set_settings(s);
    Ok(vec![Change {
        target: DOC.into(),
        property: "design".into(),
        old: o,
        new: n,
    }])
}

// ---- WRD-F3.1 Bảng

fn table_insert(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let id = target(cx.p, "target")?;
    let (rows, cols) = (index(cx.p, "rows")?, index(cx.p, "cols")?);
    let t = cx.doc.insert_table_after(id, rows, cols)?;
    Ok(vec![Change {
        target: cx.doc.table_reference(t)?,
        property: "created".into(),
        old: json!(false),
        new: json!({"rows": rows, "cols": cols}),
    }])
}

fn table_edit(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let id = target(cx.p, "target")?;
    let doc = &mut *cx.doc;
    if cx.command == "table.delete" {
        let t = match doc.table(id) {
            Ok(_) => id,
            Err(_) => doc
                .cell_of(id)
                .map(|(t, ..)| t)
                .ok_or(vw_doc::DocError::NotATable(id))?,
        };
        doc.delete_table(t)?;
        return Ok(vec![deleted_table(t)]);
    }
    doc.paragraph(id)?;
    let (t, r, c) = doc
        .cell_of(id)
        .ok_or_else(|| bad("Đích phải là một đoạn trong ô bảng."))?;
    match cx.command {
        "table.insert_row" => doc.insert_row(t, r + usize::from(flag(cx.p, "below", true)))?,
        "table.insert_col" => doc.insert_col(t, c + usize::from(flag(cx.p, "right", true)))?,
        "table.delete_row" => doc.delete_row(t, r)?,
        _ => doc.delete_col(t, c)?,
    }
    Ok(vec![match doc.table(t) {
        Ok(table) => Change {
            target: doc.table_reference(t)?,
            property: "shape".into(),
            old: Value::Null,
            new: json!({"rows": table.rows().len(), "cols": table.cols()}),
        },
        Err(_) => deleted_table(t),
    }])
}

fn deleted_table(t: BlockId) -> Change {
    Change {
        target: format!("t:{t}"),
        property: "deleted".into(),
        old: json!(false),
        new: json!(true),
    }
}

// ---- WRD-F3.2 Hình ảnh

/// The width of the page's text area, in points.
fn text_width_pt(doc: &Document) -> f32 {
    let p = &doc.settings().page;
    (p.width_mm - p.left_mm - p.right_mm) * 72.0 / 25.4
}

fn width_param(p: &Map<String, Value>) -> Result<Option<f32>, CmdError> {
    size_param(p, "width")
}

fn size_param(p: &Map<String, Value>, name: &str) -> Result<Option<f32>, CmdError> {
    match p.get(name).and_then(Value::as_f64) {
        None => Ok(None),
        Some(w) if (1.0..=MAX_IMAGE_PT).contains(&w) => Ok(Some(w as f32)),
        Some(_) => Err(bad(format!("Tham số '{name}' phải từ 1 đến 2000 pt."))),
    }
}

fn image_json(i: &Image) -> Value {
    json!({
        "kind": i.kind.extension(),
        "width": i.width_pt,
        "height": i.height_pt,
        "crop": i.crop,
        "rotation": i.rotation,
        "flip_h": i.flip_h,
        "flip_v": i.flip_v,
        "alt": i.alt,
        "wrap": i.wrap.code(),
        "x": i.offset[0],
        "y": i.offset[1],
    })
}

/// The picture of a paragraph, for a command that changes it.
fn picture(cx: &Cx<'_>, id: BlockId) -> Result<Image, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    cx.doc
        .paragraph(id)?
        .image()
        .cloned()
        .ok_or_else(|| bad("Đoạn này không có ảnh."))
}

/// Puts a changed picture back, as one change.
fn replace_picture(
    cx: &mut Cx<'_>,
    id: BlockId,
    old: &Image,
    new: Image,
) -> Result<Vec<Change>, CmdError> {
    let described = image_json(&new);
    cx.doc.set_image(id, Some(new))?;
    Ok(vec![Change {
        target: cx.doc.reference(id)?,
        property: "image".into(),
        old: image_json(old),
        new: described,
    }])
}

/// The most of a picture that cropping may take from one side, or from two opposite sides.
const MAX_CROP: f32 = 0.9;

fn image_crop(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    let id = target(cx.p, "target")?;
    let old = picture(cx, id)?;
    let mut crop = old.crop;
    for (k, name) in ["left", "top", "right", "bottom"].iter().enumerate() {
        if let Some(v) = cx.p.get(*name).and_then(Value::as_f64) {
            if !(0.0..=f64::from(MAX_CROP)).contains(&v) {
                return Err(bad(format!("Tham số '{name}' phải từ 0 đến 0,9.")));
            }
            crop[k] = v as f32;
        }
    }
    if crop[0] + crop[2] > MAX_CROP || crop[1] + crop[3] > MAX_CROP {
        return Err(bad(
            "Phần cắt ở hai cạnh đối nhau phải chừa lại ít nhất một phần mười ảnh.",
        ));
    }
    // The scale stays: the whole picture's size, then the part of it left.
    let whole_w = old.width_pt / (1.0 - old.crop[0] - old.crop[2]).max(0.05);
    let whole_h = old.height_pt / (1.0 - old.crop[1] - old.crop[3]).max(0.05);
    let mut new = old.clone();
    new.crop = crop;
    new.width_pt = whole_w * (1.0 - crop[0] - crop[2]);
    new.height_pt = whole_h * (1.0 - crop[1] - crop[3]);
    replace_picture(cx, id, &old, new)
}

fn image_set(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    let id = target(cx.p, "target")?;
    let old = picture(cx, id)?;
    let mut new = old.clone();
    if let Some(r) = cx.p.get("rotation").and_then(Value::as_i64) {
        if r % 90 != 0 {
            return Err(bad("Tham số 'rotation' phải là 0, 90, 180 hoặc 270."));
        }
        new.rotation = u16::try_from(r.rem_euclid(360)).unwrap_or_default();
    }
    if let Some(f) = cx.p.get("flip_h").and_then(Value::as_bool) {
        new.flip_h = f;
    }
    if let Some(f) = cx.p.get("flip_v").and_then(Value::as_bool) {
        new.flip_v = f;
    }
    if let Some(alt) = cx.p.get("alt").and_then(Value::as_str) {
        let alt: String = alt.trim().nfc().collect();
        if alt.chars().count() > MAX_ALT_CHARS {
            return Err(bad("Văn bản thay thế dài quá 1000 ký tự."));
        }
        new.alt = alt;
    }
    if let Some(code) = cx.p.get("wrap").and_then(Value::as_str) {
        new.wrap = Wrap::from_code(code).ok_or_else(|| {
            bad("Tham số 'wrap' phải là inline, square, top_bottom, behind hoặc front.")
        })?;
    }
    for (k, name) in ["x", "y"].iter().enumerate() {
        if let Some(v) = cx.p.get(*name).and_then(Value::as_f64) {
            if !(-MAX_IMAGE_PT..=MAX_IMAGE_PT).contains(&v) {
                return Err(bad(format!("Tham số '{name}' phải từ -2000 đến 2000 pt.")));
            }
            new.offset[k] = v as f32;
        }
    }
    match cx.p.get("from_top").and_then(Value::as_str) {
        None => {}
        Some("paragraph") => new.from_top = FromTop::Paragraph,
        Some("page") => new.from_top = FromTop::Page,
        Some(_) => return Err(bad("Tham số 'from_top' phải là paragraph hoặc page.")),
    }
    replace_picture(cx, id, &old, new)
}

fn image_reset(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    let id = target(cx.p, "target")?;
    let old = picture(cx, id)?;
    let (_, w, h) = sniff_image(&old.data)
        .filter(|(_, w, h)| *w > 0 && *h > 0)
        .ok_or_else(|| bad("Không đọc được cỡ gốc của ảnh."))?;
    let width = (w as f32 * 0.75).min(text_width_pt(cx.doc));
    let mut new = Image::new(
        old.data.clone(),
        old.kind,
        width,
        width * h as f32 / w as f32,
    );
    new.alt.clone_from(&old.alt);
    new.wrap = old.wrap;
    new.offset = old.offset;
    new.from_top = old.from_top;
    replace_picture(cx, id, &old, new)
}

fn image_delete(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    let id = target(cx.p, "target")?;
    let old = picture(cx, id)?;
    cx.doc.set_image(id, None)?;
    Ok(vec![Change {
        target: cx.doc.reference(id)?,
        property: "image".into(),
        old: image_json(&old),
        new: Value::Null,
    }])
}

fn image_move(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    let id = target(cx.p, "target")?;
    let after = target(cx.p, "after")?;
    let image = picture(cx, id)?;
    cx.doc.paragraph(after)?;
    let old = json!(cx.doc.index_of(id).ok());
    let moved = if cx.doc.paragraph(id)?.text().is_empty() {
        cx.doc.move_paragraph_after(id, after)?;
        id
    } else {
        // The paragraph's text stays where it is; the picture gets a paragraph of its own.
        let new = cx.doc.insert_paragraph_after(after, "", None)?;
        cx.doc.set_image(id, None)?;
        cx.doc.set_image(new, Some(image))?;
        new
    };
    Ok(vec![Change {
        target: cx.doc.reference(moved)?,
        property: "position".into(),
        old,
        new: json!(cx.doc.index_of(moved).ok()),
    }])
}

fn image_insert(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let id = target(cx.p, "target")?;
    cx.doc.paragraph(id)?;
    let data = decode_base64(text(cx.p, "data"))
        .ok_or_else(|| bad("Tham số 'data' phải là dữ liệu ảnh dạng base64."))?;
    let (kind, w, h) = sniff_image(&data)
        .filter(|(_, w, h)| *w > 0 && *h > 0)
        .ok_or_else(|| bad("Chỉ chèn được ảnh PNG hoặc JPEG."))?;
    let width = match width_param(cx.p)? {
        Some(w) => w,
        // A pixel is 0.75 pt at 96 dpi; a large picture fits the text width.
        None => (w as f32 * 0.75).min(text_width_pt(cx.doc)),
    };
    let image = Image::new(Arc::from(data), kind, width, width * h as f32 / w as f32);
    let new = cx.doc.insert_paragraph_after(id, "", None)?;
    let mut props = cx.doc.paragraph(new)?.props().clone();
    props.align = Align::Center;
    cx.doc.set_props(new, props)?;
    let described = image_json(&image);
    cx.doc.set_image(new, Some(image))?;
    Ok(vec![Change {
        target: cx.doc.reference(new)?,
        property: "image".into(),
        old: Value::Null,
        new: described,
    }])
}

fn image_resize(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    let id = target(cx.p, "target")?;
    let old = picture(cx, id)?;
    let ratio = old.height_pt / old.width_pt.max(f32::EPSILON);
    let (width, height) = match (size_param(cx.p, "width")?, size_param(cx.p, "height")?) {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None) => (w, w * ratio),
        (None, Some(h)) => (h / ratio.max(f32::EPSILON), h),
        (None, None) => return Err(bad("Cần tham số 'width' hoặc 'height'.")),
    };
    let mut image = old.clone();
    image.width_pt = width;
    image.height_pt = height;
    replace_picture(cx, id, &old, image)
}

// ---- WRD-F2.2 Mục lục

fn is_toc_entry(style: Option<&str>) -> bool {
    style
        .and_then(|s| s.strip_prefix("TOC"))
        .is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
}

/// Adds the entries after the title: one per heading of level 1–3, or a hint when there are
/// none. Returns how many entries point at a heading.
fn fill_toc(doc: &mut Document, title: BlockId) -> Result<usize, CmdError> {
    let headings: Vec<(BlockId, u8, String)> = doc
        .paragraphs()
        .filter_map(|p| {
            let level = p.heading_level().filter(|l| *l <= 3)?;
            let text = p.text().trim();
            (!text.is_empty()).then(|| (p.id(), level, text.to_owned()))
        })
        .collect();
    if headings.is_empty() {
        doc.insert_paragraph_after(title, TOC_EMPTY, Some("TOC1"))?;
        return Ok(0);
    }
    let mut after = title;
    for (heading, level, text) in &headings {
        let entry = doc.insert_paragraph_after(after, text, Some(&format!("TOC{level}")))?;
        let mut props = doc.paragraph(entry)?.props().clone();
        props.toc = Some(*heading);
        doc.set_props(entry, props)?;
        after = entry;
    }
    Ok(headings.len())
}

fn toc_title(doc: &Document) -> Option<BlockId> {
    doc.paragraphs()
        .find(|p| p.style() == Some(TOC_TITLE_STYLE))
        .map(vw_doc::Paragraph::id)
}

fn toc_insert(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let id = target(cx.p, "target")?;
    if toc_title(cx.doc).is_some() {
        return Err(bad(
            "Tài liệu đã có mục lục; dùng lệnh toc.update để cập nhật.",
        ));
    }
    let title = if flag(cx.p, "before", false) {
        let at = cx
            .doc
            .blocks()
            .iter()
            .position(|b| matches!(b, Block::Para(p) if p.id() == id))
            .ok_or_else(|| {
                bad("Chỉ chèn được mục lục trước một đoạn trong thân bài, không trong bảng.")
            })?;
        cx.doc
            .insert_paragraph(at, TOC_TITLE, Some(TOC_TITLE_STYLE))
    } else {
        cx.doc
            .insert_paragraph_after(id, TOC_TITLE, Some(TOC_TITLE_STYLE))?
    };
    let n = fill_toc(cx.doc, title)?;
    Ok(vec![Change {
        target: cx.doc.reference(title)?,
        property: "toc".into(),
        old: Value::Null,
        new: json!({"entries": n}),
    }])
}

fn toc_update(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let title = toc_title(cx.doc)
        .ok_or_else(|| bad("Tài liệu chưa có mục lục. Hãy chèn mục lục trước."))?;
    let old: Vec<BlockId> = cx
        .doc
        .paragraphs()
        .skip_while(|p| p.id() != title)
        .skip(1)
        .take_while(|p| is_toc_entry(p.style()))
        .map(vw_doc::Paragraph::id)
        .collect();
    for id in &old {
        cx.doc.remove(*id)?;
    }
    let n = fill_toc(cx.doc, title)?;
    Ok(vec![Change {
        target: cx.doc.reference(title)?,
        property: "toc".into(),
        old: json!({"entries": old.len()}),
        new: json!({"entries": n}),
    }])
}

// ---- WRD-F2.3 Chú thích hình, bảng

fn caption_insert(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let id = target(cx.p, "target")?;
    let label = text(cx.p, "label").trim();
    if label.is_empty() || label.chars().count() > MAX_LABEL_CHARS {
        return Err(bad(
            "Nhãn chú thích (ví dụ Hình, Bảng) phải có từ 1 đến 30 ký tự.",
        ));
    }
    let new = cx
        .doc
        .insert_paragraph_after(id, text(cx.p, "text"), Some("Caption"))?;
    let mut props = cx.doc.paragraph(new)?.props().clone();
    props.caption = Some(label.to_owned());
    cx.doc.set_props(new, props)?;
    Ok(vec![Change {
        target: cx.doc.reference(new)?,
        property: "created".into(),
        old: json!(false),
        new: json!({"caption": label}),
    }])
}

// ---- WRD-F7.1 Chú thích cuối trang

fn anchor_id(p: &Map<String, Value>) -> Result<u32, CmdError> {
    p.get("id")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| bad("Tham số 'id' không hợp lệ."))
}

fn note(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    refuse_agents(cx.command, cx.origin)?;
    let doc = &mut *cx.doc;
    let (para, old, new) = match cx.command {
        "note.insert" => {
            let id = target(cx.p, "target")?;
            let n = doc.add_note(id, index(cx.p, "at")?, text(cx.p, "text"))?;
            (
                id,
                Value::Null,
                json!({"id": n, "text": text(cx.p, "text")}),
            )
        }
        "note.edit" => {
            let n = anchor_id(cx.p)?;
            let old = doc.set_note_text(n, text(cx.p, "text"))?;
            let para = note_para(doc, n)?;
            (
                para,
                json!({"id": n, "text": old}),
                json!({"id": n, "text": text(cx.p, "text")}),
            )
        }
        _ => {
            let n = anchor_id(cx.p)?;
            let gone = doc.remove_note(n)?;
            (gone.para, json!({"id": n, "text": gone.text}), Value::Null)
        }
    };
    Ok(vec![Change {
        target: doc.reference(para)?,
        property: "footnote".into(),
        old,
        new,
    }])
}

fn note_para(doc: &Document, n: u32) -> Result<BlockId, CmdError> {
    doc.notes()
        .iter()
        .find(|x| x.id == n)
        .map(|x| x.para)
        .ok_or(CmdError::Doc(vw_doc::DocError::NoSuchNote(n)))
}

// ---- WRD-F6.2 Bình luận

fn comment(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    let author = cx.track.map_or(cx.user, |t| t.author.as_str()).to_owned();
    let doc = &mut *cx.doc;
    if cx.command == "comment.add" {
        let id = target(cx.p, "target")?;
        let body = text(cx.p, "text").trim();
        if body.is_empty() {
            return Err(bad("Bình luận không được để trống."));
        }
        let (start, end) = (index(cx.p, "start")?, index(cx.p, "end")?);
        let n = doc.add_comment(id, start, end, &author, body)?;
        return Ok(vec![Change {
            target: doc.reference(id)?,
            property: "comment".into(),
            old: Value::Null,
            new: json!({"id": n, "author": author, "text": body}),
        }]);
    }
    let n = anchor_id(cx.p)?;
    if let Origin::Agent { .. } = cx.origin {
        let theirs = doc
            .comments()
            .iter()
            .any(|c| c.id == n && c.author == author);
        if !theirs {
            return Err(CmdError::UserOnly(cx.command.to_owned()));
        }
    }
    let gone = doc.remove_comment(n)?;
    Ok(vec![Change {
        target: doc
            .reference(gone.para)
            .unwrap_or_else(|_| format!("p:{}", gone.para)),
        property: "comment".into(),
        old: json!({"id": n, "author": gone.author, "text": gone.text}),
        new: Value::Null,
    }])
}

// ---- WRD-F6.1 Theo dõi thay đổi: duyệt

fn review(cx: &mut Cx<'_>) -> Result<Vec<Change>, CmdError> {
    if let Origin::Agent { .. } = cx.origin {
        return Err(CmdError::UserOnly(cx.command.to_owned()));
    }
    let ids: Vec<BlockId> = match cx.p.get("target").and_then(Value::as_str) {
        Some(_) => {
            let id = target(cx.p, "target")?;
            cx.doc.paragraph(id)?;
            vec![id]
        }
        None => cx.doc.block_ids().collect(),
    };
    let before = cx.doc.clone();
    if cx.command == "review.accept" {
        cx.doc.accept_revisions_in(&ids, |_| true);
    } else {
        cx.doc.reject_revisions_in(&ids, |_| true);
    }
    revision_changes(&before, cx.doc)
}

/// One change per paragraph whose tracked changes were decided.
pub(crate) fn revision_changes(before: &Document, doc: &Document) -> Result<Vec<Change>, CmdError> {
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
    // A rejected new paragraph is gone, with its changes.
    for old in before.paragraphs() {
        if doc.paragraph(old.id()).is_err() {
            changes.push(Change {
                target: before.reference(old.id())?,
                property: "deleted".into(),
                old: json!(false),
                new: json!(true),
            });
        }
    }
    Ok(changes)
}
