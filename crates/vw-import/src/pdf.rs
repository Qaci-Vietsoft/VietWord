//! The text of a PDF: which letters stand where, put together into lines. A PDF stores placed
//! glyphs, not words or paragraphs; [`crate::flow`] makes those of the lines.

use std::collections::HashSet;

use hayro_interpret::font::{Glyph, GlyphRun};
use hayro_interpret::hayro_cmap::BfString;
use hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, SoftMask, TransformExt, interpret_page,
};
use hayro_syntax::{DecryptionError, LoadPdfError, Pdf};
use kurbo::{Affine, BezPath, Point, Rect};
use unicode_normalization::UnicodeNormalization;

use crate::ImportError;

/// A page of a PDF, sizes in points, places from its top left corner.
#[derive(Debug, Clone)]
pub struct PdfPage {
    pub width: f32,
    pub height: f32,
    /// From the top down, and from left to right.
    pub lines: Vec<Line>,
    pub pictures: usize,
    /// Straight lines and boxes drawn: a table, as a rule.
    pub strokes: usize,
}

/// Letters on one baseline with no wide gap between them.
#[derive(Debug, Clone)]
pub struct Line {
    pub text: String,
    pub x0: f32,
    pub x1: f32,
    /// The baseline.
    pub y: f32,
    /// The size most of it has.
    pub size: f32,
    /// Turned text, as a watermark is.
    pub turned: bool,
    pub spans: Vec<Span>,
}

/// Text of one look in a line.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub text: String,
    pub font: String,
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
}

struct Letter {
    text: String,
    at: Point,
    /// Where the next letter would stand.
    end: Point,
    size: f32,
    font: String,
    bold: bool,
    italic: bool,
}

struct Reader {
    letters: Vec<Letter>,
    /// Places letters were already put at: some files draw a letter twice to make it bold.
    seen: HashSet<(i32, i32, String)>,
    pictures: usize,
    strokes: usize,
}

impl Device<'_> for Reader {
    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'_>, _: &DrawMode) {
        self.strokes += 1;
    }

    fn push_clip_path(&mut self, _: &ClipPath) {}

    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'_>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, '_>, props: DrawProps<'_>, _: &DrawMode) {
        for g in run.glyphs() {
            let Some(text) = g.as_unicode() else { continue };
            let text = match text {
                BfString::Char(c) => c.to_string(),
                BfString::String(s) => s,
            };
            // Glyph space has 1000 units to the em, y up.
            let to_page = props.transform * g.transform();
            let (advance, font) = match &**g {
                Glyph::Outline(o) => (o.advance_width(), o.font_data()),
                Glyph::Type3(t) => (t.advance_width(), None),
            };
            let at = to_page * Point::ZERO;
            let end = to_page * Point::new(f64::from(advance.unwrap_or(500.0)), 0.0);
            let size = (to_page * Point::new(0.0, 1000.0) - at).hypot() as f32;
            if !(at.is_finite() && end.is_finite() && size > 0.1) {
                continue;
            }
            let place = |v: f64| (v * 5.0).round() as i32;
            let key = (place(at.x), place(at.y), text.clone());
            if text.trim().is_empty() || self.seen.insert(key) {
                let name = font.as_ref().and_then(|f| f.postscript_name.clone());
                let name = name.unwrap_or_default();
                let low = name.to_lowercase();
                let heavy = font
                    .as_ref()
                    .and_then(|f| f.weight)
                    .is_some_and(|w| w >= 600);
                let leans = font.as_ref().is_some_and(|f| f.is_italic);
                self.letters.push(Letter {
                    text,
                    at,
                    end,
                    size,
                    bold: heavy || low.contains("bold") || low.contains("black"),
                    italic: leans || low.contains("italic") || low.contains("oblique"),
                    font: name,
                });
            }
        }
    }

    fn draw_image(&mut self, _: Image<'_, '_>, _: ImageDrawProps<'_>) {
        self.pictures += 1;
    }

    fn pop_clip(&mut self) {}

    fn pop_transparency_group(&mut self) {}
}

