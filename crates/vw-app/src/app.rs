//! The VietWord window: command tabs, the ribbon of the open tab, the page, the status bar,
//! find and replace, and the save prompt. Buttons and shortcuts produce [`Action`]s; every
//! edit an action makes goes through the [`Editor`] and so through engine commands.

mod ai;
mod ai_accounts;
mod ai_settings;
mod mailings;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Id, Key, KeyboardShortcut, Margin,
    Modifiers, Rect, Response, RichText, Sense, Stroke, Ui, Vec2, ViewportCommand, vec2,
};
use serde_json::json;
use vs_ai_client::{Ai, KeyStore, OsKeys, Policy, Provider};
use vs_text_vi::Marks;
use vw_doc::{
    Align as ParaAlign, BlockId, BorderLine, BorderPages, Image, ListKind, NumberPlace, PageBorder,
    TextFormat, VertAlign, Wrap,
};
use vw_docx::{BUILTIN_STYLES, DEFAULT_FONT};
use vw_engine::{Origin, Session};

use crate::agents::Agents;
use crate::assistant::{Assistant, Wake};
use crate::editor::{Editor, FONT_SIZES, Pos, blank_document, headings, word_count, word_stats};
use crate::icons::{self, Icon};
use crate::page::PageView;
use crate::theme::{self, Fonts};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    File,
    Home,
    Insert,
    Design,
    Layout,
    References,
    Mailings,
    Review,
    View,
    /// The picked picture's own tab, there only while a picture is picked.
    Picture,
}

impl Tab {
    const ALL: [Tab; 9] = [
        Tab::File,
        Tab::Home,
        Tab::Insert,
        Tab::Design,
        Tab::Layout,
        Tab::References,
        Tab::Mailings,
        Tab::Review,
        Tab::View,
    ];

    fn label(self) -> &'static str {
        match self {
            Tab::File => "Tệp",
            Tab::Home => "Trang chủ",
            Tab::Insert => "Chèn",
            Tab::Design => "Thiết kế",
            Tab::Layout => "Bố cục",
            Tab::References => "Tham chiếu",
            Tab::Mailings => "Gửi thư",
            Tab::Review => "Xem lại",
            Tab::View => "Xem",
            Tab::Picture => "Định dạng ảnh",
        }
    }
}

/// Something a button, menu or shortcut asks for.
#[derive(Debug, Clone, PartialEq)]
enum Action {
    New,
    Open,
    Save,
    SaveAs,
    Exit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Find,
    Replace,
    Toggle(&'static str),
    Vert(VertAlign),
    Grow,
    Shrink,
    ClearFormat,
    FormatPainter,
    Font(String),
    Size(f32),
    Color(Option<[u8; 3]>),
    Highlight(Option<[u8; 3]>),
    List(ListKind),
    Indent(i8),
    Align(ParaAlign),
    Spacing(f32),
    Style(Option<&'static str>),
    ZoomIn,
    ZoomOut,
    Zoom100,
    ZoomOnePage,
    ZoomPageWidth,
    NotYet(&'static str),
    // Insert
    PageBreak,
    Table(usize, usize),
    TableOp(&'static str, Option<(&'static str, bool)>),
    Picture,
    ImageWidth(f32),
    Link,
    RemoveLink,
    /// Opens a link's address in the browser or mail app.
    OpenLink(String),
    /// Selects the link at the caret and asks for its new address.
    EditLink,
    CopyLink(String),
    Type(String),
    HeaderFooter,
    Numbers(NumberPlace, ParaAlign),
    // Layout
    Margins([f32; 4]),
    Page(serde_json::Value),
    /// The Design tab: watermark, page colour and border, theme (`design.set`).
    Design(serde_json::Value),
    /// Asks for a watermark of one's own.
    Watermark,
    /// Asks for a page border of one's own.
    PageBorder,
    /// Asks for a page colour of one's own.
    PageColor,
    ParaSpacing(Option<f32>, Option<f32>),
    // References
    Toc,
    Footnote,
    Caption,
    // Review
    WordCount,
    Tracking,
    Review(bool, bool),
    Comment,
    DeleteComment,
    DeleteCommentId(u32),
    GoTo(BlockId, usize),
    /// Goes to a paragraph and selects it.
    Select(BlockId),
    // View
    Nav,
    Comments,
    ShowMarks,
    Ai(ai::Act),
    /// The "Gửi thư" tab.
    Mail(mailings::MailAct),
    /// Something done to the picked picture.
    Pic(PicAct),
}

/// What the picture tab, its menu and its keys do to the picked picture.
#[derive(Debug, Clone, Copy, PartialEq)]
enum PicAct {
    /// Turn by a quarter: clockwise when positive.
    Turn(i16),
    FlipH,
    FlipV,
    Wrap(Wrap),
    /// Starts or ends cropping with the mouse.
    Crop,
    /// Asks for the words read out in place of the picture.
    Alt,
    Reset,
    Delete,
    /// A new width or height in points, the other following the shape when `keep`.
    Size(Option<f32>, Option<f32>),
    Align(ParaAlign),
}

/// The ways text goes around a picture, as the picture tab names them.
const WRAPS: [(Wrap, &str); 5] = [
    (Wrap::Inline, "Cùng dòng với chữ"),
    (Wrap::Square, "Vuông"),
    (Wrap::TopBottom, "Trên và dưới"),
    (Wrap::Behind, "Sau chữ"),
    (Wrap::Front, "Trước chữ"),
];

/// A dialog the ribbon opened.
#[derive(Debug, Clone, PartialEq)]
enum Dialog {
    Table {
        rows: usize,
        cols: usize,
    },
    Link {
        url: String,
        text: String,
    },
    HeaderFooter {
        header: String,
        footer: String,
        numbers: NumberPlace,
        align: ParaAlign,
        first: bool,
    },
    Margins([f32; 4]),
    Note(String),
    Comment(String),
    Caption {
        label: String,
        text: String,
    },
    WordCount,
    /// The picked picture's alternative text.
    Alt(String),
    /// A watermark of one's own words.
    Watermark {
        text: String,
        diagonal: bool,
    },
    /// A page border of one's own, with a preview.
    PageBorder(PageBorder),
    /// A page colour of one's own: as `#RRGGBB` and as picked.
    PageColor(String, [u8; 3]),
}

/// The colours a page border is offered in.
const BORDER_COLORS: [(&str, [u8; 3]); 8] = [
    ("Đen", [0, 0, 0]),
    ("Xanh đậm", [0x1F, 0x38, 0x64]),
    ("Xanh dương", [0x2F, 0x54, 0x96]),
    ("Đỏ sẫm", [0xC0, 0x00, 0x00]),
    ("Xanh lá", [0x38, 0x76, 0x1D]),
    ("Cam", [0xC5, 0x5A, 0x11]),
    ("Tím", [0x70, 0x30, 0xA0]),
    ("Xám", [0x7F, 0x7F, 0x7F]),
];

/// The widths a page border is offered in, in points, and how they are written.
const BORDER_WIDTHS: [(f32, &str); 8] = [
    (0.5, "0,5 pt"),
    (0.75, "0,75 pt"),
    (1.0, "1 pt"),
    (1.5, "1,5 pt"),
    (2.25, "2,25 pt"),
    (3.0, "3 pt"),
    (4.5, "4,5 pt"),
    (6.0, "6 pt"),
];

/// How far in from the edge of the paper a page border is offered, in points.
const BORDER_SPACES: [(f32, &str); 4] = [
    (12.0, "12 pt"),
    (18.0, "18 pt"),
    (24.0, "24 pt"),
    (31.0, "31 pt"),
];

fn line_label(line: BorderLine) -> &'static str {
    match line {
        BorderLine::Single => "Nét liền",
        BorderLine::Dotted => "Chấm",
        BorderLine::Dashed => "Gạch",
        BorderLine::Double => "Đôi",
        BorderLine::Triple => "Ba nét",
        BorderLine::ThickThin => "Dày – mỏng",
        BorderLine::ThinThick => "Mỏng – dày",
        BorderLine::Wave => "Lượn sóng",
    }
}

/// `#RRGGBB` (the `#` may be left out) as a colour.
fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let t = text.trim().trim_start_matches('#');
    if t.len() != 6 || !t.is_ascii() {
        return None;
    }
    let byte = |k: usize| u8::from_str_radix(&t[k..k + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// The page border lines by their names in `design.set`.
const BORDER_LINE_NAMES: [(BorderLine, &str); 8] = [
    (BorderLine::Single, "single"),
    (BorderLine::Dotted, "dotted"),
    (BorderLine::Dashed, "dashed"),
    (BorderLine::Double, "double"),
    (BorderLine::Triple, "triple"),
    (BorderLine::ThickThin, "thick_thin"),
    (BorderLine::ThinThick, "thin_thick"),
    (BorderLine::Wave, "wave"),
];

/// The choices of a page border on the left, the pages as they will look on the right.
fn page_border_form(ui: &mut Ui, b: &mut PageBorder, paper: Color32) {
    let caption = |ui: &mut Ui, t: &str| {
        ui.label(RichText::new(t).strong().size(12.5));
    };
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(400.0, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_max_width(400.0);
                caption(ui, "Kiểu nét");
                egui::Grid::new("border-lines")
                    .num_columns(2)
                    .spacing(vec2(10.0, 4.0))
                    .show(ui, |ui| {
                        for (k, line) in BorderLine::ALL.into_iter().enumerate() {
                            ui.horizontal(|ui| {
                                let sample = PageBorder {
                                    line,
                                    shadow: false,
                                    width_pt: b.width_pt.min(3.0),
                                    space_pt: 0.0,
                                    ..*b
                                };
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(44.0, 14.0), Sense::hover());
                                // Only the top edge of a frame, as a sample of the line.
                                let p = ui.painter_at(r);
                                let frame = Rect::from_min_size(
                                    r.min + vec2(0.0, 3.0),
                                    vec2(r.width(), 40.0),
                                );
                                crate::page::paint_border(&p, &sample, frame, 1.0);
                                if ui
                                    .selectable_label(b.line == line, line_label(line))
                                    .clicked()
                                {
                                    b.line = line;
                                }
                            });
                            if k % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                ui.add_space(4.0);
                caption(ui, "Màu");
                ui.horizontal_wrapped(|ui| {
                    for (name, c) in BORDER_COLORS {
                        if color_chip(ui, c, name, b.color == c).clicked() {
                            b.color = c;
                        }
                    }
                    ui.add_space(6.0);
                    ui.label(RichText::new("Màu khác").size(12.5));
                    ui.color_edit_button_srgb(&mut b.color);
                });
                ui.add_space(4.0);
                caption(ui, "Độ dày");
                ui.horizontal_wrapped(|ui| {
                    for (w, label) in BORDER_WIDTHS {
                        if ui.selectable_label(b.width_pt == w, label).clicked() {
                            b.width_pt = w;
                        }
                    }
                });
                ui.add_space(4.0);
                caption(ui, "Cách mép trang");
                ui.horizontal_wrapped(|ui| {
                    for (v, label) in BORDER_SPACES {
                        if ui.selectable_label(b.space_pt == v, label).clicked() {
                            b.space_pt = v;
                        }
                    }
                });
                ui.checkbox(&mut b.shadow, "Đổ bóng");
                ui.add_space(4.0);
                caption(ui, "Áp dụng cho");
                ui.horizontal_wrapped(|ui| {
                    for (pages, label) in [
                        (BorderPages::All, "Mọi trang"),
                        (BorderPages::FirstOnly, "Chỉ trang đầu"),
                        (BorderPages::AllButFirst, "Trừ trang đầu"),
                    ] {
                        if ui.selectable_label(b.pages == pages, label).clicked() {
                            b.pages = pages;
                        }
                    }
                });
            },
        );
        ui.allocate_ui_with_layout(
            vec2(220.0, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                caption(ui, "Xem trước");
                let r = ui
                    .horizontal(|ui| {
                        for k in 0..2 {
                            ui.vertical(|ui| {
                                let shown = PageBorder {
                                    width_pt: b.width_pt.max(1.0),
                                    ..*b
                                };
                                let on = b.on_page(k).then_some(&shown);
                                border_sample(ui, on, vec2(100.0, 141.0), paper);
                                ui.label(
                                    RichText::new(format!("Trang {}", k + 1))
                                        .size(11.5)
                                        .color(theme::MUTED_FG),
                                );
                            });
                        }
                    })
                    .response;
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Image, true, "Xem trước viền trang")
                });
            },
        );
    });
}

/// A colour to pick, as a small square named for screen readers and on hover.
fn color_chip(ui: &mut Ui, c: [u8; 3], name: &str, on: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    let p = ui.painter();
    p.rect_filled(r.shrink(3.0), 3, theme::rgb(c));
    if on {
        p.rect_stroke(
            r,
            4,
            Stroke::new(2.0, theme::PRIMARY),
            egui::StrokeKind::Inside,
        );
    } else if resp.hovered() {
        p.rect_stroke(
            r,
            4,
            Stroke::new(1.0, theme::BORDER),
            egui::StrokeKind::Inside,
        );
    }
    resp.on_hover_text(name)
}

/// A small sheet of paper with the border on it, as the page will look.
fn border_sample(ui: &mut Ui, b: Option<&PageBorder>, size: Vec2, paper: Color32) -> Response {
    let (r, resp) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(r.expand(4.0));
    p.rect_filled(r, 2, paper);
    p.rect_stroke(
        r,
        2,
        Stroke::new(1.0, theme::BORDER),
        egui::StrokeKind::Inside,
    );
    // A4 is 595 pt wide.
    if let Some(b) = b {
        crate::page::paint_border(&p, b, r, r.width() / 595.0);
    }
    resp
}

/// Themes of the Design tab: name, body font, size, heading colour.
const THEMES: [(&str, &str, f32, Option<[u8; 3]>); 4] = [
    ("Hành chính", "Times New Roman", 13.0, None),
    (
        "Học thuật",
        "Times New Roman",
        13.0,
        Some([0x1F, 0x38, 0x64]),
    ),
    ("Hiện đại", "Arial", 12.0, Some([0x2F, 0x54, 0x96])),
    ("Trang nhã", "Cambria", 12.0, Some([0x38, 0x56, 0x23])),
];

/// Heading colours of the colour sets.
const HEADING_COLORS: [(&str, Option<[u8; 3]>); 6] = [
    ("Đen", None),
    ("Xanh dương", Some([0x2F, 0x54, 0x96])),
    ("Xanh đậm", Some([0x1F, 0x38, 0x64])),
    ("Xanh lá", Some([0x38, 0x56, 0x23])),
    ("Đỏ sẫm", Some([0x83, 0x3C, 0x0B])),
    ("Tím", Some([0x70, 0x30, 0xA0])),
];

/// Body fonts of the font sets.
const FONT_SETS: [&str; 6] = [
    "Times New Roman",
    "Arial",
    "Calibri",
    "Cambria",
    "Tahoma",
    "Verdana",
];

/// Ready watermarks.
const WATERMARKS: [&str; 4] = ["BẢN NHÁP", "MẬT", "KHẨN", "MẪU"];

/// Page colours: soft enough to read black text on.
const PAGE_COLORS: [(&str, [u8; 3]); 6] = [
    ("Vàng nhạt", [0xFF, 0xF2, 0xCC]),
    ("Xanh nhạt", [0xDE, 0xEA, 0xF6]),
    ("Xanh lá nhạt", [0xE2, 0xEF, 0xDA]),
    ("Hồng nhạt", [0xFB, 0xE4, 0xD5]),
    ("Xám nhạt", [0xF2, 0xF2, 0xF2]),
    ("Kem", [0xFD, 0xF6, 0xE3]),
];

/// Symbols the symbol menu offers.
const SYMBOLS: [&str; 40] = [
    "©", "®", "™", "°", "±", "×", "÷", "≈", "≠", "≤", "≥", "∞", "√", "∑", "π", "µ", "α", "β", "γ",
    "Δ", "Ω", "€", "£", "¥", "₫", "§", "¶", "•", "…", "–", "—", "«", "»", "←", "→", "↑", "↓", "✓",
    "★", "№",
];

