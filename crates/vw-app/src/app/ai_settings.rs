//! The AI settings dialog: which model answers, what leaves this computer and what it may
//! cost, the switch for outside agents, task packs, and the log of what was sent (AI-F01 to
//! AI-F13).

use std::time::Duration;

use eframe::egui::{self, Id, Margin, RichText, Stroke, Ui, vec2};
use vs_ai_client::{Allowed, Kind, Price, Provider, Secret, Status, group as thousands};

use super::ai::{OFF_BY_POLICY, bold, modal, muted, primary, primary_if};
use super::{VietWordApp, theme};
use crate::agents::{bridge, setup_text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Model,
    Privacy,
    Agents,
    Packs,
    Log,
}

impl Tab {
    const ALL: [Tab; 5] = [Tab::Model, Tab::Privacy, Tab::Agents, Tab::Packs, Tab::Log];

    fn label(self) -> &'static str {
        match self {
            Tab::Model => "Mô hình",
            Tab::Privacy => "Riêng tư và chi phí",
            Tab::Agents => "Agent bên ngoài",
            Tab::Packs => "Gói tác vụ",
            Tab::Log => "Nhật ký AI",
        }
    }
}

/// The form for connecting a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Key,
    Local,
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
}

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
        });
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
        modal(ctx, "ai-settings", 760.0, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Cài đặt AI");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close = ui.button("Đóng").clicked();
                });
            });
            ui.add_space(4.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(170.0);
                    for t in Tab::ALL {
                        if ui.selectable_label(st.tab == t, t.label()).clicked() {
                            st.tab = t;
                            st.message = None;
                        }
                    }
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.set_min_height(430.0);
                    egui::ScrollArea::vertical()
                        .id_salt(("ai-settings-scroll", st.tab.label()))
                        .max_height(430.0)
                        .auto_shrink(false)
                        .show(ui, |ui| {
                            match st.tab {
                                Tab::Model => self.model_tab(ui, &mut st),
                                Tab::Privacy => self.privacy_tab(ui, &mut st),
                                Tab::Agents => self.agents_tab(ui, &mut st),
                                Tab::Packs => self.packs_tab(ui, &mut st),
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
                });
            });
            // Escape first closes a list that is open over the dialog.
            close |= !egui::Popup::is_any_open(ui.ctx())
                && ui.input(|i| i.key_pressed(egui::Key::Escape));
        });
        if close {
            self.assistant.forget_found();
            self.focus_page = true;
        } else {
            self.settings = Some(st);
        }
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
        self.connected(ui, st, &status);
        section(ui, "Kết nối mô hình");
        let way = |ui: &mut Ui, on: bool, text: &str| {
            let button = egui::Button::new(text).selected(on);
            ui.add(button.min_size(vec2(160.0, 34.0)).frame_when_inactive(true))
        };
        ui.horizontal_wrapped(|ui| {
            let key = way(ui, st.way == Some(Way::Key), "Khóa API của bạn");
            if key.clicked() {
                st.way = Some(Way::Key);
                st.message = None;
                self.assistant.forget_found();
            }
            let local = way(ui, st.way == Some(Way::Local), "Mô hình trên máy");
            if local.clicked() {
                st.way = Some(Way::Local);
                st.message = None;
                st.url.clear();
                self.assistant.find_local();
            }
            if way(ui, false, "Agent bên ngoài").clicked() {
                st.tab = Tab::Agents;
            }
        });
        match st.way {
            None => {
                for text in [
                    "Khóa API của bạn: dùng mô hình của một nhà cung cấp, trả tiền cho họ theo lượng dùng.",
                    "Mô hình trên máy: chạy bằng Ollama hoặc LM Studio, miễn phí, dùng được khi mất mạng.",
                    "Agent bên ngoài: để một ứng dụng AI có hỗ trợ MCP tự làm việc trong VietWord.",
                ] {
                    ui.label(muted(text));
                }
            }
            Some(Way::Key) => self.key_form(ui, st),
            Some(Way::Local) => self.local_form(ui, st),
        }
    }

    /// What is connected now.
    fn connected(&mut self, ui: &mut Ui, st: &mut Settings, status: &Status) {
        let settings = self.assistant.ai().settings();
        let Some(provider) = settings.provider.clone() else {
            ui.label("Chưa kết nối mô hình nào. AI đang tắt.");
            return;
        };
        let mut on = settings.enabled;
        if ui.checkbox(&mut on, "Bật tính năng AI").changed() {
            let done = self.assistant.ai_mut().update(|s| s.enabled = on);
            st.message = done.err().map(|e| (e.message_vi(), true));
        }
        let model = match status {
            Status::Ready { provider: p, model } => {
                if *p != provider {
                    danger(
                        ui,
                        &format!(
                            "Tổ chức của bạn không cho dùng {}; đang dùng {} thay thế.",
                            provider.kind.label(),
                            p.kind.label()
                        ),
                    );
                }
                Some(model.clone())
            }
            _ => self.assistant.ai().settings().model(&provider).cloned(),
        };
        let mut forget = false;
        egui::Grid::new("ai-connected")
            .num_columns(2)
            .spacing(vec2(14.0, 6.0))
            .show(ui, |ui| {
                ui.label(muted("Nơi chạy"));
                ui.label(format!("{} · {}", provider.kind.label(), provider.host()));
                ui.end_row();
                if let Some(m) = &model {
                    ui.label(muted("Mô hình"));
                    ui.label(format!(
                        "{} (đọc được khoảng {} token)",
                        m.id,
                        thousands(f64::from(m.context))
                    ));
                    ui.end_row();
                }
                if let Some(hint) = &st.hint {
                    ui.label(muted("Khóa"));
                    ui.label(hint);
                    ui.end_row();
                }
            });
        if ui
            .button("Gỡ kết nối này")
            .on_hover_text("Xóa khóa khỏi máy và thôi dùng nhà cung cấp này")
            .clicked()
        {
            forget = true;
        }
        if forget {
            let done = self.assistant.ai_mut().disconnect(&provider);
            st.message = Some(match done {
                Ok(()) => ("Đã gỡ kết nối và xóa khóa khỏi máy.".to_owned(), false),
                Err(e) => (e.message_vi(), true),
            });
            st.hint = self.saved_key_hint();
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
        let Some(first) = kinds.first() else {
            danger(ui, "Tổ chức của bạn chỉ cho dùng mô hình trên máy.");
            return;
        };
        if !kinds.contains(&st.kind) {
            st.kind = *first;
        }
        let before = st.kind;
        egui::Grid::new("ai-key-form")
            .num_columns(2)
            .spacing(vec2(14.0, 8.0))
            .show(ui, |ui| {
                field(ui, "Nhà cung cấp", |ui| {
                    egui::ComboBox::from_id_salt("ai-kind")
                        .width(320.0)
                        .selected_text(st.kind.label())
                        .show_ui(ui, |ui| {
                            for k in kinds {
                                ui.selectable_value(&mut st.kind, k, k.label());
                            }
                        })
                        .response
                });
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
        if st.kind != before {
            self.assistant.forget_found();
        }
        ui.label(muted(
            "Tạo khóa ở trang quản trị của nhà cung cấp. Gói chat trả theo tháng không dùng được ở đây. Khóa được cất trong kho khóa của hệ điều hành, không ghi vào tệp nào của VietWord.",
        ));
        if self.test_button(ui, "Kiểm tra kết nối") {
            let provider = match st.kind {
                Kind::Custom => Provider::at(Kind::Custom, &st.url),
                kind => Ok(Provider::new(kind)),
            };
            self.probe(st, provider);
        }
        self.found_models(ui, st);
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
            self.found_models(ui, st);
        }
        if !self.assistant.is_probing() && ui.button("Tìm lại").clicked() {
            st.message = None;
            self.assistant.find_local();
        }
        egui::CollapsingHeader::new(RichText::new("Phần mềm khác, hoặc cổng khác").size(13.0))
            .id_salt("ai-local-other")
            .show(ui, |ui| {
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
                if self.test_button(ui, "Kiểm tra kết nối") {
                    st.key.clear();
                    self.probe(st, Provider::at(Kind::Custom, &st.url));
                }
            });
    }

    fn test_button(&self, ui: &mut Ui, label: &str) -> bool {
        let probing = self.assistant.is_probing();
        ui.horizontal(|ui| {
            let clicked = primary_if(ui, label, !probing);
            if probing {
                ui.spinner();
            }
            clicked
        })
        .inner
    }

    fn probe(&mut self, st: &mut Settings, provider: Result<Provider, vs_ai_client::AiError>) {
        st.message = None;
        st.model.clear();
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

    /// The models of the provider that answered, to pick one.
    fn found_models(&mut self, ui: &mut Ui, st: &mut Settings) {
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
        if primary_if(ui, "Dùng mô hình này", !st.model.is_empty()) {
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
                ui.label("Dán đoạn này vào phần cài đặt máy chủ MCP của ứng dụng AI:");
                let text = setup_text(&bridge);
                mono(ui, &text);
                if ui.button("Sao chép đoạn cài đặt").clicked() {
                    ui.ctx().copy_text(text);
                    st.message = Some(("Đã sao chép.".to_owned(), false));
                }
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

    // ---- packs and the log

    fn packs_tab(&mut self, ui: &mut Ui, st: &mut Settings) {
        ui.label("Gói tác vụ là các câu lệnh soạn sẵn do khoa, trường hoặc VietSoft chia sẻ. Gói chỉ chứa chữ, và bạn luôn đọc được cả câu lệnh trước khi gửi.");
        let mut remove = None;
        for pack in self.assistant.packs() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(bold(&pack.name));
                ui.label(muted(format!("{} · bản {}", pack.publisher, pack.version)));
                if !self.assistant.is_ours(pack) && ui.small_button("Gỡ").clicked() {
                    remove = Some(pack.clone());
                }
            });
            if !pack.description.is_empty() {
                ui.label(muted(&pack.description));
            }
            for task in &pack.tasks {
                ui.label(format!("  •  {}", task.name))
                    .on_hover_text(&task.description);
            }
        }
        if let Some(pack) = remove {
            let done = self.assistant.remove(&pack);
            st.message = Some(match done {
                Ok(()) => (format!("Đã gỡ {}.", pack.name), false),
                Err(why) => (why, true),
            });
        }
        ui.add_space(8.0);
        if primary(ui, "Cài gói…") {
            let picked = rfd::FileDialog::new()
                .set_title("Cài gói tác vụ")
                .add_filter("Gói tác vụ (*.vspack)", &[vs_task_pack::EXTENSION])
                .pick_file();
            if let Some(path) = picked {
                st.message = Some(match self.assistant.install(&path) {
                    Ok(name) => (format!("Đã cài {name}."), false),
                    Err(why) => (why, true),
                });
            }
        }
    }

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
