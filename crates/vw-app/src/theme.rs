//! Colours and type from the VietSoft design system, and the fonts the page can use.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
};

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

/// The interface font, bundled (SIL Open Font License).
pub const UI_FONT: &str = "Be Vietnam Pro";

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

/// Which faces of a family were found.
#[derive(Debug, Clone, Copy, Default)]
struct Faces {
    bold: bool,
    italic: bool,
    bold_italic: bool,
}

/// Fonts the page can show, by the name a document uses.
#[derive(Debug, Clone, Default)]
pub struct Fonts {
    names: Vec<String>,
    faces: HashMap<String, Faces>,
}

/// A font as the page lays it out: the family to use and whether italic must be slanted by hand
/// because the italic face is missing.
pub struct Face {
    pub family: FontFamily,
    pub fake_italic: bool,
}

impl Fonts {
    /// Font names for the font box, the default first.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn has(&self, name: &str) -> bool {
        self.faces.contains_key(name)
    }

    /// The face for a font name; unknown names fall back to the document default, then to the
    /// bundled font.
    pub fn face(&self, name: &str, bold: bool, italic: bool) -> Face {
        let name = if self.has(name) {
            name
        } else if self.has(vw_docx::DEFAULT_FONT) {
            vw_docx::DEFAULT_FONT
        } else {
            UI_FONT
        };
        let faces = self.faces.get(name).copied().unwrap_or_default();
        let (key, fake_italic) = match (bold, italic) {
            (true, true) if faces.bold_italic => (format!("{name} Bold Italic"), false),
            (true, true) if faces.bold => (format!("{name} Bold"), true),
            (true, _) if faces.bold => (format!("{name} Bold"), false),
            (_, true) if faces.italic => (format!("{name} Italic"), false),
            (_, italic) => (name.to_owned(), italic),
        };
        Face {
            family: FontFamily::Name(key.into()),
            fake_italic,
        }
    }
}

const BUNDLED: [(&str, &[u8]); 4] = [
    (
        "",
        include_bytes!("../assets/fonts/BeVietnamPro-Regular.ttf"),
    ),
    (
        " Bold",
        include_bytes!("../assets/fonts/BeVietnamPro-Bold.ttf"),
    ),
    (
        " Italic",
        include_bytes!("../assets/fonts/BeVietnamPro-Italic.ttf"),
    ),
    (
        " Bold Italic",
        include_bytes!("../assets/fonts/BeVietnamPro-BoldItalic.ttf"),
    ),
];

/// Document fonts looked for on the system: name and files for regular, bold, italic, bold
/// italic. Missing files are skipped; a missing family falls back to the bundled font.
const SYSTEM: [(&str, [&str; 4]); 7] = [
    (
        "Times New Roman",
        ["times.ttf", "timesbd.ttf", "timesi.ttf", "timesbi.ttf"],
    ),
    (
        "Arial",
        ["arial.ttf", "arialbd.ttf", "ariali.ttf", "arialbi.ttf"],
    ),
    (
        "Calibri",
        [
            "calibri.ttf",
            "calibrib.ttf",
            "calibrii.ttf",
            "calibriz.ttf",
        ],
    ),
    (
        "Cambria",
        [
            "cambria.ttc",
            "cambriab.ttf",
            "cambriai.ttf",
            "cambriaz.ttf",
        ],
    ),
    ("Tahoma", ["tahoma.ttf", "tahomabd.ttf", "-", "-"]),
    (
        "Verdana",
        [
            "verdana.ttf",
            "verdanab.ttf",
            "verdanai.ttf",
            "verdanaz.ttf",
        ],
    ),
    (
        "Segoe UI",
        [
            "segoeui.ttf",
            "segoeuib.ttf",
            "segoeuii.ttf",
            "segoeuiz.ttf",
        ],
    ),
];

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(win) = std::env::var_os("WINDIR") {
        dirs.push(PathBuf::from(win).join("Fonts"));
    }
    dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
    dirs.push(PathBuf::from("/usr/share/fonts/truetype/msttcorefonts"));
    dirs.push(PathBuf::from("/Library/Fonts"));
    dirs.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
    dirs
}

fn read_font(file: &str) -> Option<Vec<u8>> {
    if file == "-" {
        return None;
    }
    font_dirs()
        .iter()
        .find_map(|d| std::fs::read(d.join(file)).ok())
}

/// Installs the bundled interface font and whichever document fonts the system has.
pub fn install_fonts(ctx: &egui::Context) -> Fonts {
    let mut defs = FontDefinitions::default();
    let fallback = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut fonts = Fonts::default();
    let add = |defs: &mut FontDefinitions, key: String, data: FontData| {
        defs.font_data.insert(key.clone(), Arc::new(data));
        let mut chain = vec![key.clone()];
        if !key.starts_with(UI_FONT) {
            chain.push(UI_FONT.to_owned());
        }
        chain.extend(fallback.iter().cloned());
        defs.families.insert(FontFamily::Name(key.into()), chain);
    };
    for (suffix, bytes) in BUNDLED {
        add(
            &mut defs,
            format!("{UI_FONT}{suffix}"),
            FontData::from_static(bytes),
        );
    }
    fonts.faces.insert(
        UI_FONT.to_owned(),
        Faces {
            bold: true,
            italic: true,
            bold_italic: true,
        },
    );
    for (name, files) in SYSTEM {
        let Some(regular) = read_font(files[0]) else {
            continue;
        };
        add(&mut defs, name.to_owned(), FontData::from_owned(regular));
        let mut faces = Faces::default();
        for (suffix, file, slot) in [
            (" Bold", files[1], &mut faces.bold),
            (" Italic", files[2], &mut faces.italic),
            (" Bold Italic", files[3], &mut faces.bold_italic),
        ] {
            if let Some(bytes) = read_font(file) {
                add(
                    &mut defs,
                    format!("{name}{suffix}"),
                    FontData::from_owned(bytes),
                );
                *slot = true;
            }
        }
        fonts.faces.insert(name.to_owned(), faces);
        fonts.names.push(name.to_owned());
    }
    fonts.names.push(UI_FONT.to_owned());
    if let Some(list) = defs.families.get_mut(&FontFamily::Proportional) {
        list.insert(0, UI_FONT.to_owned());
    }
    ctx.set_fonts(defs);
    fonts
}

/// A colour from document bytes.
pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