/// Paper sizes, portrait width and height in millimetres.
const PAPERS: [(&str, &str); 5] = [
    ("A4", "A4 (21 × 29,7 cm)"),
    ("A3", "A3 (29,7 × 42 cm)"),
    ("A5", "A5 (14,8 × 21 cm)"),
    ("Letter", "Letter (21,6 × 27,9 cm)"),
    ("Legal", "Legal (21,6 × 35,6 cm)"),
];

/// Margin presets: name, then top, bottom, left, right in millimetres.
const MARGINS: [(&str, [f32; 4]); 4] = [
    ("Văn bản hành chính", [20.0, 20.0, 30.0, 20.0]),
    ("Thường", [25.4, 25.4, 25.4, 25.4]),
    ("Hẹp", [12.7, 12.7, 12.7, 12.7]),
    ("Rộng", [25.4, 25.4, 50.8, 50.8]),
];

const CAPTION_LABELS: [&str; 4] = ["Hình", "Bảng", "Biểu đồ", "Sơ đồ"];

/// What tracking changes is for, said where it is turned on.
const TRACK_TIP: &str = "Theo dõi thay đổi (Ctrl+Shift+E)\n\
Khi bật, mỗi chỗ thêm, xóa hay đổi định dạng không sửa thẳng vào bài mà được đánh dấu màu \
kèm tên người sửa: chữ thêm gạch chân, chữ xóa gạch ngang.\n\
Dùng khi nhờ thầy cô, bạn cùng nhóm sửa bài: người viết xem từng chỗ rồi bấm Chấp nhận hoặc \
Từ chối. Sửa của trợ lý AI và agent cũng hiện như vậy.";

/// What to do once the save prompt is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Then {
    New,
    Open,
    Exit,
    /// Back from a merge result to its template.
    Template,
}

struct Note {
    text: String,
    error: bool,
    at: f64,
}

#[derive(Default)]
struct Find {
    open: bool,
    replace: bool,
    needle: String,
    with: String,
    keep_marks: bool,
    focus: bool,
    result: String,
}

const TEXT_COLORS: [[u8; 3]; 20] = [
    [0x00, 0x00, 0x00],
    [0x40, 0x40, 0x40],
    [0x7F, 0x7F, 0x7F],
    [0xC0, 0x00, 0x00],
    [0xFF, 0x00, 0x00],
    [0xFF, 0xC0, 0x00],
    [0xFF, 0xFF, 0x00],
    [0x92, 0xD0, 0x50],
    [0x00, 0xB0, 0x50],
    [0x00, 0xB0, 0xF0],
    [0x00, 0x70, 0xC0],
    [0x00, 0x20, 0x60],
    [0x70, 0x30, 0xA0],
    [0x23, 0x54, 0xCE],
    [0x16, 0x65, 0x34],
    [0x92, 0x40, 0x0E],
    [0x99, 0x33, 0x66],
    [0x33, 0x66, 0x99],
    [0x80, 0x80, 0x00],
    [0xFF, 0xFF, 0xFF],
];

const HIGHLIGHTS: [[u8; 3]; 15] = [
    [0xFF, 0xFF, 0x00],
    [0x00, 0xFF, 0x00],
    [0x00, 0xFF, 0xFF],
    [0xFF, 0x00, 0xFF],
    [0x00, 0x00, 0xFF],
    [0xFF, 0x00, 0x00],
    [0x00, 0x00, 0x80],
    [0x00, 0x80, 0x80],
    [0x00, 0x80, 0x00],
    [0x80, 0x00, 0x80],
    [0x80, 0x00, 0x00],
    [0x80, 0x80, 0x00],
    [0x80, 0x80, 0x80],
    [0xC0, 0xC0, 0xC0],
    [0x00, 0x00, 0x00],
];

const SPACINGS: [f32; 6] = [1.0, 1.15, 1.5, 2.0, 2.5, 3.0];

/// What the window takes from the computer it runs on.
pub struct Setup {
    /// Where the person's settings are kept.
    pub dir: PathBuf,
    /// What the organization allows.
    pub policy: Policy,
    /// Opens the store for API keys and the access token.
    pub keys: Box<dyn Fn() -> Box<dyn KeyStore>>,
    /// Where connecting in one step goes: the gateway and its page for allowing the app.
    /// `None` is OpenRouter's own.
    pub gateway: Option<(Provider, String)>,
    /// Claude Code at a known place; `None` looks for it by name.
    pub claude_code: Option<Provider>,
    /// OpenAI's API and sign-in for the ChatGPT plan; `None` is OpenAI's own.
    pub chatgpt: Option<(Provider, String)>,
}

impl Setup {
    /// This person's settings on this computer.
    pub fn of_this_computer() -> Setup {
        Setup {
            dir: vw_mcp::settings_dir().unwrap_or_else(|| std::env::temp_dir().join("VietSoft")),
            policy: Policy::load(),
            keys: Box::new(|| Box::new(OsKeys::new(vw_mcp::KEY_SERVICE))),
            gateway: None,
            claude_code: None,
            chatgpt: None,
        }
    }
}

pub struct VietWordApp {
    session: Session,
    editor: Editor,
    page: PageView,
    fonts: Fonts,
    path: Option<PathBuf>,
    tab: Tab,
    zoom: f32,
    find: Find,
    painter_format: Option<TextFormat>,
    note: Option<Note>,
    confirm: Option<Then>,
    allow_close: bool,
    title: String,
    font_color: [u8; 3],
    highlight: [u8; 3],
    caret_page: usize,
    pages: usize,
    focus_page: bool,
    dialog: Option<Dialog>,
    show_nav: bool,
    show_comments: bool,
    user_name: String,
    view: Vec2,
    page_px: Vec2,
    assistant: Assistant,
    /// Away only while it serves agents, who need the rest of the window.
    agents: Option<Agents>,
    panes: ai::Panes,
    settings: Option<ai_settings::Settings>,
    /// Counts the documents opened in this window, so an agent let into one is not let into
    /// the next.
    opened: u64,
    /// The document as the page last laid it out: its number and version.
    laid_out: (u64, u64),
    /// The "Gửi thư" tab: the list, the preview, the merge result's template.
    mail: mailings::Mail,
}

impl VietWordApp {
    pub fn new(cc: &eframe::CreationContext<'_>, path: Option<PathBuf>) -> Self {
        VietWordApp::with(&cc.egui_ctx, path, Setup::of_this_computer())
    }

