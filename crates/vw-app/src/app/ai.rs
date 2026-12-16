//! What the person sees of AI: the AI tab, the assistant's pane, the pane of what agents did,
//! and the questions only the person can answer. The work itself is in [`crate::assistant`]
//! and [`crate::agents`]; the settings are in the `ai_settings` module.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, Id, Margin, RichText, Stroke, Ui, vec2};
use serde_json::json;
use vs_ai_client::{Status, Stop, group as thousands};
use vw_agent::PageFacts;
use vw_agent::assist::{Scope, Selection, Task, Tone};
use vw_doc::{BlockId, Document};
use vw_engine::{LogEntry, Origin, Session};
use vw_mcp::{Host, tools};

use super::ai_settings::Tab as SettingsTab;
use super::{Action, VietWordApp, big, big_on, group, theme, tool_small};
use crate::agents;
use crate::assistant::{Ask, Card, Place, Stage};
use crate::icons::Icon;

pub(super) const OFF_BY_POLICY: &str = "Tổ chức của bạn đã tắt tính năng AI";
const SELECT_FIRST: &str = "Hãy bôi đen một đoạn trước";

/// What to send along with a request.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum With {
    #[default]
    Nothing,
    Selection,
    Chapter,
    Document,
}

impl With {
    const ALL: [With; 4] = [
        With::Nothing,
        With::Selection,
        With::Chapter,
        With::Document,
    ];

    fn label(self) -> &'static str {
        match self {
            With::Nothing => "Không gửi tài liệu",
            With::Selection => "Chữ đang chọn",
            With::Chapter => "Chương có con trỏ",
            With::Document => "Cả tài liệu",
        }
    }
}

/// An AI matter a button asks for.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Act {
    Pane,
    Rewrite(Tone),
    Summarize(With),
    SummarizeChapter(BlockId),
    Outline,
    Ask,
    UseTask(usize, usize),
    Again,
    Send,
    Stop,
    Accept(Place),
    Discard,
    Activity,
    Review(u64, bool),
    Export,
    Labels,
    Settings(SettingsTab),
}

/// The panes' own state.
#[derive(Default)]
pub(super) struct Panes {
    pub open: bool,
    pub activity: bool,
    request: String,
    with: With,
    /// The task from a pack in the request box: its name and what to know before sending.
    task: Option<(String, String)>,
    /// Which hidden place to jump to next.
    next_hidden: usize,
    focus_request: bool,
    /// A request just started: bring its card into view.
    show_card: bool,
}

pub(super) fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).size(12.5).color(theme::MUTED_FG)
}

pub(super) fn bold(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .family(theme::bold_ui())
        .color(theme::HEADING)
}

/// A dialog over everything, with the same room around it as the save prompt.
pub(super) fn modal(ctx: &egui::Context, id: &str, width: f32, add: impl FnOnce(&mut Ui)) {
    let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(Margin::same(20));
    egui::Modal::new(Id::unique(id))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            add(ui);
        });
}

pub(super) fn primary(ui: &mut Ui, text: &str) -> bool {
    primary_if(ui, text, true)
}

pub(super) fn primary_if(ui: &mut Ui, text: &str, enabled: bool) -> bool {
    let button = egui::Button::new(RichText::new(text).color(Color32::WHITE))
        .fill(theme::PRIMARY)
        .min_size(vec2(84.0, 30.0));
    ui.add_enabled(enabled, button).clicked()
}

fn boxed<R>(ui: &mut Ui, fill: Color32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(8)
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Text to read and copy, not to change.
fn passage(ui: &mut Ui, text: &str) {
    // Columns justify their content; a proposal reads better with a ragged edge.
    let text = RichText::new(text).size(13.5);
    ui.add(egui::Label::new(text).wrap().halign(egui::Align::LEFT));
}

/// The Heading 1 the paragraph is under.
fn chapter_of(doc: &Document, para: BlockId) -> Option<BlockId> {
    let mut chapter = None;
    for p in doc.paragraphs() {
        if p.heading_level() == Some(1) {
            chapter = Some(p.id());
        }
        if p.id() == para {
            return chapter;
        }
    }
    None
}

/// The open document, as the gate for outside agents uses it.
struct Desk<'a> {
    app: &'a mut VietWordApp,
}

impl Host for Desk<'_> {
    fn session(&mut self) -> &mut Session {
        &mut self.app.session
    }

    fn file(&self) -> Option<PathBuf> {
        self.app.path.clone()
    }

    fn document(&self) -> u64 {
        self.app.opened
    }

    fn pages(&mut self) -> Option<PageFacts> {
        // Only when the pages on screen are of the document as it is now.
        (self.app.laid_out == self.app.version()).then(|| PageFacts {
            pages: self.app.pages,
            page_of: self.app.page.para_pages.clone(),
        })
    }

    fn open(&mut self, path: &Path) -> Result<(), String> {
        self.app.load(path)
    }

    fn save(&mut self, path: &Path) -> Result<(), String> {
        self.app.store(path)
    }
}

