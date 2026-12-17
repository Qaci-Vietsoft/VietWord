//! The list of AI accounts (AI-F01): the ways to connect a model, shown as cards to pick from,
//! the accounts connected so far, and the steps to sign in at a provider for a key.

use eframe::egui::{self, Color32, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui, vec2};
use vs_ai_client::{Kind, Provider};

use super::ai::{bold, muted};
use super::{VietWordApp, theme};

/// One way to connect, as a card in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pick {
    /// Claude, ChatGPT and Gemini through one gateway account, allowed in the browser: no key
    /// to copy.
    Gateway,
    /// A provider that takes the person's key.
    Key(Kind),
    /// Ollama or LM Studio on this computer.
    Local,
    /// An AI app the person already uses drives VietWord over MCP.
    Agents,
}

impl Pick {
    pub(super) const ALL: [Pick; 10] = [
        Pick::Gateway,
        Pick::Key(Kind::ClaudeCode),
        Pick::Key(Kind::ChatGpt),
        Pick::Key(Kind::Anthropic),
        Pick::Key(Kind::OpenAi),
        Pick::Key(Kind::Gemini),
        Pick::Key(Kind::OpenRouter),
        Pick::Local,
        Pick::Key(Kind::Custom),
        Pick::Agents,
    ];

    pub(super) fn title(self) -> &'static str {
        match self {
            Pick::Gateway => "Claude, ChatGPT, Gemini",
            Pick::Key(Kind::Anthropic) => "Claude (Anthropic)",
            Pick::Key(Kind::OpenAi) => "OpenAI",
            Pick::Key(Kind::Gemini) => "Google Gemini",
            Pick::Key(Kind::OpenRouter) => "OpenRouter",
            Pick::Key(Kind::Custom) => "Máy chủ khác",
            Pick::Key(Kind::Gateway) => "Tài khoản tổ chức",
            Pick::Key(Kind::ClaudeCode) => "Claude Code trên máy",
            Pick::Key(Kind::ChatGpt) => "Gói ChatGPT của bạn",
            Pick::Key(Kind::Ollama | Kind::LmStudio) | Pick::Local => "Mô hình trên máy",
            Pick::Agents => "Ứng dụng AI bạn đang dùng",
        }
    }

    pub(super) fn about(self) -> &'static str {
        match self {
            Pick::Gateway => {
                "Nhanh nhất: vào tài khoản trên trình duyệt, bấm cho phép là dùng được. Không phải dán khóa."
            }
            Pick::Key(Kind::Anthropic) => "Khóa API từ Claude Console. Trả theo lượng dùng.",
            Pick::Key(Kind::OpenAi) => "Khóa API từ OpenAI Platform. Trả theo lượng dùng.",
            Pick::Key(Kind::Gemini) => "Khóa từ Google AI Studio. Có gói miễn phí.",
            Pick::Key(Kind::OpenRouter) => "Một khóa dùng được mô hình của nhiều hãng.",
            Pick::Key(Kind::Custom) => "Địa chỉ tương thích OpenAI, ví dụ máy chủ của trường.",
            Pick::Key(Kind::Gateway) => {
                "Đăng nhập bằng tài khoản trường hoặc công ty là dùng được. Tổ chức lo khóa và chi phí."
            }
            Pick::Key(Kind::Ollama | Kind::LmStudio) | Pick::Local => {
                "Ollama hoặc LM Studio. Miễn phí, không gửi đi đâu."
            }
            Pick::Key(Kind::ChatGpt) => {
                "Dùng gói ChatGPT Plus hoặc Pro bạn đang có, không cần khóa API. Đăng nhập trên trang của OpenAI."
            }
            Pick::Key(Kind::ClaudeCode) => {
                "Dùng gói Claude (Pro, Max…) bạn đang có, không cần khóa API. Cần cài Claude Code."
            }
            Pick::Agents => "Claude Desktop, Cursor… làm việc trong VietWord bằng gói của bạn.",
        }
    }

    /// The letter on its badge, and the badge's colour.
    fn badge(self) -> (&'static str, Color32) {
        match self {
            Pick::Gateway => ("AI", theme::PRIMARY),
            Pick::Key(Kind::Anthropic) => ("C", Color32::from_rgb(0xB8, 0x5C, 0x38)),
            Pick::Key(Kind::OpenAi) => ("O", Color32::from_rgb(0x1D, 0x1D, 0x1F)),
            Pick::Key(Kind::Gemini) => ("G", Color32::from_rgb(0x23, 0x54, 0xCE)),
            Pick::Key(Kind::OpenRouter) => ("R", Color32::from_rgb(0x5B, 0x4B, 0xC4)),
            Pick::Key(Kind::Custom) => ("…", theme::MUTED_FG),
            Pick::Key(Kind::Gateway) => ("T", Color32::from_rgb(0x0F, 0x76, 0x6E)),
            Pick::Key(Kind::ClaudeCode) => ("C", Color32::from_rgb(0x8A, 0x45, 0x2A)),
            Pick::Key(Kind::ChatGpt) => ("G", Color32::from_rgb(0x10, 0x7C, 0x5E)),
            Pick::Key(Kind::Ollama | Kind::LmStudio) | Pick::Local => {
                ("M", Color32::from_rgb(0x16, 0x65, 0x34))
            }
            Pick::Agents => ("A", Color32::from_rgb(0x70, 0x30, 0xA0)),
        }
    }

    /// The card a connected provider belongs to.
    pub(super) fn of(provider: &Provider) -> Pick {
        match provider.kind {
            Kind::Ollama | Kind::LmStudio => Pick::Local,
            Kind::Custom if provider.is_local() => Pick::Local,
            kind => Pick::Key(kind),
        }
    }
}

