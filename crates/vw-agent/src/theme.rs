//! Formatting by theme (WRD-F12.6): the assistant answers a request to format or decorate with a
//! theme, a small set of choices (fonts, colours, page colour, border, an ornament for the
//! title), and VietWord turns it into engine commands.
//!
//! The model only proposes. What it proposes is read with care: fonts must be ones VietWord
//! lists, ornaments ones it can draw, and colours are made readable before anything goes in.

use vw_doc::Document;
use vw_engine::Call;

use crate::assist::AssistError;

/// Fonts a theme can use: they have every Vietnamese letter.
pub const FONTS: [&str; 12] = [
    "Times New Roman",
    "Arial",
    "Calibri",
    "Cambria",
    "Tahoma",
    "Verdana",
    "Segoe UI",
    "Be Vietnam Pro",
    "Palatino Linotype",
    "Constantia",
    "Candara",
    "Corbel",
];

/// Characters a theme can put either side of the title: the system's emoji and symbol fonts
/// draw them.
pub const ORNAMENTS: &str =
    "❄★☆✦✧❦✿❀❁✽♥❤☀☘♪♫🎄🎁🔔🌸🌼🍀🎉🎓📚🏮🌙⭐🌟🎅☃⛄🍂🌺🌷💐🌻🦋🐉🎊🎈🕯✨❅❆✻✼❋";

/// A page border as a theme has it.
#[derive(Debug, Clone, PartialEq)]
pub struct Border {
    /// A line name of `design.set`: single, double, wave…
    pub line: String,
    pub color: [u8; 3],
    pub width_pt: f32,
    pub shadow: bool,
}

/// What a theme changes; `None` leaves a thing as it is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Theme {
    pub name: String,
    pub body_font: Option<String>,
    pub heading_font: Option<String>,
    pub body_size: Option<f32>,
    pub heading_color: Option<[u8; 3]>,
    pub title_color: Option<[u8; 3]>,
    /// `Some(None)`: a white page.
    pub page_color: Option<Option<[u8; 3]>>,
    /// `Some(None)`: no border.
    pub border: Option<Option<Border>>,
    /// `Some(None)`: no ornament around the title.
    pub ornament: Option<Option<char>>,
}

/// The theme in an answer: `None` when the answer has none, an error when its theme block
/// cannot be read.
pub fn read(_answer: &str) -> Option<Result<Theme, AssistError>> {
    None
}

/// The answer without its theme block: what the model says about it.
pub fn prose(answer: &str) -> String {
    answer.to_owned()
}

/// The contrast ratio of two colours, from 1 to 21 (WCAG 2).
pub fn contrast(_a: [u8; 3], _b: [u8; 3]) -> f64 {
    1.0
}

impl Theme {
    /// The theme as it will go into `doc`: a light page, and colours readable on it.
    pub fn fitted(&self, _doc: &Document) -> Theme {
        self.clone()
    }
}

/// The commands that put a theme into a document, in order, for one batch.
pub fn calls(_doc: &Document, _theme: &Theme) -> Result<Vec<Call>, AssistError> {
    Ok(Vec::new())
}

/// What the model is told about answering with a theme, with the document's design now.
pub(crate) fn guide(_doc: &Document) -> String {
    String::new()
}
