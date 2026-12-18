//! The AI settings dialog: which model answers, what leaves this computer and what it may
//! cost, the switch for outside agents, task packs, and the log of what was sent (AI-F01 to
//! AI-F13).

use std::time::Duration;

use eframe::egui::{
    self, Color32, CornerRadius, Id, Margin, RichText, Sense, Stroke, StrokeKind, Ui, vec2,
};
use vs_ai_client::{AiError, Allowed, Kind, Price, Provider, Secret, Status, group as thousands};

use super::ai::{OFF_BY_POLICY, bold, modal, muted, primary, primary_if};
use super::ai_accounts::{self, Pick};
use super::{VietWordApp, theme, tool_small};
use crate::agents::{
    add_to_app, bridge, claude_desktop_here, cursor_here, is_in_app, remove_from_app, setup_text,
};
use crate::icons::{self, Icon};

/// An AI app VietWord adds itself to with one button.
#[derive(Debug, Clone, Copy)]
enum AiApp {
    ClaudeDesktop,
    Cursor,
}

impl AiApp {
    fn name(self) -> &'static str {
        match self {
            AiApp::ClaudeDesktop => "Claude Desktop",
            AiApp::Cursor => "Cursor",
        }
    }

    fn download(self) -> &'static str {
        match self {
            AiApp::ClaudeDesktop => "claude.ai/download",
            AiApp::Cursor => "cursor.com/download",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Model,
    Privacy,
    Agents,
    Log,
}

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::Model => "Mô hình",
            Tab::Privacy => "Riêng tư và chi phí",
            Tab::Agents => "Agent bên ngoài",
            Tab::Log => "Nhật ký AI",
        }
    }
}

/// The form for connecting a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// Signing in with the organization's account at its own gateway.
    Org,
    /// Connecting in one step through the gateway.
    Gateway,
    Key,
    Local,
    /// Claude Code on this computer, signed in with the person's own plan.
    ClaudeCode,
    /// The person's ChatGPT plan, signed in on OpenAI's page.
    ChatGpt,
}

pub(super) struct Settings {
    tab: Tab,
    way: Option<Way>,
    kind: Kind,
    url: String,
    key: String,
    /// The model picked from the list.
    model: String,
    filter: String,
    /// The end of the saved key, read from the key store once and not every frame.
    hint: Option<String>,
    message: Option<(String, bool)>,
    /// A page to open in the browser on the next frame.
    open: Option<String>,
    /// Whether "Tùy chọn khác" and its advanced part are open.
    open_more: bool,
    open_advanced: bool,
    /// The last check was of the account in use, not of a card.
    checking_current: bool,
    /// The models found by the last check were brought into sight.
    shown_models: bool,
}

/// The dialog's title, the same in every VietSoft app.
const SETUP_TITLE: &str = "Cấu hình Trợ lý AI";
const MORE: &str = "Tùy chọn khác: khóa API, Ollama, OpenRouter";
const GUIDE_URL: &str = "https://github.com/Qaci-Vietsoft/VietWord/blob/main/docs/vietsoft/03-ung-dung/vietword/huong-dan-ai.md";

/// More models than this get a filter above them.
const MANY: usize = 12;
const KEY_FIELD: &str = "ai-key-field";

/// A label and the control it names, on one row of a grid.
fn field(ui: &mut Ui, name: &str, add: impl FnOnce(&mut Ui) -> egui::Response) -> egui::Response {
    let label = ui.label(name);
    let r = add(ui).labelled_by(label.id);
    ui.end_row();
    r
}

fn danger(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).color(theme::DANGER_FG)).wrap());
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(8.0);
    ui.label(bold(title));
}

fn mono(ui: &mut Ui, text: &str) {
    egui::Frame::new()
        .fill(theme::BG)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(8)
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(text).monospace().size(12.0)).wrap());
        });
}

fn ago(t: Duration) -> String {
    match t.as_secs() {
        s if s < 60 => "vừa xong".to_owned(),
        s if s < 3600 => format!("{} phút trước", s / 60),
        s => format!("{} giờ trước", s / 3600),
    }
}

impl VietWordApp {
    pub(super) fn open_settings(&mut self, tab: Tab) {
        self.assistant.forget_found();
        self.settings = Some(Settings {
            tab,
            way: None,
            kind: Kind::Anthropic,
            url: String::new(),
            key: String::new(),
            model: String::new(),
            filter: String::new(),
            hint: self.saved_key_hint(),
            message: None,
            open: None,
            open_more: false,
            open_advanced: false,
            checking_current: false,
            shown_models: false,
        });
        self.assistant.check_claude_code();
    }

    /// Marks the check under way as one of the account in use.
    pub(super) fn recheck_current(&mut self) {
        if let Some(st) = &mut self.settings {
            st.checking_current = true;
        }
    }

    /// Opens the AI setup with a message on it.
    pub(super) fn open_settings_saying(&mut self, tab: Tab, message: String, error: bool) {
        self.open_settings(tab);
        if let Some(st) = &mut self.settings {
            st.message = Some((message, error)).filter(|(m, _)| !m.is_empty());
            st.open_more = tab == Tab::Model;
        }
    }

    fn saved_key_hint(&self) -> Option<String> {
        let provider = self.assistant.ai().settings().provider.as_ref()?;
        self.assistant.key_hint(provider)
    }