    /// The window with settings, policy and keys from `setup`.
    pub fn with(ctx: &egui::Context, path: Option<PathBuf>, setup: Setup) -> Self {
        theme::apply(ctx);
        let fonts = theme::install_fonts(ctx);
        let repaint = ctx.clone();
        let wake: Wake = Arc::new(move || repaint.request_repaint());
        let agents_wake = Arc::clone(&wake);
        let allowed = setup.policy.allow_agents;
        let agents = Agents::open(&setup.dir, (setup.keys)(), allowed, agents_wake);
        let ai = Ai::open(&setup.dir, setup.policy, (setup.keys)());
        let session = Session::new(blank_document());
        let editor = Editor::new(session.doc());
        let mut app = VietWordApp {
            session,
            editor,
            page: PageView::default(),
            fonts,
            path: None,
            tab: Tab::Home,
            zoom: 1.0,
            find: Find::default(),
            painter_format: None,
            note: None,
            confirm: None,
            allow_close: false,
            title: String::new(),
            font_color: [0xC0, 0x00, 0x00],
            highlight: [0xFF, 0xFF, 0x00],
            caret_page: 0,
            pages: 1,
            focus_page: true,
            dialog: None,
            show_nav: false,
            show_comments: false,
            user_name: "Tác giả".into(),
            view: Vec2::ZERO,
            page_px: Vec2::ZERO,
            assistant: {
                let mut a = Assistant::new(ai, setup.dir.join("packs"), wake);
                a.set_gateway(setup.gateway);
                a.set_claude_code(setup.claude_code);
                a.set_chatgpt(setup.chatgpt);
                a
            },
            agents: Some(agents),
            panes: ai::Panes::default(),
            settings: None,
            opened: 1,
            laid_out: (0, 0),
            mail: mailings::Mail::default(),
        };
        if let Some(p) = path {
            app.open_path(&p, ctx.input(|i| i.time));
        }
        app
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn assistant(&self) -> &Assistant {
        &self.assistant
    }

    pub fn selected_text(&self) -> String {
        self.editor.selected_text(self.session.doc())
    }

    fn doc_name(&self) -> String {
        self.path.as_deref().and_then(Path::file_stem).map_or_else(
            || "Tài liệu mới".to_owned(),
            |s| s.to_string_lossy().into_owned(),
        )
    }

    fn say(&mut self, ctx: &egui::Context, text: impl Into<String>, error: bool) {
        self.note = Some(Note {
            text: text.into(),
            error,
            at: ctx.input(|i| i.time),
        });
    }

    // ---- files

    fn new_document(&mut self) {
        self.set_document(blank_document(), None);
    }

    fn set_document(&mut self, doc: vw_doc::Document, path: Option<PathBuf>) {
        self.session = Session::new(doc);
        self.editor = Editor::new(self.session.doc());
        self.path = path;
        self.opened += 1;
        // A proposal for the old document has no place in this one.
        self.assistant.discard();
        self.page.reveal_caret();
        // Nor a merge result's template, a preview or a list named in the old one.
        self.mail.template = None;
        self.mail.row = None;
        self.mail.preview = None;
        self.mail.mapping = None;
        self.mail.named = None;
    }

    /// Which document is open, and how it is now.
    fn version(&self) -> (u64, u64) {
        (self.opened, self.session.version())
    }

    /// Whether something waits for the person over the page.
    fn is_asking(&self) -> bool {
        self.confirm.is_some()
            || self.dialog.is_some()
            || self.settings.is_some()
            || self.mail.mapping.is_some()
            || self.ai_asks()
    }

    fn open_dialog(&mut self, ctx: &egui::Context) {
        let picked = rfd::FileDialog::new()
            .set_title("Mở tài liệu")
            .add_filter("Tài liệu DOCX (*.docx)", &["docx"])
            .pick_file();
        if let Some(p) = picked {
            self.open_path(&p, ctx.input(|i| i.time));
        }
    }

    fn open_path(&mut self, p: &Path, now: f64) {
        let (text, error) = match self.load(p) {
            Ok(()) => (format!("Đã mở {}", p.display()), false),
            Err(e) => (e, true),
        };
        self.note = Some(Note {
            text,
            error,
            at: now,
        });
    }

    /// Opens a file in place of the document, whoever asked. The error is in Vietnamese, and
    /// then nothing changed.
    fn load(&mut self, p: &Path) -> Result<(), String> {
        let bytes = std::fs::read(p).map_err(|e| format!("Không đọc được tệp: {e}"))?;
        let loaded = vw_docx::read(&bytes).map_err(|e| e.message_vi())?;
        let mut doc = loaded.doc;
        if doc.paragraphs().next().is_none() {
            doc.push_paragraph("", None);
        }
        self.set_document(doc, Some(p.to_owned()));
        // Asked about, never read here (WRD-SEC-08).
        self.mail.named = loaded.merge_source;
        Ok(())
    }

    /// Writes the document to a file, whoever asked.
    fn store(&mut self, p: &Path) -> Result<(), String> {
        let options = vw_docx::WriteOptions {
            heading_pages: self.page.heading_pages.clone(),
        };
        let bytes =
            vw_docx::write_with(self.session.doc(), &options).map_err(|e| e.message_vi())?;
        std::fs::write(p, bytes).map_err(|e| format!("Không ghi được tệp: {e}"))?;
        self.session.mark_saved();
        self.path = Some(p.to_owned());
        Ok(())
    }

    fn save(&mut self, ctx: &egui::Context) -> bool {
        match self.path.clone() {
            Some(p) => self.write_to(ctx, &p),
            None => self.save_as(ctx),
        }
    }

    fn save_as(&mut self, ctx: &egui::Context) -> bool {
        let picked = rfd::FileDialog::new()
            .set_title("Lưu thành")
            .add_filter("Tài liệu DOCX (*.docx)", &["docx"])
            .set_file_name(format!("{}.docx", self.doc_name()))
            .save_file();
        let Some(mut p) = picked else {
            return false;
        };
        if p.extension()
            .is_none_or(|e| !e.eq_ignore_ascii_case("docx"))
        {
            p.set_extension("docx");
        }
        self.write_to(ctx, &p)
    }

    fn write_to(&mut self, ctx: &egui::Context, p: &Path) -> bool {
        match self.store(p) {
            Ok(()) => {
                self.say(ctx, format!("Đã lưu {}", p.display()), false);
                true
            }
            Err(e) => {
                self.say(ctx, e, true);
                false
            }
        }
    }

    fn proceed(&mut self, ctx: &egui::Context, then: Then) {
        match then {
            Then::New => self.new_document(),
            Then::Open => self.open_dialog(ctx),
            Then::Template => self.back_to_template(),
            Then::Exit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    // ---- actions

    fn act(&mut self, ctx: &egui::Context, a: Action) {
        if let Action::Ai(act) = a {
            self.ai_act(ctx, act);
            return;
        }
        if let Action::Mail(act) = a {
            self.mail_act(ctx, act);
            return;
        }
        let s = &mut self.session;
        let ed = &mut self.editor;
        let mut edited = true;
        let done = match a {
            Action::New | Action::Open => {
                let then = if a == Action::New {
                    Then::New
                } else {
                    Then::Open
                };
                if s.is_dirty() {
                    self.confirm = Some(then);
                } else {
                    self.proceed(ctx, then);
                }
                return;
            }
            Action::Save => {
                self.save(ctx);
                return;
            }
            Action::SaveAs => {
                self.save_as(ctx);
                return;
            }
            Action::Exit => {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            Action::Undo => {
                s.break_group();
                if !s.undo() {
                    self.say(ctx, "Không còn gì để hoàn tác.", false);
                }
                Ok(())
            }
            Action::Redo => {
                if !s.redo() {
                    self.say(ctx, "Không còn gì để làm lại.", false);
                }
                Ok(())
            }
            Action::Copy | Action::Cut => {
                if ed.sel.is_empty() {
                    return;
                }
                ctx.copy_text(ed.selected_text(s.doc()));
                if a == Action::Cut {
                    ed.delete_selection(s)
                } else {
                    Ok(())
                }
            }
            Action::Paste => match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                Ok(t) => ed.type_text(s, &t),
                Err(_) => {
                    self.say(ctx, "Bộ nhớ tạm không có chữ để dán.", false);
                    return;
                }
            },
            Action::SelectAll => {
                ed.select_all(s.doc());
                edited = false;
                Ok(())
            }
            Action::Find | Action::Replace => {
                self.find.open = true;
                self.find.replace = a == Action::Replace;
                self.find.focus = true;
                if !ed.sel.is_empty() && ed.sel.anchor.para == ed.sel.head.para {
                    self.find.needle = ed.selected_text(s.doc());
                }
                return;
            }
            Action::Toggle(k) => ed.toggle(s, k),
            Action::Vert(v) => ed.toggle_vert(s, v),
            Action::Grow => ed.grow_font(s, true),
            Action::Shrink => ed.grow_font(s, false),
            Action::ClearFormat => ed.clear_format(s),
            Action::FormatPainter => {
                self.painter_format = match self.painter_format {
                    Some(_) => None,
                    None => Some(ed.current_format(s.doc())),
                };
                edited = false;
                Ok(())
            }
            Action::Font(name) => ed.set_font(s, &name),
            Action::Size(z) => ed.set_size(s, z),
            Action::Color(c) => {
                if let Some(c) = c {
                    self.font_color = c;
                }
                ed.set_color(s, c)
            }
            Action::Highlight(c) => {
                if let Some(c) = c {
                    self.highlight = c;
                }
                ed.set_highlight(s, c)
            }
            Action::List(k) => ed.toggle_list(s, k),
            Action::Indent(d) => ed.change_indent(s, d),
            Action::Align(al) => ed.set_align(s, al),
            Action::Spacing(x) => ed.set_line_spacing(s, x),
            Action::Style(st) => ed.set_style(s, st),
            Action::ZoomIn | Action::ZoomOut | Action::Zoom100 => {
                self.zoom = match a {
                    Action::ZoomIn => (self.zoom + 0.1).min(4.0),
                    Action::ZoomOut => (self.zoom - 0.1).max(0.3),
                    _ => 1.0,
                };
                edited = false;
                Ok(())
            }
            Action::ZoomOnePage | Action::ZoomPageWidth => {
                if self.page_px.x > 0.0 && self.view.x > 0.0 {
                    let fit_w = (self.view.x - 80.0) / self.page_px.x;
                    let fit_h = (self.view.y - 60.0) / self.page_px.y;
                    self.zoom = if a == Action::ZoomPageWidth {
                        fit_w
                    } else {
                        fit_w.min(fit_h)
                    }
                    .clamp(0.3, 4.0);
                }
                Ok(())
            }
            Action::NotYet(what) => {
                self.say(ctx, format!("{what} chưa có trong bản này."), false);
                return;
            }
            Action::PageBreak => ed.page_break(s),
            Action::Table(r, c) => ed.insert_table(s, r, c),
            Action::TableOp(cmd, flag) => {
                let mut extra = json!({});
                if let Some((k, v)) = flag {
                    extra[k] = json!(v);
                }
                ed.table_command(s, cmd, extra)
            }
            Action::Picture => {
                let picked = rfd::FileDialog::new()
                    .set_title("Chèn ảnh")
                    .add_filter("Ảnh (*.png, *.jpg)", &["png", "jpg", "jpeg"])
                    .pick_file();
                let Some(path) = picked else {
                    return;
                };
                match std::fs::read(&path) {
                    Ok(bytes) => ed.insert_image(s, &bytes),
                    Err(e) => {
                        self.say(ctx, format!("Không đọc được ảnh: {e}"), true);
                        return;
                    }
                }
            }
            Action::ImageWidth(w) => ed.resize_image(s, w),
            Action::Link => {
                let url = ed.link_at(s.doc()).unwrap_or_else(|| "https://".into());
                let text = if ed.sel.is_empty() {
                    String::new()
                } else {
                    ed.selected_text(s.doc())
                };
                self.dialog = Some(Dialog::Link { url, text });
                return;
            }
            Action::RemoveLink => ed.remove_link(s),
            Action::Pic(pa) => {
                let Some(id) = self.page.picked else {
                    return;
                };
                let Some(img) = s.doc().paragraph(id).ok().and_then(|p| p.image().cloned()) else {
                    self.page.picked = None;
                    return;
                };
                let text_w = text_width_pt(s.doc());
                let set = |ed: &mut Editor, s: &mut Session, v: serde_json::Value| {
                    ed.picture(s, id, "image.set", v).map(|_| ())
                };
                match pa {
                    PicAct::Turn(q) => {
                        let r = (i32::from(img.rotation) + i32::from(q) * 90).rem_euclid(360);
                        set(ed, s, json!({"rotation": r}))
                    }
                    PicAct::FlipH => set(ed, s, json!({"flip_h": !img.flip_h})),
                    PicAct::FlipV => set(ed, s, json!({"flip_v": !img.flip_v})),
                    PicAct::Wrap(w) => {
                        // Out of the line, the picture starts where it was shown.
                        let place = if img.wrap == Wrap::Inline && w != Wrap::Inline {
                            let align = s.doc().paragraph(id).map(|p| p.props().align);
                            let x = across(&img, align.unwrap_or(ParaAlign::Left), text_w);
                            json!({"wrap": w.code(), "x": x, "y": 0})
                        } else {
                            json!({"wrap": w.code()})
                        };
                        set(ed, s, place)
                    }
                    PicAct::Crop => {
                        self.page.cropping = !self.page.cropping;
                        return;
                    }
                    PicAct::Alt => {
                        self.dialog = Some(Dialog::Alt(img.alt.clone()));
                        return;
                    }
                    PicAct::Reset => ed.picture(s, id, "image.reset", json!({})).map(|_| ()),
                    PicAct::Delete => {
                        self.page.picked = None;
                        self.page.cropping = false;
                        ed.delete_picture(s, id)
                    }
                    PicAct::Size(w, h) => {
                        let mut v = json!({});
                        if let Some(w) = w {
                            v["width"] = json!(w);
                        }
                        if let Some(h) = h {
                            v["height"] = json!(h);
                        }
                        ed.picture(s, id, "image.resize", v).map(|_| ())
                    }
                    PicAct::Align(a) if img.wrap == Wrap::Inline => ed.set_align(s, a),
                    PicAct::Align(a) => set(ed, s, json!({"x": across(&img, a, text_w)})),
                }
            }
            Action::OpenLink(url) => {
                if vw_engine::valid_link(&url) {
                    ctx.open_url(egui::OpenUrl::new_tab(url));
                } else {
                    self.say(ctx, crate::page::NOT_OPENED, true);
                }
                self.focus_page = true;
                return;
            }
            Action::EditLink => {
                ed.select_link(s.doc());
                self.act(ctx, Action::Link);
                return;
            }
            Action::CopyLink(url) => {
                ctx.copy_text(url);
                self.say(ctx, "Đã chép địa chỉ liên kết.", false);
                self.focus_page = true;
                return;
            }
            Action::Type(t) => ed.type_text(s, &t),
            Action::HeaderFooter => {
                let st = s.doc().settings();
                self.dialog = Some(Dialog::HeaderFooter {
                    header: st.header.clone(),
                    footer: st.footer.clone(),
                    numbers: st.numbers,
                    align: st.number_align,
                    first: st.number_first_page,
                });
                return;
            }
            Action::Numbers(place, align) => {
                let numbers = match place {
                    NumberPlace::None => "none",
                    NumberPlace::Header => "header",
                    NumberPlace::Footer => "footer",
                };
                let align = match align {
                    ParaAlign::Left => "left",
                    ParaAlign::Right => "right",
                    ParaAlign::Center | ParaAlign::Justify => "center",
                };
                s.run(
                    "page.header_footer",
                    &json!({"numbers": numbers, "number_align": align}),
                    &Origin::User,
                )
                .map(|_| ())
            }
            Action::Margins(m) => s
                .run(
                    "page.setup",
                    &json!({"top": m[0], "bottom": m[1], "left": m[2], "right": m[3]}),
                    &Origin::User,
                )
                .map(|_| ()),
            Action::Page(params) => s.run("page.setup", &params, &Origin::User).map(|_| ()),
            Action::Design(params) => s.run("design.set", &params, &Origin::User).map(|_| ()),
            Action::PageBorder => {
                let doc = s.doc().settings();
                let ink = doc.base.heading_color.unwrap_or([0, 0, 0]);
                let b = doc.design.border.unwrap_or(PageBorder {
                    color: ink,
                    width_pt: 0.75,
                    ..PageBorder::default()
                });
                self.dialog = Some(Dialog::PageBorder(b));
                return;
            }
            Action::PageColor => {
                let c = s.doc().settings().design.page_color.unwrap_or([0xFF; 3]);
                self.dialog = Some(Dialog::PageColor(crate::editor::hex(c), c));
                return;
            }
            Action::Watermark => {
                let (text, diagonal) = s
                    .doc()
                    .settings()
                    .design
                    .watermark
                    .as_ref()
                    .map_or((String::new(), true), |w| (w.text.clone(), w.diagonal));
                self.dialog = Some(Dialog::Watermark { text, diagonal });
                return;
            }
            Action::ParaSpacing(b, af) => ed.set_para_spacing(s, b, af),
            Action::Toc => ed.insert_toc(s),
            Action::Footnote => {
                self.dialog = Some(Dialog::Note(String::new()));
                return;
            }
            Action::Caption => {
                let label = if ed.cell(s.doc()).is_some() {
                    "Bảng"
                } else {
                    "Hình"
                };
                self.dialog = Some(Dialog::Caption {
                    label: label.into(),
                    text: String::new(),
                });
                return;
            }
            Action::WordCount => {
                self.dialog = Some(Dialog::WordCount);
                return;
            }
            Action::Tracking => {
                let on = !s.tracking();
                s.set_tracking(on);
                let msg = if on {
                    "Đã bật theo dõi thay đổi: từ giờ chữ thêm, chữ xóa và định dạng đổi được đánh dấu kèm tên người sửa, chờ duyệt."
                } else {
                    "Đã tắt theo dõi thay đổi."
                };
                self.say(ctx, msg, false);
                return;
            }
            Action::Review(accept, all) => ed.review(s, accept, all),
            Action::Comment => {
                self.dialog = Some(Dialog::Comment(String::new()));
                return;
            }
            Action::DeleteComment => ed.delete_comment(s),
            Action::DeleteCommentId(id) => ed.delete_comment_id(s, id),
            Action::GoTo(para, offset) => {
                ed.move_to(s.doc(), Pos { para, offset }, false);
                edited = true;
                Ok(())
            }
            Action::Select(para) => {
                ed.move_to(s.doc(), Pos { para, offset: 0 }, false);
                ed.select_paragraph(s.doc());
                Ok(())
            }
            // Done above: it needs the whole window.
            Action::Ai(_) | Action::Mail(_) => return,
            Action::Nav => {
                self.show_nav = !self.show_nav;
                return;
            }
            Action::Comments => {
                self.show_comments = !self.show_comments;
                if self.show_comments {
                    self.panes.open = false;
                    self.panes.activity = false;
                }
                return;
            }
            Action::ShowMarks => {
                self.page.show_marks = !self.page.show_marks;
                return;
            }
        };
        self.editor.fix(self.session.doc());
        if let Err(e) = done {
            self.say(ctx, e.message_vi(), true);
        }
        if edited {
            self.page.reveal_caret();
        }
        self.focus_page = true;
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let cmd = Modifiers::COMMAND;
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        let ca = Modifiers::COMMAND | Modifiers::ALT;
        let page_focused = ctx.memory(|m| m.focused().is_none_or(|id| id == self.page.id));
        // Most specific first: extra Shift and Alt are ignored when matching.
        let table: Vec<(Modifiers, Key, Action, bool)> = vec![
            (ca, Key::F, Action::Footnote, true),
            (ca, Key::M, Action::Comment, true),
            (ca, Key::I, Action::Ai(ai::Act::Pane), false),
            (cs, Key::S, Action::SaveAs, false),
            (cmd, Key::S, Action::Save, false),
            (cmd, Key::O, Action::Open, false),
            (cmd, Key::N, Action::New, false),
            (cmd, Key::F, Action::Find, false),
            (cmd, Key::H, Action::Replace, false),
            (cmd, Key::P, Action::NotYet("In"), false),
            (cs, Key::Z, Action::Redo, true),
            (cmd, Key::Z, Action::Undo, true),
            (cmd, Key::Y, Action::Redo, true),
            (cmd, Key::A, Action::SelectAll, true),
            (cmd, Key::B, Action::Toggle("bold"), true),
            (cmd, Key::I, Action::Toggle("italic"), true),
            (cmd, Key::U, Action::Toggle("underline"), true),
            (cs, Key::Plus, Action::Vert(VertAlign::Super), true),
            (cs, Key::Equals, Action::Vert(VertAlign::Super), true),
            (cmd, Key::Equals, Action::Vert(VertAlign::Sub), true),
            (cs, Key::L, Action::List(ListKind::Bullet), true),
            (cmd, Key::L, Action::Align(ParaAlign::Left), true),
            (cmd, Key::E, Action::Align(ParaAlign::Center), true),
            (cmd, Key::R, Action::Align(ParaAlign::Right), true),
            (cmd, Key::J, Action::Align(ParaAlign::Justify), true),
            (cs, Key::M, Action::Indent(-1), true),
            (cmd, Key::M, Action::Indent(1), true),
            (cmd, Key::CloseBracket, Action::Grow, true),
            (cmd, Key::OpenBracket, Action::Shrink, true),
            (cs, Key::Period, Action::Grow, true),
            (cs, Key::Comma, Action::Shrink, true),
            (cmd, Key::Space, Action::ClearFormat, true),
            (ca, Key::Num1, Action::Style(Some("Heading1")), true),
            (ca, Key::Num2, Action::Style(Some("Heading2")), true),
            (ca, Key::Num3, Action::Style(Some("Heading3")), true),
            (cs, Key::N, Action::Style(None), true),
            (cmd, Key::Num1, Action::Spacing(1.0), true),
            (cmd, Key::Num5, Action::Spacing(1.5), true),
            (cmd, Key::Num2, Action::Spacing(2.0), true),
            (cmd, Key::K, Action::Link, true),
            (cs, Key::E, Action::Tracking, true),
        ];
        let mut fired = Vec::new();
        ctx.input_mut(|i| {
            for (m, k, a, needs_page) in table {
                if (!needs_page || page_focused) && i.consume_shortcut(&KeyboardShortcut::new(m, k))
                {
                    fired.push(a);
                }
            }
        });
        for a in fired {
            self.act(ctx, a);
        }
    }

    // ---- tabs row

    fn tabs_row(&mut self, ui: &mut Ui) {
        ui.horizontal_centered(|ui| {
            let (r, logo) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
            logo.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "VietWord"));
            crate::icons::paint_logo(ui.painter(), r);
            ui.add_space(10.0);
            for t in Tab::ALL {
                if tab_button(ui, t.label(), self.tab == t).clicked() {
                    self.tab = t;
                }
            }
            if self.page.picked.is_some() {
                let r = tab_button(ui, Tab::Picture.label(), self.tab == Tab::Picture)
                    .on_hover_text("Cắt, xoay, bao chữ và đổi cỡ ảnh đang chọn");
                if r.clicked() {
                    self.tab = Tab::Picture;
                }
            } else if self.tab == Tab::Picture {
                self.tab = Tab::Home;
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled(
                    false,
                    egui::Button::new(RichText::new("Chia sẻ").color(Color32::WHITE))
                        .fill(theme::PRIMARY)
                        .min_size(vec2(84.0, 30.0)),
                )
                .on_disabled_hover_text("Chia sẻ chưa có trong bản này.");
                ui.add_space(4.0);
                let saved = !self.session.is_dirty() && self.path.is_some();
                let (text, bg, fg) = if saved {
                    ("Đã lưu", theme::SAVED_BG, theme::SAVED_FG)
                } else if self.session.is_dirty() {
                    ("Chưa lưu", theme::UNSAVED_BG, theme::UNSAVED_FG)
                } else {
                    ("Tài liệu mới", theme::MUTED, theme::MUTED_FG)
                };
                badge(ui, text, bg, fg);
            });
        });
    }

    // ---- ribbon

    fn ribbon(&mut self, ui: &mut Ui) -> Vec<Action> {
        let mut acts = Vec::new();
        ui.set_min_height(84.0);
        match self.tab {
            Tab::File => self.file_ribbon(ui, &mut acts),
            Tab::Home => self.home_ribbon(ui, &mut acts),
            Tab::Insert => self.insert_ribbon(ui, &mut acts),
            Tab::Design => self.design_ribbon(ui, &mut acts),
            Tab::Layout => self.layout_ribbon(ui, &mut acts),
            Tab::References => self.references_ribbon(ui, &mut acts),
            Tab::Mailings => self.mailings_ribbon(ui, &mut acts),
            Tab::Review => self.review_ribbon(ui, &mut acts),
            Tab::View => self.view_ribbon(ui, &mut acts),
            Tab::Picture => self.picture_ribbon(ui, &mut acts),
        }
        acts
    }

