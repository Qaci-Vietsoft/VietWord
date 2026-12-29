//! What the person sees of AI: the bar of panes on the right, the assistant's pane, the pane of what agents did,
//! and the questions only the person can answer. The work itself is in [`crate::assistant`]
//! and [`crate::agents`]; the settings are in the `ai_settings` module.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Color32, FontFamily, FontId, Id, Margin, Response, RichText, Stroke, Ui, vec2,
};
use serde_json::json;
use vs_ai_client::{Kind, Provider, Status, Stop, group as thousands};
use vw_agent::PageFacts;
use vw_agent::assist::{self, Scope, Selection, Task, Tone};
use vw_agent::theme::{self as looks, Theme};
use vw_doc::{BlockId, BorderLine, Document, PageBorder};
use vw_engine::{LogEntry, Origin, Session};
use vw_layout::fonts::Fonts;
use vw_mcp::{Host, tools};

use super::ai_accounts::{self, Pick};
use super::ai_settings::Tab as SettingsTab;
use super::{Action, VietWordApp, theme, tool_small};
use crate::agents;
use crate::assistant::{Ask, Card, Place, Stage};
use crate::editor::Pos;
use crate::icons::Icon;

pub(super) const OFF_BY_POLICY: &str = "Tổ chức của bạn đã tắt tính năng AI";
const SELECT_FIRST: &str = "Hãy bôi đen một đoạn trước";
/// What "Trình bày tài liệu này bằng AI" asks for (WRD-F12.6).
const DESIGN: &str = "Trình bày tài liệu này cho đẹp và hợp nội dung: chọn phông chữ, màu đề mục, màu trang, viền trang và hoa văn tiêu đề. Không sửa chữ của tài liệu.";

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

/// How another theme is asked for, before the request it is for (WRD-F12.6).
const ANOTHER: &str = "Một bộ định dạng khác hẳn bộ vừa rồi, vẫn đúng yêu cầu: ";

/// An AI matter a button asks for.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Act {
    Pane,
    Rewrite(Tone),
    Summarize(With),
    SummarizeChapter(BlockId),
    Outline,
    Ask,
    /// Asks for a layout of the whole document, as a theme to apply.
    Design,
    Again,
    Send,
    Stop,
    Accept(Place),
    /// Puts the answer in place of the one put in before.
    AcceptOver,
    /// Puts the proposed theme into the document (WRD-F12.6).
    ApplyTheme,
    /// Puts the answer in, laid out, with the theme that came with it (WRD-F12.6).
    AcceptStyled,
    Discard,
    Activity,
    NewChat,
    Review(u64, bool),
    Export,
    Labels,
    Settings(SettingsTab),
    /// Opens the settings at a card of the list of accounts.
    Connect(Pick),
    UseAccount(Provider),
    /// One touch: a plan connected before, or Claude Code signed in on this computer.
    AutoConnect,
    /// The AI setup with "Tùy chọn khác" open.
    MoreOptions,
    /// Checks the account in use again, in the AI setup.
    Reconnect,
}

/// The panes' own state.
#[derive(Default)]
pub(super) struct Panes {
    pub open: bool,
    pub activity: bool,
    request: String,
    with: With,
    /// Which hidden place to jump to next.
    next_hidden: usize,
    focus_request: bool,
    /// A request just started: bring its card into view.
    show_card: bool,
    /// Earlier requests of this conversation and what came of them, oldest first.
    history: Vec<Turn>,
    /// The paragraphs the last answer put in became, for the next one to take their place.
    placed: Vec<BlockId>,
}

/// One earlier exchange with the assistant, as the conversation shows it.
pub(super) struct Turn {
    you: String,
    /// The start of the answer, to show.
    ai: String,
    /// The whole answer, to send with the next request.
    answer: String,
    note: String,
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

/// A command as wide as the pane: the main one filled, the others outlined (as in VietSlide).
fn wide(ui: &mut Ui, label: &str, enabled: bool, main: bool) -> Response {
    let (fill, text, stroke) = if main {
        (theme::PRIMARY, Color32::WHITE, Stroke::NONE)
    } else {
        (theme::CARD, theme::FG, Stroke::new(1.0, theme::BORDER))
    };
    let button = egui::Button::new(RichText::new(label).size(13.5).color(text))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(8);
    let size = vec2(ui.available_width(), if main { 40.0 } else { 36.0 });
    // Sized, not stretched, so the label sits in the middle as in VietSlide.
    ui.add_enabled_ui(enabled, |ui| ui.add_sized(size, button))
        .inner
}

/// What the person asked, on the right like a message they sent.
fn you_said(ui: &mut Ui, text: &str) {
    ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
        egui::Frame::new()
            .fill(theme::PRIMARY_SOFT)
            .corner_radius(10)
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() * 0.85);
                ui.add(egui::Label::new(RichText::new(text).color(theme::HEADING)).wrap());
            });
    });
    ui.add_space(4.0);
}

/// Whether the card is a theme and nothing to put in (WRD-F12.6).
fn theme_only(card: &Card) -> bool {
    card.theme.is_some() && looks::body(&card.text).is_none()
}