impl VietWordApp {
    /// Takes in what models and agents did since the last frame.
    pub(super) fn serve_ai(&mut self, ctx: &egui::Context) {
        if self.assistant.poll() {
            ctx.request_repaint();
        }
        let Some(mut agents) = self.agents.take() else {
            return;
        };
        let back = |e: &egui::Event| matches!(e, egui::Event::WindowFocused(true));
        if ctx.input(|i| i.events.iter().any(back)) {
            agents.come_to_front();
        }
        let before = (self.opened, self.session.agent_log().len());
        let asked = agents.gate().question().map(|q| q.id);
        let served = agents.serve(&mut Desk { app: self });
        let asks = agents.gate().question().map(|q| q.id);
        self.agents = Some(agents);
        if served == 0 {
            return;
        }
        ctx.request_repaint();
        self.editor.fix(self.session.doc());
        if asks.is_some() && asks != asked {
            let attention = egui::UserAttentionType::Informational;
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(attention));
        }
        let from = if self.opened == before.0 { before.1 } else { 0 };
        let new = self.session.agent_log().iter().skip(from);
        let mut edits = new.filter(|e| !e.dry_run && e.outcome == "ok" && !e.targets.is_empty());
        let edit = edits.rfind(|e| is_edit(e));
        let said = edit.map(|e| {
            format!(
                "{} vừa đề xuất thay đổi ở {} chỗ. Xem ở AI › Hoạt động của agent.",
                e.agent,
                e.targets.len()
            )
        });
        if let Some(said) = said {
            self.say(ctx, said, false);
        }
    }

    fn selection(&self) -> Option<Selection> {
        if self.editor.sel.is_empty() {
            return None;
        }
        let (a, b) = self.editor.sel.ordered(self.session.doc());
        Some(Selection {
            first: a.para,
            start: a.offset,
            last: b.para,
            end: b.offset,
        })
    }

    /// The text to work on, or why there is none.
    fn scope(&self, with: With) -> Result<Scope, &'static str> {
        match with {
            With::Nothing => Ok(Scope::None),
            With::Document => Ok(Scope::Document),
            With::Selection => self
                .selection()
                .map(Scope::Selection)
                .ok_or("Hãy bôi đen một đoạn trước."),
            With::Chapter => chapter_of(self.session.doc(), self.editor.sel.head.para)
                .map(Scope::Chapter)
                .ok_or("Con trỏ chưa nằm trong chương nào (kiểu Đề mục 1)."),
        }
    }

    fn start(&mut self, title: Option<String>, task: Task, scope: Scope, request: String) {
        let doc = self.session.doc();
        let after = match &scope {
            Scope::Selection(s) => s.last,
            _ => self.editor.sel.head.para,
        };
        self.panes.next_hidden = 0;
        self.panes.show_card = true;
        self.assistant.ask(
            doc,
            Ask {
                title,
                task,
                scope,
                request,
                after,
            },
        );
    }

    pub(super) fn ai_act(&mut self, ctx: &egui::Context, act: Act) {
        let opens = matches!(
            act,
            Act::Rewrite(_)
                | Act::Summarize(_)
                | Act::SummarizeChapter(_)
                | Act::Outline
                | Act::Ask
                | Act::UseTask(..)
        );
        if opens {
            self.show_assistant(true);
        }
        let ready = matches!(self.assistant.ai().status(), Status::Ready { .. });
        // The page keeps the keyboard, so typing goes on; the request box and dialogs take it.
        self.focus_page = !matches!(act, Act::UseTask(..) | Act::Settings(_) | Act::Export);
        let scoped = |app: &mut Self, task: Task, with: With| match app.scope(with) {
            Ok(scope) => app.start(None, task, scope, String::new()),
            Err(why) => app.say(ctx, why, false),
        };
        match act {
            Act::Pane => self.show_assistant(!self.panes.open),
            // The pane says that AI is off, and how to turn it on.
            Act::Rewrite(_) | Act::Summarize(_) | Act::SummarizeChapter(_) | Act::Ask if !ready => {
            }
            Act::Rewrite(tone) => scoped(self, Task::Rewrite(tone), With::Selection),
            Act::Summarize(with) => scoped(self, Task::Summarize, with),
            Act::SummarizeChapter(id) => {
                self.start(None, Task::Summarize, Scope::Chapter(id), String::new());
            }
            Act::Outline => {
                let request = self.panes.request.trim().to_owned();
                let with = self.panes.with;
                if !ready || (request.is_empty() && with == With::Nothing) {
                    self.panes.focus_request = true;
                    self.focus_page = false;
                    if ready {
                        self.say(ctx, "Nhập chủ đề của dàn ý ở bảng trợ lý.", false);
                    }
                    return;
                }
                match self.scope(with) {
                    Ok(scope) => self.start(None, Task::Outline, scope, request),
                    Err(why) => self.say(ctx, why, false),
                }
            }
            Act::Ask => {
                let request = self.panes.request.trim().to_owned();
                if request.is_empty() {
                    self.say(ctx, "Hãy nhập yêu cầu trước.", false);
                    return;
                }
                let title = self.panes.task.as_ref().map(|(name, _)| name.clone());
                match self.scope(self.panes.with) {
                    Ok(scope) => self.start(title, Task::Ask, scope, request),
                    Err(why) => self.say(ctx, why, false),
                }
            }
            Act::UseTask(pack, task) => {
                let task = self.assistant.packs().get(pack).map(|p| p.tasks.get(task));
                if let Some(task) = task.flatten() {
                    // Shown in full, to be read and changed before it is sent.
                    self.panes.request.clone_from(&task.prompt);
                    self.panes.task = Some((task.name.clone(), task.description.clone()));
                    self.panes.with = if self.editor.sel.is_empty() {
                        With::Nothing
                    } else {
                        With::Selection
                    };
                    self.panes.focus_request = true;
                }
            }
            Act::Again => {
                if let Some(ask) = self.assistant.card().map(|c| c.ask.clone()) {
                    self.assistant.ask(self.session.doc(), ask);
                }
            }
            Act::Send => self.assistant.send(),
            Act::Stop => self.assistant.stop(),
            Act::Discard => self.assistant.discard(),
            Act::Accept(place) => {
                let done = self.assistant.accept(&mut self.session, place);
                self.editor.fix(self.session.doc());
                self.page.reveal_caret();
                match done {
                    Ok(()) => self.say(ctx, "Đã đưa vào tài liệu. Ctrl+Z để hoàn tác.", false),
                    Err(why) => self.say(ctx, why, true),
                }
            }
            Act::Activity => {
                self.panes.activity = !self.panes.activity;
                if self.panes.activity {
                    self.panes.open = false;
                    self.show_comments = false;
                }
            }
            Act::Review(session, accept) => {
                let command = if accept {
                    "agent.session.accept"
                } else {
                    "agent.session.reject"
                };
                let params = json!({"session": session});
                let done = self.session.run(command, &params, &Origin::User);
                self.editor.fix(self.session.doc());
                match done {
                    Ok(_) if accept => self.say(ctx, "Đã chấp nhận thay đổi của phiên.", false),
                    Ok(_) => self.say(ctx, "Đã bỏ mọi thay đổi của phiên agent này.", false),
                    Err(e) => self.say(ctx, e.message_vi(), true),
                }
            }
            Act::Export => self.export_log(ctx),
            Act::Labels => self.page.show_ai = !self.page.show_ai,
            Act::Settings(tab) => self.open_settings(tab),
        }
    }

    /// The panes on the right take turns: there is room for one.
    fn show_assistant(&mut self, open: bool) {
        self.panes.open = open;
        if open {
            self.panes.activity = false;
            self.show_comments = false;
        }
    }

    fn export_log(&mut self, ctx: &egui::Context) {
        let picked = rfd::FileDialog::new()
            .set_title("Xuất nhật ký agent")
            .add_filter("JSON (*.json)", &["json"])
            .set_file_name("nhat-ky-agent.json")
            .save_file();
        let Some(path) = picked else {
            return;
        };
        let log = serde_json::to_string_pretty(&self.session.agent_log_json());
        match std::fs::write(&path, log.unwrap_or_default()) {
            Ok(()) => self.say(ctx, format!("Đã xuất {}", path.display()), false),
            Err(e) => self.say(ctx, format!("Không ghi được tệp: {e}"), true),
        }
    }

    // ---- ribbon

    pub(super) fn ai_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let allowed = self.assistant.ai().status() != Status::OffByPolicy;
        let has_sel = !self.editor.sel.is_empty();
        let agents = self.agents.as_ref();
        let agents_on = agents.is_some_and(crate::agents::Agents::is_on);
        let mut out = Vec::new();
        ui.horizontal(|ui| {
            group(ui, "Trợ lý", |ui| {
                ui.horizontal(|ui| {
                    if allowed {
                        big_on(ui, Icon::Ai, "Bảng trợ lý", self.panes.open)
                            .on_hover_text("Mở bảng trợ lý AI ở bên phải")
                            .clicked()
                            .then(|| out.push(Act::Pane));
                    } else {
                        big(ui, Icon::Ai, "Bảng trợ lý", false)
                            .on_disabled_hover_text(OFF_BY_POLICY);
                    }
                });
            });
            group(ui, "Chữ đang chọn", |ui| {
                ui.horizontal(|ui| {
                    let why = if allowed { SELECT_FIRST } else { OFF_BY_POLICY };
                    let on = allowed && has_sel;
                    let r = big(ui, Icon::Rewrite, "Viết lại", on).on_disabled_hover_text(why);
                    egui::Popup::menu(&r)
                        .id(Id::unique("ai-rewrite"))
                        .show(|ui| {
                            for tone in Tone::ALL {
                                if ui.button(tone.label()).clicked() {
                                    out.push(Act::Rewrite(tone));
                                    ui.close();
                                }
                            }
                        });
                    let r = big(ui, Icon::Summary, "Tóm tắt", on)
                        .on_hover_text("Tóm tắt phần đang chọn thành các ý chính")
                        .on_disabled_hover_text(why);
                    if on && r.clicked() {
                        out.push(Act::Summarize(With::Selection));
                    }
                });
            });
            group(ui, "Tài liệu", |ui| {
                ui.horizontal(|ui| {
                    let r = big(ui, Icon::Summary, "Tóm tắt bài", allowed)
                        .on_disabled_hover_text(OFF_BY_POLICY);
                    egui::Popup::menu(&r).id(Id::unique("ai-sum")).show(|ui| {
                        if ui.button("Cả tài liệu").clicked() {
                            out.push(Act::Summarize(With::Document));
                            ui.close();
                        }
                        if ui.button("Chương có con trỏ").clicked() {
                            out.push(Act::Summarize(With::Chapter));
                            ui.close();
                        }
                    });
                    let r = big(ui, Icon::Outline, "Dàn ý", allowed)
                        .on_hover_text("Tạo dàn ý từ một chủ đề hoặc từ nội dung có sẵn")
                        .on_disabled_hover_text(OFF_BY_POLICY);
                    if allowed && r.clicked() {
                        out.push(Act::Outline);
                    }
                    let r = big(ui, Icon::Pack, "Tác vụ mẫu", allowed)
                        .on_disabled_hover_text(OFF_BY_POLICY);
                    egui::Popup::menu(&r).id(Id::unique("ai-tasks")).show(|ui| {
                        for (p, pack) in self.assistant.packs().iter().enumerate() {
                            ui.label(muted(&pack.name));
                            for (t, task) in pack.tasks.iter().enumerate() {
                                let b = ui.button(&task.name).on_hover_text(&task.description);
                                if b.clicked() {
                                    out.push(Act::UseTask(p, t));
                                    ui.close();
                                }
                            }
                        }
                        ui.separator();
                        if ui.button("Cài thêm gói…").clicked() {
                            out.push(Act::Settings(SettingsTab::Packs));
                            ui.close();
                        }
                    });
                });
            });
            group(ui, "Agent bên ngoài", |ui| {
                ui.horizontal(|ui| {
                    big_on(ui, Icon::Agent, "Hoạt động của agent", self.panes.activity)
                        .on_hover_text("Các lần agent đọc và sửa tài liệu này; hoàn tác cả phiên")
                        .clicked()
                        .then(|| out.push(Act::Activity));
                    let label = if agents_on {
                        "Cổng: bật"
                    } else {
                        "Cổng: tắt"
                    };
                    big(ui, Icon::Plug, label, true)
                        .on_hover_text("Cho một ứng dụng AI có hỗ trợ MCP điều khiển VietWord")
                        .clicked()
                        .then(|| out.push(Act::Settings(SettingsTab::Agents)));
                });
            });
            group(ui, "Thiết lập", |ui| {
                ui.horizontal(|ui| {
                    big_on(ui, Icon::Label, "Nhãn AI", self.page.show_ai)
                        .on_hover_text("Hiện dấu \u{201c}do AI tạo\u{201d} bên lề trang")
                        .clicked()
                        .then(|| out.push(Act::Labels));
                    big(ui, Icon::Gear, "Cài đặt AI", true)
                        .clicked()
                        .then(|| out.push(Act::Settings(SettingsTab::Model)));
                });
            });
        });
        acts.extend(out.into_iter().map(Action::Ai));
    }

    /// The quick commands on a right click.
    pub(super) fn page_menu(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let has_sel = !self.editor.sel.is_empty();
        for (label, action, on) in [
            ("Cắt", Action::Cut, has_sel),
            ("Sao chép", Action::Copy, has_sel),
            ("Dán", Action::Paste, true),
        ] {
            if ui.add_enabled(on, egui::Button::new(label)).clicked() {
                acts.push(action);
                ui.close();
            }
        }
        ui.separator();
        if self.assistant.ai().status() == Status::OffByPolicy {
            ui.label(muted(OFF_BY_POLICY));
            return;
        }
        ui.add_enabled_ui(has_sel, |ui| {
            ui.menu_button("AI viết lại", |ui| {
                for tone in Tone::ALL {
                    if ui.button(tone.label()).clicked() {
                        acts.push(Action::Ai(Act::Rewrite(tone)));
                        ui.close();
                    }
                }
            });
            if ui.button("AI tóm tắt phần này").clicked() {
                acts.push(Action::Ai(Act::Summarize(With::Selection)));
                ui.close();
            }
        });
    }

    // ---- the assistant's pane

    pub(super) fn assistant_pane(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let mut out = Vec::new();
        pane_head(ui, "Trợ lý AI", Act::Pane, &mut out);
        let status = self.assistant.ai().status();
        let Status::Ready { provider, model } = status else {
            self.assistant_off(ui, &status, &mut out);
            acts.extend(out.into_iter().map(Action::Ai));
            return;
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let place = if provider.is_local() {
                "chạy trên máy, không gửi đi đâu".to_owned()
            } else {
                format!("gửi tới {}", provider.host())
            };
            let text = format!("{} · {place}", model.id);
            ui.add(egui::Label::new(muted(text)).truncate());
        });
        // What to do with the proposal stays in sight, however long the proposal is.
        if let Some(card) = self.assistant.card() {
            egui::Panel::bottom("assistant-foot")
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::new().inner_margin(Margin::symmetric(0, 8)))
                .show(ui, |ui| card_foot(ui, card, &mut out));
        }
        let show_card = std::mem::take(&mut self.panes.show_card);
        egui::ScrollArea::vertical()
            .id_salt("assistant-scroll")
            .auto_shrink(false)
            .show(ui, |ui| {
                self.composer(ui, &mut out);
                if let Some(card) = self.assistant.card() {
                    ui.add_space(6.0);
                    let outgoing = self.assistant.outgoing();
                    let hidden = self.panes.next_hidden;
                    let view = ui.scope(|ui| {
                        card_view(ui, card, outgoing.as_deref(), hidden, &mut out, acts);
                    });
                    if show_card {
                        view.response.scroll_to_me(Some(egui::Align::TOP));
                    }
                }
                ui.add_space(8.0);
                ui.label(muted(
                    "AI có thể sai. Hãy kiểm tra lại số liệu và trích dẫn.",
                ));
            });
        if acts.iter().any(|a| matches!(a, Action::Select(_))) {
            self.panes.next_hidden += 1;
        }
        acts.extend(out.into_iter().map(Action::Ai));
    }

    fn assistant_off(&mut self, ui: &mut Ui, status: &Status, out: &mut Vec<Act>) {
        ui.add_space(12.0);
        if *status == Status::OffByPolicy {
            ui.label(bold(format!("{OFF_BY_POLICY}.")));
            ui.label(muted("Mọi tính năng soạn thảo khác vẫn dùng được."));
            return;
        }
        let was = self.assistant.ai().settings().provider.is_some();
        let title = if *status == Status::Off {
            "AI đang tắt"
        } else {
            "Chưa chọn được mô hình"
        };
        ui.label(bold(title).size(15.0));
        ui.label(muted(
            "Kết nối một mô hình để viết lại, tóm tắt và tạo dàn ý ngay trong VietWord. Khi chưa kết nối, VietWord không gửi gì đi.",
        ));
        ui.add_space(6.0);
        if primary(ui, "Kết nối mô hình") {
            out.push(Act::Settings(SettingsTab::Model));
        }
        if was && *status == Status::Off && ui.button("Bật lại AI").clicked() {
            let _ = self.assistant.ai_mut().update(|s| s.enabled = true);
        }
        ui.add_space(10.0);
        ui.label(muted(
            "Hoặc để một ứng dụng AI bạn đang dùng, có hỗ trợ MCP, tự làm việc trong VietWord.",
        ));
        if ui.button("Kết nối agent bên ngoài…").clicked() {
            out.push(Act::Settings(SettingsTab::Agents));
        }
    }

    fn composer(&mut self, ui: &mut Ui, out: &mut Vec<Act>) {
        let sel = self.selection();
        let words = self.selected_text().split_whitespace().count();
        ui.add_space(6.0);
        if sel.is_some() {
            ui.label(muted(format!("Chữ đang chọn ({words} từ)")));
        } else {
            ui.label(muted("Bôi đen một đoạn để viết lại hoặc tóm tắt"));
        }
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(sel.is_some(), |ui| {
                for tone in Tone::ALL {
                    let tip = format!("Viết lại theo văn phong {}", tone.label().to_lowercase());
                    if ui.button(tone.label()).on_hover_text(tip).clicked() {
                        out.push(Act::Rewrite(tone));
                    }
                }
                if ui.button("Tóm tắt").clicked() {
                    out.push(Act::Summarize(With::Selection));
                }
            });
        });
        ui.add_space(6.0);
        if let Some((name, about)) = self.panes.task.clone() {
            ui.horizontal(|ui| {
                ui.label(bold(&name).size(13.0));
                if tool_small(ui, Icon::Close, "Bỏ tác vụ này").clicked() {
                    self.panes.task = None;
                    self.panes.request.clear();
                }
            });
            if !about.is_empty() {
                ui.label(muted(about));
            }
        }
        let rows = if self.panes.task.is_some() { 8 } else { 3 };
        let name = ui.label(muted("Yêu cầu cho trợ lý"));
        let field = ui.add(
            egui::TextEdit::multiline(&mut self.panes.request)
                .desired_width(f32::INFINITY)
                .desired_rows(rows)
                .hint_text(
                    "Nhập yêu cầu hoặc chủ đề, ví dụ: báo cáo đồ án về ứng dụng quản lý thư viện",
                ),
        );
        let field = field.labelled_by(name.id);
        if std::mem::take(&mut self.panes.focus_request) {
            field.request_focus();
        }
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("ai-with")
                .width(150.0)
                .selected_text(self.panes.with.label())
                .show_ui(ui, |ui| {
                    for w in With::ALL {
                        ui.selectable_value(&mut self.panes.with, w, w.label());
                    }
                })
                .response
                .on_hover_text("Phần tài liệu gửi kèm yêu cầu");
            if primary(ui, "Gửi yêu cầu") {
                out.push(Act::Ask);
            }
            if ui
                .button("Tạo dàn ý")
                .on_hover_text("Tạo dàn ý theo chủ đề đã nhập, hoặc từ phần gửi kèm")
                .clicked()
            {
                out.push(Act::Outline);
            }
        });
        let shown = egui::CollapsingHeader::new(RichText::new("Tác vụ mẫu").size(13.0))
            .id_salt("ai-pack-tasks")
            .default_open(false);
        shown.show(ui, |ui| {
            for (p, pack) in self.assistant.packs().iter().enumerate() {
                ui.label(muted(format!("{} · {}", pack.name, pack.publisher)));
                for (t, task) in pack.tasks.iter().enumerate() {
                    let b = ui.add(egui::Button::new(&task.name).wrap());
                    if b.on_hover_text(&task.description).clicked() {
                        out.push(Act::UseTask(p, t));
                    }
                }
            }
            if ui.link("Cài thêm gói…").clicked() {
                out.push(Act::Settings(SettingsTab::Packs));
            }
        });
    }

    // ---- what agents did

    pub(super) fn activity_pane(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let mut out = Vec::new();
        pane_head(ui, "Hoạt động của agent", Act::Activity, &mut out);
        let on = self.agents.as_ref().is_some_and(|a| a.is_on());
        let log = self.session.agent_log();
        if !on {
            ui.label(muted("Cổng cho agent đang tắt."));
            if ui.button("Mở cài đặt cổng…").clicked() {
                out.push(Act::Settings(SettingsTab::Agents));
            }
        }
        if log.is_empty() {
            if on {
                ui.label(muted(
                    "Cổng đang bật. Chưa có agent nào đọc hay sửa tài liệu này.",
                ));
            }
            acts.extend(out.into_iter().map(Action::Ai));
            return;
        }
        ui.horizontal(|ui| {
            ui.label(muted(format!("{} lần gọi, mới nhất ở trên", log.len())));
            if ui.small_button("Xuất nhật ký…").clicked() {
                out.push(Act::Export);
            }
        });
        // Sessions that still have changes waiting for the person.
        let mut waiting: BTreeMap<u64, usize> = BTreeMap::new();
        for r in self.session.doc().paragraphs().flat_map(|p| p.revisions()) {
            if let Some(s) = r.agent_session {
                *waiting.entry(s).or_default() += 1;
            }
        }
        egui::ScrollArea::vertical()
            .id_salt("activity-scroll")
            .auto_shrink(false)
            .show(ui, |ui| {
                let mut sessions: Vec<(u64, &str)> = Vec::new();
                for e in log.iter().rev() {
                    if !sessions.iter().any(|(s, _)| *s == e.session) {
                        sessions.push((e.session, &e.agent));
                    }
                }
                for (session, agent) in sessions {
                    boxed(ui, theme::CARD, |ui| {
                        ui.label(bold(agent));
                        let n = waiting.get(&session).copied().unwrap_or(0);
                        if n > 0 {
                            ui.label(muted(format!("{n} thay đổi đang chờ bạn duyệt")));
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Chấp nhận tất cả").clicked() {
                                    out.push(Act::Review(session, true));
                                }
                                if ui
                                    .button("Hoàn tác tất cả")
                                    .on_hover_text("Bỏ mọi thay đổi của phiên agent này; chữ bạn tự gõ vẫn còn")
                                    .clicked()
                                {
                                    out.push(Act::Review(session, false));
                                }
                            });
                        }
                        ui.separator();
                        for e in log.iter().rev().filter(|e| e.session == session) {
                            self.activity_row(ui, e, acts);
                        }
                    });
                    ui.add_space(6.0);
                }
            });
        acts.extend(out.into_iter().map(Action::Ai));
    }

    fn activity_row(&self, ui: &mut Ui, e: &LogEntry, acts: &mut Vec<Action>) {
        let at = i64::try_from(e.at_ms).ok();
        let at = at.and_then(chrono::DateTime::from_timestamp_millis);
        let at = at.map(|t| {
            t.with_timezone(&chrono::Local)
                .format("%H:%M:%S")
                .to_string()
        });
        let what = tools::find(&e.tool).map_or(e.tool.as_str(), |t| t.title);
        let mut text = format!("{}  {what}", at.unwrap_or_default());
        if !e.targets.is_empty() {
            text.push_str(&format!(" · {} chỗ", e.targets.len()));
        }
        if e.dry_run {
            text.push_str(" · chạy thử");
        }
        if e.outcome != "ok" {
            text.push_str(" · ");
            text.push_str(agents::refusal_vi(&e.outcome));
        }
        let color = if e.outcome == "ok" {
            theme::FG
        } else {
            theme::DANGER_FG
        };
        let mut tip = e.tool.clone();
        if e.outcome != "ok" {
            tip = format!("{tip} ({})", e.outcome);
        }
        if !e.commands.is_empty() {
            let mut names: Vec<&str> = e.commands.iter().map(String::as_str).collect();
            names.dedup();
            tip = format!("{tip}\n{}", names.join(", "));
        }
        let row = egui::Button::new(RichText::new(text).size(12.5).color(color))
            .frame(false)
            .wrap();
        let first = e.targets.iter().find_map(|t| {
            let id = BlockId::parse_reference(t).ok()?;
            self.session.doc().paragraph(id).ok().map(|_| id)
        });
        let r = ui.add(row).on_hover_text(tip);
        if r.clicked()
            && let Some(id) = first
        {
            acts.push(Action::Select(id));
        }
    }

    // ---- questions only the person can answer

    /// Whether an AI matter waits for the person, over everything else.
    pub(super) fn ai_asks(&self) -> bool {
        self.assistant.consent().is_some() || self.question().is_some()
    }

    fn question(&self) -> Option<&vw_mcp::Question> {
        self.agents.as_ref()?.gate().question()
    }

    pub(super) fn ai_modals(&mut self, ctx: &egui::Context) {
        if let Some(provider) = self.assistant.consent().cloned() {
            let mut answer = None;
            modal(ctx, "ai-consent", 460.0, |ui| {
                ui.heading("Gửi nội dung ra ngoài máy?");
                ui.add_space(4.0);
                ui.label("Đây là lần đầu bạn gửi nội dung tới nhà cung cấp này. Phần văn bản của yêu cầu sẽ đi thẳng từ máy bạn tới họ.");
                egui::Grid::new("ai-consent-grid")
                    .num_columns(2)
                    .spacing(vec2(14.0, 8.0))
                    .show(ui, |ui| {
                        for (name, value) in [
                            ("Nhà cung cấp", provider.kind.label()),
                            ("Địa chỉ", provider.host()),
                            ("Nơi xử lý", provider.kind.country()),
                            ("Huấn luyện", provider.kind.training()),
                        ] {
                            ui.label(muted(name));
                            ui.add(egui::Label::new(value).wrap());
                            ui.end_row();
                        }
                    });
                if let Some(url) = provider.kind.terms_url() {
                    ui.hyperlink_to("Đọc điều khoản của nhà cung cấp", url);
                }
                let mask =
                    self.assistant.ai().settings().mask || self.assistant.ai().policy().force_mask;
                ui.label(muted(if mask {
                    "CCCD, số điện thoại, email, mã số thuế và số tài khoản được che trên máy trước khi gửi."
                } else {
                    "Bạn đang tắt tính năng che dữ liệu cá nhân trước khi gửi."
                }));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if primary(ui, "Đồng ý") {
                        answer = Some(true);
                    }
                    if ui.button("Không đồng ý").clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Escape))
                    {
                        answer = Some(false);
                    }
                });
            });
            match answer {
                Some(true) => self.assistant.agree(self.session.doc()),
                Some(false) => self.assistant.decline(),
                None => {}
            }
            return;
        }
        let Some(question) = self.question().cloned() else {
            return;
        };
        let mut answer = None;
        modal(ctx, "agent-question", 480.0, |ui| {
            ui.heading("Agent xin phép");
            ui.add_space(4.0);
            ui.add(egui::Label::new(question.text_vi()).wrap());
            ui.label(muted(
                "Chỉ cho phép nếu chính bạn vừa nhờ ứng dụng AI đó làm việc này. Nội dung trong tài liệu có thể xúi agent làm điều bạn không muốn.",
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                // The safe answer is the plain one; Enter answers neither.
                if ui.button("Từ chối").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    answer = Some(false);
                }
                if ui.button("Cho phép lần này").clicked() {
                    answer = Some(true);
                }
            });
        });
        if let (Some(allow), Some(agents)) = (answer, &mut self.agents) {
            agents.gate_mut().answer(question.id, allow);
        }
    }
}