    pub(super) fn settings_modal(&mut self, ctx: &egui::Context) {
        let Some(mut st) = self.settings.take() else {
            return;
        };
        let mut close = false;
        let mut save = false;
        modal(ctx, "ai-settings", 560.0, |ui| {
            let (title, about) = match st.tab {
                Tab::Model => (
                    SETUP_TITLE,
                    "Chọn nhà cung cấp, mô hình và xác thực khóa API",
                ),
                t => (t.label(), SETUP_TITLE),
            };
            let (closed, back) = setup_head(ui, title, about, st.tab != Tab::Model);
            close |= closed;
            if back {
                st.tab = Tab::Model;
                st.message = None;
            }
            ui.separator();
            // As tall as the window allows, so the list fits without scrolling.
            let tall = (ui.ctx().content_rect().height() - 250.0).clamp(360.0, 640.0);
            egui::ScrollArea::vertical()
                .id_salt(("ai-settings-scroll", st.tab.label()))
                .max_height(tall)
                // A centred window offers little room below its middle; without this the
                // list would be cut to a strip and the buttons under it hidden.
                .min_scrolled_height(tall)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    match st.tab {
                        Tab::Model => self.model_tab(ui, &mut st),
                        Tab::Privacy => self.privacy_tab(ui, &mut st),
                        Tab::Agents => self.agents_tab(ui, &mut st),
                        Tab::Log => self.log_tab(ui, &mut st),
                    }
                    if let Some((text, error)) = &st.message {
                        ui.add_space(6.0);
                        let color = if *error {
                            theme::DANGER_FG
                        } else {
                            theme::SAVED_FG
                        };
                        ui.add(egui::Label::new(RichText::new(text).color(color)).wrap());
                    }
                });
            let focused = matches!(
                st.way,
                Some(Way::Org | Way::Gateway | Way::ClaudeCode | Way::ChatGpt)
            );
            let off = self.assistant.ai().status() == Status::OffByPolicy;
            if st.tab == Tab::Model && !focused && !off {
                // Kept under the list, not in it, so it is always in sight.
                ui.add_space(4.0);
                self.check_row(ui, &mut st);
                ui.separator();
                // As tall as its buttons: a layout given the rest of the window would keep the
                // dialog at its tallest height after a section closes.
                let row = vec2(ui.available_width(), 36.0);
                let right = egui::Layout::right_to_left(egui::Align::Center);
                ui.allocate_ui_with_layout(row, right, |ui| {
                    let wide = |text: &str, fill: Option<Color32>| {
                        let text = match fill {
                            Some(_) => bold(text).color(Color32::WHITE),
                            None => bold(text).color(theme::HEADING),
                        };
                        let b = egui::Button::new(text)
                            .min_size(vec2(150.0, 36.0))
                            .corner_radius(8);
                        match fill {
                            Some(f) => b.fill(f),
                            None => b.fill(theme::CARD).stroke(Stroke::new(1.0, theme::BORDER)),
                        }
                    };
                    save = ui.add(wide("Lưu cấu hình", Some(theme::PRIMARY))).clicked();
                    let cancel = egui::Button::new(bold("Hủy").color(theme::HEADING))
                        .min_size(vec2(88.0, 36.0))
                        .corner_radius(8)
                        .fill(theme::CARD)
                        .stroke(Stroke::new(1.0, theme::BORDER));
                    close |= ui.add(cancel).clicked();
                });
            }
            // Escape first closes a list that is open over the dialog.
            close |= !egui::Popup::is_any_open(ui.ctx())
                && ui.input(|i| i.key_pressed(egui::Key::Escape));
        });
        if save {
            match self.save_setup(&mut st, ctx) {
                Ok(()) => close = true,
                Err(why) => st.message = Some((why, true)),
            }
        }
        if close {
            self.assistant.forget_found();
            self.focus_page = true;
        } else {
            self.settings = Some(st);
        }
    }

    /// "Lưu cấu hình": the model picked after a check is used; with nothing picked, nothing
    /// changes.
    fn save_setup(&mut self, st: &mut Settings, ctx: &egui::Context) -> Result<(), String> {
        let checked = matches!(self.assistant.found(), Some(Ok(_))) && !st.checking_current;
        let form = matches!(st.way, Some(Way::Key | Way::Local));
        if !checked {
            return Ok(());
        }
        if st.model.is_empty() {
            return if form {
                Err("Hãy chọn một mô hình.".to_owned())
            } else {
                Ok(())
            };
        }
        let done = self.assistant.connect(&st.model);
        // Not in memory longer than needed, the field's undo history included.
        st.key.clear();
        ctx.data_mut(|d| d.remove::<egui::text_edit::TextEditState>(Id::unique(KEY_FIELD)));
        done
    }

    // ---- the model

    fn model_tab(&mut self, ui: &mut Ui, st: &mut Settings) {
        let status = self.assistant.ai().status();
        if status == Status::OffByPolicy {
            danger(ui, &format!("{OFF_BY_POLICY}."));
            ui.label(muted(
                "Cài đặt này do người quản trị máy đặt, không đổi được ở đây.",
            ));
            return;
        }
        if let Some(way @ (Way::Org | Way::Gateway | Way::ClaudeCode | Way::ChatGpt)) = st.way {
            // One provider's steps, with the way back to the list.
            if ui.button("Quay lại danh sách tài khoản AI").clicked() {
                st.way = None;
                st.message = None;
                self.assistant.forget_found();
                return;
            }
            match way {
                Way::Org => self.org_form(ui, st),
                Way::Gateway => self.gateway_form(ui, st),
                Way::ClaudeCode => self.claude_code_form(ui, st),
                _ => self.chatgpt_form(ui, st),
            }
            return;
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(
                bold("Tài khoản AI của bạn")
                    .size(14.5)
                    .color(theme::HEADING),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Kiểm tra lại").clicked() {
                    st.message = None;
                    self.assistant.check_claude_code();
                }
            });
        });
        ui.label(muted(
            "Nội dung tài liệu được gửi tới tài khoản bạn chọn. Tài liệu chỉ thay đổi khi bạn bấm Chèn hoặc Áp dụng.",
        ).size(12.0));
        if !self.assistant.ai().settings().enabled && !self.assistant.ai().accounts().is_empty() {
            ui.horizontal(|ui| {
                ui.label(muted("AI đang tắt."));
                if ui.small_button("Bật lại AI").clicked() {
                    let done = self.assistant.ai_mut().update(|s| s.enabled = true);
                    st.message = done.err().map(|e| (e.message_vi(), true));
                }
            });
        }
        self.plan_rows(ui, st);
        self.other_rows(ui, st);
        st.hint = self.saved_key_hint();

        ui.add_space(4.0);
        disclosure(ui, &mut st.open_more, MORE);
        if st.open_more {
            ui.indent("ai-more", |ui| self.more_options(ui, st));
        }

        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.label(muted("Cài đặt khác:").size(12.5));
            for t in [Tab::Privacy, Tab::Agents, Tab::Log] {
                let link =
                    egui::Button::new(RichText::new(t.label()).size(12.5).color(theme::PRIMARY))
                        .frame(false);
                if ui.add(link).clicked() {
                    st.tab = t;
                    st.message = None;
                }
            }
        });
    }

    /// The accounts run on the person's own plan: one row each, with its state and one button.
    fn plan_rows(&mut self, ui: &mut Ui, st: &mut Settings) {
        let ai = self.assistant.ai();
        let using = ai
            .settings()
            .provider
            .clone()
            .filter(|_| ai.settings().enabled);
        // ChatGPT: connected before, or one button to OpenAI's page.
        let plan = ai.accounts().into_iter().find(|p| p.kind == Kind::ChatGpt);
        let (state, color, button) = match &plan {
            Some(p) if using.as_ref() == Some(p) => {
                ("Đã đăng nhập · Đang dùng", theme::SAVED_FG, None)
            }
            Some(_) => ("Đã đăng nhập", theme::SAVED_FG, Some("Dùng")),
            None => (
                "Chưa kết nối",
                theme::MUTED_FG,
                Some("Tiếp tục với ChatGPT"),
            ),
        };
        let (pressed, removed) =
            account_row(ui, "ChatGPT", None, state, color, button, plan.is_some());
        if pressed {
            match &plan {
                Some(p) => self.use_provider(st, p.clone()),
                None => {
                    st.way = Some(Way::ChatGpt);
                    self.assistant.forget_found();
                    self.start_chatgpt(st);
                }
            }
        }
        if removed && let Some(p) = plan {
            self.remove_provider(st, &p);
        }

        // Claude Code: asked whether it is installed and signed in.
        let in_use = using.as_ref().is_some_and(|p| p.kind == Kind::ClaudeCode);
        let (state, color, button) = match self.assistant.claude_code_state() {
            None => ("Đang kiểm tra…".to_owned(), theme::MUTED_FG, None),
            Some(Ok(_)) if in_use => ("Đã đăng nhập · Đang dùng".to_owned(), theme::SAVED_FG, None),
            Some(Ok(_)) => ("Đã đăng nhập".to_owned(), theme::SAVED_FG, Some("Dùng")),
            Some(Err(AiError::NoProgram(_))) => {
                ("Chưa cài".to_owned(), theme::MUTED_FG, Some("Cách cài"))
            }
            Some(Err(AiError::SignedOut(_))) => (
                "Chưa đăng nhập".to_owned(),
                theme::UNSAVED_FG,
                Some("Đăng nhập"),
            ),
            Some(Err(e)) => (e.message_vi(), theme::DANGER_FG, None),
        };
        // Once used, it is in the list of accounts, and can be taken out of it.
        let saved =
            (self.assistant.ai().accounts().into_iter()).find(|p| p.kind == Kind::ClaudeCode);
        let (pressed, removed) = account_row(
            ui,
            "Claude Code",
            None,
            &state,
            color,
            button,
            saved.is_some(),
        );
        if removed && let Some(p) = saved {
            self.remove_provider(st, &p);
            if st.message.as_ref().is_some_and(|(_, error)| !error) {
                st.message = Some((
                    "Đã gỡ Claude Code khỏi danh sách tài khoản. Claude Code vẫn đăng nhập trên máy."
                        .to_owned(),
                    false,
                ));
            }
        }
        if pressed {
            match button {
                Some("Dùng") => {
                    st.message = Some(match self.assistant.use_claude_code() {
                        Ok(model) => (format!("Trợ lý AI đang dùng Claude Code · {model}."), false),
                        Err(why) => (why, true),
                    });
                }
                Some("Cách cài") => {
                    if let Some(url) = Kind::ClaudeCode.sign_in_url() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                    }
                }
                _ => {
                    st.message = Some(match self.assistant.sign_in_claude_code() {
                        Ok(()) => (
                            "Cửa sổ đăng nhập của Claude Code đã mở. Đăng nhập xong thì bấm Kiểm tra lại.".to_owned(),
                            false,
                        ),
                        Err(e) => (e, true),
                    });
                }
            }
        }
    }

    /// The other accounts connected so far: keys, models on this computer, gateways.
    fn other_rows(&mut self, ui: &mut Ui, st: &mut Settings) {
        let ai = self.assistant.ai();
        let using = ai
            .settings()
            .provider
            .clone()
            .filter(|_| ai.settings().enabled);
        if let (Some(chosen), Status::Ready { provider, .. }) =
            (&ai.settings().provider, ai.status())
            && *chosen != provider
        {
            danger(
                ui,
                &format!(
                    "Tổ chức của bạn không cho dùng {}; đang dùng {} thay thế.",
                    chosen.kind.label(),
                    provider.kind.label()
                ),
            );
        }
        let rows: Vec<(Provider, String, String, bool, bool)> = ai
            .accounts()
            .into_iter()
            .filter(|p| !matches!(p.kind, Kind::ChatGpt | Kind::ClaudeCode))
            .map(|p| {
                let name = match p.kind {
                    Kind::Ollama => "Ollama (trên máy)".to_owned(),
                    Kind::LmStudio => "LM Studio (trên máy)".to_owned(),
                    _ => Pick::of(&p).title().to_owned(),
                };
                let mut line = ai
                    .settings()
                    .model(&p)
                    .map(|m| m.id.clone())
                    .unwrap_or_default();
                line.push_str(" · ");
                line.push_str(p.host());
                if let Some(h) = self.assistant.key_hint(&p) {
                    line.push_str(" · khóa ");
                    line.push_str(&h);
                }
                let on = using.as_ref() == Some(&p);
                let allowed = ai.policy().allows(&p);
                (p, name, line, on, allowed)
            })
            .collect();
        for (p, name, line, on, allowed) in rows {
            let (state, button) = if on {
                ("Đã kết nối · Đang dùng", None)
            } else {
                ("Đã kết nối", allowed.then_some("Dùng"))
            };
            let (pressed, removed) =
                account_row(ui, &name, Some(&line), state, theme::SAVED_FG, button, true);
            if pressed {
                self.use_provider(st, p.clone());
            }
            if removed {
                self.remove_provider(st, &p);
            }
        }
    }

    fn use_provider(&mut self, st: &mut Settings, provider: Provider) {
        let done = self.assistant.ai_mut().use_account(&provider);
        st.message = Some(match done {
            Ok(()) => (
                format!("Đã chuyển sang {}.", Pick::of(&provider).title()),
                false,
            ),
            Err(e) => (e.message_vi(), true),
        });
    }

    fn remove_provider(&mut self, st: &mut Settings, provider: &Provider) {
        let done = self.assistant.ai_mut().disconnect(provider);
        st.message = Some(match done {
            Ok(()) => (
                "Đã gỡ tài khoản và xóa khóa của nó khỏi máy.".to_owned(),
                false,
            ),
            Err(e) => (e.message_vi(), true),
        });
    }

    /// "Tùy chọn khác": three services as cards, the open card's form, and the other ways.
    fn more_options(&mut self, ui: &mut Ui, st: &mut Settings) {
        ui.hyperlink_to(
            RichText::new("Hướng dẫn chi tiết (khóa API, Ollama, OpenRouter)").size(13.0),
            GUIDE_URL,
        );
        ui.label(bold("Dịch vụ AI").color(theme::HEADING));
        let open = match st.way {
            Some(Way::Key) => Some(Pick::Key(st.kind)),
            Some(Way::Local) => Some(Pick::Local),
            _ => None,
        };
        let services = [
            (
                Pick::Key(Kind::Gemini),
                "Google Gemini",
                "Nhanh & đa ngôn ngữ",
                Icon::Ai,
            ),
            (
                Pick::Key(Kind::OpenAi),
                "OpenAI",
                "API tương thích",
                Icon::Gear,
            ),
            (
                Pick::Local,
                "Ollama",
                "Chạy offline hoặc mạng nội bộ",
                Icon::Gear,
            ),
        ];
        let gap = 10.0;
        let width = ((ui.available_width() - 2.0 * gap) / 3.0).max(120.0);
        let mut picked = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (pick, title, about, icon) in services {
                if service_card(ui, title, about, icon, open == Some(pick), width).clicked() {
                    picked = Some(pick);
                }
            }
        });
        if let Some(pick) = picked {
            self.pick(st, pick);
        }
        match st.way {
            Some(Way::Key) => self.key_form(ui, st),
            Some(Way::Local) => self.local_form(ui, st),
            _ => {}
        }
        disclosure(ui, &mut st.open_advanced, "Thiết lập kết nối nâng cao");
        if st.open_advanced {
            ui.indent("ai-advanced", |ui| {
                if st.way == Some(Way::Local) {
                    egui::Grid::new("ai-local-form")
                        .num_columns(2)
                        .spacing(vec2(14.0, 8.0))
                        .show(ui, |ui| {
                            field(ui, "Địa chỉ", |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut st.url)
                                        .desired_width(320.0)
                                        .hint_text("http://127.0.0.1:8080/v1"),
                                )
                            });
                        });
                }
                ui.label(muted("Cách kết nối khác:").size(12.5));
                let mut ways = vec![
                    ("Claude (Anthropic)", Pick::Key(Kind::Anthropic)),
                    ("OpenRouter một chạm", Pick::Gateway),
                    ("Khóa OpenRouter", Pick::Key(Kind::OpenRouter)),
                    ("Máy chủ khác", Pick::Key(Kind::Custom)),
                    ("Ứng dụng AI bạn đang dùng", Pick::Agents),
                ];
                if self.assistant.ai().policy().gateway_provider().is_some() {
                    ways.insert(0, ("Tài khoản tổ chức", Pick::Key(Kind::Gateway)));
                }
                let mut chosen = None;
                ui.horizontal_wrapped(|ui| {
                    for (label, pick) in ways {
                        if ui.selectable_label(open == Some(pick), label).clicked() {
                            chosen = Some(pick);
                        }
                    }
                });
                if let Some(pick) = chosen {
                    self.pick(st, pick);
                }
            });
        }
    }

    /// "Kiểm tra kết nối": the open card, or the account in use when no card is open.
    fn check_row(&mut self, ui: &mut Ui, st: &mut Settings) {
        let probing = self.assistant.is_probing();
        let form = matches!(st.way, Some(Way::Key | Way::Local));
        let (text, color) = match (probing, self.assistant.found()) {
            (true, _) => ("Đang kiểm tra kết nối…".to_owned(), theme::MUTED_FG),
            (false, Some(Ok(_))) if st.checking_current => {
                let line = self
                    .assistant
                    .ai()
                    .settings()
                    .provider
                    .as_ref()
                    .map(|p| ai_accounts::line(self.assistant.ai(), p))
                    .unwrap_or_default();
                (format!("Kết nối tốt: {line}"), theme::SAVED_FG)
            }
            (false, Some(Ok(_))) => ("Kết nối thành công".to_owned(), theme::SAVED_FG),
            (false, Some(Err(why))) => (why.clone(), theme::DANGER_FG),
            (false, None) => ("Chưa kiểm tra kết nối".to_owned(), theme::FG),
        };
        let mismatch =
            st.way == Some(Way::Key) && ai_accounts::key_mismatch(st.kind, &st.key).is_some();
        let mut clicked = false;
        egui::Frame::new()
            .fill(theme::BG)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(10)
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Label::new(RichText::new(text).size(13.0).color(color)).truncate(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ready = !probing && !mismatch;
                        clicked = ui
                            .add_enabled(ready, egui::Button::new("Kiểm tra kết nối"))
                            .clicked();
                        if probing {
                            ui.spinner();
                        }
                    });
                });
            });
        if !clicked {
            return;
        }
        st.checking_current = !form;
        match st.way {
            Some(Way::Key) => {
                let provider = match st.kind {
                    Kind::Custom => Provider::at(Kind::Custom, &st.url),
                    kind => Ok(Provider::new(kind)),
                };
                self.probe(st, provider);
            }
            Some(Way::Local) if !st.url.trim().is_empty() => {
                st.key.clear();
                self.probe(st, Provider::at(Kind::Custom, &st.url));
            }
            Some(Way::Local) => {
                st.message = None;
                self.assistant.find_local();
            }
            _ => match self.assistant.ai().settings().provider.clone() {
                Some(p) => {
                    st.key.clear();
                    self.probe(st, Ok(p));
                    st.checking_current = true;
                }
                None => {
                    st.message = Some((
                        "Chưa có tài khoản AI nào để kiểm tra. Hãy chọn một tài khoản ở trên."
                            .to_owned(),
                        true,
                    ));
                }
            },
        }
    }

    /// Opens the form of a card.
    pub(super) fn pick(&mut self, st: &mut Settings, pick: Pick) {
        st.message = None;
        st.model.clear();
        st.checking_current = false;
        st.open_more = true;
        if matches!(
            pick,
            Pick::Key(Kind::Anthropic | Kind::OpenRouter | Kind::Custom)
        ) {
            st.open_advanced = true;
        }
        match pick {
            Pick::Key(Kind::Gateway) => {
                st.way = Some(Way::Org);
                st.message = None;
                let org = self.assistant.ai().policy().gateway_provider();
                match org.map(|(provider, page)| self.assistant.sign_in_at(provider, &page)) {
                    Some(Ok(url)) => st.open = Some(url),
                    Some(Err(why)) => st.message = Some((why, true)),
                    None => {
                        st.message = Some(("Tổ chức của bạn chưa đặt cổng AI.".into(), true));
                    }
                }
            }
            Pick::Gateway => {
                st.way = Some(Way::Gateway);
                if self.kinds_allowed().contains(&Kind::OpenRouter) {
                    self.start_sign_in(st);
                } else {
                    self.assistant.forget_found();
                }
            }
            Pick::Key(Kind::ClaudeCode) => {
                st.way = Some(Way::ClaudeCode);
                self.assistant.find_claude_code();
            }
            Pick::Key(Kind::ChatGpt) => {
                if st.way != Some(Way::ChatGpt) {
                    self.assistant.forget_found();
                }
                st.way = Some(Way::ChatGpt);
            }
            Pick::Key(kind) => {
                if st.way != Some(Way::Key) || st.kind != kind {
                    self.assistant.forget_found();
                    st.key.clear();
                }
                st.way = Some(Way::Key);
                st.kind = kind;
            }
            Pick::Local => {
                st.way = Some(Way::Local);
                st.url.clear();
                self.assistant.find_local();
            }
            Pick::Agents => st.tab = Tab::Agents,
        }
    }

    /// Why a provider that costs money cannot be used here, if so.
    fn kinds_allowed(&self) -> Vec<Kind> {
        let kinds = [
            Kind::Anthropic,
            Kind::OpenAi,
            Kind::Gemini,
            Kind::OpenRouter,
            Kind::Custom,
        ];
        let allowed = &self.assistant.ai().policy().allowed;
        let ok = |k: &Kind| match allowed {
            Allowed::Any => true,
            Allowed::Nothing | Allowed::LocalOnly => false,
            Allowed::Only(list) => list.contains(k),
        };
        kinds.into_iter().filter(ok).collect()
    }

    fn key_form(&mut self, ui: &mut Ui, st: &mut Settings) {
        let kinds = self.kinds_allowed();
        if kinds.is_empty() {
            danger(ui, "Tổ chức của bạn chỉ cho dùng mô hình trên máy.");
            return;
        }
        if !kinds.contains(&st.kind) {
            danger(ui, "Tổ chức của bạn không cho dùng nhà cung cấp này.");
            return;
        }
        let name = Pick::Key(st.kind).title();
        egui::Frame::new()
            .fill(theme::BG)
            .corner_radius(10)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold(format!("Kết nối {name}")));
                if let Some(url) = st.kind.sign_in_url() {
                    ui.label(format!(
                        "Bước 1. Mở trang khóa API của {name}, dùng tài khoản của bạn ở đó để tạo một khóa."
                    ));
                    let open = ui.button(format!("Mở trang lấy khóa {name}"));
                    if open.on_hover_text(url).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                    }
                    ui.label("Bước 2. Chép khóa vừa tạo và dán vào ô dưới đây.");
                } else {
                    ui.label("Nhập địa chỉ máy chủ, và khóa nếu máy chủ cần.");
                }
                egui::Grid::new("ai-key-form")
                    .num_columns(2)
                    .spacing(vec2(14.0, 8.0))
                    .show(ui, |ui| {
                        if st.kind == Kind::Custom {
                            field(ui, "Địa chỉ", |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut st.url)
                                        .desired_width(320.0)
                                        .hint_text("https://may-chu-cua-truong.vn/v1"),
                                )
                            });
                        }
                        field(ui, "Khóa API", |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut st.key)
                                    .id(Id::unique(KEY_FIELD))
                                    .password(true)
                                    .desired_width(320.0)
                                    .hint_text("Dán khóa vào đây"),
                            )
                        });
                    });
                if let Some(other) = ai_accounts::key_mismatch(st.kind, &st.key) {
                    let other_name = Pick::Key(other).title();
                    danger(
                        ui,
                        &format!("Khóa này có vẻ là của {other_name}, không phải {name}. Khóa chưa được gửi đi đâu."),
                    );
                    if kinds.contains(&other)
                        && ui.button(format!("Chuyển sang {other_name}")).clicked()
                    {
                        st.kind = other;
                        self.assistant.forget_found();
                    }
                }
                ui.label(muted(
                    "Gói chat trả theo tháng không dùng được ở đây. Có gói Claude (Pro, Max…) thì chọn thẻ \"Claude Code trên máy\"; gói khác thì chọn thẻ \"Ứng dụng AI bạn đang dùng\". Khóa được cất trong kho khóa của hệ điều hành, không ghi vào tệp nào của VietWord.",
                ));
                if st.kind.sign_in_url().is_some() {
                    ui.label("Bước 3. Bấm Kiểm tra kết nối ở dưới, chọn mô hình rồi Lưu cấu hình.");
                }
                self.models_to_pick(ui, st);
            });
    }

    fn start_sign_in(&mut self, st: &mut Settings) {
        st.message = None;
        match self.assistant.sign_in() {
            Ok(url) => st.open = Some(url),
            Err(why) => st.message = Some((why, true)),
        }
    }

    /// Connecting in one step: the gateway's page is open in the browser; once the person allows
    /// VietWord there, one button per family of models.
    fn gateway_form(&mut self, ui: &mut Ui, st: &mut Settings) {
        if let Some(url) = st.open.take() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
        let kinds = self.kinds_allowed();
        if kinds.is_empty() {
            danger(ui, "Tổ chức của bạn chỉ cho dùng mô hình trên máy.");
            return;
        }
        if !kinds.contains(&Kind::OpenRouter) {
            danger(ui, "Tổ chức của bạn không cho dùng nhà cung cấp này.");
            return;
        }
        egui::Frame::new()
            .fill(theme::BG)
            .corner_radius(10)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold("Claude, ChatGPT, Gemini bằng một tài khoản"));
                match self.assistant.found() {
                    Some(Ok(_)) => self.family_buttons(ui, st),
                    Some(Err(why)) => {
                        danger(ui, why);
                        if primary(ui, "Thử lại") {
                            self.start_sign_in(st);
                        }
                    }
                    None => {
                        ui.label("Trang OpenRouter đã mở trong trình duyệt. Vào tài khoản của bạn ở đó (chưa có thì tạo bằng tài khoản Google), rồi bấm cho phép.");
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(muted("VietWord đang chờ trình duyệt…"));
                        });
                        ui.horizontal(|ui| {
                            let url = self.assistant.sign_in_url().map(str::to_owned);
                            if let Some(url) = url
                                && ui.button("Mở lại trang").on_hover_text(&url).clicked()
                            {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                            }
                            if ui.button("Hủy").clicked() {
                                self.assistant.forget_found();
                                st.way = None;
                            }
                        });
                    }
                }
                ui.label(muted(
                    "Chi phí tính vào tài khoản OpenRouter của bạn theo lượng dùng; nạp tiền tại openrouter.ai. VietWord không thấy mật khẩu của bạn; khóa được cất trong kho khóa của hệ điều hành.",
                ));
            });
    }

    /// Signing in with the organization's account: its page is open in the browser; once the
    /// person is signed in, the organization's model is used at once.
    fn org_form(&mut self, ui: &mut Ui, st: &mut Settings) {
        if let Some(url) = st.open.take() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
        let Some(org) = self.assistant.ai().policy().gateway.clone() else {
            danger(ui, "Tổ chức của bạn chưa đặt cổng AI.");
            return;
        };
        let name = org.name.clone();
        egui::Frame::new()
            .fill(theme::BG)
            .corner_radius(10)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold(format!("Đăng nhập tài khoản {name}")));
                let found = self.assistant.found().map(|f| {
                    f.as_ref()
                        .map(|c| c.models.iter().map(|m| m.id.clone()).collect::<Vec<_>>())
                        .map_err(Clone::clone)
                });
                match found {
                    Some(Ok(models)) => {
                        let wanted = org.model.filter(|m| models.contains(m));
                        let Some(model) = wanted.or_else(|| models.first().cloned()) else {
                            danger(ui, &format!("Cổng AI của {name} chưa có mô hình nào cho bạn. Hãy hỏi người quản lý."));
                            return;
                        };
                        match self.assistant.connect(&model) {
                            Ok(()) => {
                                st.message = Some((
                                    format!("Đã đăng nhập {name}. Trợ lý AI đang dùng {model}."),
                                    false,
                                ));
                                st.way = None;
                                self.assistant.forget_found();
                            }
                            Err(why) => st.message = Some((why, true)),
                        }
                    }
                    Some(Err(why)) => {
                        danger(ui, &why);
                        if primary(ui, "Đăng nhập lại") {
                            self.pick(st, Pick::Key(Kind::Gateway));
                        }
                    }
                    None => {
                        ui.label(format!("Trang đăng nhập của {name} đã mở trong trình duyệt. Đăng nhập bằng tài khoản của bạn ở đó."));
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(muted("VietWord đang chờ trình duyệt…"));
                        });
                        ui.horizontal(|ui| {
                            let url = self.assistant.sign_in_url().map(str::to_owned);
                            if let Some(url) = url
                                && ui.button("Mở lại trang").on_hover_text(&url).clicked()
                            {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                            }
                            if ui.button("Hủy").clicked() {
                                self.assistant.forget_found();
                                st.way = None;
                            }
                        });
                    }
                }
                ui.label(muted(format!(
                    "Khóa của Claude, OpenAI nằm trên cổng của {name}, không nằm trên máy bạn. VietWord chỉ giữ phiên đăng nhập, trong kho khóa của hệ điều hành."
                )));
            });
    }

    /// One button per family of models, to use it at once; every model under "Mô hình khác".
    fn family_buttons(&mut self, ui: &mut Ui, st: &mut Settings) {
        let picks: Vec<(String, String)> = match self.assistant.found() {
            Some(Ok(checked)) => vs_ai_client::featured(&checked.models)
                .into_iter()
                .map(|(family, model)| (family.label().to_owned(), model.id.clone()))
                .collect(),
            _ => return,
        };
        ui.label(bold("Đã kết nối tài khoản. Chọn mô hình để dùng ngay:").color(theme::SAVED_FG));
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            for (family, model) in &picks {
                let button =
                    egui::Button::new(bold(format!("Dùng {family}")).color(egui::Color32::WHITE))
                        .fill(theme::PRIMARY)
                        .corner_radius(8);
                if ui.add(button).on_hover_text(model).clicked() {
                    chosen = Some((family.clone(), model.clone()));
                }
            }
        });
        if let Some((family, model)) = chosen {
            match self.assistant.connect(&model) {
                Ok(()) => {
                    st.message = Some((format!("Trợ lý AI đang dùng {family} ({model})."), false));
                    st.way = None;
                    self.assistant.forget_found();
                    st.hint = self.saved_key_hint();
                }
                Err(why) => st.message = Some((why, true)),
            }
            return;
        }
        egui::CollapsingHeader::new(RichText::new("Mô hình khác").size(13.0))
            .id_salt("ai-gateway-more")
            .show(ui, |ui| self.found_models(ui, st));
    }

    /// Claude Code on this computer: where it is, whether it is signed in, then its models.
    fn claude_code_form(&mut self, ui: &mut Ui, st: &mut Settings) {
        let probe = vs_ai_client::Provider::new(Kind::ClaudeCode);
        if !self.assistant.ai().policy().allows(&probe) {
            danger(ui, "Tổ chức của bạn không cho dùng nhà cung cấp này.");
            return;
        }
        let missing = AiError::NoProgram(Kind::ClaudeCode).message_vi();
        let signed_out = AiError::SignedOut(Kind::ClaudeCode).message_vi();
        egui::Frame::new()
            .fill(theme::BG)
            .corner_radius(10)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold("Dùng gói Claude của bạn qua Claude Code"));
                let why = match self.assistant.found() {
                    Some(Err(why)) => Some(why.clone()),
                    _ => None,
                };
                if self.assistant.is_probing() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Đang tìm Claude Code trên máy…");
                    });
                } else if let Some(why) = why {
                    danger(ui, &why);
                    if why == missing {
                        ui.label("Cài Claude Code theo hướng dẫn của Anthropic, đăng nhập bằng tài khoản Claude của bạn, rồi bấm Kiểm tra lại.");
                        if let Some(url) = Kind::ClaudeCode.sign_in_url() {
                            ui.hyperlink_to("Hướng dẫn cài Claude Code", url);
                        }
                    } else if why == signed_out && primary(ui, "Đăng nhập") {
                        st.message = Some(match self.assistant.sign_in_claude_code() {
                            Ok(()) => (
                                "Cửa sổ đăng nhập của Claude Code đã mở. Đăng nhập xong thì bấm Kiểm tra lại.".to_owned(),
                                false,
                            ),
                            Err(e) => (e, true),
                        });
                    }
                } else {
                    self.found_models(ui, st);
                }
                if !self.assistant.is_probing()
                    && !matches!(self.assistant.found(), Some(Ok(_)))
                    && ui.button("Kiểm tra lại").clicked()
                {
                    st.message = None;
                    self.assistant.find_claude_code();
                }
                ui.label(muted(
                    "VietWord chạy Claude Code bạn đã cài; yêu cầu tính vào hạn mức gói Claude của bạn. VietWord không thấy và không giữ thông tin đăng nhập. Mỗi yêu cầu chạy trong một thư mục tạm rỗng, Claude Code không được đọc tệp hay chạy lệnh.",
                ));
            });
    }

    /// The person's ChatGPT plan: one button to OpenAI's page, then the plan's models.
    fn chatgpt_form(&mut self, ui: &mut Ui, st: &mut Settings) {
        if let Some(url) = st.open.take() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
        let probe = vs_ai_client::Provider::new(Kind::ChatGpt);
        if !self.assistant.ai().policy().allows(&probe) {
            danger(ui, "Tổ chức của bạn không cho dùng nhà cung cấp này.");
            return;
        }
        egui::Frame::new()
            .fill(theme::BG)
            .corner_radius(10)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold("Dùng gói ChatGPT Plus hoặc Pro của bạn"));
                let why = match self.assistant.found() {
                    Some(Err(why)) => Some(why.clone()),
                    _ => None,
                };
                if matches!(self.assistant.found(), Some(Ok(_))) {
                    self.found_models(ui, st);
                } else if let Some(why) = why {
                    danger(ui, &why);
                    if primary(ui, "Thử lại") {
                        self.start_chatgpt(st);
                    }
                } else if self.assistant.sign_in_url().is_some() {
                    ui.label("Trang của OpenAI đã mở trong trình duyệt. Đăng nhập tài khoản ChatGPT của bạn ở đó, rồi bấm cho phép VietWord.");
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(muted("VietWord đang chờ trình duyệt…"));
                    });
                    ui.horizontal(|ui| {
                        let url = self.assistant.sign_in_url().map(str::to_owned);
                        if let Some(url) = url
                            && ui.button("Mở lại trang").on_hover_text(&url).clicked()
                        {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        }
                        if ui.button("Hủy").clicked() {
                            self.assistant.forget_found();
                            st.way = None;
                        }
                    });
                } else if primary(ui, "Tiếp tục với ChatGPT") {
                    self.start_chatgpt(st);
                }
                ui.label(muted(
                    "Yêu cầu tính vào hạn mức gói ChatGPT của bạn, không tính tiền theo lượt. VietWord không thấy mật khẩu của bạn; phiên đăng nhập được cất trong kho khóa của hệ điều hành.",
                ));
                ui.hyperlink_to("Quản lý hạn mức", vs_ai_client::CHATGPT_USAGE);
            });
    }

    fn start_chatgpt(&mut self, st: &mut Settings) {
        st.message = None;
        match self.assistant.sign_in_chatgpt() {
            Ok(url) => st.open = Some(url),
            Err(why) => st.message = Some((why, true)),
        }
    }

    fn local_form(&mut self, ui: &mut Ui, st: &mut Settings) {
        if self.assistant.is_probing() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Đang tìm Ollama và LM Studio trên máy…");
            });
        }
        if let Some(Err(why)) = self.assistant.found() {
            danger(ui, "Không tìm thấy mô hình trên máy.");
            ui.label(muted(why));
            ui.label("Cài một trong hai phần mềm dưới đây, tải một mô hình, rồi bấm Tìm lại.");
            ui.horizontal(|ui| {
                ui.hyperlink_to("Cài Ollama", "https://ollama.com/download");
                ui.hyperlink_to("Cài LM Studio", "https://lmstudio.ai");
            });
        } else {
            self.models_to_pick(ui, st);
        }
        if !self.assistant.is_probing() && ui.button("Tìm lại").clicked() {
            st.message = None;
            self.assistant.find_local();
        }
    }

    fn probe(&mut self, st: &mut Settings, provider: Result<Provider, vs_ai_client::AiError>) {
        st.message = None;
        st.model.clear();
        st.shown_models = false;
        match provider {
            Ok(provider) => {
                let typed = Some(Secret::new(st.key.trim())).filter(|k| !k.is_empty());
                let saved = || self.assistant.ai().key(&provider).ok().flatten();
                let key = typed.or_else(saved);
                self.assistant.probe(provider, key);
            }
            Err(e) => {
                self.assistant.forget_found();
                st.message = Some((e.message_vi(), true));
            }
        }
    }

    /// The models of the provider that answered, to pick one and save with "Lưu cấu hình".
    fn models_to_pick(&mut self, ui: &mut Ui, st: &mut Settings) {
        if st.checking_current {
            return;
        }
        self.found_models_with(ui, st, false);
    }

    /// The models of the provider that answered, to pick one and use at once.
    fn found_models(&mut self, ui: &mut Ui, st: &mut Settings) {
        self.found_models_with(ui, st, true);
    }

    fn found_models_with(&mut self, ui: &mut Ui, st: &mut Settings, use_button: bool) {
        let checked = match self.assistant.found() {
            None => return,
            Some(Err(why)) => {
                danger(ui, why);
                return;
            }
            Some(Ok(checked)) => checked,
        };
        ui.label(bold("Kết nối thành công").color(theme::SAVED_FG));
        if checked.models.is_empty() {
            ui.label(match checked.provider.kind {
                Kind::Ollama => "Ollama đang chạy nhưng chưa có mô hình nào. Tải một mô hình, ví dụ gõ trong cửa sổ lệnh: ollama pull qwen2.5:7b",
                _ => "Nơi này chưa có mô hình nào dùng được.",
            });
            return;
        }
        ui.label(format!(
            "{} có {} mô hình. Chọn một:",
            checked.provider.kind.label(),
            checked.models.len()
        ));
        if checked.models.len() > MANY {
            let name = ui.label(muted("Lọc theo tên"));
            ui.add(egui::TextEdit::singleline(&mut st.filter).desired_width(320.0))
                .labelled_by(name.id);
        }
        if let [only] = checked.models.as_slice() {
            st.model.clone_from(&only.id);
        }
        if !st.shown_models {
            // The list opens below the fold of a long dialog; bring it into sight once.
            ui.scroll_to_cursor(Some(egui::Align::Center));
            st.shown_models = true;
        }
        let wanted = st.filter.trim().to_lowercase();
        let shown = checked.models.iter();
        let shown = shown.filter(|m| m.id.to_lowercase().contains(&wanted));
        egui::ScrollArea::vertical()
            .id_salt("ai-models")
            .max_height(150.0)
            .show(ui, |ui| {
                for m in shown {
                    if ui.selectable_label(st.model == m.id, &m.id).clicked() {
                        st.model.clone_from(&m.id);
                    }
                }
            });
        if !use_button {
            let name = ui.label(muted("Mô hình"));
            ui.add(
                egui::TextEdit::singleline(&mut st.model)
                    .desired_width(f32::INFINITY)
                    .hint_text("Chọn trong danh sách"),
            )
            .labelled_by(name.id);
            return;
        }
        // Its own id, so a click lands even when a line above it comes or goes.
        let picked = !st.model.is_empty();
        let used = ui
            .push_id("ai-use-model", |ui| {
                primary_if(ui, "Dùng mô hình này", picked)
            })
            .inner;
        if used {
            match self.assistant.connect(&st.model) {
                Ok(()) => {
                    st.message = Some((format!("Đã kết nối {}.", st.model), false));
                    st.way = None;
                    self.assistant.forget_found();
                    st.hint = self.saved_key_hint();
                }
                Err(why) => st.message = Some((why, true)),
            }
            // Not in memory longer than needed, the field's undo history included.
            st.key.clear();
            ui.ctx().data_mut(|d| {
                d.remove::<egui::text_edit::TextEditState>(Id::unique(KEY_FIELD));
            });
        }
    }

    // ---- privacy and cost

    fn privacy_tab(&mut self, ui: &mut Ui, st: &mut Settings) {
        let forced = self.assistant.ai().policy().force_mask;
        let mut s = self.assistant.ai().settings().clone();
        let before = s.clone();
        section(ui, "Tính năng AI");
        ui.checkbox(&mut s.enabled, "Bật tính năng AI");
        section(ui, "Che dữ liệu cá nhân");
        ui.label(muted(
            "CCCD, số điện thoại, email, mã số thuế và số tài khoản được thay bằng ký hiệu trước khi gửi, rồi trả lại chỗ cũ trong câu trả lời.",
        ));
        let mut mask = s.mask || forced;
        ui.add_enabled(
            !forced,
            egui::Checkbox::new(&mut mask, "Che khi gửi ra ngoài máy"),
        )
        .on_disabled_hover_text("Tổ chức của bạn bắt buộc che dữ liệu cá nhân");
        if !forced {
            s.mask = mask;
        }
        ui.checkbox(&mut s.mask_local, "Che cả khi dùng mô hình trên máy");

        section(ui, "Chi phí");
        let day = chrono::Local::now().format("%d/%m/%Y").to_string();
        let spent = self.assistant.ai().spent_on(&day);
        ui.label(format!("Hôm nay đã dùng khoảng {} ₫.", thousands(spent)));
        let provider = s.provider.clone().filter(|p| !p.is_local());
        let model = provider.as_ref().and_then(|p| s.model(p)).cloned();
        if let (Some(provider), Some(model)) = (&provider, &model) {
            let mut price = s.price(provider, &model.id).unwrap_or_default();
            ui.label(muted(format!(
                "Giá của {} bằng tiền Việt, cho một triệu token. Xem bảng giá của nhà cung cấp; VietWord không tự biết giá.",
                model.id
            )));
            egui::Grid::new("ai-price")
                .num_columns(2)
                .spacing(vec2(14.0, 8.0))
                .show(ui, |ui| {
                    for (name, value) in [
                        ("Chữ gửi đi", &mut price.input),
                        ("Chữ nhận về", &mut price.output),
                    ] {
                        field(ui, name, |ui| dong(ui, value));
                    }
                });
            let entered = price != Price::default();
            s.set_price(provider, &model.id, entered.then_some(price));
        } else {
            ui.label(muted(
                "Mô hình trên máy không tốn tiền, nên không cần nhập giá.",
            ));
        }
        let mut capped = s.daily_cap.is_some();
        let mut cap = s.daily_cap.unwrap_or(20_000.0);
        ui.horizontal(|ui| {
            let name = ui.checkbox(&mut capped, "Dừng khi một ngày dùng tới");
            ui.add_enabled_ui(capped, |ui| dong(ui, &mut cap).labelled_by(name.id));
        });
        s.daily_cap = capped.then_some(cap);
        let priced = provider
            .as_ref()
            .zip(model.as_ref())
            .is_some_and(|(p, m)| s.price(p, &m.id).is_some());
        if capped && provider.is_some() && !priced {
            ui.label(
                RichText::new(
                    "Cần nhập giá mô hình ở trên: chưa có giá thì yêu cầu sẽ không được gửi.",
                )
                .size(12.5)
                .color(theme::UNSAVED_FG),
            );
        }
        if s != before {
            let done = self.assistant.ai_mut().update(|now| *now = s);
            st.message = done.err().map(|e| (e.message_vi(), true));
        }
    }

    // ---- outside agents

    fn agents_tab(&mut self, ui: &mut Ui, st: &mut Settings) {
        let Some(agents) = &mut self.agents else {
            return;
        };
        let mut done: Result<(), String> = Ok(());
        ui.label("Cho ứng dụng AI có hỗ trợ MCP đọc và sửa tài liệu đang mở. Mỗi sửa đổi là một đề xuất mang tên agent, chờ bạn duyệt.");
        let mut on = agents.is_on();
        let switch = egui::Checkbox::new(&mut on, "Cho phép AI điều khiển VietSoft");
        if ui
            .add_enabled(agents.is_allowed(), switch)
            .on_disabled_hover_text("Tổ chức của bạn không cho agent bên ngoài kết nối")
            .changed()
        {
            st.message = None;
            done = if on {
                agents.turn_on()
            } else {
                agents.turn_off()
            };
        }
        if !agents.is_allowed() {
            danger(ui, "Tổ chức của bạn không cho agent bên ngoài kết nối.");
        }
        ui.label(muted(
            "Cổng chỉ nhận kết nối từ chính máy này và tắt sẵn. Agent muốn mở hay lưu tệp ngoài các thư mục dưới đây thì VietWord hỏi bạn trước.",
        ));

        section(ui, "Thư mục agent được dùng");
        if agents.folders().is_empty() {
            ui.label(muted("Chưa chọn thư mục nào: tệp nào cũng phải hỏi bạn."));
        }
        let mut gone = None;
        for f in agents.folders() {
            ui.horizontal(|ui| {
                let name = f.display().to_string();
                if ui
                    .small_button("Bỏ")
                    .on_hover_text(format!("Bỏ {name}"))
                    .clicked()
                {
                    gone = Some(f.clone());
                }
                ui.add(egui::Label::new(name).truncate());
            });
        }
        if let Some(f) = gone {
            done = agents.remove_folder(&f);
        }
        if ui.button("Thêm thư mục…").clicked() {
            let picked = rfd::FileDialog::new()
                .set_title("Chọn thư mục agent được dùng")
                .pick_folder();
            if let Some(f) = picked {
                done = agents.add_folder(&f);
            }
        }

        section(ui, "Agent đang kết nối");
        let list = agents.gate().agents().to_vec();
        if list.is_empty() {
            ui.label(muted("Chưa có agent nào."));
        }
        for a in list {
            ui.horizontal(|ui| {
                let state = if a.blocked {
                    "đã ngắt".to_owned()
                } else {
                    ago(a.last_seen.elapsed())
                };
                ui.label(bold(&a.name));
                ui.label(muted(format!(
                    "kết nối {}, gọi lần cuối {state}",
                    ago(a.first_seen.elapsed())
                )));
                let label = if a.blocked {
                    "Cho kết nối lại"
                } else {
                    "Ngắt kết nối"
                };
                if ui.small_button(label).clicked() {
                    agents.gate_mut().block(&a.name, !a.blocked);
                }
            });
        }
        ui.label(muted(
            "Tên là do agent tự khai, VietWord không kiểm chứng được.",
        ));

        section(ui, "Thêm VietSoft vào ứng dụng AI");
        match bridge() {
            Some(bridge) => {
                ui.label("Bấm một nút: VietWord tự thêm VietSoft vào ứng dụng AI, bạn không phải dán gì.");
                let mut to = None;
                ui.horizontal(|ui| {
                    if primary(ui, "Thêm vào Claude Desktop") {
                        to = Some(AiApp::ClaudeDesktop);
                    }
                    if ui.button("Thêm vào Cursor").clicked() {
                        to = Some(AiApp::Cursor);
                    }
                });
                // What was added can be taken out again, the app's other settings kept.
                let mut out_of = None;
                ui.horizontal(|ui| {
                    for app in [AiApp::ClaudeDesktop, AiApp::Cursor] {
                        let files = app_files(app);
                        if files.iter().any(|f| is_in_app(f))
                            && ui.button(format!("Gỡ khỏi {}", app.name())).clicked()
                        {
                            out_of = Some((app, files));
                        }
                    }
                });
                if let Some((app, files)) = out_of {
                    st.message = Some(match files.iter().try_for_each(|f| remove_from_app(f)) {
                        Ok(()) => (
                            format!(
                                "Đã gỡ VietSoft khỏi {name}. Thoát hẳn rồi mở lại {name} để thay đổi có hiệu lực.",
                                name = app.name()
                            ),
                            false,
                        ),
                        Err(why) => (why, true),
                    });
                }
                if let Some(app) = to {
                    let files = app_files(app);
                    st.message = Some(if files.is_empty() {
                        (
                            format!(
                                "Chưa thấy {} trên máy này. Tải tại {}, mở một lần, rồi bấm lại.",
                                app.name(),
                                app.download()
                            ),
                            true,
                        )
                    } else {
                        let on = if agents.is_on() {
                            Ok(())
                        } else {
                            agents.turn_on()
                        };
                        let added =
                            on.and_then(|()| files.iter().try_for_each(|f| add_to_app(f, &bridge)));
                        match added {
                            Ok(()) => (
                                format!(
                                    "Đã thêm VietSoft vào {name}. Thoát hẳn {name} (cả biểu tượng ở khay hệ thống), mở lại, rồi nhờ nó, ví dụ: \"Đọc tài liệu đang mở trong VietWord và tóm tắt\". Nhớ để VietWord mở.",
                                    name = app.name()
                                ),
                                false,
                            ),
                            Err(why) => (why, true),
                        }
                    });
                }
                egui::CollapsingHeader::new(
                    RichText::new("Ứng dụng khác: tự dán đoạn cài đặt").size(13.0),
                )
                .id_salt("mcp-setup-text")
                .show(ui, |ui| {
                    ui.label("Dán đoạn này vào phần cài đặt máy chủ MCP của ứng dụng AI:");
                    let text = setup_text(&bridge);
                    mono(ui, &text);
                    if ui.button("Sao chép đoạn cài đặt").clicked() {
                        ui.ctx().copy_text(text);
                        st.message = Some(("Đã sao chép.".to_owned(), false));
                    }
                });
            }
            None => {
                ui.label(muted(
                    "Không thấy chương trình vietsoft-mcp cạnh VietWord. Hãy cài lại VietWord, hoặc dùng địa chỉ dưới đây.",
                ));
            }
        }
        if let Some(url) = agents.url() {
            egui::CollapsingHeader::new(RichText::new("Kết nối bằng địa chỉ").size(13.0))
                .id_salt("mcp-url")
                .show(ui, |ui| {
                    ui.label(muted(
                        "Dành cho ứng dụng nối thẳng tới địa chỉ. Ai có mã truy cập và đang ở trên máy này thì vào được cổng.",
                    ));
                    mono(ui, &url);
                    ui.horizontal(|ui| {
                        if ui.button("Sao chép mã truy cập").clicked() {
                            match agents.token() {
                                Some(t) => {
                                    ui.ctx().copy_text(t.expose().to_owned());
                                    st.message = Some(("Đã sao chép mã truy cập.".into(), false));
                                }
                                None => done = Err("Không đọc được mã truy cập.".to_owned()),
                            }
                        }
                        if ui
                            .button("Đổi mã truy cập")
                            .on_hover_text("Ai đang giữ mã cũ sẽ không vào được nữa")
                            .clicked()
                        {
                            done = agents.change_token();
                            if done.is_ok() {
                                st.message = Some(("Đã đổi mã truy cập.".into(), false));
                            }
                        }
                    });
                });
        }
        if let Err(why) = done {
            st.message = Some((why, true));
        }
    }

    // ---- the log

    fn log_tab(&mut self, ui: &mut Ui, st: &mut Settings) {
        ui.label(muted(
            "VietWord đã gửi gì, cho ai, lúc nào. Nhật ký chỉ nằm trên máy này; dữ liệu cá nhân trong đó đã được che.",
        ));
        if self.assistant.ai().log().is_empty() {
            ui.label("Chưa có yêu cầu nào.");
            return;
        }
        if ui.button("Xóa nhật ký AI").clicked() {
            let done = self.assistant.ai_mut().clear_log();
            st.message = Some(match done {
                Ok(()) => ("Đã xóa nhật ký.".to_owned(), false),
                Err(e) => (e.message_vi(), true),
            });
        }
        for e in self.assistant.ai().log().iter().rev() {
            let about = if e.estimated { "khoảng " } else { "" };
            let mut line = format!(
                "{} · gửi tới {} ({}) · {about}{} token gửi, {} token nhận",
                e.at,
                e.model,
                e.host,
                thousands(e.input_tokens as f64),
                thousands(e.output_tokens as f64)
            );
            if let Some(cost) = e.cost {
                line.push_str(&format!(" · {} ₫", thousands(cost.ceil())));
            }
            if e.masked > 0 {
                line.push_str(&format!(" · che {} chỗ", e.masked));
            }
            egui::CollapsingHeader::new(format!("{} · {}", e.task, e.outcome))
                .id_salt(("ai-log", e.id))
                .show(ui, |ui| mono(ui, &e.excerpt));
            ui.label(muted(line));
        }
    }
}