/// An answer as it will go in: its title, headings, lists, bold, italic, colours and
/// alignment, without the marks the model wrote them with (WRD-F12.6).
fn rich_view(ui: &mut Ui, text: &str) {
    use egui::text::{LayoutJob, TextFormat};
    let plain = ui.visuals().text_color();
    for p in assist::rich(text) {
        let (size, strong, color) = match p.style.as_deref() {
            Some("Title") => (18.0, true, theme::HEADING),
            Some("Heading1") => (15.5, true, theme::HEADING),
            Some(_) => (14.0, true, theme::HEADING),
            None => (13.5, false, plain),
        };
        let mut job = LayoutJob::default();
        if p.list.is_some() {
            job.append(
                "•  ",
                0.0,
                TextFormat::simple(FontId::proportional(size), color),
            );
        }
        for r in &p.runs {
            let family = if r.bold || strong {
                theme::bold_ui()
            } else if r.italic {
                theme::italic_ui()
            } else {
                FontFamily::Proportional
            };
            let color = r.color.map_or(color, |[red, green, blue]| {
                Color32::from_rgb(red, green, blue)
            });
            let mut f = TextFormat::simple(FontId::new(size, family), color);
            // Bold and italic at once: bold, slanted.
            f.italics = r.italic && (r.bold || strong);
            job.append(&r.text, 0.0, f);
        }
        let align = match p.align {
            Some("center") => egui::Align::Center,
            Some("right") => egui::Align::Max,
            _ => egui::Align::Min,
        };
        ui.with_layout(egui::Layout::top_down(align), |ui| {
            ui.add(egui::Label::new(job).wrap());
        });
    }
}

/// The account's name, short: as the AI setup shows it.
fn short_name(provider: &Provider) -> &'static str {
    match provider.kind {
        Kind::ClaudeCode => "Claude Code",
        Kind::ChatGpt => "ChatGPT",
        _ => ai_accounts::Pick::of(provider).title(),
    }
}

/// "Kết nối AI một chạm": the account signed in on this computer, with no key.
fn one_touch(ui: &mut Ui, working: bool, out: &mut Vec<Act>) {
    boxed(ui, theme::CARD, |ui| {
        ui.label(bold("Kết nối AI một chạm").size(14.0).color(theme::HEADING));
        ui.label(
            muted("Dùng gói ChatGPT hoặc Claude Code có sẵn trên máy này. Không cần khóa API.")
                .size(12.5),
        );
        ui.horizontal(|ui| {
            if primary_if(ui, "Thiết lập tự động", !working) {
                out.push(Act::AutoConnect);
            }
            if ui.button("Tùy chọn khác").clicked() {
                out.push(Act::MoreOptions);
            }
            if working {
                ui.spinner();
            }
        });
    });
}