    fn file_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            group(ui, "Tài liệu", |ui| {
                ui.horizontal(|ui| {
                    for (icon, label, tip, a) in [
                        (Icon::New, "Mới", "Tài liệu mới (Ctrl+N)", Action::New),
                        (Icon::Open, "Mở…", "Mở tệp .docx (Ctrl+O)", Action::Open),
                        (Icon::Save, "Lưu", "Lưu (Ctrl+S)", Action::Save),
                        (
                            Icon::SaveAs,
                            "Lưu thành…",
                            "Lưu thành tệp khác (Ctrl+Shift+S)",
                            Action::SaveAs,
                        ),
                    ] {
                        if big(ui, icon, label, true).on_hover_text(tip).clicked() {
                            acts.push(a);
                        }
                    }
                });
            });
            group(ui, "Xuất bản", |ui| {
                ui.horizontal(|ui| {
                    big(ui, Icon::Pdf, "Xuất PDF", false)
                        .on_disabled_hover_text("Xuất PDF chưa có trong bản này.");
                    big(ui, Icon::Print, "In", false)
                        .on_disabled_hover_text("In chưa có trong bản này.");
                });
            });
            group(ui, "Cửa sổ", |ui| {
                if big(ui, Icon::Close, "Thoát", true)
                    .on_hover_text("Đóng VietWord")
                    .clicked()
                {
                    acts.push(Action::Exit);
                }
            });
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(self.doc_name())
                        .strong()
                        .color(theme::HEADING),
                );
                let where_ = self.path.as_deref().map_or_else(
                    || "Chưa lưu vào tệp nào".to_owned(),
                    |p| p.display().to_string(),
                );
                ui.label(RichText::new(where_).size(12.5).color(theme::MUTED_FG));
                ui.label(
                    RichText::new(format!(
                        "{} đoạn · {} từ · định dạng .docx",
                        self.session.doc().paragraphs().count(),
                        word_count(self.session.doc())
                    ))
                    .size(12.5)
                    .color(theme::MUTED_FG),
                );
            });
        });
    }

    fn home_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let doc = self.session.doc();
        let eff = self.editor.effective(doc);
        let props = self.editor.current_props(doc);
        let style = self.editor.current_style(doc);
        let has_sel = !self.editor.sel.is_empty();
        let (can_undo, can_redo) = (self.session.can_undo(), self.session.can_redo());
        ui.horizontal(|ui| {
            group(ui, "Hoàn tác", |ui| {
                push(
                    acts,
                    tool(ui, Icon::Undo, "Hoàn tác (Ctrl+Z)", false, can_undo).clicked(),
                    Action::Undo,
                );
                push(
                    acts,
                    tool(ui, Icon::Redo, "Làm lại (Ctrl+Y)", false, can_redo).clicked(),
                    Action::Redo,
                );
            });
            group(ui, "Bộ nhớ tạm", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::Paste, "Dán", true)
                            .on_hover_text("Dán (Ctrl+V)")
                            .clicked(),
                        Action::Paste,
                    );
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            push(
                                acts,
                                tool(ui, Icon::Cut, "Cắt (Ctrl+X)", false, has_sel).clicked(),
                                Action::Cut,
                            );
                            push(
                                acts,
                                tool(ui, Icon::Copy, "Sao chép (Ctrl+C)", false, has_sel).clicked(),
                                Action::Copy,
                            );
                        });
                        push(
                            acts,
                            tool(
                                ui,
                                Icon::FormatPainter,
                                "Sao định dạng: bấm rồi quét chọn chữ cần áp (Esc để thôi)",
                                self.painter_format.is_some(),
                                true,
                            )
                            .clicked(),
                            Action::FormatPainter,
                        );
                    });
                });
            });
            group(ui, "Phông chữ", |ui| {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("font")
                        .width(156.0)
                        .selected_text(eff.font.clone())
                        .show_ui(ui, |ui| {
                            for name in self.fonts.names() {
                                let face = self.fonts.face(name, false, false);
                                let label = RichText::new(name).family(face.family).size(15.0);
                                if ui.selectable_label(*name == eff.font, label).clicked() {
                                    acts.push(Action::Font(name.clone()));
                                }
                            }
                        })
                        .response
                        .on_hover_text("Phông chữ");
                    egui::ComboBox::from_id_salt("size")
                        .width(52.0)
                        .selected_text(size_label(eff.size_pt))
                        .show_ui(ui, |ui| {
                            for z in FONT_SIZES {
                                if ui
                                    .selectable_label((z - eff.size_pt).abs() < 0.01, size_label(z))
                                    .clicked()
                                {
                                    acts.push(Action::Size(z));
                                }
                            }
                        })
                        .response
                        .on_hover_text("Cỡ chữ");
                    if tool(ui, Icon::Grow, "Tăng cỡ chữ (Ctrl+])", false, true).clicked() {
                        acts.push(Action::Grow);
                    }
                    if tool(ui, Icon::Shrink, "Giảm cỡ chữ (Ctrl+[)", false, true).clicked() {
                        acts.push(Action::Shrink);
                    }
                });
                ui.horizontal(|ui| {
                    for (icon, tip, on, a) in [
                        (Icon::Bold, "Đậm (Ctrl+B)", eff.bold, Action::Toggle("bold")),
                        (
                            Icon::Italic,
                            "Nghiêng (Ctrl+I)",
                            eff.italic,
                            Action::Toggle("italic"),
                        ),
                        (
                            Icon::Underline,
                            "Gạch chân (Ctrl+U)",
                            eff.underline,
                            Action::Toggle("underline"),
                        ),
                        (
                            Icon::Strike,
                            "Gạch ngang",
                            eff.strike,
                            Action::Toggle("strike"),
                        ),
                        (
                            Icon::Subscript,
                            "Chỉ số dưới (Ctrl+=)",
                            eff.vert == VertAlign::Sub,
                            Action::Vert(VertAlign::Sub),
                        ),
                        (
                            Icon::Superscript,
                            "Chỉ số trên (Ctrl+Shift+=)",
                            eff.vert == VertAlign::Super,
                            Action::Vert(VertAlign::Super),
                        ),
                    ] {
                        if tool(ui, icon, tip, on, true).clicked() {
                            acts.push(a);
                        }
                    }
                    if let Some(a) = color_split(
                        ui,
                        "text-color",
                        Icon::FontColor,
                        "Màu chữ",
                        self.font_color,
                        &TEXT_COLORS,
                        "Tự động (đen)",
                    ) {
                        acts.push(Action::Color(a));
                    }
                    if let Some(a) = color_split(
                        ui,
                        "highlight",
                        Icon::Highlight,
                        "Tô sáng chữ",
                        self.highlight,
                        &HIGHLIGHTS,
                        "Không tô",
                    ) {
                        acts.push(Action::Highlight(a));
                    }
                    if tool(
                        ui,
                        Icon::ClearFormat,
                        "Xóa định dạng (Ctrl+Space)",
                        false,
                        true,
                    )
                    .clicked()
                    {
                        acts.push(Action::ClearFormat);
                    }
                });
            });
            group(ui, "Đoạn văn", |ui| {
                ui.horizontal(|ui| {
                    for (icon, tip, on, a) in [
                        (
                            Icon::Bullets,
                            "Dấu đầu dòng (Ctrl+Shift+L)",
                            props.list == Some(ListKind::Bullet),
                            Action::List(ListKind::Bullet),
                        ),
                        (
                            Icon::Numbering,
                            "Đánh số",
                            props.list == Some(ListKind::Number),
                            Action::List(ListKind::Number),
                        ),
                        (
                            Icon::IndentLess,
                            "Giảm thụt lề (Ctrl+Shift+M)",
                            false,
                            Action::Indent(-1),
                        ),
                        (
                            Icon::IndentMore,
                            "Tăng thụt lề (Ctrl+M)",
                            false,
                            Action::Indent(1),
                        ),
                    ] {
                        if tool(ui, icon, tip, on, true).clicked() {
                            acts.push(a);
                        }
                    }
                });
                ui.horizontal(|ui| {
                    for (icon, tip, al) in [
                        (Icon::AlignLeft, "Căn trái (Ctrl+L)", ParaAlign::Left),
                        (Icon::AlignCenter, "Căn giữa (Ctrl+E)", ParaAlign::Center),
                        (Icon::AlignRight, "Căn phải (Ctrl+R)", ParaAlign::Right),
                        (
                            Icon::Justify,
                            "Căn đều hai bên (Ctrl+J)",
                            ParaAlign::Justify,
                        ),
                    ] {
                        if tool(ui, icon, tip, props.align == al, true).clicked() {
                            acts.push(Action::Align(al));
                        }
                    }
                    let now = props.line_spacing.unwrap_or(1.15);
                    let r = tool(ui, Icon::LineSpacing, "Giãn dòng", false, true);
                    egui::Popup::menu(&r).show(|ui| {
                        for x in SPACINGS {
                            let label = format!("{}", x).replace('.', ",");
                            if ui.selectable_label((x - now).abs() < 0.01, label).clicked() {
                                acts.push(Action::Spacing(x));
                                ui.close();
                            }
                        }
                    });
                });
            });
            group(ui, "Kiểu", |ui| {
                let current = style.as_deref().unwrap_or("Normal");
                for (k, row) in [&BUILTIN_STYLES[..3], &BUILTIN_STYLES[3..5]]
                    .into_iter()
                    .enumerate()
                {
                    ui.horizontal(|ui| {
                        for st in row {
                            let mut text = RichText::new(st.name_vi).size(13.0);
                            if st.bold {
                                text = text.family(theme::bold_ui());
                            }
                            if st.italic {
                                text = text.italics();
                            }
                            let b = egui::Button::selectable(current == st.id, text)
                                .min_size(vec2(104.0, 30.0));
                            if ui.add(b).clicked() {
                                acts.push(Action::Style(Some(st.id)));
                            }
                        }
                        if k == 1 {
                            let more = BUILTIN_STYLES[5..].iter().find(|s| s.id == current);
                            let label = more.map_or("Thêm kiểu", |s| s.name_vi);
                            let b = egui::Button::selectable(more.is_some(), label)
                                .min_size(vec2(104.0, 30.0));
                            let r = ui.add(b).on_hover_text("Tiêu đề phụ, Đề mục 4–6");
                            egui::Popup::menu(&r)
                                .id(Id::unique("more-styles"))
                                .show(|ui| {
                                    for st in &BUILTIN_STYLES[5..] {
                                        if ui.button(st.name_vi).clicked() {
                                            acts.push(Action::Style(Some(st.id)));
                                            ui.close();
                                        }
                                    }
                                });
                        }
                    });
                }
            });
            group(ui, "Chỉnh sửa", |ui| {
                if wide(ui, Icon::Find, "Tìm", "Tìm (Ctrl+F)").clicked() {
                    acts.push(Action::Find);
                }
                if wide(ui, Icon::Replace, "Thay thế", "Thay thế (Ctrl+H)").clicked() {
                    acts.push(Action::Replace);
                }
                if wide(ui, Icon::SelectAll, "Chọn tất cả", "Chọn tất cả (Ctrl+A)").clicked()
                {
                    acts.push(Action::SelectAll);
                }
            });
        });
    }

    // ---- Insert, Layout, References, Review and View

    fn insert_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let doc = self.session.doc();
        let in_image = doc
            .paragraph(self.editor.sel.head.para)
            .ok()
            .and_then(|p| p.image().cloned());
        let has_link = self.editor.link_at(doc).is_some();
        let mut open_table = false;
        ui.horizontal(|ui| {
            group(ui, "Trang", |ui| {
                push(
                    acts,
                    big(ui, Icon::PageBreak, "Ngắt trang", true)
                        .on_hover_text("Ngắt trang: phần sau con trỏ sang trang mới (Ctrl+Enter)")
                        .clicked(),
                    Action::PageBreak,
                );
            });
            group(ui, "Bảng", |ui| {
                let r = big(ui, Icon::Table, "Bảng", true).on_hover_text("Chèn bảng");
                egui::Popup::menu(&r)
                    .id(Id::unique("table-grid"))
                    .show(|ui| {
                        ui.label(RichText::new("Chọn số cột × hàng").size(12.5));
                        let id = Id::unique("table-grid-hover");
                        let mut hover: (usize, usize) =
                            ui.data(|d| d.get_temp(id)).unwrap_or((0, 0));
                        let mut picked = None;
                        ui.spacing_mut().item_spacing.y = 3.0;
                        for r in 1..=8 {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                                for c in 1..=10 {
                                    let (rect, resp) =
                                        ui.allocate_exact_size(vec2(16.0, 16.0), Sense::click());
                                    if resp.hovered() {
                                        hover = (r, c);
                                    }
                                    let on = r <= hover.0 && c <= hover.1;
                                    ui.painter().rect_filled(
                                        rect,
                                        2,
                                        if on { theme::PRIMARY_SOFT } else { theme::CARD },
                                    );
                                    ui.painter().rect_stroke(
                                        rect,
                                        2,
                                        Stroke::new(
                                            1.0,
                                            if on { theme::PRIMARY } else { theme::BORDER },
                                        ),
                                        egui::StrokeKind::Inside,
                                    );
                                    if resp.clicked() {
                                        picked = Some((r, c));
                                    }
                                }
                            });
                        }
                        ui.data_mut(|d| d.insert_temp(id, hover));
                        if hover.0 > 0 {
                            ui.label(format!("Bảng {} cột × {} hàng", hover.1, hover.0));
                        }
                        if let Some((r, c)) = picked {
                            acts.push(Action::Table(r, c));
                            ui.close();
                        }
                        if ui.button("Chèn bảng…").clicked() {
                            open_table = true;
                            ui.close();
                        }
                    });
            });
            group(ui, "Minh họa", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::Picture, "Ảnh", true)
                            .on_hover_text("Chèn ảnh PNG hoặc JPEG từ máy")
                            .clicked(),
                        Action::Picture,
                    );
                    if let Some(img) = &in_image {
                        ui.vertical(|ui| {
                            ui.add_space(6.0);
                            let name = ui.label(RichText::new("Rộng ảnh").size(12.0)).id;
                            let mut w = img.width_pt;
                            let r = ui.add(
                                egui::DragValue::new(&mut w)
                                    .range(10.0..=2000.0)
                                    .speed(1.0)
                                    .suffix(" pt"),
                            );
                            let r = r.labelled_by(name);
                            if r.changed() {
                                acts.push(Action::ImageWidth(w));
                            }
                            ui.label(
                                RichText::new(format!("Cao {:.0} pt", img.height_pt))
                                    .size(11.5)
                                    .color(theme::MUTED_FG),
                            );
                        });
                    }
                });
            });
            group(ui, "Liên kết", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::Link, "Liên kết", true)
                            .on_hover_text("Chèn hoặc sửa liên kết (Ctrl+K)")
                            .clicked(),
                        Action::Link,
                    );
                    if has_link {
                        push(
                            acts,
                            tool(ui, Icon::Close, "Bỏ liên kết", false, true).clicked(),
                            Action::RemoveLink,
                        );
                    }
                });
            });
            group(ui, "Đầu trang và chân trang", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::Header, "Đầu trang", true)
                            .on_hover_text(
                                "Sửa đầu trang, chân trang (hoặc bấm đúp vào lề trên, lề dưới)",
                            )
                            .clicked(),
                        Action::HeaderFooter,
                    );
                    push(
                        acts,
                        big(ui, Icon::Footer, "Chân trang", true).clicked(),
                        Action::HeaderFooter,
                    );
                    let r = big(ui, Icon::PageNumber, "Số trang", true);
                    egui::Popup::menu(&r)
                        .id(Id::unique("page-numbers"))
                        .show(|ui| {
                            for (label, place, align) in [
                                ("Đầu trang, giữa", NumberPlace::Header, ParaAlign::Center),
                                ("Đầu trang, phải", NumberPlace::Header, ParaAlign::Right),
                                ("Chân trang, giữa", NumberPlace::Footer, ParaAlign::Center),
                                ("Chân trang, phải", NumberPlace::Footer, ParaAlign::Right),
                                ("Bỏ số trang", NumberPlace::None, ParaAlign::Center),
                            ] {
                                if ui.button(label).clicked() {
                                    acts.push(Action::Numbers(place, align));
                                    ui.close();
                                }
                            }
                        });
                });
            });
            group(ui, "Ký hiệu", |ui| {
                ui.horizontal(|ui| {
                    let r = big(ui, Icon::Symbol, "Ký hiệu", true);
                    egui::Popup::menu(&r).id(Id::unique("symbols")).show(|ui| {
                        for row in SYMBOLS.chunks(8) {
                            ui.horizontal(|ui| {
                                for sym in row {
                                    let b = egui::Button::new(RichText::new(*sym).size(16.0))
                                        .min_size(vec2(30.0, 30.0));
                                    if ui.add(b).clicked() {
                                        acts.push(Action::Type((*sym).to_owned()));
                                        ui.close();
                                    }
                                }
                            });
                        }
                    });
                    let r = big(ui, Icon::Date, "Ngày giờ", true);
                    egui::Popup::menu(&r).id(Id::unique("date")).show(|ui| {
                        let now = chrono::Local::now();
                        for text in [
                            now.format("%d/%m/%Y").to_string(),
                            now.format("ngày %d tháng %m năm %Y").to_string(),
                            now.format("%d/%m/%Y %H:%M").to_string(),
                            now.format("%H:%M").to_string(),
                        ] {
                            if ui.button(&text).clicked() {
                                acts.push(Action::Type(text));
                                ui.close();
                            }
                        }
                    });
                });
            });
        });
        if open_table {
            self.dialog = Some(Dialog::Table { rows: 3, cols: 3 });
        }
    }

    /// The Design tab: the look of the whole document (WRD-F4.4).
    fn design_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let settings = self.session.doc().settings().clone();
        let base = &settings.base;
        let design = &settings.design;
        let d = Action::Design;
        let hex = crate::editor::hex;
        ui.horizontal(|ui| {
            group(ui, "Định dạng tài liệu", |ui| {
                ui.horizontal(|ui| {
                    let r = big(ui, Icon::FormatPainter, "Chủ đề", true)
                        .on_hover_text("Phông, cỡ chữ thân bài và màu đề mục đi cùng nhau");
                    egui::Popup::menu(&r).id(Id::unique("themes")).show(|ui| {
                        for (name, font, size, color) in THEMES {
                            let on = base.font.as_deref().unwrap_or(DEFAULT_FONT) == font
                                && base.heading_color == color;
                            let tip = format!("{font} {} pt", num(size));
                            if swatch(ui, color, name, on).on_hover_text(tip).clicked() {
                                acts.push(d(json!({
                                    "font": font,
                                    "size": size,
                                    "heading_color": color.map(hex),
                                })));
                                ui.close();
                            }
                        }
                    });
                    let r = big(ui, Icon::FontColor, "Bộ màu", true)
                        .on_hover_text("Màu của tiêu đề và các đề mục");
                    egui::Popup::menu(&r)
                        .id(Id::unique("colour-sets"))
                        .show(|ui| {
                            for (name, color) in HEADING_COLORS {
                                if swatch(ui, color, name, base.heading_color == color).clicked() {
                                    acts.push(d(json!({"heading_color": color.map(hex)})));
                                    ui.close();
                                }
                            }
                        });
                    let r = big(ui, Icon::Grow, "Bộ phông", true)
                        .on_hover_text("Phông chữ của thân bài và đề mục");
                    egui::Popup::menu(&r)
                        .id(Id::unique("font-sets"))
                        .show(|ui| {
                            let now = base.font.as_deref().unwrap_or(DEFAULT_FONT);
                            for font in FONT_SETS {
                                if ui.selectable_label(now == font, font).clicked() {
                                    acts.push(d(json!({"font": font})));
                                    ui.close();
                                }
                            }
                        });
                });
            });
            group(ui, "Nền trang", |ui| {
                ui.horizontal(|ui| {
                    let r = big(ui, Icon::OnePage, "Hình mờ", true)
                        .on_hover_text("Chữ mờ nằm sau nội dung của mọi trang");
                    egui::Popup::menu(&r)
                        .id(Id::unique("watermarks"))
                        .show(|ui| {
                            let now = design.watermark.as_ref().map(|w| w.text.as_str());
                            for text in WATERMARKS {
                                if ui.selectable_label(now == Some(text), text).clicked() {
                                    acts.push(d(
                                        json!({"watermark": text, "watermark_layout": "diagonal"}),
                                    ));
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.button("Hình mờ tùy chỉnh…").clicked() {
                                acts.push(Action::Watermark);
                                ui.close();
                            }
                            if ui
                                .add_enabled(now.is_some(), egui::Button::new("Bỏ hình mờ"))
                                .clicked()
                            {
                                acts.push(d(json!({"watermark": ""})));
                                ui.close();
                            }
                        });
                    let r = big(ui, Icon::Highlight, "Màu trang", true)
                        .on_hover_text("Màu nền của trang, khi xem và trong tệp");
                    egui::Popup::menu(&r)
                        .id(Id::unique("page-colours"))
                        .show(|ui| {
                            if swatch(ui, None, "Không màu", design.page_color.is_none()).clicked()
                            {
                                acts.push(d(json!({"page_color": null})));
                                ui.close();
                            }
                            for (name, c) in PAGE_COLORS {
                                if swatch(ui, Some(c), name, design.page_color == Some(c)).clicked()
                                {
                                    acts.push(d(json!({"page_color": hex(c)})));
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.button("Màu khác…").clicked() {
                                acts.push(Action::PageColor);
                                ui.close();
                            }
                        });
                    let r = big(ui, Icon::Margins, "Viền trang", true)
                        .on_hover_text("Đường viền quanh mỗi trang");
                    egui::Popup::menu(&r)
                        .id(Id::unique("page-borders"))
                        .show(|ui| {
                            // The border takes the headings' colour, black without one.
                            let ink = hex(base.heading_color.unwrap_or([0, 0, 0]));
                            let line = design.border.map(|b| (b.line, b.width_pt));
                            for (label, value, width) in [
                                ("Viền đơn", "single", 0.75),
                                ("Viền đậm", "single", 3.0),
                                ("Viền đôi", "double", 0.75),
                            ] {
                                let kind = if value == "double" {
                                    BorderLine::Double
                                } else {
                                    BorderLine::Single
                                };
                                if ui
                                    .selectable_label(line == Some((kind, width)), label)
                                    .clicked()
                                {
                                    acts.push(d(json!({
                                        "border": value,
                                        "border_width": width,
                                        "border_color": ink,
                                    })));
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.button("Tùy chỉnh viền trang…").clicked() {
                                acts.push(Action::PageBorder);
                                ui.close();
                            }
                            if ui
                                .add_enabled(line.is_some(), egui::Button::new("Không viền"))
                                .clicked()
                            {
                                acts.push(d(json!({"border": "none"})));
                                ui.close();
                            }
                        });
                });
            });
        });
    }

    fn layout_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let doc = self.session.doc();
        let page = doc.settings().page.clone();
        let props = self.editor.current_props(doc);
        let in_table = self.editor.cell(doc).is_some();
        let mut custom = false;
        ui.horizontal(|ui| {
            group(ui, "Thiết lập trang", |ui| {
                ui.horizontal(|ui| {
                    let r = big(ui, Icon::Margins, "Lề", true);
                    egui::Popup::menu(&r).id(Id::unique("margins")).show(|ui| {
                        for (name, m) in MARGINS {
                            let label = format!(
                                "{name}\nTrên {} · Dưới {} · Trái {} · Phải {} mm",
                                num(m[0]),
                                num(m[1]),
                                num(m[2]),
                                num(m[3])
                            );
                            if ui.button(label).clicked() {
                                acts.push(Action::Margins(m));
                                ui.close();
                            }
                        }
                        if ui.button("Lề tùy chỉnh…").clicked() {
                            custom = true;
                            ui.close();
                        }
                    });
                    let r = big(ui, Icon::Orientation, "Hướng", true);
                    egui::Popup::menu(&r)
                        .id(Id::unique("orientation"))
                        .show(|ui| {
                            for (label, value, on) in [
                                ("Dọc", "portrait", !page.landscape()),
                                ("Ngang", "landscape", page.landscape()),
                            ] {
                                if ui.selectable_label(on, label).clicked() {
                                    acts.push(Action::Page(json!({"orientation": value})));
                                    ui.close();
                                }
                            }
                        });
                    let r = big(ui, Icon::PaperSize, "Khổ giấy", true);
                    egui::Popup::menu(&r).id(Id::unique("paper")).show(|ui| {
                        for (size, label) in PAPERS {
                            if ui.button(label).clicked() {
                                acts.push(Action::Page(json!({"size": size})));
                                ui.close();
                            }
                        }
                    });
                    push(
                        acts,
                        big(ui, Icon::PageBreak, "Ngắt trang", true)
                            .on_hover_text("Ngắt trang (Ctrl+Enter)")
                            .clicked(),
                        Action::PageBreak,
                    );
                });
            });
            group(ui, "Giãn đoạn", |ui| {
                egui::Grid::new("para-spacing")
                    .num_columns(2)
                    .spacing(vec2(6.0, 4.0))
                    .show(ui, |ui| {
                        let name = ui.label(RichText::new("Trước").size(12.5)).id;
                        let mut before = props.space_before.unwrap_or(0.0);
                        if ui
                            .add(
                                egui::DragValue::new(&mut before)
                                    .range(0.0..=1584.0)
                                    .speed(1.0)
                                    .suffix(" pt"),
                            )
                            .labelled_by(name)
                            .on_hover_text("Khoảng cách trước đoạn")
                            .changed()
                        {
                            acts.push(Action::ParaSpacing(Some(before), None));
                        }
                        ui.end_row();
                        let name = ui.label(RichText::new("Sau").size(12.5)).id;
                        let mut after = props.space_after.unwrap_or(6.0);
                        if ui
                            .add(
                                egui::DragValue::new(&mut after)
                                    .range(0.0..=1584.0)
                                    .speed(1.0)
                                    .suffix(" pt"),
                            )
                            .labelled_by(name)
                            .on_hover_text("Khoảng cách sau đoạn")
                            .changed()
                        {
                            acts.push(Action::ParaSpacing(None, Some(after)));
                        }
                        ui.end_row();
                    });
            });
            group(ui, "Thụt lề", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        tool(ui, Icon::IndentLess, "Giảm thụt lề", false, true).clicked(),
                        Action::Indent(-1),
                    );
                    push(
                        acts,
                        tool(ui, Icon::IndentMore, "Tăng thụt lề", false, true).clicked(),
                        Action::Indent(1),
                    );
                });
                ui.label(
                    RichText::new(format!("Mức {}", props.indent))
                        .size(12.0)
                        .color(theme::MUTED_FG),
                );
            });
            if in_table {
                group(ui, "Bảng", |ui| {
                    ui.horizontal(|ui| {
                        for (icon, tip, a) in [
                            (
                                Icon::RowAdd,
                                "Chèn hàng phía trên",
                                Action::TableOp("table.insert_row", Some(("below", false))),
                            ),
                            (
                                Icon::RowAdd,
                                "Chèn hàng phía dưới",
                                Action::TableOp("table.insert_row", Some(("below", true))),
                            ),
                            (
                                Icon::ColAdd,
                                "Chèn cột bên trái",
                                Action::TableOp("table.insert_col", Some(("right", false))),
                            ),
                            (
                                Icon::ColAdd,
                                "Chèn cột bên phải",
                                Action::TableOp("table.insert_col", Some(("right", true))),
                            ),
                        ] {
                            if tool_accent(
                                ui,
                                icon,
                                tip,
                                false,
                                true,
                                theme::PRIMARY,
                                vec2(32.0, 30.0),
                            )
                            .clicked()
                            {
                                acts.push(a);
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        for (icon, tip, a) in [
                            (
                                Icon::RowDelete,
                                "Xóa hàng",
                                Action::TableOp("table.delete_row", None),
                            ),
                            (
                                Icon::ColDelete,
                                "Xóa cột",
                                Action::TableOp("table.delete_col", None),
                            ),
                            (
                                Icon::TableDelete,
                                "Xóa bảng",
                                Action::TableOp("table.delete", None),
                            ),
                        ] {
                            if tool_accent(
                                ui,
                                icon,
                                tip,
                                false,
                                true,
                                theme::DANGER_FG,
                                vec2(32.0, 30.0),
                            )
                            .clicked()
                            {
                                acts.push(a);
                            }
                        }
                    });
                });
            }
            ui.vertical(|ui| {
                ui.add_space(8.0);
                let orient = if page.landscape() { "ngang" } else { "dọc" };
                ui.label(
                    RichText::new(format!(
                        "Trang {} × {} cm, {orient}",
                        num(page.width_mm / 10.0),
                        num(page.height_mm / 10.0)
                    ))
                    .size(12.5)
                    .color(theme::MUTED_FG),
                );
                ui.label(
                    RichText::new(format!(
                        "Lề trên {} · dưới {} · trái {} · phải {} mm",
                        num(page.top_mm),
                        num(page.bottom_mm),
                        num(page.left_mm),
                        num(page.right_mm)
                    ))
                    .size(12.5)
                    .color(theme::MUTED_FG),
                );
            });
        });
        if custom {
            self.dialog = Some(Dialog::Margins([
                page.top_mm,
                page.bottom_mm,
                page.left_mm,
                page.right_mm,
            ]));
        }
    }

    fn references_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let has_toc = self
            .session
            .doc()
            .paragraphs()
            .any(|p| p.style() == Some(vw_engine::TOC_TITLE_STYLE));
        ui.horizontal(|ui| {
            group(ui, "Mục lục", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::Toc, "Mục lục", !has_toc)
                            .on_hover_text(
                                "Chèn mục lục sau đoạn có con trỏ, từ các đoạn kiểu Đề mục 1–3",
                            )
                            .on_disabled_hover_text("Tài liệu đã có mục lục: dùng Cập nhật")
                            .clicked(),
                        Action::Toc,
                    );
                    push(
                        acts,
                        big(ui, Icon::TocUpdate, "Cập nhật", has_toc)
                            .on_hover_text("Cập nhật mục lục theo các đề mục hiện có")
                            .on_disabled_hover_text("Chưa có mục lục")
                            .clicked(),
                        Action::Toc,
                    );
                });
            });
            group(ui, "Chú thích cuối trang", |ui| {
                push(
                    acts,
                    big(ui, Icon::Footnote, "Chèn", true)
                        .on_hover_text("Chèn chú thích cuối trang tại con trỏ (Ctrl+Alt+F)")
                        .clicked(),
                    Action::Footnote,
                );
            });
            group(ui, "Chú thích hình, bảng", |ui| {
                push(
                    acts,
                    big(ui, Icon::Caption, "Chèn", true)
                        .on_hover_text(
                            "Chèn chú thích “Hình 1.”, “Bảng 1.” sau đoạn có con trỏ; số tự đếm",
                        )
                        .clicked(),
                    Action::Caption,
                );
            });
        });
    }

    fn review_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let tracking = self.session.tracking();
        let in_comment = self.editor.comment_at(self.session.doc()).is_some();
        let has_revisions = self
            .session
            .doc()
            .paragraphs()
            .any(|p| !p.revisions().is_empty());
        let mut name_changed = false;
        ui.horizontal(|ui| {
            group(ui, "Kiểm tra", |ui| {
                push(
                    acts,
                    big(ui, Icon::WordCount, "Đếm từ", true)
                        .on_hover_text("Số trang, từ, ký tự và đoạn")
                        .clicked(),
                    Action::WordCount,
                );
            });
            group(ui, "Bình luận", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::Comment, "Bình luận", true)
                            .on_hover_text(
                                "Bình luận về chữ đang chọn, hoặc từ có con trỏ (Ctrl+Alt+M)",
                            )
                            .clicked(),
                        Action::Comment,
                    );
                    ui.vertical(|ui| {
                        push(
                            acts,
                            tool(
                                ui,
                                Icon::CommentDelete,
                                "Xóa bình luận có con trỏ",
                                false,
                                in_comment,
                            )
                            .clicked(),
                            Action::DeleteComment,
                        );
                        push(
                            acts,
                            tool(
                                ui,
                                Icon::Comments,
                                "Hiện ngăn bình luận",
                                self.show_comments,
                                true,
                            )
                            .clicked(),
                            Action::Comments,
                        );
                    });
                });
            });
            group(ui, "Theo dõi", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big_on(ui, Icon::Track, "Theo dõi", tracking)
                            .on_hover_text(TRACK_TIP)
                            .clicked(),
                        Action::Tracking,
                    );
                    ui.vertical(|ui| {
                        ui.add_space(6.0);
                        let name = ui.label(RichText::new("Tên tác giả").size(12.0)).id;
                        name_changed = ui
                            .add(
                                egui::TextEdit::singleline(&mut self.user_name)
                                    .desired_width(110.0),
                            )
                            .labelled_by(name)
                            .changed();
                    });
                });
            });
            group(ui, "Thay đổi", |ui| {
                ui.horizontal(|ui| {
                    let r = big(ui, Icon::Accept, "Chấp nhận", has_revisions);
                    egui::Popup::menu(&r).id(Id::unique("accept")).show(|ui| {
                        if ui.button("Chấp nhận thay đổi ở đoạn này").clicked() {
                            acts.push(Action::Review(true, false));
                            ui.close();
                        }
                        if ui.button("Chấp nhận mọi thay đổi").clicked() {
                            acts.push(Action::Review(true, true));
                            ui.close();
                        }
                    });
                    let r = big(ui, Icon::Reject, "Từ chối", has_revisions);
                    egui::Popup::menu(&r).id(Id::unique("reject")).show(|ui| {
                        if ui.button("Từ chối thay đổi ở đoạn này").clicked() {
                            acts.push(Action::Review(false, false));
                            ui.close();
                        }
                        if ui.button("Từ chối mọi thay đổi").clicked() {
                            acts.push(Action::Review(false, true));
                            ui.close();
                        }
                    });
                });
            });
        });
        if name_changed {
            self.session.set_user_name(&self.user_name);
        }
    }

    /// The picked picture's tab: size, crop, turn and flip, wrapping and place, description.
    fn picture_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let Some(img) = self
            .page
            .picked
            .and_then(|id| self.session.doc().paragraph(id).ok())
            .and_then(|p| p.image().cloned())
        else {
            return;
        };
        let pic = |a: PicAct| Action::Pic(a);
        ui.horizontal(|ui| {
            group(ui, "Điều chỉnh", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::ClearFormat, "Đặt lại ảnh", true)
                            .on_hover_text("Bỏ cắt, xoay, lật và về cỡ gốc")
                            .clicked(),
                        pic(PicAct::Reset),
                    );
                    push(
                        acts,
                        big(ui, Icon::Comment, "Văn bản thay thế", true)
                            .on_hover_text(
                                "Mô tả ảnh cho người dùng trình đọc màn hình; được lưu vào tệp",
                            )
                            .clicked(),
                        pic(PicAct::Alt),
                    );
                });
            });
            group(ui, "Sắp xếp", |ui| {
                ui.horizontal(|ui| {
                    let r = big(ui, Icon::Justify, "Bao chữ", true)
                        .on_hover_text("Chữ chạy quanh ảnh thế nào");
                    egui::Popup::menu(&r).id(Id::unique("pic-wrap")).show(|ui| {
                        for (w, label) in WRAPS {
                            if ui.selectable_label(img.wrap == w, label).clicked() {
                                acts.push(pic(PicAct::Wrap(w)));
                                ui.close();
                            }
                        }
                    });
                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            for (icon, tip, al) in [
                                (Icon::AlignLeft, "Ảnh sát lề trái", ParaAlign::Left),
                                (Icon::AlignCenter, "Ảnh ở giữa", ParaAlign::Center),
                                (Icon::AlignRight, "Ảnh sát lề phải", ParaAlign::Right),
                            ] {
                                push(
                                    acts,
                                    tool(ui, icon, tip, false, true).clicked(),
                                    pic(PicAct::Align(al)),
                                );
                            }
                        });
                        ui.horizontal(|ui| {
                            push(
                                acts,
                                tool(ui, Icon::Redo, "Xoay phải 90°", false, true).clicked(),
                                pic(PicAct::Turn(1)),
                            );
                            push(
                                acts,
                                tool(ui, Icon::Undo, "Xoay trái 90°", false, true).clicked(),
                                pic(PicAct::Turn(-1)),
                            );
                            push(
                                acts,
                                ui.small_button("Lật ngang").clicked(),
                                pic(PicAct::FlipH),
                            );
                            push(
                                acts,
                                ui.small_button("Lật dọc").clicked(),
                                pic(PicAct::FlipV),
                            );
                        });
                    });
                });
            });
            group(ui, "Kích thước", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big_on(ui, Icon::Cut, "Cắt ảnh", self.page.cropping)
                            .on_hover_text("Kéo các vạch đen ở mép ảnh để cắt; Enter để xong")
                            .clicked(),
                        pic(PicAct::Crop),
                    );
                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        egui::Grid::new("pic-size").num_columns(2).show(ui, |ui| {
                            let mut w = img.width_pt;
                            let name = ui.label(RichText::new("Rộng").size(12.0)).id;
                            let r = ui
                                .add(
                                    egui::DragValue::new(&mut w)
                                        .range(1.0..=2000.0)
                                        .speed(1.0)
                                        .suffix(" pt"),
                                )
                                .labelled_by(name);
                            if r.changed() {
                                acts.push(pic(PicAct::Size(Some(w), None)));
                            }
                            ui.end_row();
                            let mut h = img.height_pt;
                            let name = ui.label(RichText::new("Cao").size(12.0)).id;
                            let r = ui
                                .add(
                                    egui::DragValue::new(&mut h)
                                        .range(1.0..=2000.0)
                                        .speed(1.0)
                                        .suffix(" pt"),
                                )
                                .labelled_by(name);
                            if r.changed() {
                                acts.push(pic(PicAct::Size(None, Some(h))));
                            }
                            ui.end_row();
                        });
                    });
                    push(
                        acts,
                        big(ui, Icon::Close, "Xóa ảnh", true).clicked(),
                        pic(PicAct::Delete),
                    );
                });
            });
        });
    }

    fn view_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            group(ui, "Hiện", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big_on(ui, Icon::NavPane, "Điều hướng", self.show_nav)
                            .on_hover_text("Ngăn điều hướng: danh sách đề mục, bấm để tới")
                            .clicked(),
                        Action::Nav,
                    );
                    push(
                        acts,
                        big_on(ui, Icon::Marks, "Ký tự ẩn", self.page.show_marks)
                            .on_hover_text("Hiện dấu cuối đoạn ¶ và ngắt trang")
                            .clicked(),
                        Action::ShowMarks,
                    );
                    push(
                        acts,
                        big_on(ui, Icon::Comments, "Bình luận", self.show_comments)
                            .on_hover_text("Ngăn bình luận")
                            .clicked(),
                        Action::Comments,
                    );
                });
            });
            group(ui, "Thu phóng", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::ZoomOut, "Thu nhỏ", true).clicked(),
                        Action::ZoomOut,
                    );
                    push(
                        acts,
                        big(ui, Icon::ZoomIn, "Phóng to", true).clicked(),
                        Action::ZoomIn,
                    );
                    push(
                        acts,
                        big(ui, Icon::ZoomReset, "100%", true).clicked(),
                        Action::Zoom100,
                    );
                    push(
                        acts,
                        big(ui, Icon::OnePage, "Một trang", true)
                            .on_hover_text("Vừa một trang trong cửa sổ")
                            .clicked(),
                        Action::ZoomOnePage,
                    );
                    push(
                        acts,
                        big(ui, Icon::PageWidth, "Vừa rộng", true)
                            .on_hover_text("Trang vừa bề rộng cửa sổ")
                            .clicked(),
                        Action::ZoomPageWidth,
                    );
                });
            });
        });
    }

    // ---- side panes

    fn nav_pane(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        ui.add_space(8.0);
        ui.label(RichText::new("Điều hướng").strong().color(theme::HEADING));
        ui.add_space(4.0);
        let list = headings(self.session.doc());
        if list.is_empty() {
            ui.label(
                RichText::new("Chưa có đề mục. Dùng kiểu Đề mục 1–3 ở thẻ Trang chủ để tạo.")
                    .size(12.5)
                    .color(theme::MUTED_FG),
            );
            return;
        }
        let here = self.editor.sel.head.para;
        egui::ScrollArea::vertical()
            .id_salt("nav-scroll")
            .show(ui, |ui| {
                for (level, text, id) in list {
                    ui.horizontal(|ui| {
                        ui.add_space(f32::from(level.saturating_sub(1)) * 14.0);
                        let mut t = RichText::new(text).size(13.0);
                        if level == 1 {
                            t = t.family(theme::bold_ui());
                        }
                        if ui.selectable_label(id == here, t).clicked() {
                            acts.push(Action::GoTo(id, 0));
                        }
                    });
                }
            });
    }

    fn comments_pane(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        ui.add_space(8.0);
        ui.label(RichText::new("Bình luận").strong().color(theme::HEADING));
        ui.add_space(4.0);
        let doc = self.session.doc();
        if doc.comments().is_empty() {
            ui.label(
                RichText::new("Chưa có bình luận. Chọn chữ rồi bấm Bình luận ở thẻ Xem lại.")
                    .size(12.5)
                    .color(theme::MUTED_FG),
            );
            return;
        }
        let here = self.editor.comment_at(doc);
        let order: Vec<BlockId> = doc.block_ids().collect();
        let mut list: Vec<&vw_doc::Comment> = doc.comments().iter().collect();
        list.sort_by_key(|c| (order.iter().position(|p| *p == c.para), c.start));
        egui::ScrollArea::vertical()
            .id_salt("comments-scroll")
            .show(ui, |ui| {
                for c in list {
                    let quoted = doc
                        .paragraph(c.para)
                        .ok()
                        .and_then(|p| p.text().get(c.start..c.end))
                        .unwrap_or_default()
                        .to_owned();
                    let fill = if here == Some(c.id) {
                        theme::PRIMARY_SOFT
                    } else {
                        theme::CARD
                    };
                    egui::Frame::new()
                        .fill(fill)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .corner_radius(8)
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(&c.author).strong().size(12.5));
                            if !quoted.is_empty() {
                                ui.label(
                                    RichText::new(format!("“{quoted}”"))
                                        .italics()
                                        .size(12.0)
                                        .color(theme::MUTED_FG),
                                );
                            }
                            ui.label(RichText::new(&c.text).size(13.0));
                            ui.horizontal(|ui| {
                                if ui.small_button("Tới chỗ này").clicked() {
                                    acts.push(Action::GoTo(c.para, c.start));
                                }
                                if ui.small_button("Xóa").clicked() {
                                    acts.push(Action::DeleteCommentId(c.id));
                                }
                            });
                        });
                    ui.add_space(6.0);
                }
            });
    }

    // ---- dialogs

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.dialog.clone() else {
            return;
        };
        let mut ok = false;
        let mut cancel = false;
        let title = match &d {
            Dialog::Table { .. } => "Chèn bảng",
            Dialog::Link { .. } => "Liên kết",
            Dialog::HeaderFooter { .. } => "Đầu trang, chân trang và số trang",
            Dialog::Margins(_) => "Lề tùy chỉnh",
            Dialog::Note(_) => "Chú thích cuối trang",
            Dialog::Comment(_) => "Bình luận mới",
            Dialog::Caption { .. } => "Chèn chú thích hình, bảng",
            Dialog::WordCount => "Đếm từ",
            Dialog::Alt(_) => "Văn bản thay thế",
            Dialog::Watermark { .. } => "Hình mờ tùy chỉnh",
            Dialog::PageBorder(_) => "Viền trang tùy chỉnh",
            Dialog::PageColor(..) => "Màu trang",
        };
        let wide = matches!(d, Dialog::PageBorder(_));
        let paper =
            (self.session.doc().settings().design.page_color).map_or(theme::CARD, theme::rgb);
        let stats = word_stats(self.session.doc());
        let pages = self.pages;
        let sel_empty = self.editor.sel.is_empty();
        let author = self.session.user_name().to_owned();
        egui::Modal::new(Id::unique("vw-dialog")).show(ctx, |ui| {
            ui.set_width(if wide { 640.0 } else { 440.0 });
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.heading(title);
            ui.add_space(4.0);
            let mut first_field = None;
            match &mut d {
                Dialog::Table { rows, cols } => {
                    egui::Grid::new("dlg-table").num_columns(2).show(ui, |ui| {
                        let name = ui.label("Số cột").id;
                        ui.add(egui::DragValue::new(cols).range(1..=63))
                            .labelled_by(name);
                        ui.end_row();
                        let name = ui.label("Số hàng").id;
                        ui.add(egui::DragValue::new(rows).range(1..=500))
                            .labelled_by(name);
                        ui.end_row();
                    });
                }
                Dialog::Link { url, text } => {
                    egui::Grid::new("dlg-link").num_columns(2).show(ui, |ui| {
                        let name = ui.label("Địa chỉ").id;
                        let field = egui::TextEdit::singleline(url)
                            .desired_width(320.0)
                            .hint_text("https://… hoặc mailto:…");
                        first_field = Some(ui.add(field).labelled_by(name));
                        ui.end_row();
                        let name = ui.label("Chữ hiển thị").id;
                        ui.add_enabled(
                            sel_empty,
                            egui::TextEdit::singleline(text)
                                .desired_width(320.0)
                                .hint_text("Để trống: hiện địa chỉ"),
                        )
                        .labelled_by(name);
                        ui.end_row();
                    });
                }
                Dialog::HeaderFooter {
                    header,
                    footer,
                    numbers,
                    align,
                    first,
                } => {
                    let two_lines = |text| {
                        egui::TextEdit::multiline(text)
                            .desired_rows(2)
                            .desired_width(400.0)
                    };
                    let name = ui.label("Đầu trang").id;
                    first_field = Some(ui.add(two_lines(header)).labelled_by(name));
                    let name = ui.label("Chân trang").id;
                    ui.add(two_lines(footer)).labelled_by(name);
                    ui.horizontal(|ui| {
                        let name = ui.label("Số trang").id;
                        egui::ComboBox::from_id_salt("dlg-numbers")
                            .selected_text(match numbers {
                                NumberPlace::None => "Không đánh số",
                                NumberPlace::Header => "Ở đầu trang",
                                NumberPlace::Footer => "Ở chân trang",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(numbers, NumberPlace::None, "Không đánh số");
                                ui.selectable_value(numbers, NumberPlace::Header, "Ở đầu trang");
                                ui.selectable_value(numbers, NumberPlace::Footer, "Ở chân trang");
                            })
                            .response
                            .labelled_by(name);
                        let name = ui.label("Canh số trang").id;
                        egui::ComboBox::from_id_salt("dlg-align")
                            .selected_text(match align {
                                ParaAlign::Left => "Trái",
                                ParaAlign::Right => "Phải",
                                _ => "Giữa",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(align, ParaAlign::Left, "Trái");
                                ui.selectable_value(align, ParaAlign::Center, "Giữa");
                                ui.selectable_value(align, ParaAlign::Right, "Phải");
                            })
                            .response
                            .labelled_by(name);
                    });
                    ui.checkbox(first, "Đánh số cả trang đầu");
                }
                Dialog::Margins(m) => {
                    egui::Grid::new("dlg-margins")
                        .num_columns(4)
                        .show(ui, |ui| {
                            for (k, side) in ["Trên", "Dưới", "Trái", "Phải"].iter().enumerate()
                            {
                                let name = ui.label(*side).id;
                                ui.add(
                                    egui::DragValue::new(&mut m[k])
                                        .range(0.0..=200.0)
                                        .speed(0.5)
                                        .suffix(" mm"),
                                )
                                .labelled_by(name);
                                if k % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                }
                Dialog::PageBorder(b) => page_border_form(ui, b, paper),
                Dialog::PageColor(text, picked) => {
                    ui.horizontal(|ui| {
                        let name = ui.label("Mã màu").id;
                        let field = egui::TextEdit::singleline(text)
                            .desired_width(120.0)
                            .hint_text("#E8F4EA");
                        let r = ui.add(field).labelled_by(name);
                        if r.changed()
                            && let Some(c) = parse_hex(text)
                        {
                            *picked = c;
                        }
                        first_field = Some(r);
                        if ui
                            .color_edit_button_srgb(picked)
                            .on_hover_text("Chọn trên bảng màu")
                            .changed()
                        {
                            *text = crate::editor::hex(*picked);
                        }
                    });
                    if parse_hex(text).is_none() {
                        ui.label(
                            RichText::new("Nhập mã màu dạng #RRGGBB, ví dụ #E8F4EA.")
                                .size(12.5)
                                .color(theme::UNSAVED_FG),
                        );
                    }
                }
                Dialog::Watermark { text, diagonal } => {
                    let name = ui.label("Chữ hình mờ").id;
                    let field = egui::TextEdit::singleline(text)
                        .desired_width(400.0)
                        .hint_text("Ví dụ: BẢN NHÁP, MẬT, TÀI LIỆU NỘI BỘ");
                    first_field = Some(ui.add(field).labelled_by(name));
                    ui.checkbox(diagonal, "Chéo trang");
                }
                Dialog::Alt(text) => {
                    let name = ui.label("Mô tả ảnh").id;
                    let field = egui::TextEdit::multiline(text)
                        .desired_rows(3)
                        .desired_width(400.0)
                        .hint_text("Ảnh cho thấy gì, cho người dùng trình đọc màn hình");
                    first_field = Some(ui.add(field).labelled_by(name));
                }
                Dialog::Note(text) => {
                    let name = ui
                        .label("Nội dung chú thích (ghi nguồn, giải thích thêm)")
                        .id;
                    let field = egui::TextEdit::multiline(text)
                        .desired_rows(3)
                        .desired_width(400.0);
                    first_field = Some(ui.add(field).labelled_by(name));
                }
                Dialog::Comment(text) => {
                    let name = ui.label(format!("Bình luận của {author}")).id;
                    let field = egui::TextEdit::multiline(text)
                        .desired_rows(3)
                        .desired_width(400.0);
                    first_field = Some(ui.add(field).labelled_by(name));
                }
                Dialog::Caption { label, text } => {
                    ui.horizontal(|ui| {
                        let name = ui.label("Nhãn");
                        egui::ComboBox::from_id_salt("dlg-caption")
                            .selected_text(label.as_str())
                            .show_ui(ui, |ui| {
                                for l in CAPTION_LABELS {
                                    ui.selectable_value(label, l.to_owned(), l);
                                }
                            })
                            .response
                            .labelled_by(name.id);
                    });
                    let name = ui.label("Tên hình, bảng").id;
                    let field = egui::TextEdit::singleline(text)
                        .desired_width(400.0)
                        .hint_text("Ví dụ: Sơ đồ hệ thống");
                    first_field = Some(ui.add(field).labelled_by(name));
                }
                Dialog::WordCount => {
                    egui::Grid::new("dlg-count")
                        .num_columns(2)
                        .spacing(vec2(24.0, 6.0))
                        .show(ui, |ui| {
                            for (k, v) in [
                                ("Trang", pages),
                                ("Từ", stats.words),
                                ("Ký tự (không kể dấu cách)", stats.chars_no_spaces),
                                ("Ký tự (kể cả dấu cách)", stats.chars),
                                ("Đoạn", stats.paragraphs),
                            ] {
                                ui.label(k);
                                ui.label(RichText::new(v.to_string()).strong());
                                ui.end_row();
                            }
                        });
                }
            }
            let focused = Id::unique("vw-dialog-focused");
            if let Some(f) = first_field
                && ui.data(|m| m.get_temp::<bool>(focused)).is_none()
            {
                f.request_focus();
                ui.data_mut(|m| m.insert_temp(focused, true));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if matches!(d, Dialog::WordCount) {
                    ok = ui.button("Đóng").clicked();
                } else {
                    ok = ui
                        .add(
                            egui::Button::new(RichText::new("Đồng ý").color(Color32::WHITE))
                                .fill(theme::PRIMARY)
                                .min_size(vec2(80.0, 30.0)),
                        )
                        .clicked();
                    cancel = ui.button("Hủy").clicked();
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                cancel = true;
            }
        });
        if !ok && !cancel {
            self.dialog = Some(d);
            return;
        }
        self.dialog = None;
        ctx.data_mut(|m| m.remove::<bool>(Id::unique("vw-dialog-focused")));
        self.focus_page = true;
        if cancel {
            return;
        }
        let s = &mut self.session;
        let ed = &mut self.editor;
        let done = match d {
            Dialog::Table { rows, cols } => ed.insert_table(s, rows, cols),
            Dialog::Link { url, text } => ed.set_link(s, &url, &text),
            Dialog::HeaderFooter {
                header,
                footer,
                numbers,
                align,
                first,
            } => {
                let numbers = match numbers {
                    NumberPlace::None => "none",
                    NumberPlace::Header => "header",
                    NumberPlace::Footer => "footer",
                };
                let align = match align {
                    ParaAlign::Left => "left",
                    ParaAlign::Right => "right",
                    _ => "center",
                };
                s.run(
                    "page.header_footer",
                    &json!({
                        "header": header.trim_end(),
                        "footer": footer.trim_end(),
                        "numbers": numbers,
                        "number_align": align,
                        "number_first_page": first,
                    }),
                    &Origin::User,
                )
                .map(|_| ())
            }
            Dialog::Margins(m) => s
                .run(
                    "page.setup",
                    &json!({"top": m[0], "bottom": m[1], "left": m[2], "right": m[3]}),
                    &Origin::User,
                )
                .map(|_| ()),
            Dialog::Note(text) => ed.insert_note(s, &text),
            Dialog::Comment(text) => ed.add_comment(s, &text),
            Dialog::Caption { label, text } => ed.insert_caption(s, &label, &text),
            Dialog::WordCount => Ok(()),
            Dialog::Alt(text) => match self.page.picked {
                Some(id) => ed
                    .picture(s, id, "image.set", json!({"alt": text}))
                    .map(|_| ()),
                None => Ok(()),
            },
            Dialog::PageBorder(b) => {
                let line = BORDER_LINE_NAMES
                    .iter()
                    .find(|(l, _)| *l == b.line)
                    .map_or("single", |(_, n)| n);
                let pages = match b.pages {
                    BorderPages::All => "all",
                    BorderPages::FirstOnly => "first",
                    BorderPages::AllButFirst => "not_first",
                };
                s.run(
                    "design.set",
                    &json!({
                        "border": line,
                        "border_color": crate::editor::hex(b.color),
                        "border_width": b.width_pt,
                        "border_shadow": b.shadow,
                        "border_space": b.space_pt,
                        "border_pages": pages,
                    }),
                    &Origin::User,
                )
                .map(|_| ())
            }
            Dialog::PageColor(text, _) => match parse_hex(&text) {
                Some(c) => s
                    .run(
                        "design.set",
                        &json!({"page_color": crate::editor::hex(c)}),
                        &Origin::User,
                    )
                    .map(|_| ()),
                None => {
                    self.say(ctx, "Mã màu phải có dạng #RRGGBB, ví dụ #E8F4EA.", true);
                    return;
                }
            },
            Dialog::Watermark { text, diagonal } => {
                let layout = if diagonal { "diagonal" } else { "horizontal" };
                s.run(
                    "design.set",
                    &json!({"watermark": text, "watermark_layout": layout}),
                    &Origin::User,
                )
                .map(|_| ())
            }
        };
        self.editor.fix(self.session.doc());
        self.page.reveal_caret();
        if let Err(e) = done {
            self.say(ctx, e.message_vi(), true);
        }
    }

    // ---- status bar

    fn status_bar(&mut self, ui: &mut Ui, now: f64) {
        ui.horizontal_centered(|ui| {
            // The zoom takes its room first; a long note ends with "…" before it.
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                self.zoom_controls(ui);
                ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                    self.status_texts(ui, now);
                });
            });
        });
    }

    fn zoom_controls(&mut self, ui: &mut Ui) {
        ui.scope(|ui| {
            let mut pct = self.zoom * 100.0;
            let text = RichText::new(format!("Thu phóng {pct:.0}%"));
            ui.label(text.size(12.5).color(theme::MUTED_FG));
            if tool_small(ui, Icon::ZoomIn, "Phóng to").clicked() {
                pct += 10.0;
            }
            ui.spacing_mut().slider_width = 110.0;
            ui.visuals_mut().widgets.inactive.bg_fill = theme::BORDER;
            ui.visuals_mut().selection.bg_fill = theme::PRIMARY;
            ui.add(
                egui::Slider::new(&mut pct, 30.0..=400.0)
                    .show_value(false)
                    .trailing_fill(true),
            )
            .on_hover_text("Thu phóng (Ctrl + cuộn chuột)");
            if tool_small(ui, Icon::ZoomOut, "Thu nhỏ").clicked() {
                pct -= 10.0;
            }
            self.zoom = (pct / 100.0).clamp(0.3, 4.0);
        });
    }

    fn status_texts(&mut self, ui: &mut Ui, now: f64) {
        let muted = |t: String| RichText::new(t).size(12.5).color(theme::MUTED_FG);
        ui.label(muted(format!(
            "Trang {} / {}",
            self.caret_page + 1,
            self.pages
        )));
        ui.label(muted("·".into()));
        ui.label(muted(format!("{} từ", word_count(self.session.doc()))));
        ui.label(muted("·".into()));
        ui.label(muted("Tiếng Việt".into()));
        if self.session.tracking() {
            ui.label(muted("·".into()));
            ui.label(
                RichText::new("Đang theo dõi thay đổi")
                    .size(12.5)
                    .color(theme::DANGER_FG),
            );
        }
        if self.agents.as_ref().is_some_and(Agents::is_on) {
            ui.label(muted("·".into()));
            ui.label(muted("Cổng agent đang bật".into()))
                    .on_hover_text("Ứng dụng AI có mã truy cập đọc và đề xuất sửa được tài liệu này, sau khi bạn cho phép");
        }
        if self.painter_format.is_some() {
            ui.label(muted("·".into()));
            ui.label(
                RichText::new("Sao định dạng: quét chọn chữ để áp (Esc để thôi)")
                    .size(12.5)
                    .color(theme::PRIMARY),
            );
        }
        if let Some(n) = &self.note {
            if now - n.at > 8.0 {
                self.note = None;
            } else {
                ui.label(muted("·".into()));
                let c = if n.error {
                    theme::DANGER_FG
                } else {
                    theme::SAVED_FG
                };
                let text = RichText::new(&n.text).size(12.5).color(c);
                ui.add(egui::Label::new(text).truncate());
            }
        }
    }

    // ---- find and replace

    fn find_window(&mut self, ctx: &egui::Context) {
        if !self.find.open {
            return;
        }
        let mut open = true;
        let mut find_next = false;
        let mut replace_one = false;
        let mut replace_all = false;
        let title = if self.find.replace {
            "Tìm và thay thế"
        } else {
            "Tìm"
        };
        egui::Window::new(title)
            .id(Id::unique("find-window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::RIGHT_TOP, vec2(-28.0, 148.0))
            .show(ctx, |ui| {
                egui::Grid::new("find-grid")
                    .num_columns(2)
                    .spacing(vec2(8.0, 8.0))
                    .show(ui, |ui| {
                        let name = ui.label("Tìm").id;
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.find.needle)
                                .desired_width(240.0)
                                .hint_text("Gõ chữ cần tìm"),
                        );
                        let r = r.labelled_by(name);
                        if self.find.focus {
                            r.request_focus();
                            self.find.focus = false;
                        }
                        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            find_next = true;
                            r.request_focus();
                        }
                        ui.end_row();
                        if self.find.replace {
                            let name = ui.label("Thay bằng").id;
                            ui.add(
                                egui::TextEdit::singleline(&mut self.find.with)
                                    .desired_width(240.0),
                            )
                            .labelled_by(name);
                            ui.end_row();
                        }
                    });
                ui.checkbox(&mut self.find.keep_marks, "Phân biệt dấu (ê khác e)");
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Tìm tiếp").color(Color32::WHITE))
                                .fill(theme::PRIMARY),
                        )
                        .clicked()
                    {
                        find_next = true;
                    }
                    if self.find.replace {
                        replace_one = ui.button("Thay").clicked();
                        replace_all = ui.button("Thay tất cả").clicked();
                    }
                });
                if !self.find.result.is_empty() {
                    ui.label(
                        RichText::new(&self.find.result)
                            .size(12.5)
                            .color(theme::MUTED_FG),
                    );
                }
            });
        let marks = if self.find.keep_marks {
            Marks::Keep
        } else {
            Marks::Drop
        };
        let needle = self.find.needle.clone();
        if find_next {
            self.find.result = if self.editor.find_next(self.session.doc(), &needle, marks) {
                self.page.reveal_caret();
                String::new()
            } else {
                "Không tìm thấy.".into()
            };
        }
        if replace_one {
            let with = self.find.with.clone();
            match self
                .editor
                .replace(&mut self.session, &needle, &with, marks)
            {
                Ok(true) => {
                    self.page.reveal_caret();
                    self.find.result.clear();
                }
                Ok(false) => self.find.result = "Không tìm thấy.".into(),
                Err(e) => self.find.result = e.message_vi(),
            }
        }
        if replace_all {
            let with = self.find.with.clone();
            self.find.result =
                match self
                    .editor
                    .replace_all(&mut self.session, &needle, &with, marks)
                {
                    Ok(0) => "Không tìm thấy.".into(),
                    Ok(n) => format!("Đã thay {n} chỗ."),
                    Err(e) => e.message_vi(),
                };
        }
        if !open {
            self.find.open = false;
            self.find.result.clear();
            self.focus_page = true;
        }
    }

    // ---- save prompt

    fn confirm_modal(&mut self, ctx: &egui::Context) {
        let Some(then) = self.confirm else {
            return;
        };
        let verb = match then {
            Then::New => "tạo tài liệu mới",
            Then::Open => "mở tài liệu khác",
            Then::Exit => "đóng VietWord",
            Then::Template => "quay lại mẫu",
        };
        let name = self.doc_name();
        let mut choice = None;
        let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(Margin::same(20));
        egui::Modal::new(Id::unique("save-prompt"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                ui.heading("Lưu thay đổi?");
                ui.add_space(4.0);
                ui.label(format!(
                    "Tài liệu “{name}” có thay đổi chưa lưu. Lưu trước khi {verb}?"
                ));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Lưu").color(Color32::WHITE))
                                .fill(theme::PRIMARY)
                                .min_size(vec2(80.0, 30.0)),
                        )
                        .clicked()
                    {
                        choice = Some(1);
                    }
                    if ui.button("Không lưu").clicked() {
                        choice = Some(2);
                    }
                    if ui.button("Hủy").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        choice = Some(0);
                    }
                });
            });
        match choice {
            Some(1) => {
                if self.save(ctx) {
                    self.confirm = None;
                    self.proceed(ctx, then);
                }
            }
            Some(2) => {
                self.confirm = None;
                self.proceed(ctx, then);
            }
            Some(_) => self.confirm = None,
            None => {}
        }
    }
}

