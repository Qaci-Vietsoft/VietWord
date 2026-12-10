//! The VietWord window: command tabs, the ribbon of the open tab, the page, the status bar,
//! find and replace, and the save prompt. Buttons and shortcuts produce [`Action`]s; every
//! edit an action makes goes through the [`Editor`] and so through engine commands.

use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Id, Key, KeyboardShortcut, Margin,
    Modifiers, Rect, Response, RichText, Sense, Stroke, Ui, Vec2, ViewportCommand, vec2,
};
use vs_text_vi::Marks;
use vw_doc::{Align as ParaAlign, ListKind, TextFormat, VertAlign};
use vw_docx::BUILTIN_STYLES;
use vw_engine::Session;

use crate::editor::{Editor, FONT_SIZES, blank_document, word_count};
use crate::icons::{self, Icon};
use crate::page::PageView;
use crate::theme::{self, Fonts};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    File,
    Home,
    Insert,
    Layout,
    References,
    Review,
    View,
}

impl Tab {
    const ALL: [Tab; 7] = [
        Tab::File,
        Tab::Home,
        Tab::Insert,
        Tab::Layout,
        Tab::References,
        Tab::Review,
        Tab::View,
    ];

    fn label(self) -> &'static str {
        match self {
            Tab::File => "Tệp",
            Tab::Home => "Trang chủ",
            Tab::Insert => "Chèn",
            Tab::Layout => "Bố cục",
            Tab::References => "Tham chiếu",
            Tab::Review => "Xem lại",
            Tab::View => "Xem",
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
    NotYet(&'static str),
}

/// What to do once the save prompt is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Then {
    New,
    Open,
    Exit,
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
}

impl VietWordApp {
    pub fn new(cc: &eframe::CreationContext<'_>, path: Option<PathBuf>) -> Self {
        theme::apply(&cc.egui_ctx);
        let fonts = theme::install_fonts(&cc.egui_ctx);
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
        };
        if let Some(p) = path {
            app.open_path(&p, cc.egui_ctx.input(|i| i.time));
        }
        app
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
        self.session = Session::new(blank_document());
        self.editor = Editor::new(self.session.doc());
        self.path = None;
        self.page.reveal_caret();
    }

    fn open_dialog(&mut self, ctx: &egui::Context) {
        let picked = rfd::FileDialog::new()
            .set_title("Mở tài liệu")
            .add_filter("Tài liệu Word (*.docx)", &["docx"])
            .pick_file();
        if let Some(p) = picked {
            self.open_path(&p, ctx.input(|i| i.time));
        }
    }

    fn open_path(&mut self, p: &Path, now: f64) {
        let result = std::fs::read(p)
            .map_err(|e| format!("Không đọc được tệp: {e}"))
            .and_then(|bytes| vw_docx::read(&bytes).map_err(|e| e.message_vi()));
        let (text, error) = match result {
            Ok(loaded) => {
                let mut doc = loaded.doc;
                if doc.paragraphs().next().is_none() {
                    doc.push_paragraph("", None);
                }
                self.session = Session::new(doc);
                self.editor = Editor::new(self.session.doc());
                self.path = Some(p.to_owned());
                self.page.reveal_caret();
                (format!("Đã mở {}", p.display()), false)
            }
            Err(e) => (e, true),
        };
        self.note = Some(Note {
            text,
            error,
            at: now,
        });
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
            .add_filter("Tài liệu Word (*.docx)", &["docx"])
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
        let written = vw_docx::write(self.session.doc())
            .map_err(|e| e.message_vi())
            .and_then(|bytes| {
                std::fs::write(p, bytes).map_err(|e| format!("Không ghi được tệp: {e}"))
            });
        match written {
            Ok(()) => {
                self.session.mark_saved();
                self.path = Some(p.to_owned());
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
            Then::Exit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    // ---- actions

    fn act(&mut self, ctx: &egui::Context, a: Action) {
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
            Action::NotYet(what) => {
                self.say(ctx, format!("{what} chưa có trong bản này."), false);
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
            let (r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
            ui.painter().rect_filled(r, 7, theme::PRIMARY);
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                "V",
                FontId::new(15.0, theme::bold_ui()),
                Color32::WHITE,
            );
            ui.add_space(10.0);
            for t in Tab::ALL {
                if tab_button(ui, t.label(), self.tab == t).clicked() {
                    self.tab = t;
                }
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
            Tab::View => {
                ui.horizontal(|ui| {
                    group(ui, "Thu phóng", |ui| {
                        ui.horizontal(|ui| {
                            if big(ui, Icon::ZoomOut, "Thu nhỏ", true).clicked() {
                                acts.push(Action::ZoomOut);
                            }
                            if big(ui, Icon::ZoomIn, "Phóng to", true).clicked() {
                                acts.push(Action::ZoomIn);
                            }
                            if big(ui, Icon::ZoomReset, "100%", true).clicked() {
                                acts.push(Action::Zoom100);
                            }
                        });
                    });
                });
            }
            other => {
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!(
                            "Thẻ «{}» đang được phát triển. Bản này có đủ thẻ Tệp và Trang chủ.",
                            other.label()
                        ))
                        .color(theme::MUTED_FG),
                    );
                });
            }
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
                for row in [&BUILTIN_STYLES[..3], &BUILTIN_STYLES[3..]] {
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

    // ---- status bar

    fn status_bar(&mut self, ui: &mut Ui, now: f64) {
        ui.horizontal_centered(|ui| {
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
                    ui.label(RichText::new(&n.text).size(12.5).color(c));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let mut pct = self.zoom * 100.0;
                ui.label(muted(format!("Thu phóng {:.0}%", pct)));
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
        });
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
                        ui.label("Tìm");
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.find.needle)
                                .desired_width(240.0)
                                .hint_text("Gõ chữ cần tìm"),
                        );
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
                            ui.label("Thay bằng");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.find.with)
                                    .desired_width(240.0),
                            );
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
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        if self.confirm.is_none() {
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
            "{}{} — VietWord",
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
        let out = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::CANVAS))
            .show(ui, |ui| {
                self.page.show(
                    ui,
                    &mut self.session,
                    &mut self.editor,
                    &self.fonts,
                    &mut self.zoom,
                    self.confirm.is_none(),
                )
            })
            .inner;
        self.caret_page = out.caret_page;
        self.pages = out.pages.max(1);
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
        self.confirm_modal(&ctx);
        if self.focus_page && self.confirm.is_none() {
            ctx.memory_mut(|m| m.request_focus(self.page.id));
            self.focus_page = false;
        }
    }
}

// ---- widgets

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

fn tool_small(ui: &mut Ui, icon: Icon, tip: &str) -> Response {
    tool_accent(ui, icon, tip, false, true, theme::FG, vec2(24.0, 24.0))
}

/// A tall button with the icon above its label.
fn big(ui: &mut Ui, icon: Icon, label: &str, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(64.0, 64.0), sense);
    let (bg, fg) = paint_button(ui, rect, &resp, false, enabled);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center_top() + vec2(0.0, 22.0), vec2(26.0, 26.0)),
        icon,
        fg,
        theme::FG,
        bg,
    );
    ui.painter().text(
        rect.center_top() + vec2(0.0, 50.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.5),
        fg,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    resp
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
