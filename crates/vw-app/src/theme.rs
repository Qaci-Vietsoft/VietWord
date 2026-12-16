//! Colours and type from the VietSoft design system, and the fonts the page can use.

use std::collections::BTreeMap;

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle};

pub const PRIMARY: Color32 = Color32::from_rgb(0x23, 0x54, 0xCE);
pub const PRIMARY_SOFT: Color32 = Color32::from_rgb(0xEC, 0xEC, 0xFB);
pub const BG: Color32 = Color32::from_rgb(0xF5, 0xF5, 0xF7);
pub const CARD: Color32 = Color32::WHITE;
pub const HEADING: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x1F);
pub const FG: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3C);
pub const MUTED: Color32 = Color32::from_rgb(0xEF, 0xEF, 0xF2);
pub const MUTED_FG: Color32 = Color32::from_rgb(0x62, 0x62, 0x67);
pub const BORDER: Color32 = Color32::from_rgb(0xE0, 0xE0, 0xE5);
pub const RING: Color32 = Color32::from_rgb(0x43, 0x38, 0xCA);
pub const CANVAS: Color32 = Color32::from_rgb(0xEF, 0xEF, 0xF2);
pub const SAVED_BG: Color32 = Color32::from_rgb(0xE8, 0xF5, 0xEC);
pub const SAVED_FG: Color32 = Color32::from_rgb(0x16, 0x65, 0x34);
pub const UNSAVED_BG: Color32 = Color32::from_rgb(0xFE, 0xF3, 0xC7);
pub const UNSAVED_FG: Color32 = Color32::from_rgb(0x92, 0x40, 0x0E);
pub const DANGER_FG: Color32 = Color32::from_rgb(0xB4, 0x23, 0x18);
/// Selection on the page: the primary colour, see-through.
pub const SELECTION: Color32 = Color32::from_rgba_premultiplied(0x1C, 0x43, 0xA4, 0x50);

pub use vw_layout::fonts::{Fonts, UI_FONT};

/// Light theme from the design tokens.
pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Light);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    ctx.style_mut_of(egui::Theme::Light, style_tokens);
}

fn style_tokens(style: &mut egui::Style) {
    style.visuals = egui::Visuals::light();
    style.text_styles = BTreeMap::from([
        (TextStyle::Small, FontId::proportional(12.0)),
        (TextStyle::Body, FontId::proportional(14.0)),
        (TextStyle::Button, FontId::proportional(14.0)),
        (TextStyle::Heading, FontId::new(18.0, bold_ui())),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]);
    style.spacing.item_spacing = egui::vec2(6.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size.y = 30.0;
    let v = &mut style.visuals;
    v.panel_fill = CARD;
    v.window_fill = CARD;
    v.extreme_bg_color = CARD;
    v.faint_bg_color = BG;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(8);
    v.override_text_color = Some(FG);
    v.selection.bg_fill = PRIMARY_SOFT;
    v.selection.stroke = Stroke::new(1.0, PRIMARY);
    v.hyperlink_color = PRIMARY;
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(8);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.bg_fill = CARD;
    v.widgets.inactive.weak_bg_fill = CARD;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.hovered.bg_fill = MUTED;
    v.widgets.hovered.weak_bg_fill = MUTED;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.active.bg_fill = PRIMARY_SOFT;
    v.widgets.active.weak_bg_fill = PRIMARY_SOFT;
    v.widgets.active.bg_stroke = Stroke::new(1.0, RING);
    v.widgets.open.bg_fill = PRIMARY_SOFT;
    v.widgets.open.weak_bg_fill = PRIMARY_SOFT;
}

pub fn bold_ui() -> FontFamily {
    FontFamily::Name(format!("{UI_FONT} Bold").into())
}

pub fn italic_ui() -> FontFamily {
    FontFamily::Name(format!("{UI_FONT} Italic").into())
}

/// Installs the bundled interface font and whichever document fonts the system has.
pub fn install_fonts(ctx: &egui::Context) -> Fonts {
    let (defs, fonts) = vw_layout::fonts::definitions();
    ctx.set_fonts(defs);
    fonts
}

/// A colour from document bytes.
pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