impl eframe::App for VietWordApp {
    /// Also runs while the window is hidden, so an agent is answered then too.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.serve_ai(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        if !self.is_asking() {
            self.shortcuts(&ctx);
        }
        if ctx.input(|i| i.viewport().close_requested())
            && self.session.is_dirty()
            && !self.allow_close
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.confirm = Some(Then::Exit);
        }
        let title = format!(
            "VietWord - {}{}",
            self.doc_name(),
            if self.session.is_dirty() { " •" } else { "" }
        );
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }

        egui::Panel::top("tabs")
            .exact_size(44.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::CARD)
                    .inner_margin(Margin::symmetric(14, 0)),
            )
            .show(ui, |ui| self.tabs_row(ui));
        let acts = egui::Panel::top("ribbon")
            .exact_size(104.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .inner_margin(Margin {
                        left: 14,
                        right: 14,
                        top: 8,
                        bottom: 6,
                    }),
            )
            .show(ui, |ui| self.ribbon(ui))
            .inner;
        for a in acts {
            self.act(&ctx, a);
        }
        self.take_dropped_lists(&ctx);
        self.mail_bar(ui);
        let mut side_acts = Vec::new();
        if self.show_nav {
            egui::Panel::left("nav")
                .default_size(240.0)
                .min_size(200.0)
                .resizable(true)
                .frame(
                    egui::Frame::new()
                        .fill(theme::CARD)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .inner_margin(Margin::symmetric(12, 4)),
                )
                .show(ui, |ui| self.nav_pane(ui, &mut side_acts));
        }
        // A narrow bar on the right edge opens the side panes, as in a code editor.
        egui::Panel::right("bar")
            .exact_size(48.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .inner_margin(Margin::symmetric(5, 8)),
            )
            .show(ui, |ui| self.pane_bar(ui, &mut side_acts));
        if self.show_comments {
            egui::Panel::right("comments")
                .default_size(280.0)
                .min_size(220.0)
                .resizable(true)
                .frame(
                    egui::Frame::new()
                        .fill(theme::BG)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .inner_margin(Margin::symmetric(12, 4)),
                )
                .show(ui, |ui| self.comments_pane(ui, &mut side_acts));
        }
        if self.panes.open || self.panes.activity {
            egui::Panel::right("ai")
                .default_size(400.0)
                .min_size(280.0)
                .resizable(true)
                .frame(
                    egui::Frame::new()
                        .fill(theme::BG)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .inner_margin(Margin::symmetric(12, 4)),
                )
                .show(ui, |ui| {
                    if self.panes.open {
                        self.assistant_pane(ui, &mut side_acts);
                    } else {
                        self.activity_pane(ui, &mut side_acts);
                    }
                });
        }
        for a in side_acts {
            self.act(&ctx, a);
        }
        egui::Panel::bottom("status")
            .exact_size(32.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .inner_margin(Margin::symmetric(14, 0)),
            )
            .show(ui, |ui| self.status_bar(ui, now));
        let interactive = !self.is_asking();
        let out = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::CANVAS))
            .show(ui, |ui| {
                let fonts = &self.fonts;
                let zoom = &mut self.zoom;
                let page = &mut self.page;
                // A copy previewed from the "Gửi thư" tab shows in place of the template.
                if let Some(p) = Self::preview_of(&mut self.mail, &self.session, self.opened) {
                    page.show(ui, &mut p.session, &mut p.editor, fonts, zoom, false)
                } else {
                    page.show(
                        ui,
                        &mut self.session,
                        &mut self.editor,
                        fonts,
                        zoom,
                        interactive,
                    )
                }
            })
            .inner;
        self.laid_out = self.version();
        let mut menu_acts = Vec::new();
        if let Some(r) = out.response.filter(|_| interactive) {
            r.context_menu(|ui| self.page_menu(ui, &mut menu_acts));
        }
        for a in menu_acts {
            self.act(&ctx, a);
        }
        if interactive
            && self.dialog.is_none()
            && !egui::Popup::is_any_open(&ctx)
            && let Some(at) = out.caret_rect
            && let Some(url) = self.editor.link_around(self.session.doc())
        {
            for a in link_bubble(&ctx, at, &url) {
                self.act(&ctx, a);
            }
        }
        self.caret_page = out.caret_page;
        self.pages = out.pages.max(1);
        self.view = out.view;
        self.page_px = out.page_px;
        if out.edit_header {
            self.act(&ctx, Action::HeaderFooter);
        }
        if let Some(e) = out.error {
            self.say(&ctx, e, true);
        }
        if out.escape {
            self.painter_format = None;
        }
        if out.mouse_selected
            && let Some(f) = self.painter_format.take()
            && let Err(e) = self.editor.paint_format(&mut self.session, &f)
        {
            self.say(&ctx, e.message_vi(), true);
        }

        self.find_window(&ctx);
        self.dialogs(&ctx);
        self.settings_modal(&ctx);
        self.confirm_modal(&ctx);
        self.mapping_modal(&ctx);
        if self.confirm.is_none() {
            self.ai_modals(&ctx);
        }
        // A dialog that closed in this very frame still holds the focus.
        if self.focus_page && interactive && !self.is_asking() {
            ctx.memory_mut(|m| m.request_focus(self.page.id));
            self.focus_page = false;
        }
    }
}