/// A sum of money.
fn dong(ui: &mut Ui, value: &mut f64) -> egui::Response {
    ui.add(
        egui::DragValue::new(value)
            .range(0.0..=100_000_000.0)
            .speed(100.0)
            .max_decimals(0)
            .suffix(" ₫")
            .custom_formatter(|n, _| thousands(n))
            .custom_parser(|s| {
                let digits: String = s.chars().filter(char::is_ascii_digit).collect();
                digits.parse().ok()
            }),
    )
}

/// The dialog's head, as in every VietSoft app: a gear in a soft square, the title, a line
/// under it, and the close button. Returns whether it was closed, and whether "back" was
/// pressed.
fn setup_head(ui: &mut Ui, title: &str, about: &str, back: bool) -> (bool, bool) {
    let mut closed = false;
    let mut went_back = false;
    ui.horizontal(|ui| {
        if back
            && ui
                .add(egui::Button::new(bold("‹").size(18.0)).frame(false))
                .on_hover_text("Quay lại Cấu hình Trợ lý AI")
                .clicked()
        {
            went_back = true;
        }
        let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, CornerRadius::same(10), theme::PRIMARY_SOFT);
        icons::paint(
            p,
            egui::Rect::from_center_size(r.center(), vec2(22.0, 22.0)),
            Icon::Gear,
            theme::PRIMARY,
            theme::PRIMARY,
            theme::PRIMARY_SOFT,
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(bold(title).size(17.0).color(theme::HEADING));
            ui.label(muted(about).size(13.0));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            closed = tool_small(ui, Icon::Close, "Đóng").clicked();
        });
    });
    (closed, went_back)
}