fn round_badge(ui: &Ui, center: egui::Pos2, pick: Pick, r: f32) {
    let (letter, color) = pick.badge();
    let p = ui.painter();
    p.circle_filled(center, r, color);
    p.text(
        center,
        egui::Align2::CENTER_CENTER,
        letter,
        egui::FontId::new(r, theme::bold_ui()),
        Color32::WHITE,
    );
}

/// A card to pick a way to connect: a badge, the name and a line about it.
pub(super) fn card(ui: &mut Ui, pick: Pick, selected: bool, width: f32) -> Response {
    let text_w = width - 64.0;
    let title = egui::WidgetText::from(bold(pick.title()).size(14.0)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        text_w,
        egui::TextStyle::Body,
    );
    let about = egui::WidgetText::from(muted(pick.about())).into_galley(
        ui,
        Some(egui::TextWrapMode::Wrap),
        text_w,
        egui::TextStyle::Small,
    );
    let h = (title.size().y + about.size().y + 20.0).max(60.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, h), Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, selected, pick.title())
    });
    let fill = if resp.hovered() {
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
    round_badge(ui, rect.left_center() + vec2(30.0, 0.0), pick, 16.0);
    let x = rect.left() + 56.0;
    let top = rect.center().y - (title.size().y + about.size().y + 2.0) / 2.0;
    let after = top + title.size().y + 2.0;
    p.galley(egui::pos2(x, top), title, theme::HEADING);
    p.galley(egui::pos2(x, after), about, theme::MUTED_FG);
    resp
}

/// The cards in rows of `per_row`; returns the one clicked.
pub(super) fn cards(
    ui: &mut Ui,
    picks: &[Pick],
    selected: Option<Pick>,
    per_row: usize,
) -> Option<Pick> {
    let gap = 8.0;
    let per_row = per_row.max(1);
    let width = ((ui.available_width() - gap * (per_row as f32 - 1.0)) / per_row as f32).max(160.0);
    let mut clicked = None;
    for row in picks.chunks(per_row) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &pick in row {
                if card(ui, pick, selected == Some(pick), width).clicked() {
                    clicked = Some(pick);
                }
            }
        });
    }
    clicked
}

/// What a row in the list of connected accounts asks for.
pub(super) enum Ask {
    Use(Provider),
    Remove(Provider),
}

impl VietWordApp {
    /// The ways to connect: the organization's own account first, when it has a gateway.
    pub(super) fn picks(&self) -> Vec<Pick> {
        let org = self.assistant.ai().policy().gateway_provider().is_some();
        let mut out = Vec::with_capacity(Pick::ALL.len() + 1);
        if org {
            out.push(Pick::Key(Kind::Gateway));
        }
        out.extend(Pick::ALL);
        out
    }

    /// The accounts connected so far: the one in use, the others to move to or remove.
    pub(super) fn account_rows(&self, ui: &mut Ui) -> Option<Ask> {
        let ai = self.assistant.ai();
        let using = ai.settings().provider.clone();
        let mut ask = None;
        for provider in ai.accounts() {
            let pick = Pick::of(&provider);
            let model = ai.settings().model(&provider).map(|m| m.id.clone());
            let on = using.as_ref() == Some(&provider) && ai.settings().enabled;
            let allowed = ai.policy().allows(&provider);
            egui::Frame::new()
                .fill(if on { theme::PRIMARY_SOFT } else { theme::CARD })
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(10)
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                        round_badge(ui, r.center(), pick, 13.0);
                        ui.vertical(|ui| {
                            let name = match provider.kind {
                                Kind::Ollama => "Ollama (trên máy)",
                                Kind::LmStudio => "LM Studio (trên máy)",
                                _ => pick.title(),
                            };
                            ui.label(bold(name).size(13.5));
                            let hint = self.assistant.key_hint(&provider);
                            let mut line = model.clone().unwrap_or_default();
                            line.push_str(" · ");
                            line.push_str(provider.host());
                            if let Some(h) = hint {
                                line.push_str(" · khóa ");
                                line.push_str(&h);
                            }
                            ui.add(egui::Label::new(muted(line)).truncate());
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button("Gỡ")
                                .on_hover_text("Xóa khóa của tài khoản này khỏi máy")
                                .clicked()
                            {
                                ask = Some(Ask::Remove(provider.clone()));
                            }
                            if on {
                                ui.label(bold("Đang dùng").color(theme::SAVED_FG).size(12.5));
                            } else if ui
                                .add_enabled(allowed, egui::Button::new("Dùng"))
                                .on_disabled_hover_text(
                                    "Tổ chức của bạn không cho dùng nhà cung cấp này",
                                )
                                .clicked()
                            {
                                ask = Some(Ask::Use(provider.clone()));
                            }
                        });
                    });
                });
        }
        ask
    }
}

/// One account on one line: where, which model, and the address when it is not the usual one.
pub(super) fn line(ai: &vs_ai_client::Ai, provider: &Provider) -> String {
    let model = ai.settings().model(provider).map(|m| m.id.as_str());
    let mut text = Pick::of(provider).title().to_owned();
    if let Some(m) = model {
        text.push_str(" · ");
        text.push_str(m);
    }
    if provider.url() != provider.kind.default_url() {
        text.push_str(" · ");
        text.push_str(provider.host());
    }
    text
}

/// Shown when a pasted key belongs to another provider than the one picked.
pub(super) fn key_mismatch(picked: Kind, key: &str) -> Option<Kind> {
    let from = Kind::from_key(key)?;
    let fits = from == picked || picked == Kind::Custom;
    // OpenRouter and the others also take keys that start with `sk-`; only a clear mismatch
    // is worth a warning.
    let vague = from == Kind::OpenAi && picked != Kind::Anthropic;
    (!fits && !vague).then_some(from)
}