// ---- widgets

/// What a right click on a picture offers.
fn picture_menu(ui: &mut Ui, acts: &mut Vec<Action>) {
    for (label, a) in [
        ("Cắt ảnh", PicAct::Crop),
        ("Xoay phải 90°", PicAct::Turn(1)),
        ("Văn bản thay thế…", PicAct::Alt),
        ("Đặt lại ảnh", PicAct::Reset),
        ("Xóa ảnh", PicAct::Delete),
    ] {
        if ui.button(label).clicked() {
            acts.push(Action::Pic(a));
            ui.close();
        }
    }
    ui.menu_button("Bao chữ", |ui| {
        for (w, label) in WRAPS {
            if ui.button(label).clicked() {
                acts.push(Action::Pic(PicAct::Wrap(w)));
                ui.close();
            }
        }
    });
}

/// The width of the text on a page, in points.
fn text_width_pt(doc: &vw_doc::Document) -> f32 {
    let p = &doc.settings().page;
    (p.width_mm - p.left_mm - p.right_mm) * 72.0 / 25.4
}

/// How far from the text's left edge a picture sits when aligned left, centred or right.
fn across(img: &Image, align: ParaAlign, text_w: f32) -> f32 {
    let room = (text_w - img.box_size().0).max(0.0);
    match align {
        ParaAlign::Left | ParaAlign::Justify => 0.0,
        ParaAlign::Center => room / 2.0,
        ParaAlign::Right => room,
    }
}