/// The lines of every page.
pub fn pdf_lines(bytes: &[u8]) -> Result<Vec<PdfPage>, ImportError> {
    let pdf = Pdf::new(bytes.to_vec()).map_err(|e| match e {
        LoadPdfError::Decryption(DecryptionError::PasswordProtected) => ImportError::Password,
        _ => ImportError::Broken,
    })?;
    let cache = InterpreterCache::new();
    let mut out = Vec::new();
    for page in pdf.pages().iter() {
        let (width, height) = page.render_dimensions();
        let area = Rect::new(0.0, 0.0, f64::from(width), f64::from(height));
        let start: Affine = page.initial_transform(true).to_kurbo();
        let mut context = Context::new(
            start,
            area,
            &cache,
            page.xref(),
            InterpreterSettings::default(),
        );
        let mut reader = Reader {
            letters: Vec::new(),
            seen: HashSet::new(),
            pictures: 0,
            strokes: 0,
        };
        interpret_page(page, &mut context, &mut reader);
        // Letters off the page are not seen, so not read either.
        reader
            .letters
            .retain(|l| area.inflate(1.0, 1.0).contains(l.at));
        out.push(PdfPage {
            width,
            height,
            lines: lines(reader.letters),
            pictures: reader.pictures,
            strokes: reader.strokes,
        });
    }
    if out.is_empty() {
        return Err(ImportError::Broken);
    }
    Ok(out)
}

/// Letters being put together: in their own direction, `along` it and `across` it.
struct Draft {
    letters: Vec<Letter>,
    dir: (f64, f64),
    size: f32,
}

impl Draft {
    fn along(&self, p: Point) -> f64 {
        p.x * self.dir.0 + p.y * self.dir.1
    }

    fn across(&self, p: Point) -> f64 {
        p.y * self.dir.0 - p.x * self.dir.1
    }

    fn start(&self) -> f64 {
        self.letters.first().map_or(0.0, |l| self.along(l.at))
    }

    fn end(&self) -> f64 {
        let ends = self.letters.iter().map(|l| self.along(l.end));
        ends.fold(f64::MIN, f64::max)
    }

    fn base(&self) -> f64 {
        // Of the first letter in the line's own size: not of a raised mark.
        let own = self.letters.iter().find(|l| l.size >= self.size * 0.9);
        own.or(self.letters.first())
            .map_or(0.0, |l| self.across(l.at))
    }

    /// Whether something in `size` at `across`, from `from` on, goes on with this line; a
    /// raised or lowered mark is smaller and off the baseline.
    fn goes_on(&self, dir: (f64, f64), across: f64, from: f64, size: f32) -> bool {
        let big = f64::from(self.size.max(size));
        let same = (dir.0 - self.dir.0).abs() < 0.02 && (dir.1 - self.dir.1).abs() < 0.02;
        let off = (across - self.base()).abs();
        let mark = f64::from(self.size.min(size)) < 0.8 * big;
        let gap = from - self.end();
        same && off < big * if mark { 0.45 } else { 0.12 } && gap > -0.35 * big && gap < WIDE * big
    }
}

/// Wider than this, in ems, is not a space between words but a new column or cell.
const WIDE: f64 = 1.2;

fn direction(l: &Letter) -> Option<(f64, f64)> {
    let d = l.end - l.at;
    let len = d.hypot();
    (len > 0.01).then_some((d.x / len, d.y / len))
}

