//! The format text shows with: a paragraph's style filled in, tracked changes, and what AI
//! wrote. The page layout and the window's toolbar both read it.

use std::ops::Range;

use vw_doc::{Base, BlockId, Paragraph, RevisionKind, TextFormat, VertAlign};
use vw_docx::{BUILTIN_STYLES, BuiltinStyle, DEFAULT_FONT, DEFAULT_SIZE_PT};

/// A caret position: a paragraph and a byte offset in its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pos {
    pub para: BlockId,
    pub offset: usize,
}

/// Character format with the paragraph style filled in: what the toolbar shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Effective {
    pub font: String,
    pub size_pt: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub vert: VertAlign,
    pub color: Option<[u8; 3]>,
    pub highlight: Option<[u8; 3]>,
}

/// The built-in style a paragraph style id names; `None` is the body style.
pub fn style_of(id: Option<&str>) -> Option<&'static BuiltinStyle> {
    let id = id.unwrap_or("Normal");
    BUILTIN_STYLES.iter().find(|s| s.id == id)
}

/// Size, bold and italic of the styles the app adds for references: the table of contents,
/// captions and footnotes, as the file writer defines them.
pub fn reference_style(id: Option<&str>) -> Option<(f32, bool, bool)> {
    match id? {
        "TOCHeading" => Some((14.0, true, false)),
        "TOC1" | "TOC2" | "TOC3" => Some((DEFAULT_SIZE_PT, false, false)),
        "Caption" => Some((12.0, false, true)),
        "FootnoteText" => Some((10.0, false, false)),
        _ => None,
    }
}

/// A run's format with what the paragraph style gives for anything it leaves unset.
pub fn effective_format(style: Option<&str>, f: &TextFormat) -> Effective {
    effective_format_in(&Base::default(), style, f)
}

/// [`effective_format`] in a document whose body text has the font and size of `base`.
pub fn effective_format_in(base: &Base, style: Option<&str>, f: &TextFormat) -> Effective {
    let st = style_of(style);
    let reference = reference_style(style);
    let body = base.size_pt.unwrap_or(DEFAULT_SIZE_PT);
    Effective {
        // The title and headings take the font of the document's font set, if it has one.
        font: f
            .font
            .clone()
            .or_else(|| {
                st.filter(|s| s.id != "Normal")
                    .and(base.heading_font.clone())
            })
            .or_else(|| base.font.clone())
            .unwrap_or_else(|| DEFAULT_FONT.to_owned()),
        size_pt: f.size_pt.unwrap_or(match (st, reference) {
            (Some(s), _) if s.id == "Normal" => body,
            (Some(s), _) => s.size_pt,
            (None, Some((size, _, _))) => size,
            (None, None) => body,
        }),
        bold: f
            .bold
            .unwrap_or_else(|| st.map_or(reference.is_some_and(|r| r.1), |s| s.bold)),
        italic: f
            .italic
            .unwrap_or_else(|| st.map_or(reference.is_some_and(|r| r.2), |s| s.italic)),
        underline: f.underline.unwrap_or(false),
        strike: f.strike.unwrap_or(false),
        vert: f.vert.unwrap_or_default(),
        // The title and headings take the colour of the document's colour set.
        color: f
            .color
            .or_else(|| st.filter(|s| s.id != "Normal").and(base.heading_color)),
        highlight: f.highlight,
    }
}

/// How a stretch of text shows because of a tracked change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Added,
    Removed,
    /// Only its format changed: the text itself is nobody's addition.
    Restyled,
}

/// The tracked change to show on bytes `range` of a paragraph, and who made it.
pub fn mark_at<'a>(p: &'a Paragraph, range: &Range<usize>) -> Option<(Mark, &'a str)> {
    let on = p.revisions().iter().filter_map(|r| {
        let covered = r.kind.range()?;
        let mark = match r.kind {
            RevisionKind::Delete { .. } => Mark::Removed,
            RevisionKind::Insert { .. } => Mark::Added,
            _ => Mark::Restyled,
        };
        (covered.start <= range.start && range.end <= covered.end)
            .then_some((mark, r.author.as_str()))
    });
    // What was added and then deleted is on its way out; a format matters least.
    on.min_by_key(|(mark, _)| match mark {
        Mark::Removed => 0,
        Mark::Added => 1,
        Mark::Restyled => 2,
    })
}

/// The stretches of a paragraph written by AI, each with the name of the model or agent
/// (WRD-F12.1, AI-F08).
pub fn ai_spans(p: &Paragraph) -> Vec<(Range<usize>, String)> {
    let mut out: Vec<(Range<usize>, String)> = Vec::new();
    for (range, format) in p.spans() {
        let Some(name) = &format.ai else {
            continue;
        };
        match out.last_mut() {
            Some((last, by)) if last.end == range.start && by == name => last.end = range.end,
            _ => out.push((range, name.clone())),
        }
    }
    out
}