/// One account as a row: its name, a line about it, its state in colour, and at most one
/// button, with "Gỡ" when it can be removed. Returns whether the button, then "Gỡ", was pressed.
fn account_row(
    ui: &mut Ui,
    name: &str,
    line: Option<&str>,
    state: &str,
    color: Color32,
    button: Option<&str>,
    removable: bool,
) -> (bool, bool) {
    let mut pressed = (false, false);
    egui::Frame::new()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(10)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.horizontal(|ui| {
                        ui.label(bold(name).size(14.0).color(theme::HEADING));
                        ui.label(RichText::new(state).size(13.0).color(color));
                    });
                    if let Some(line) = line {
                        ui.add(egui::Label::new(muted(line).size(12.0)).truncate());
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(b) = button {
                        pressed.0 = ui.button(b).clicked();
                    }
                    if removable {
                        let gone = egui::Button::new(muted("Gỡ").size(12.5)).frame(false);
                        pressed.1 = ui
                            .add(gone)
                            .on_hover_text("Gỡ tài khoản này và xóa khóa của nó khỏi máy")
                            .clicked();
                    }
                });
            });
        });
    pressed
}

/// A service to connect, as a card: an icon, its name, a line, and a tick when it is open.
fn service_card(
    ui: &mut Ui,
    title: &str,
    about: &str,
    icon: Icon,
    selected: bool,
    width: f32,
) -> egui::Response {
    let text_w = width - 28.0;
    let name = egui::WidgetText::from(bold(title).size(14.0)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        text_w,
        egui::TextStyle::Body,
    );
    let line = egui::WidgetText::from(muted(about).size(12.0)).into_galley(
        ui,
        Some(egui::TextWrapMode::Wrap),
        text_w,
        egui::TextStyle::Small,
    );
    let h = 14.0 + 20.0 + 10.0 + name.size().y + 4.0 + line.size().y + 14.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, h.max(100.0)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, title));
    let fill = if selected {
        theme::PRIMARY_SOFT
    } else if resp.hovered() {
        theme::BG
    } else {
        theme::CARD
    };
    let stroke = if selected {
        Stroke::new(2.0, theme::PRIMARY)
    } else {
        Stroke::new(1.0, theme::BORDER)
    };
    let p = ui.painter();
    p.rect(
        rect,
        CornerRadius::same(10),
        fill,
        stroke,
        StrokeKind::Inside,
    );
    let icon_rect = egui::Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(18.0, 18.0));
    icons::paint(p, icon_rect, icon, theme::PRIMARY, theme::PRIMARY, fill);
    if selected {
        p.text(
            rect.right_top() + vec2(-16.0, 22.0),
            egui::Align2::CENTER_CENTER,
            "✓",
            egui::FontId::proportional(15.0),
            theme::PRIMARY,
        );
    }
    let top = rect.top() + 14.0 + 20.0 + 10.0;
    p.galley(
        egui::pos2(rect.left() + 14.0, top),
        name.clone(),
        theme::HEADING,
    );
    p.galley(
        egui::pos2(rect.left() + 14.0, top + name.size().y + 4.0),
        line,
        theme::MUTED_FG,
    );
    resp
}

/// A heading that opens and closes what is under it, with a triangle before it.
fn disclosure(ui: &mut Ui, open: &mut bool, text: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(12.0, 16.0), Sense::hover());
        let c = r.center();
        let pts = if *open {
            vec![
                c + vec2(-4.0, -2.0),
                c + vec2(4.0, -2.0),
                c + vec2(0.0, 3.0),
            ]
        } else {
            vec![
                c + vec2(-2.0, -4.0),
                c + vec2(3.0, 0.0),
                c + vec2(-2.0, 4.0),
            ]
        };
        ui.painter()
            .add(egui::Shape::convex_polygon(pts, theme::FG, Stroke::NONE));
        let head =
            egui::Button::new(RichText::new(text).size(13.5).color(theme::HEADING)).frame(false);
        if ui.add(head).clicked() {
            *open = !*open;
            // The dialog fits its new height on the next frame; draw it now, not on the next input.
            ui.ctx().request_repaint();
        }
    });
}

/// The settings files of an AI app on this computer.
fn app_files(app: AiApp) -> Vec<std::path::PathBuf> {
    match app {
        AiApp::ClaudeDesktop => claude_desktop_here(),
        AiApp::Cursor => cursor_here().into_iter().collect(),
    }
}