/// Whether a log entry is of a call that changes the document.
fn is_edit(e: &LogEntry) -> bool {
    e.tool == tools::BATCH || e.tool == tools::RUN
}

fn pane_head(ui: &mut Ui, title: &str, close: Act, out: &mut Vec<Act>) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(bold(title));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if tool_small(ui, Icon::Close, "Đóng bảng").clicked() {
                out.push(close);
            }
            if tool_small(ui, Icon::Gear, "Cài đặt AI").clicked() {
                out.push(Act::Settings(SettingsTab::Model));
            }
        });
    });
}

fn card_view(
    ui: &mut Ui,
    card: &Card,
    outgoing: Option<&str>,
    next_hidden: usize,
    out: &mut Vec<Act>,
    acts: &mut Vec<Action>,
) {
    let rewrite = matches!(card.ask.task, Task::Rewrite(_));
    boxed(ui, theme::CARD, |ui| {
        ui.label(RichText::new(&card.title).strong().color(theme::HEADING));
        if !card.hidden.is_empty() {
            hidden_warning(ui, card, next_hidden, acts);
        }
        match &card.stage {
            Stage::Ready => ready_view(ui, card, outgoing),
            Stage::Failed(why) => failed_view(ui, card, why, out),
            Stage::Working | Stage::Done(_) | Stage::Placed => {
                let (from, to) = ("Bản gốc", "Đề xuất");
                if !rewrite {
                    passage(ui, &card.text);
                } else if ui.available_width() >= 340.0 {
                    ui.columns(2, |c| {
                        c[0].label(muted(from));
                        passage(&mut c[0], &card.original);
                        c[1].label(muted(to));
                        passage(&mut c[1], &card.text);
                    });
                } else {
                    ui.label(muted(from));
                    passage(ui, &card.original);
                    ui.separator();
                    ui.label(muted(to));
                    passage(ui, &card.text);
                }
            }
        }
    });
}