/// "AI đã kết nối": where the answers come from.
fn connected_card(ui: &mut Ui, account: &str, out: &mut Vec<Act>) {
    boxed(ui, theme::CARD, |ui| {
        ui.label(bold("AI đã kết nối").size(14.0).color(theme::HEADING));
        ui.label(muted(format!("Câu trả lời đến từ tài khoản {account} của bạn.")).size(12.5));
        ui.horizontal(|ui| {
            if primary(ui, "Kết nối lại") {
                out.push(Act::Reconnect);
            }
            if ui.button("Tùy chọn khác").clicked() {
                out.push(Act::MoreOptions);
            }
        });
    });
    ui.add_space(6.0);
}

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
        self.app.load(path).map(|_| ())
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
        if let Some(why) = self.assistant.take_auto_failed() {
            self.open_settings_saying(SettingsTab::Model, why, true);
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
        let after = match &scope {
            Scope::Selection(s) => s.last,
            _ => self.editor.sel.head.para,
        };
        self.remember(None);
        self.share_history();
        let doc = self.session.doc();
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
                | Act::Design
        );
        if opens {
            self.show_assistant(true);
        }
        let ready = matches!(self.assistant.ai().status(), Status::Ready { .. });
        // The page keeps the keyboard, so typing goes on; the request box and dialogs take it.
        self.focus_page = !matches!(act, Act::Settings(_) | Act::Export | Act::NewChat);
        let scoped = |app: &mut Self, task: Task, with: With| match app.scope(with) {
            Ok(scope) => app.start(None, task, scope, String::new()),
            Err(why) => app.say(ctx, why, false),
        };
        match act {
            Act::Pane => self.show_assistant(!self.panes.open),
            // The pane says that AI is off, and how to turn it on.
            Act::Rewrite(_)
            | Act::Summarize(_)
            | Act::SummarizeChapter(_)
            | Act::Ask
            | Act::Design
                if !ready => {}
            Act::Design => {
                let title = Some("Trình bày tài liệu này".to_owned());
                self.start(title, Task::Ask, Scope::Document, DESIGN.to_owned());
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
                match self.scope(self.panes.with) {
                    Ok(scope) => {
                        self.start(None, Task::Ask, scope, request);
                        // Sent, as in a chat: the box is ready for the next message.
                        self.panes.request.clear();
                    }
                    Err(why) => self.say(ctx, why, false),
                }
            }
            Act::Again if self.assistant.card().is_some_and(theme_only) => {
                // Another theme, the model knowing which one it proposed.
                let Some(ask) = self.assistant.card().map(|c| c.ask.clone()) else {
                    return;
                };
                self.remember(None);
                self.share_history();
                self.panes.show_card = true;
                // The request is said again, or the model drifts from it.
                let request = match ask.request.strip_prefix(ANOTHER) {
                    Some(_) => ask.request.clone(),
                    None => format!("{ANOTHER}{}", ask.request.trim()),
                };
                let other = Ask { request, ..ask };
                self.assistant.ask(self.session.doc(), other);
            }
            Act::ApplyTheme => {
                let done = self.assistant.apply_theme(&mut self.session);
                self.editor.fix(self.session.doc());
                match done {
                    Ok(()) => self.say(ctx, "Đã áp dụng định dạng.", false),
                    Err(why) => self.say(ctx, why, true),
                }
            }
            Act::Again => {
                let placed = self.assistant.card().map(|c| c.stage == Stage::Placed);
                if placed == Some(true) {
                    // The answer that went in stays in the conversation, for the next to differ.
                    self.remember(None);
                    self.share_history();
                }
                if let Some(ask) = self.assistant.card().map(|c| c.ask.clone()) {
                    self.assistant.ask(self.session.doc(), ask);
                }
            }
            Act::AcceptOver => {
                let before: Vec<BlockId> =
                    self.session.doc().paragraphs().map(|p| p.id()).collect();
                let kept = self.panes.placed.clone();
                let done = self.assistant.accept_over(&mut self.session, &kept);
                if done.is_ok() {
                    self.placed(&before, &kept);
                }
                self.editor.fix(self.session.doc());
                self.page.reveal_caret();
                match done {
                    Ok(()) => self.say(ctx, "Đã thay bản trước.", false),
                    Err(why) => self.say(ctx, why, true),
                }
            }
            Act::Send => self.assistant.send(),
            Act::Stop => self.assistant.stop(),
            Act::Discard => {
                self.remember(Some("Đã bỏ"));
                self.assistant.discard();
            }
            Act::NewChat => {
                // An answer still coming is stopped, as when its card is closed.
                self.assistant.discard();
                self.panes.history.clear();
                self.panes.placed.clear();
                self.assistant.set_earlier(Vec::new());
                self.panes.request.clear();
                self.panes.focus_request = true;
            }
            act @ (Act::Accept(_) | Act::AcceptStyled) => {
                let (place, styled) = match act {
                    Act::Accept(place) => (place, false),
                    _ => (Place::Insert, true),
                };
                let before: Vec<BlockId> =
                    self.session.doc().paragraphs().map(|p| p.id()).collect();
                let replaced = match (&place, self.assistant.card().map(|c| &c.ask.scope)) {
                    (Place::Replace, Some(Scope::Selection(sel))) => Some(sel.clone()),
                    _ => None,
                };
                // What follows the selection in its last paragraph is left as it was.
                let rest = replaced.as_ref().and_then(|sel| {
                    let p = self.session.doc().paragraph(sel.last).ok()?;
                    Some(p.text().len().saturating_sub(sel.end))
                });
                // An empty paragraph the answer starts in becomes part of it.
                let filled: Vec<BlockId> = match (place, self.assistant.card()) {
                    (Place::Insert, Some(c)) => (self.session.doc().paragraph(c.ask.after))
                        .ok()
                        .filter(|p| p.text().is_empty())
                        .map(|p| vec![p.id()])
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
                let done = if styled {
                    self.assistant.accept_styled(&mut self.session)
                } else {
                    self.assistant.accept(&mut self.session, place)
                };
                if done.is_ok() {
                    self.panes.placed = if place == Place::Insert {
                        let doc = self.session.doc();
                        doc.paragraphs()
                            .map(|p| p.id())
                            .filter(|id| !before.contains(id) || filled.contains(id))
                            .collect()
                    } else {
                        Vec::new()
                    };
                    // As after typing: the caret ends up after what was put in, nothing selected.
                    let doc = self.session.doc();
                    let added = doc
                        .paragraphs()
                        .filter(|p| !before.contains(&p.id()))
                        .last();
                    let caret = match (added, &replaced, rest) {
                        (Some(p), _, _) => Some(Pos {
                            para: p.id(),
                            offset: p.text().len(),
                        }),
                        (None, Some(sel), Some(rest)) => match doc.paragraph(sel.last) {
                            Ok(p) => Some(Pos {
                                para: sel.last,
                                offset: p.text().len().saturating_sub(rest),
                            }),
                            Err(_) => before
                                .iter()
                                .take_while(|id| **id != sel.last)
                                .filter_map(|id| doc.paragraph(*id).ok())
                                .last()
                                .map(|p| Pos {
                                    para: p.id(),
                                    offset: p.text().len(),
                                }),
                        },
                        _ => None,
                    };
                    if let Some(caret) = caret {
                        self.editor.move_to(doc, caret, false);
                    }
                }
                self.editor.fix(self.session.doc());
                self.page.reveal_caret();
                match done {
                    Ok(()) if styled => self.say(ctx, "Đã đưa vào tài liệu và định dạng.", false),
                    Ok(()) => self.say(ctx, "Đã đưa vào tài liệu.", false),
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
            Act::Connect(pick) => {
                self.open_settings(SettingsTab::Model);
                if let Some(mut st) = self.settings.take() {
                    self.pick(&mut st, pick);
                    self.settings = Some(st);
                }
            }
            Act::AutoConnect => {
                if self.assistant.connect_auto() {
                    self.say(ctx, "Trợ lý AI đang dùng gói ChatGPT của bạn.", false);
                }
            }
            Act::MoreOptions => self.open_settings_saying(SettingsTab::Model, String::new(), false),
            Act::Reconnect => {
                self.open_settings(SettingsTab::Model);
                if let Some(provider) = self.assistant.ai().settings().provider.clone() {
                    let key = self.assistant.ai().key(&provider).ok().flatten();
                    self.assistant.probe(provider, key);
                    self.recheck_current();
                }
            }
            Act::UseAccount(provider) => match self.assistant.ai_mut().use_account(&provider) {
                Ok(()) => {
                    let name = Pick::of(&provider).title();
                    self.say(ctx, format!("Trợ lý AI đang dùng {name}."), false);
                }
                Err(e) => self.say(ctx, e.message_vi(), true),
            },
        }
    }

    /// Puts the current card into the conversation's history, with `note` or what its stage
    /// says came of it.
    fn remember(&mut self, note: Option<&str>) {
        let Some(card) = self.assistant.card() else {
            return;
        };
        let you = if card.ask.request.trim().is_empty() {
            card.title.clone()
        } else {
            card.ask.request.trim().to_owned()
        };
        let note = match (note, &card.stage) {
            (Some(n), _) => n.to_owned(),
            (None, Stage::Placed) if theme_only(card) => "Đã áp dụng định dạng".to_owned(),
            (None, Stage::Placed) => "Đã đưa vào tài liệu".to_owned(),
            (None, Stage::Failed(why)) => why.clone(),
            (None, Stage::Ready) => "Chưa gửi".to_owned(),
            (None, _) => String::new(),
        };
        // A theme shows by its name, not as the block the model wrote it in.
        let mut ai = looks::prose(&card.text);
        if let Some(t) = &card.theme {
            ai = format!("{ai}\nBộ định dạng: {}", t.name).trim().to_owned();
        }
        let ai: String = ai.chars().take(1200).collect();
        let answer = card.text.clone();
        self.panes.history.push(Turn {
            you,
            ai,
            answer,
            note,
        });
    }

    /// Tells the assistant what was said so far in this conversation.
    fn share_history(&mut self) {
        let turns = (self.panes.history.iter())
            .filter(|t| !t.answer.trim().is_empty())
            .map(|t| (t.you.clone(), t.answer.clone()))
            .collect();
        self.assistant.set_earlier(turns);
    }

    /// The answer put in before is still in the document, all of it.
    fn placed_is_there(&self) -> bool {
        let doc = self.session.doc();
        !self.panes.placed.is_empty()
            && self
                .panes
                .placed
                .iter()
                .all(|id| doc.paragraph(*id).is_ok())
    }

    /// After an answer went in: remembers the paragraphs it became (`kept`, and any new one)
    /// and leaves the caret after them, as after typing.
    fn placed(&mut self, before: &[BlockId], kept: &[BlockId]) {
        let doc = self.session.doc();
        self.panes.placed = doc
            .paragraphs()
            .map(|p| p.id())
            .filter(|id| !before.contains(id) || kept.contains(id))
            .collect();
        let last = self
            .panes
            .placed
            .last()
            .and_then(|id| doc.paragraph(*id).ok());
        if let Some(p) = last {
            let caret = Pos {
                para: p.id(),
                offset: p.text().len(),
            };
            self.editor.move_to(doc, caret, false);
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

    // ---- the bar of panes on the right edge

    /// A narrow bar on the window's right edge, one button per pane, like the side bar of a
    /// code editor: a click opens the pane, a second click closes it.
    pub(super) fn pane_bar(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            let bar = |ui: &mut Ui, icon: Icon, name: &str, tip: &str, on: bool| {
                let (rect, r) = ui.allocate_exact_size(vec2(38.0, 38.0), egui::Sense::click());
                let r = r.on_hover_text(tip);
                r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
                let bg = if on {
                    theme::PRIMARY_SOFT
                } else if r.hovered() {
                    theme::MUTED
                } else {
                    theme::CARD
                };
                ui.painter().rect_filled(rect, 8, bg);
                if on {
                    let edge = egui::Rect::from_min_size(
                        rect.left_top() + vec2(-5.0, 8.0),
                        vec2(3.0, rect.height() - 16.0),
                    );
                    ui.painter().rect_filled(edge, 2, theme::PRIMARY);
                }
                let color = if on { theme::PRIMARY } else { theme::MUTED_FG };
                crate::icons::paint(ui.painter(), rect.shrink(9.0), icon, color, color, bg);
                ui.add_space(4.0);
                r.clicked()
            };
            if bar(
                ui,
                Icon::Ai,
                "Trợ lý AI",
                "Trợ lý AI: viết lại, tóm tắt, hỏi đáp (Ctrl+Alt+I)",
                self.panes.open,
            ) {
                acts.push(Action::Ai(Act::Pane));
            }
            if bar(
                ui,
                Icon::Agent,
                "Hoạt động của agent",
                "Các lần agent đọc và sửa tài liệu này; hoàn tác cả phiên",
                self.panes.activity,
            ) {
                acts.push(Action::Ai(Act::Activity));
            }
            if bar(
                ui,
                Icon::Comments,
                "Ngăn bình luận",
                "Bình luận trong tài liệu",
                self.show_comments,
            ) {
                acts.push(Action::Comments);
            }
        });
    }

    /// The quick commands on a right click.
    pub(super) fn page_menu(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        if self.page.picked.is_some() {
            super::picture_menu(ui, acts);
            ui.separator();
        }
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
        if let Some(url) = self.editor.link_around(self.session.doc()) {
            ui.separator();
            for (label, action) in [
                ("Mở liên kết", Action::OpenLink(url.clone())),
                ("Sửa liên kết…", Action::EditLink),
                ("Sao chép liên kết", Action::CopyLink(url)),
                ("Bỏ liên kết", Action::RemoveLink),
            ] {
                if ui.button(label).clicked() {
                    acts.push(action);
                    ui.close();
                }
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
        let status = self.assistant.ai().status();
        self.assistant_head(ui, &status, &mut out);
        let Status::Ready { provider, model } = status else {
            self.assistant_off(ui, &status, &mut out);
            acts.extend(out.into_iter().map(Action::Ai));
            return;
        };
        let place = if provider.is_local() {
            "chạy trên máy, không gửi đi đâu".to_owned()
        } else if provider.kind == Kind::ClaudeCode {
            "gửi tới Anthropic qua Claude Code".to_owned()
        } else if provider.kind == Kind::ChatGpt {
            "Đang dùng gói ChatGPT".to_owned()
        } else {
            format!("gửi tới {}", provider.host())
        };
        self.account_menu(ui, &provider, &format!("{} · {place}", model.id), &mut out);
        if provider.kind == Kind::ChatGpt {
            ui.hyperlink_to("Quản lý hạn mức", vs_ai_client::CHATGPT_USAGE);
        }
        let over = self.placed_is_there();
        // What to do with the proposal and the request box stay in sight at the bottom.
        egui::Panel::bottom("assistant-foot")
            .resizable(false)
            .frame(egui::Frame::new().inner_margin(Margin::symmetric(0, 8)))
            .show(ui, |ui| {
                if let Some(card) = self.assistant.card() {
                    card_foot(ui, card, over, &mut out);
                    ui.separator();
                }
                self.composer(ui, &mut out, acts);
            });
        let show_card = std::mem::take(&mut self.panes.show_card);
        egui::ScrollArea::vertical()
            .id_salt("assistant-scroll")
            .auto_shrink(false)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.add_space(6.0);
                if self.panes.history.is_empty() && self.assistant.card().is_none() {
                    self.ready_to_help(ui, true, &mut out);
                    connected_card(
                        ui,
                        &format!("{} · {}", short_name(&provider), model.id),
                        &mut out,
                    );
                }
                for turn in &self.panes.history {
                    you_said(ui, &turn.you);
                    boxed(ui, theme::CARD, |ui| {
                        if !turn.ai.is_empty() {
                            passage(ui, &turn.ai);
                        }
                        if !turn.note.is_empty() {
                            ui.label(muted(&turn.note));
                        }
                    });
                    ui.add_space(6.0);
                }
                if let Some(card) = self.assistant.card() {
                    let you = if card.ask.request.trim().is_empty() {
                        card.title.as_str()
                    } else {
                        card.ask.request.trim()
                    };
                    you_said(ui, you);
                    let outgoing = self.assistant.outgoing();
                    let hidden = self.panes.next_hidden;
                    let (doc, fonts) = (self.session.doc(), &self.fonts);
                    let view = ui.scope(|ui| {
                        let shown = Shown {
                            outgoing: outgoing.as_deref(),
                            next_hidden: hidden,
                            doc,
                            fonts,
                        };
                        card_view(ui, card, &shown, &mut out, acts);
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

    /// The pane's head, as in VietSlide: the assistant's mark, its name and the account in use,
    /// its buttons, then what goes with a request and the labels on the page.
    fn assistant_head(&mut self, ui: &mut Ui, status: &Status, out: &mut Vec<Act>) {
        let agents_on = self
            .agents
            .as_ref()
            .is_some_and(crate::agents::Agents::is_on);
        let account = match status {
            Status::Ready { provider, model } => format!("{} · {}", short_name(provider), model.id),
            _ => "Chưa kết nối".to_owned(),
        };
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (mark, _) = ui.allocate_exact_size(vec2(34.0, 34.0), egui::Sense::hover());
            ui.painter().rect_filled(mark, 8, theme::PRIMARY_SOFT);
            let at = egui::Rect::from_center_size(mark.center(), vec2(18.0, 18.0));
            crate::icons::paint(
                ui.painter(),
                at,
                Icon::Ai,
                theme::PRIMARY,
                theme::PRIMARY,
                theme::PRIMARY_SOFT,
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(bold("Trợ lý AI VietWord").size(15.0).color(theme::HEADING));
                ui.add(egui::Label::new(muted(account).size(12.0)).truncate());
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if tool_small(ui, Icon::Close, "Đóng bảng").clicked() {
                    out.push(Act::Pane);
                }
                if tool_small(ui, Icon::Gear, "Cài đặt AI").clicked() {
                    out.push(Act::Settings(SettingsTab::Model));
                }
                if tool_small(ui, Icon::New, "Cuộc trò chuyện mới").clicked() {
                    out.push(Act::NewChat);
                }
            });
        });
        ui.add_space(2.0);
        ui.separator();
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("ai-with")
                .width(ui.available_width() - 80.0)
                .selected_text(self.panes.with.label())
                .show_ui(ui, |ui| {
                    for w in With::ALL {
                        ui.selectable_value(&mut self.panes.with, w, w.label());
                    }
                })
                .response
                .on_hover_text("Phần tài liệu gửi kèm yêu cầu");
            let labels = super::tool(ui, Icon::Label, "Nhãn AI", self.page.show_ai, true)
                .on_hover_text("Hiện dấu \u{201c}do AI tạo\u{201d} bên lề trang");
            if labels.clicked() {
                out.push(Act::Labels);
            }
            gate_sign(ui, agents_on, out);
        });
        ui.add_space(2.0);
    }

    /// An empty conversation, as in VietSlide: what the assistant is for, one main button and
    /// the quick commands, each as wide as the pane.
    fn ready_to_help(&mut self, ui: &mut Ui, allowed: bool, out: &mut Vec<Act>) {
        let has_sel = !self.editor.sel.is_empty();
        ui.add_space(10.0);
        ui.vertical_centered(|ui| {
            let (at, _) = ui.allocate_exact_size(vec2(36.0, 36.0), egui::Sense::hover());
            crate::icons::paint(
                ui.painter(),
                at,
                Icon::Comment,
                theme::PRIMARY,
                theme::PRIMARY,
                theme::BG,
            );
            ui.label(bold("Sẵn sàng hỗ trợ tài liệu").size(14.0).color(theme::HEADING));
            ui.label(
                muted("Hỏi về tài liệu hoặc mô tả thay đổi. Tài liệu chỉ thay đổi khi bạn bấm Chèn hoặc Áp dụng.")
                    .size(12.5),
            );
        });
        ui.add_space(8.0);
        let why = if allowed { SELECT_FIRST } else { OFF_BY_POLICY };
        let on = allowed && has_sel;
        let r = wide(ui, "Trình bày tài liệu này bằng AI", allowed, true)
            .on_hover_text("Trợ lý chọn phông, màu đề mục, màu trang và hoa văn hợp nội dung")
            .on_disabled_hover_text(OFF_BY_POLICY);
        if r.clicked() {
            out.push(Act::Design);
        }
        let r = wide(ui, "Viết lại", on, false)
            .on_hover_text("Viết lại phần đang chọn theo một văn phong")
            .on_disabled_hover_text(why);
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
        let r = wide(ui, "Tóm tắt", on, false)
            .on_hover_text("Tóm tắt phần đang chọn thành các ý chính")
            .on_disabled_hover_text(why);
        if r.clicked() {
            out.push(Act::Summarize(With::Selection));
        }
        let r = wide(ui, "Tóm tắt bài", allowed, false)
            .on_hover_text("Tóm tắt cả tài liệu hoặc chương có con trỏ")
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
        let r = wide(ui, "Dàn ý", allowed, false)
            .on_hover_text("Tạo dàn ý từ chủ đề trong ô yêu cầu, hoặc từ phần gửi kèm")
            .on_disabled_hover_text(OFF_BY_POLICY);
        if r.clicked() {
            out.push(Act::Outline);
        }
        ui.add_space(8.0);
    }

    fn assistant_off(&mut self, ui: &mut Ui, status: &Status, out: &mut Vec<Act>) {
        let allowed = *status != Status::OffByPolicy;
        egui::ScrollArea::vertical()
            .id_salt("assistant-accounts")
            .auto_shrink(false)
            .show(ui, |ui| {
                self.ready_to_help(ui, allowed, out);
                if !allowed {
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
                ui.label(bold(title).size(14.0));
                if was && *status == Status::Off && ui.button("Bật lại AI").clicked() {
                    let _ = self.assistant.ai_mut().update(|s| s.enabled = true);
                }
                let accounts = self.assistant.ai().accounts();
                if !accounts.is_empty() {
                    ui.label(muted("Dùng một tài khoản đã kết nối:"));
                    for provider in accounts {
                        let text = ai_accounts::line(self.assistant.ai(), &provider);
                        if ui.button(text).clicked() {
                            out.push(Act::UseAccount(provider));
                        }
                    }
                }
                ui.add_space(6.0);
                one_touch(ui, self.assistant.is_connecting_auto(), out);
                ui.add_space(8.0);
                ui.label(bold("Hoặc chọn tài khoản AI").size(13.5));
                ui.label(muted("Khi chưa kết nối, VietWord không gửi gì đi."));
                let picks = self.picks();
                if let Some(pick) = ai_accounts::cards(ui, &picks, None, 1) {
                    out.push(Act::Connect(pick));
                }
            });
    }

    /// The model in use; a click lists the other accounts to move to.
    fn account_menu(&self, ui: &mut Ui, using: &Provider, line: &str, out: &mut Vec<Act>) {
        let accounts = self.assistant.ai().accounts();
        let button = egui::Button::new(muted(format!("{line} · Đổi")))
            .frame(false)
            .truncate();
        let (resp, _) = egui::containers::menu::MenuButton::from_button(button).ui(ui, |ui| {
            ui.label(bold("Tài khoản AI").size(13.0));
            for provider in &accounts {
                let text = ai_accounts::line(self.assistant.ai(), provider);
                let on = provider == using;
                if ui.add(egui::Button::selectable(on, text)).clicked() && !on {
                    out.push(Act::UseAccount(provider.clone()));
                    ui.close();
                }
            }
            ui.separator();
            if ui.button("Thêm tài khoản…").clicked() {
                out.push(Act::Settings(SettingsTab::Model));
                ui.close();
            }
        });
        resp.on_hover_text("Đổi tài khoản AI");
    }

    /// The request box, as in VietSlide: the request, then undo on the left and "Gửi" on the right.
    fn composer(&mut self, ui: &mut Ui, out: &mut Vec<Act>, acts: &mut Vec<Action>) {
        let sel = self.selection();
        if sel.is_some() && self.panes.with == With::Nothing {
            let words = self.selected_text().split_whitespace().count();
            ui.label(muted(format!("Đang chọn {words} từ")));
        }
        egui::Frame::new()
            .fill(theme::CARD)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(10)
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let field = ui.add(
                    egui::TextEdit::multiline(&mut self.panes.request)
                        .frame(egui::Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .desired_rows(3)
                        .return_key(egui::KeyboardShortcut::new(
                            egui::Modifiers::SHIFT,
                            egui::Key::Enter,
                        ))
                        .hint_text("Nhập yêu cầu cho AI VietWord…"),
                );
                let field = field.accessible_name("Yêu cầu cho trợ lý");
                let enter = field.has_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.is_none());
                if enter && !self.panes.request.trim().is_empty() {
                    out.push(Act::Ask);
                }
                if std::mem::take(&mut self.panes.focus_request) {
                    field.request_focus();
                }
                ui.horizontal(|ui| {
                    if tool_small(ui, Icon::Undo, "Hoàn tác thay đổi vừa rồi").clicked() {
                        acts.push(Action::Undo);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if primary(ui, "Gửi") {
                            out.push(Act::Ask);
                        }
                    });
                });
            });
    }

    // ---- what agents did

    pub(super) fn activity_pane(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let mut out = Vec::new();
        let on = self.agents.as_ref().is_some_and(|a| a.is_on());
        pane_head(ui, "Hoạt động của agent", Act::Activity, on, &mut out);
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

/// A pane's title, its close and settings buttons, and the agents' gate (`gate`: it is open).
fn pane_head(ui: &mut Ui, title: &str, close: Act, gate: bool, out: &mut Vec<Act>) {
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
            gate_sign(ui, gate, out);
        });
    });
}