fn lines(letters: Vec<Letter>) -> Vec<Line> {
    let mut drafts: Vec<Draft> = Vec::new();
    // As drawn: most letters follow the one before.
    for l in letters {
        let dir = direction(&l).or(drafts.last().map(|d| d.dir));
        let dir = dir.unwrap_or((1.0, 0.0));
        if let Some(d) = drafts.last_mut()
            && d.goes_on(dir, d.across(l.at), d.along(l.at), l.size)
        {
            d.size = d.size.max(l.size);
            d.letters.push(l);
            continue;
        }
        drafts.push(Draft {
            dir,
            size: l.size,
            letters: vec![l],
        });
    }
    // Then what was drawn apart and still is one line, from left to right.
    let order = |d: &Draft| (d.across(d.letters[0].at), d.start());
    drafts.sort_by(|a, b| {
        let ((ya, xa), (yb, xb)) = (order(a), order(b));
        xa.total_cmp(&xb).then(ya.total_cmp(&yb))
    });
    let mut joined: Vec<Draft> = Vec::new();
    for d in drafts {
        let first = d.letters[0].at;
        let to = joined
            .iter_mut()
            .rev()
            .find(|j| j.goes_on(d.dir, j.across(first), j.along(first), d.size));
        match to {
            Some(j) => {
                j.size = j.size.max(d.size);
                j.letters.extend(d.letters);
            }
            None => joined.push(d),
        }
    }
    let mut out: Vec<Line> = joined.into_iter().filter_map(line).collect();
    // From the top down; lines a hair apart are side by side.
    out.sort_by(|a, b| a.y.total_cmp(&b.y));
    let mut from = 0;
    while from < out.len() {
        let near = out[from].size * 0.3;
        let mut to = from + 1;
        while to < out.len() && out[to].y - out[from].y < near {
            to += 1;
        }
        out[from..to].sort_by(|a, b| a.x0.total_cmp(&b.x0));
        from = to;
    }
    out
}

fn line(d: Draft) -> Option<Line> {
    let mut spans: Vec<Span> = Vec::new();
    let mut end: Option<f64> = None;
    let turned = (d.dir.0 - 1.0).abs() > 0.001;
    let (start, base) = (d.start(), d.base());
    // Spaces at the end are not part of the line's width.
    let seen = d.letters.iter().filter(|l| !l.text.trim().is_empty());
    let stop = seen.map(|l| d.along(l.end)).fold(start, f64::max);
    for l in &d.letters {
        let from = d.along(l.at);
        let ends_open = |spans: &[Span]| {
            let last = spans.last().and_then(|s| s.text.chars().last());
            last.is_some_and(|c| !c.is_whitespace())
        };
        // Some programs move on instead of writing a space.
        let gap = end.is_some_and(|e| from - e > 0.18 * f64::from(d.size));
        let space = l.text.chars().all(char::is_whitespace);
        if (gap || space)
            && ends_open(&spans)
            && let Some(s) = spans.last_mut()
        {
            s.text.push(' ');
        }
        end = Some(end.map_or(d.along(l.end), |e| e.max(d.along(l.end))));
        if space {
            continue;
        }
        let same = |s: &&mut Span| {
            s.font == l.font
                && s.bold == l.bold
                && s.italic == l.italic
                && (s.size - l.size).abs() < 0.2
        };
        match spans.last_mut().filter(same) {
            Some(s) => s.text.push_str(&l.text),
            None => spans.push(Span {
                text: l.text.clone(),
                font: l.font.clone(),
                size: l.size,
                bold: l.bold,
                italic: l.italic,
            }),
        }
    }
    if let Some(s) = spans.last_mut() {
        s.text.truncate(s.text.trim_end().len());
    }
    for s in &mut spans {
        s.text = s.text.chars().filter(|c| !c.is_control()).nfc().collect();
    }
    let text: String = spans.iter().map(|s| s.text.as_str()).collect();
    let text: String = text.nfc().collect();
    if text.trim().is_empty() {
        return None;
    }
    let mut sizes: Vec<(f32, usize)> = Vec::new();
    for s in &spans {
        let n = s.text.chars().count();
        match sizes.iter_mut().find(|(z, _)| (z - s.size).abs() < 0.2) {
            Some((_, count)) => *count += n,
            None => sizes.push((s.size, n)),
        }
    }
    let size = sizes.iter().max_by_key(|(_, n)| *n).map_or(d.size, |s| s.0);
    let first = d.letters.first()?.at;
    Some(Line {
        text,
        x0: if turned { first.x } else { start } as f32,
        x1: if turned { first.x + stop - start } else { stop } as f32,
        y: if turned { first.y } else { base } as f32,
        size,
        turned,
        spans,
    })
}