fn hidden_warning(ui: &mut Ui, card: &Card, next: usize, acts: &mut Vec<Action>) {
    boxed(ui, theme::UNSAVED_BG, |ui| {
        ui.label(
            bold("Tài liệu có nội dung ẩn")
                .size(13.0)
                .color(theme::UNSAVED_FG),
        );
        ui.label(
            RichText::new(format!(
                "{} đoạn có chữ mà người đọc không thấy. Phần đó không được gửi cho mô hình.",
                card.hidden.len()
            ))
            .size(12.5)
            .color(theme::UNSAVED_FG),
        );
        if ui.button("Tới chỗ có chữ ẩn").clicked()
            && let Some(id) = card.hidden.get(next % card.hidden.len())
        {
            acts.push(Action::Select(*id));
        }
    });
}

fn ready_view(ui: &mut Ui, card: &Card, outgoing: Option<&str>) {
    if let Some(e) = card.estimate {
        ui.label(format!(
            "Khoảng {} token gửi đi, {} token trả về",
            thousands(e.input_tokens as f64),
            thousands(e.output_tokens as f64)
        ));
        ui.label(match e.cost {
            Some(cost) => format!("Ước tính {} ₫", thousands(cost.ceil())),
            None => "Chưa tính được tiền: chưa nhập giá mô hình trong Cài đặt AI.".to_owned(),
        });
    }
    if card.masked > 0 {
        ui.label(muted(format!(
            "Đã che {} dữ liệu cá nhân trước khi gửi.",
            card.masked
        )));
    }
    if let Some(text) = outgoing {
        egui::CollapsingHeader::new(RichText::new("Xem nội dung sẽ gửi").size(13.0))
            .id_salt("ai-outgoing")
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("ai-outgoing-scroll")
                    .max_height(220.0)
                    .show(ui, |ui| passage(ui, text));
            });
    }
}

