//! The fonts a page is laid out with: the bundled interface font, and the document fonts this
//! computer has, with their bold and italic faces.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use epaint::FontFamily;
use epaint::text::{FontData, FontDefinitions};

/// The interface font, bundled (SIL Open Font License).
pub const UI_FONT: &str = "Be Vietnam Pro";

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

/// The files of one family: regular, bold, italic, bold italic.
type Files = [&'static str; 4];

/// Document fonts looked for on the system, and the files each may be in: as Windows names
/// them, as macOS does, then on Linux a free font with letters of the same width, so lines and
/// pages end where they do elsewhere. The first that is there is used, missing faces are
/// skipped, and a missing family falls back to the bundled font.
const SYSTEM: [(&str, &[Files]); 11] = [
    (
        "Times New Roman",
        &[
            ["times.ttf", "timesbd.ttf", "timesi.ttf", "timesbi.ttf"],
            [
                "Times New Roman.ttf",
                "Times New Roman Bold.ttf",
                "Times New Roman Italic.ttf",
                "Times New Roman Bold Italic.ttf",
            ],
            [
                "LiberationSerif-Regular.ttf",
                "LiberationSerif-Bold.ttf",
                "LiberationSerif-Italic.ttf",
                "LiberationSerif-BoldItalic.ttf",
            ],
        ],
    ),
    (
        "Arial",
        &[
            ["arial.ttf", "arialbd.ttf", "ariali.ttf", "arialbi.ttf"],
            [
                "Arial.ttf",
                "Arial Bold.ttf",
                "Arial Italic.ttf",
                "Arial Bold Italic.ttf",
            ],
            [
                "LiberationSans-Regular.ttf",
                "LiberationSans-Bold.ttf",
                "LiberationSans-Italic.ttf",
                "LiberationSans-BoldItalic.ttf",
            ],
        ],
    ),
    (
        "Calibri",
        &[
            [
                "calibri.ttf",
                "calibrib.ttf",
                "calibrii.ttf",
                "calibriz.ttf",
            ],
            [
                "Carlito-Regular.ttf",
                "Carlito-Bold.ttf",
                "Carlito-Italic.ttf",
                "Carlito-BoldItalic.ttf",
            ],
        ],
    ),
    (
        "Cambria",
        &[
            [
                "cambria.ttc",
                "cambriab.ttf",
                "cambriai.ttf",
                "cambriaz.ttf",
            ],
            [
                "Caladea-Regular.ttf",
                "Caladea-Bold.ttf",
                "Caladea-Italic.ttf",
                "Caladea-BoldItalic.ttf",
            ],
        ],
    ),
    (
        "Tahoma",
        &[
            ["tahoma.ttf", "tahomabd.ttf", "-", "-"],
            ["Tahoma.ttf", "Tahoma Bold.ttf", "-", "-"],
        ],
    ),
    (
        "Verdana",
        &[
            [
                "verdana.ttf",
                "verdanab.ttf",
                "verdanai.ttf",
                "verdanaz.ttf",
            ],
            [
                "Verdana.ttf",
                "Verdana Bold.ttf",
                "Verdana Italic.ttf",
                "Verdana Bold Italic.ttf",
            ],
        ],
    ),
    (
        "Segoe UI",
        &[[
            "segoeui.ttf",
            "segoeuib.ttf",
            "segoeuii.ttf",
            "segoeuiz.ttf",
        ]],
    ),
    (
        "Palatino Linotype",
        &[["pala.ttf", "palab.ttf", "palai.ttf", "palabi.ttf"]],
    ),
    (
        "Constantia",
        &[[
            "constan.ttf",
            "constanb.ttf",
            "constani.ttf",
            "constanz.ttf",
        ]],
    ),
    (
        "Candara",
        &[[
            "Candara.ttf",
            "Candarab.ttf",
            "Candarai.ttf",
            "Candaraz.ttf",
        ]],
    ),
    (
        "Corbel",
        &[["corbel.ttf", "corbelb.ttf", "corbeli.ttf", "corbelz.ttf"]],
    ),
];

/// The system's emoji and symbol fonts, tried after every other font so that emoji and signs
/// such as ✓ and → are drawn and not shown as empty boxes (WRD-F12.6): Windows, macOS, Linux.
/// Emoji fonts first; the symbol fonts after them cover what the emoji fonts lack.
const EMOJI: [&str; 8] = [
    "seguiemj.ttf",
    "Apple Color Emoji.ttc",
    "NotoColorEmoji.ttf",
    "seguisym.ttf",
    "Apple Symbols.ttf",
    "ZapfDingbats.ttf",
    "Menlo.ttc",
    "DejaVuSans.ttf",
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
    dirs.push(PathBuf::from("/System/Library/Fonts"));
    // Debian and Ubuntu, then Fedora, then Arch.
    let linux = [
        "truetype/noto",
        "truetype/dejavu",
        "truetype/liberation",
        "truetype/liberation2",
        "truetype/crosextra",
        "google-noto-color-emoji-fonts",
        "dejavu-sans-fonts",
        "liberation-serif-fonts",
        "liberation-serif",
        "liberation-sans-fonts",
        "liberation-sans",
        "google-carlito-fonts",
        "noto",
        "TTF",
        "liberation",
    ];
    dirs.extend(linux.map(|d| PathBuf::from("/usr/share/fonts").join(d)));
    dirs
}

fn find_font(file: &str) -> Option<PathBuf> {
    if file == "-" {
        return None;
    }
    let mut places = font_dirs().into_iter().map(|d| d.join(file));
    places.find(|p| p.is_file())
}

fn read_font(file: &str) -> Option<Vec<u8>> {
    std::fs::read(find_font(file)?).ok()
}

/// The bundled interface font and whichever document fonts the system has, as font definitions
/// for the text engine, and the names the page can use.
pub fn definitions() -> (FontDefinitions, Fonts) {
    let mut defs = FontDefinitions::default();
    let mut emoji = Vec::new();
    for file in EMOJI {
        if let Some(bytes) = read_font(file) {
            defs.font_data
                .insert(file.to_owned(), Arc::new(FontData::from_owned(bytes)));
            emoji.push(file.to_owned());
        }
    }
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        if let Some(list) = defs.families.get_mut(&family) {
            list.extend(emoji.iter().cloned());
        }
    }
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
        // The set with the most faces: macOS takes "arial.ttf" for its "Arial.ttf", whose
        // bold it names another way.
        let faces_of = |files: &Files| files.iter().filter(|f| find_font(f).is_some()).count();
        let there = files.iter().filter(|f| find_font(f[0]).is_some());
        let Some(files) = there.rev().max_by_key(|f| faces_of(f)) else {
            continue;
        };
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
    (defs, fonts)
}