/// While outside agents may come in, a plug that opens their settings; nothing otherwise.
fn gate_sign(ui: &mut Ui, open: bool, out: &mut Vec<Act>) {
    if open && tool_small(ui, Icon::Plug, "Cổng cho agent đang bật").clicked() {
        out.push(Act::Settings(SettingsTab::Agents));
    }
}

/// What a card shows besides the card itself.
struct Shown<'a> {
    /// What will be sent, to look at before sending.
    outgoing: Option<&'a str>,
    /// Which hidden place to jump to next.
    next_hidden: usize,
    /// The document, for a theme as it will go in.
    doc: &'a Document,
    /// The fonts the page has, for a theme's fonts.
    fonts: &'a Fonts,
}

fn card_view(
    ui: &mut Ui,
    card: &Card,
    shown: &Shown<'_>,
    out: &mut Vec<Act>,
    acts: &mut Vec<Action>,
) {
    let rewrite = matches!(card.ask.task, Task::Rewrite(_));
    boxed(ui, theme::CARD, |ui| {
        ui.label(RichText::new(&card.title).strong().color(theme::HEADING));
        if !card.hidden.is_empty() {
            hidden_warning(ui, card, shown.next_hidden, acts);
        }
        match &card.stage {
            Stage::Ready => ready_view(ui, card, shown.outgoing),
            Stage::Failed(why) => failed_view(ui, card, why, out),
            Stage::Working | Stage::Done(_) | Stage::Placed => {
                let (from, to) = ("Bản gốc", "Đề xuất");
                let body = looks::body(&card.text);
                if let Some(t) = &card.theme {
                    let intro = match &body {
                        Some(body) => {
                            rich_view(ui, body);
                            ui.add_space(6.0);
                            String::new()
                        }
                        None => looks::prose(&card.text),
                    };
                    theme_view(ui, &intro, &t.fitted(shown.doc), shown.fonts);
                } else if card.ask.task == Task::Outline {
                    passage(ui, &card.text);
                } else if !rewrite {
                    // A theme block still coming is not shown as it is written.
                    rich_view(ui, &looks::prose(&card.text));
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

/// A page border line by its name in `design.set`.
fn line_named(name: &str) -> BorderLine {
    match name {
        "dotted" => BorderLine::Dotted,
        "dashed" => BorderLine::Dashed,
        "double" => BorderLine::Double,
        "triple" => BorderLine::Triple,
        "thick_thin" => BorderLine::ThickThin,
        "thin_thick" => BorderLine::ThinThick,
        "wave" => BorderLine::Wave,
        _ => BorderLine::Single,
    }
}

/// A theme as it will look: a small page, then its fonts, colours, border and ornament, each
/// font written in itself (WRD-F12.6).
fn theme_view(ui: &mut Ui, prose: &str, t: &Theme, fonts: &Fonts) {
    if !prose.is_empty() {
        passage(ui, prose);
        ui.add_space(4.0);
    }
    ui.label(bold(&t.name).size(15.0).color(theme::HEADING));
    ui.horizontal_top(|ui| {
        sample_page(ui, t, fonts);
        ui.vertical(|ui| {
            let font_line = |ui: &mut Ui, what: &str, name: &str, size: Option<f32>| {
                ui.label(muted(what).size(12.0));
                let text = match size {
                    Some(s) => format!("{name} {} pt", super::num(s)),
                    None => name.to_owned(),
                };
                let family = fonts.face(name, false, false).family;
                ui.label(RichText::new(text).family(family).size(14.0));
            };
            if let Some(f) = &t.body_font {
                font_line(ui, "Phông thân bài", f, t.body_size);
            } else if let Some(s) = t.body_size {
                ui.label(format!("Cỡ chữ thân bài {} pt", super::num(s)));
            }
            if let Some(f) = &t.heading_font {
                font_line(ui, "Phông tiêu đề, đề mục", f, None);
            }
            let border = t.border.clone().flatten();
            let colours = [
                ("Màu trang", t.page_color.map(|c| c.unwrap_or([0xFF; 3]))),
                ("Màu đề mục", t.heading_color),
                ("Màu tiêu đề", t.title_color),
                ("Màu viền", border.as_ref().map(|b| b.color)),
            ];
            for (what, c) in colours.into_iter().filter_map(|(w, c)| Some((w, c?))) {
                // A square of the colour and its name, on one short line.
                let (r, resp) = ui.allocate_exact_size(vec2(160.0, 18.0), egui::Sense::hover());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, what));
                let chip =
                    egui::Rect::from_min_size(r.left_center() - vec2(0.0, 6.0), vec2(12.0, 12.0));
                let p = ui.painter();
                p.rect_filled(chip, 3, theme::rgb(c));
                p.rect_stroke(
                    chip,
                    3,
                    Stroke::new(1.0, theme::BORDER),
                    egui::StrokeKind::Inside,
                );
                p.text(
                    r.left_center() + vec2(20.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    what,
                    egui::FontId::proportional(12.5),
                    ui.visuals().text_color(),
                );
            }
            match &t.border {
                Some(Some(b)) => {
                    let line = super::line_label(line_named(&b.line));
                    ui.label(
                        RichText::new(format!("Viền trang: {line}, {} pt", super::num(b.width_pt)))
                            .size(12.5),
                    );
                }
                Some(None) => {
                    ui.label(RichText::new("Bỏ viền trang").size(12.5));
                }
                None => {}
            }
            match t.ornament {
                Some(Some(c)) => {
                    ui.label(RichText::new(format!("Hoa văn tiêu đề: {c}")).size(12.5));
                }
                Some(None) => {
                    ui.label(RichText::new("Bỏ hoa văn tiêu đề").size(12.5));
                }
                None => {}
            }
        });
    });
}

/// A small page in the theme: paper, border, a title, a heading and lines of body text.
fn sample_page(ui: &mut Ui, t: &Theme, fonts: &Fonts) {
    let paper = t.page_color.flatten().unwrap_or([0xFF; 3]);
    let border = t.border.clone().flatten().map(|b| PageBorder {
        line: line_named(&b.line),
        color: b.color,
        width_pt: b.width_pt,
        shadow: b.shadow,
        ..PageBorder::default()
    });
    let resp = super::border_sample(ui, border.as_ref(), vec2(116.0, 150.0), theme::rgb(paper));
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Image, true, "Xem trước bộ định dạng")
    });
    let r = resp.rect;
    let p = ui.painter_at(r);
    let heading_font = t
        .heading_font
        .as_deref()
        .or(t.body_font.as_deref())
        .unwrap_or(vw_docx::DEFAULT_FONT);
    let body_font = t.body_font.as_deref().unwrap_or(vw_docx::DEFAULT_FONT);
    let ink = t.heading_color.unwrap_or([0; 3]);
    let title = match t.ornament.flatten() {
        Some(c) => format!("{c} Tiêu đề {c}"),
        None => "Tiêu đề".to_owned(),
    };
    let font = |name: &str, bold: bool, size: f32| {
        egui::FontId::new(size, fonts.face(name, bold, false).family)
    };
    p.text(
        r.center_top() + vec2(0.0, 30.0),
        egui::Align2::CENTER_CENTER,
        title,
        font(heading_font, true, 12.0),
        theme::rgb(t.title_color.unwrap_or(ink)),
    );
    p.text(
        r.left_top() + vec2(18.0, 54.0),
        egui::Align2::LEFT_CENTER,
        "Đề mục",
        font(heading_font, true, 9.5),
        theme::rgb(ink),
    );
    p.text(
        r.left_top() + vec2(18.0, 70.0),
        egui::Align2::LEFT_CENTER,
        "Thân bài",
        font(body_font, false, 7.5),
        Color32::from_gray(40),
    );
    for (k, w) in [0.72, 0.68, 0.7, 0.45, 0.66, 0.7].iter().enumerate() {
        let y = r.top() + 82.0 + k as f32 * 9.0;
        let line = egui::Rect::from_min_size(
            egui::pos2(r.left() + 18.0, y),
            vec2((r.width() - 36.0) * w / 0.72, 2.5),
        );
        p.rect_filled(line, 1, Color32::from_gray(150));
    }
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
/// `over`: an answer put in before is still in the document, for this one to take its place.
fn card_foot(ui: &mut Ui, card: &Card, over: bool, out: &mut Vec<Act>) {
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
                } else if looks::read(&card.text).is_some() {
                    "Đang chọn phông, màu…"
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
        Stage::Placed if theme_only(card) => {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Đã áp dụng định dạng.")
                        .size(12.5)
                        .color(theme::SAVED_FG),
                );
                if ui.button("Thử kiểu khác").clicked() {
                    out.push(Act::Again);
                }
            });
            return;
        }
        Stage::Placed => {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Đã đưa vào tài liệu.")
                        .size(12.5)
                        .color(theme::SAVED_FG),
                );
                if ui.button("Thử lại").clicked() {
                    out.push(Act::Again);
                }
            });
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
    if card.theme.is_some() && !theme_only(card) {
        ui.horizontal_wrapped(|ui| {
            let what = "Chèn sau đoạn có con trỏ lúc gửi, rồi áp dụng bộ định dạng";
            ui.scope(|ui| {
                if primary_if(ui, "Chèn và định dạng", usable) {
                    out.push(Act::AcceptStyled);
                }
            })
            .response
            .on_hover_text(what);
            if ui
                .add_enabled(usable, egui::Button::new("Chỉ chèn chữ"))
                .clicked()
            {
                out.push(Act::Accept(Place::Insert));
            }
            if ui.button("Bỏ").clicked() {
                out.push(Act::Discard);
            }
            if ui.button("Thử lại").clicked() {
                out.push(Act::Again);
            }
        });
        return;
    }
    if card.theme.is_some() {
        ui.horizontal_wrapped(|ui| {
            if primary_if(ui, "Áp dụng định dạng", usable) {
                out.push(Act::ApplyTheme);
            }
            if ui.button("Thử kiểu khác").clicked() {
                out.push(Act::Again);
            }
            if ui.button("Bỏ").clicked() {
                out.push(Act::Discard);
            }
        });
        return;
    }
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
            if over {
                if primary_if(ui, "Thay bản đã chèn", usable) {
                    out.push(Act::AcceptOver);
                }
                let more = ui.add_enabled(usable, egui::Button::new("Chèn thêm"));
                if more.on_hover_text(insert).clicked() {
                    out.push(Act::Accept(Place::Insert));
                }
            } else {
                ui.scope(|ui| {
                    if primary_if(ui, "Chèn vào tài liệu", usable) {
                        out.push(Act::Accept(Place::Insert));
                    }
                })
                .response
                .on_hover_text(insert);
            }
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