fn failed_view(ui: &mut Ui, card: &Card, why: &str, out: &mut Vec<Act>) {
    ui.add(egui::Label::new(RichText::new(why).color(theme::DANGER_FG)).wrap());
    if !card.chapters.is_empty() {
        ui.add_space(4.0);
        ui.label("Tóm tắt từng chương:");
        for (id, name) in &card.chapters {
            if ui.add(egui::Button::new(name).wrap()).clicked() {
                out.push(Act::SummarizeChapter(*id));
            }
        }
    }
}

/// What can be done with a request, however far it is.
fn card_foot(ui: &mut Ui, card: &Card, out: &mut Vec<Act>) {
    let stop = match card.stage {
        Stage::Ready => {
            ui.horizontal(|ui| {
                if primary(ui, "Gửi đi") {
                    out.push(Act::Send);
                }
                if ui.button("Hủy").clicked() {
                    out.push(Act::Discard);
                }
            });
            return;
        }
        Stage::Failed(_) => {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Thử lại").clicked() {
                    out.push(Act::Again);
                }
                if ui.button("Cài đặt AI…").clicked() {
                    out.push(Act::Settings(SettingsTab::Model));
                }
                if ui.button("Bỏ").clicked() {
                    out.push(Act::Discard);
                }
            });
            return;
        }
        Stage::Working => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(muted(if card.text.is_empty() {
                    "Đang chờ mô hình…"
                } else {
                    "Đang viết…"
                }));
                if ui.button("Dừng").clicked() {
                    out.push(Act::Stop);
                }
            });
            return;
        }
        Stage::Done(stop) => stop,
        Stage::Placed => {
            ui.label(
                RichText::new(
                    "Đã đưa vào tài liệu, có nhãn \u{201c}do AI tạo\u{201d}. Ctrl+Z để hoàn tác.",
                )
                .size(12.5)
                .color(theme::SAVED_FG),
            );
            return;
        }
    };
    let note = match stop {
        Stop::Done => None,
        Stop::Length => Some("Câu trả lời bị ngắt vì quá dài: phần cuối còn thiếu."),
        Stop::Refused => Some("Mô hình từ chối yêu cầu này."),
        Stop::Cancelled => Some("Bạn đã dừng giữa chừng: phần cuối còn thiếu."),
        Stop::Cut => Some("Mất kết nối giữa chừng: phần cuối còn thiếu."),
    };
    if let Some(note) = note {
        ui.label(RichText::new(note).size(12.5).color(theme::UNSAVED_FG));
    }
    let usable = stop != Stop::Refused && !card.text.trim().is_empty();
    ui.horizontal_wrapped(|ui| {
        if matches!(card.ask.task, Task::Rewrite(_)) {
            if primary_if(ui, "Chấp nhận", usable) {
                out.push(Act::Accept(Place::Replace));
            }
        } else {
            let insert = if card.ask.task == Task::Outline {
                "Chèn dàn ý với kiểu Đề mục 1–3"
            } else {
                "Chèn sau đoạn có con trỏ lúc gửi"
            };
            ui.scope(|ui| {
                if primary_if(ui, "Chèn vào tài liệu", usable) {
                    out.push(Act::Accept(Place::Insert));
                }
            })
            .response
            .on_hover_text(insert);
            let over = card.ask.task == Task::Ask && matches!(card.ask.scope, Scope::Selection(_));
            if over
                && ui
                    .add_enabled(usable, egui::Button::new("Thay chữ đã chọn"))
                    .clicked()
            {
                out.push(Act::Accept(Place::Replace));
            }
        }
        if ui.button("Bỏ").clicked() {
            out.push(Act::Discard);
        }
        if ui.button("Thử lại").clicked() {
            out.push(Act::Again);
        }
        if usable && ui.button("Sao chép").clicked() {
            ui.ctx().copy_text(card.text.clone());
        }
    });
}