/// A menu item with a colour square before its name; no colour shows as an empty square.
fn swatch(ui: &mut Ui, color: Option<[u8; 3]>, label: &str, on: bool) -> Response {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
        match color {
            Some(c) => {
                ui.painter()
                    .rect_filled(r, 2, Color32::from_rgb(c[0], c[1], c[2]));
            }
            None => {
                ui.painter().rect_stroke(
                    r,
                    2,
                    Stroke::new(1.0, theme::BORDER),
                    egui::StrokeKind::Inside,
                );
            }
        }
        ui.selectable_label(on, label)
    })
    .inner
}

fn push(acts: &mut Vec<Action>, clicked: bool, a: Action) {
    if clicked {
        acts.push(a);
    }
}

fn tab_button(ui: &mut Ui, label: &str, active: bool) -> Response {
    let font = if active {
        FontId::new(14.0, theme::bold_ui())
    } else {
        FontId::proportional(14.0)
    };
    let color = if active {
        theme::HEADING
    } else {
        theme::MUTED_FG
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let size = vec2(galley.size().x + 24.0, 44.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() && !active {
        ui.painter()
            .rect_filled(rect.shrink2(vec2(0.0, 7.0)), 8, theme::MUTED);
    }
    let pos = rect.center() - galley.size() / 2.0;
    ui.painter().galley(pos, galley, color);
    if active {
        let bar = Rect::from_min_max(
            rect.left_bottom() + vec2(10.0, -3.0),
            rect.right_bottom() - vec2(10.0, 0.0),
        );
        ui.painter()
            .rect_filled(bar, CornerRadius::same(2), theme::PRIMARY);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    resp
}

fn badge(ui: &mut Ui, text: &str, bg: Color32, fg: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(12.5), fg);
    let size = vec2(galley.size().x + 30.0, 26.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 13, bg);
    ui.painter()
        .circle_filled(rect.left_center() + vec2(12.0, 0.0), 3.5, fg);
    ui.painter().galley(
        rect.left_center() + vec2(20.0, -galley.size().y / 2.0),
        galley,
        fg,
    );
}

fn group(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 4.0);
        let top = ui.cursor().min.y;
        add(ui);
        // Two 30 px rows and their gap, so every group's label sits on one line.
        let used = ui.cursor().min.y - top;
        ui.add_space((68.0 - used).max(0.0));
        ui.label(RichText::new(label).size(11.5).color(theme::MUTED_FG));
    });
    ui.add_space(4.0);
    let (r, _) = ui.allocate_exact_size(vec2(1.0, 84.0), Sense::hover());
    ui.painter().rect_filled(r, 0, theme::BORDER);
    ui.add_space(4.0);
}

fn paint_button(
    ui: &Ui,
    rect: Rect,
    resp: &Response,
    on: bool,
    enabled: bool,
) -> (Color32, Color32) {
    let bg = if on {
        theme::PRIMARY_SOFT
    } else if enabled && resp.hovered() {
        theme::MUTED
    } else {
        theme::CARD
    };
    if bg != theme::CARD {
        ui.painter().rect_filled(rect, 8, bg);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect,
            8,
            Stroke::new(2.0, theme::RING),
            egui::StrokeKind::Inside,
        );
    }
    let fg = if !enabled {
        theme::MUTED_FG.gamma_multiply(0.45)
    } else if on {
        theme::PRIMARY
    } else {
        theme::FG
    };
    (bg, fg)
}

fn tool_accent(
    ui: &mut Ui,
    icon: Icon,
    tip: &str,
    on: bool,
    enabled: bool,
    accent: Color32,
    size: Vec2,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let (bg, fg) = paint_button(ui, rect, &resp, on, enabled);
    let side = (size.y - 10.0).min(20.0);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), vec2(side, side)),
        icon,
        fg,
        accent,
        bg,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tip));
    resp.on_hover_text(tip)
}

fn tool(ui: &mut Ui, icon: Icon, tip: &str, on: bool, enabled: bool) -> Response {
    tool_accent(ui, icon, tip, on, enabled, theme::FG, vec2(32.0, 30.0))
}

/// The bubble under a link at the caret: its real address, and what can be done with it.
fn link_bubble(ctx: &egui::Context, at: egui::Rect, url: &str) -> Vec<Action> {
    let mut acts = Vec::new();
    egui::Area::new(Id::unique("link-bubble"))
        .order(egui::Order::Foreground)
        .fixed_pos(at.left_bottom() + vec2(-8.0, 6.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_max_width(460.0);
                    let shown = RichText::new(url).color(theme::PRIMARY).underline();
                    let address = ui
                        .add(
                            egui::Label::new(shown)
                                .truncate()
                                .sense(egui::Sense::click()),
                        )
                        .on_hover_text("Bấm để mở");
                    if address.clicked() || ui.button("Mở liên kết").clicked() {
                        acts.push(Action::OpenLink(url.to_owned()));
                    }
                    ui.separator();
                    if tool_small(ui, Icon::Link, "Sửa liên kết").clicked() {
                        acts.push(Action::EditLink);
                    }
                    if tool_small(ui, Icon::Copy, "Sao chép liên kết").clicked() {
                        acts.push(Action::CopyLink(url.to_owned()));
                    }
                    if tool_small(ui, Icon::Close, "Bỏ liên kết").clicked() {
                        acts.push(Action::RemoveLink);
                    }
                });
            });
        });
    acts
}

fn tool_small(ui: &mut Ui, icon: Icon, tip: &str) -> Response {
    tool_accent(ui, icon, tip, false, true, theme::FG, vec2(24.0, 24.0))
}

/// A tall button with the icon above its label.
fn big(ui: &mut Ui, icon: Icon, label: &str, enabled: bool) -> Response {
    tall(ui, icon, label, enabled, None)
}

/// [`big`] that shows when it is on.
fn big_on(ui: &mut Ui, icon: Icon, label: &str, on: bool) -> Response {
    tall(ui, icon, label, true, Some(on))
}

/// A tall button at least 64 points wide, wider when its label needs it.
fn tall(ui: &mut Ui, icon: Icon, label: &str, enabled: bool, on: Option<bool>) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::proportional(12.5), theme::FG);
    let width = (galley.size().x + 14.0).max(64.0);
    let (rect, mut resp) = ui.allocate_exact_size(vec2(width, 64.0), sense);
    // So the hint on why it is off shows.
    resp.flags.set(egui::response::Flags::ENABLED, enabled);
    let (bg, fg) = paint_button(ui, rect, &resp, on.unwrap_or(false), enabled);
    let accent = if on.is_some() {
        theme::DANGER_FG
    } else {
        theme::FG
    };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center_top() + vec2(0.0, 22.0), vec2(26.0, 26.0)),
        icon,
        fg,
        accent,
        bg,
    );
    ui.painter().text(
        rect.center_top() + vec2(0.0, 50.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.5),
        fg,
    );
    resp.widget_info(|| match on {
        Some(on) => egui::WidgetInfo::selected(egui::Role::Button, enabled, on, label),
        None => egui::WidgetInfo::labeled(egui::Role::Button, enabled, label),
    });
    resp
}

/// A number the Vietnamese way: "25,4", "20".
fn num(x: f32) -> String {
    let r = (x * 10.0).round() / 10.0;
    format!("{r}").replace('.', ",")
}

/// A row button with an icon and a label.
fn wide(ui: &mut Ui, icon: Icon, label: &str, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(124.0, 20.0), Sense::click());
    let (bg, fg) = paint_button(ui, rect, &resp, false, true);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.left_center() + vec2(14.0, 0.0), vec2(16.0, 16.0)),
        icon,
        fg,
        fg,
        bg,
    );
    ui.painter().text(
        rect.left_center() + vec2(30.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        fg,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    resp.on_hover_text(tip)
}

/// A colour button and its palette. Returns `Some(colour)` when one was picked or the button
/// pressed, `Some(None)` for the automatic choice.
fn color_split(
    ui: &mut Ui,
    id: &str,
    icon: Icon,
    tip: &str,
    current: [u8; 3],
    palette: &[[u8; 3]],
    auto_label: &str,
) -> Option<Option<[u8; 3]>> {
    let mut picked = None;
    if tool_accent(
        ui,
        icon,
        tip,
        false,
        true,
        theme::rgb(current),
        vec2(30.0, 30.0),
    )
    .clicked()
    {
        picked = Some(Some(current));
    }
    let (rect, arrow) = ui.allocate_exact_size(vec2(14.0, 30.0), Sense::click());
    let (bg, fg) = paint_button(ui, rect, &arrow, false, true);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), vec2(12.0, 12.0)),
        Icon::Chevron,
        fg,
        fg,
        bg,
    );
    arrow.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
    let arrow = arrow.on_hover_text(format!("{tip}: chọn màu"));
    egui::Popup::menu(&arrow).id(Id::unique(id)).show(|ui| {
        if ui.button(auto_label).clicked() {
            picked = Some(None);
            ui.close();
        }
        ui.add_space(4.0);
        for row in palette.chunks(5) {
            ui.horizontal(|ui| {
                for &c in row {
                    let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                    ui.painter().rect_filled(r, 4, theme::rgb(c));
                    let stroke = if resp.hovered() {
                        Stroke::new(2.0, theme::RING)
                    } else {
                        Stroke::new(1.0, theme::BORDER)
                    };
                    ui.painter()
                        .rect_stroke(r, 4, stroke, egui::StrokeKind::Inside);
                    if resp.clicked() {
                        picked = Some(Some(c));
                        ui.close();
                    }
                }
            });
        }
    });
    picked
}

fn size_label(z: f32) -> String {
    if (z - z.round()).abs() < 0.01 {
        format!("{z:.0}")
    } else {
        format!("{z:.1}").replace('.', ",")
    }
}
