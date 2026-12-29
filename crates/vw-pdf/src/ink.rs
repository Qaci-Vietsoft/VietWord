//! Puts text, lines and pictures onto a PDF page. Text is shaped again with the font files the
//! layout used, because a PDF stores glyphs and the exact widths; where each word starts comes
//! from the layout, so lines break and align as on the screen.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use epaint::text::{ByteRangeExt, FontDefinitions, TextFormat};
use epaint::{Color32, FontFamily, Galley, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};
use harfrust::{Buffer, BufferFlags, ShapeOptions, ShaperFont};
use krilla::color::rgb;
use krilla::geom::{Path, PathBuilder, Point, Size, Transform};
use krilla::image::Image as PdfImage;
use krilla::num::NormalizedF32;
use krilla::paint::{Fill, FillRule};
use krilla::surface::Surface;
use krilla::text::{Font as PdfFont, GlyphId, KrillaGlyph};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;
use vw_doc::{Image, ImageKind};

use crate::path;

/// How far a slanted letter leans, where a font has no italic face; the window leans it the
/// same.
const LEAN: f32 = 0.25;

/// One font file, as the shaper and as the PDF see it.
struct Face {
    name: String,
    shaper: harfrust::Font,
    pdf: PdfFont,
    scale: f32,
    y_offset: f32,
}

impl Face {
    fn has(&self, c: char) -> bool {
        ShaperFont::new(&self.shaper)
            .nominal_glyph(u32::from(c))
            .is_some_and(|g| g != harfrust::GlyphId::NOTDEF)
    }
}

/// Which picture data: where it is in memory, and how long.
pub type ImageKey = (usize, usize);

pub struct Ink<'a> {
    definitions: &'a FontDefinitions,
    faces: HashMap<String, Option<Rc<Face>>>,
    /// The face each character of a family is drawn with.
    chosen: HashMap<FontFamily, HashMap<char, Option<Rc<Face>>>>,
    images: HashMap<ImageKey, Option<PdfImage>>,
    broken: HashSet<ImageKey>,
    buffer: Buffer,
}

fn fill(color: Color32) -> Fill {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    Fill {
        paint: rgb::Color::new(r, g, b).into(),
        opacity: NormalizedF32::new(f32::from(a) / 255.0).unwrap_or(NormalizedF32::ONE),
        rule: FillRule::NonZero,
    }
}

pub fn rect_path(r: Rect) -> Option<Path> {
    let r = krilla::geom::Rect::from_ltrb(r.min.x, r.min.y, r.max.x, r.max.y)?;
    let mut b = PathBuilder::new();
    b.push_rect(r);
    b.finish()
}

fn draw(surface: &mut Surface<'_>, path: Option<Path>, inside: Color32, line: Stroke) {
    let Some(path) = path else { return };
    let inked = |c: Color32| c.a() > 0;
    let outline = (line.width > 0.0 && inked(line.color)).then(|| {
        let f = fill(line.color);
        krilla::paint::Stroke {
            paint: f.paint,
            opacity: f.opacity,
            width: line.width,
            ..Default::default()
        }
    });
    let inside = inked(inside).then(|| fill(inside));
    if inside.is_some() || outline.is_some() {
        surface.set_fill(inside);
        surface.set_stroke(outline);
        surface.draw_path(&path);
        surface.set_stroke(None);
    }
}

/// Where the characters of a row stand: the exact widths added up, and the rest of the line,
/// which the layout gives to the spaces of a justified row, shared out among them. The layout's
/// own places are whole pixels of the screen, too coarse for paper.
fn places(row: &epaint::text::Row) -> Vec<f32> {
    let glyphs = &row.glyphs;
    let mut out = Vec::with_capacity(glyphs.len() + 1);
    let Some(first) = glyphs.first() else {
        return out;
    };
    let space = |c: char| c.is_whitespace();
    let lead = glyphs.iter().take_while(|g| space(g.chr)).count();
    let last = glyphs.iter().rposition(|g| !space(g.chr));
    let (mut per_space, mut per_glyph) = (0.0, 0.0);
    if let Some(last) = last.filter(|l| *l > lead) {
        let inner = &glyphs[lead..last];
        let exact: f32 = inner.iter().map(|g| g.advance_width).sum();
        let rest = glyphs[last].pos.x - glyphs[lead].pos.x - exact;
        let spaces = inner.iter().filter(|g| space(g.chr)).count();
        if spaces > 0 {
            per_space = rest / spaces as f32;
        } else {
            per_glyph = rest / inner.len() as f32;
        }
    }
    let mut x = first.pos.x;
    for (i, g) in glyphs.iter().enumerate() {
        out.push(x);
        x += g.advance_width;
        if last.is_some_and(|l| i >= lead && i < l) {
            x += per_glyph + if space(g.chr) { per_space } else { 0.0 };
        }
    }
    out.push(x);
    out
}

impl<'a> Ink<'a> {
    pub fn new(definitions: &'a FontDefinitions, broken: HashSet<ImageKey>) -> Ink<'a> {
        Ink {
            definitions,
            faces: HashMap::new(),
            chosen: HashMap::new(),
            images: HashMap::new(),
            broken,
            buffer: Buffer::new(),
        }
    }

    /// The picture data an image of the PDF came from.
    pub fn key_of(&self, image: &PdfImage) -> Option<ImageKey> {
        let mut all = self.images.iter();
        all.find(|(_, i)| i.as_ref() == Some(image))
            .map(|(k, _)| *k)
    }

    /// The name of a font of the PDF.
    pub fn name_of(&self, font: &PdfFont) -> Option<String> {
        let mut all = self.faces.values().flatten();
        all.find(|f| f.pdf == *font).map(|f| f.name.clone())
    }

    fn face(&mut self, name: &str) -> Option<Rc<Face>> {
        if let Some(f) = self.faces.get(name) {
            return f.clone();
        }
        let face = self.definitions.font_data.get(name).and_then(|d| {
            Some(Rc::new(Face {
                name: name.to_owned(),
                shaper: harfrust::Font::new(
                    harfrust::font::Blob::from(Arc::clone(&d.font)),
                    d.index,
                )?,
                pdf: PdfFont::new(Arc::clone(&d.font).into(), d.index)?,
                scale: d.tweak.scale,
                y_offset: d.tweak.y_offset_factor,
            }))
        });
        self.faces.insert(name.to_owned(), face.clone());
        face
    }

    /// The first face of the family that has the character; its first face for signs with no
    /// picture, and where none has it.
    fn face_of(&mut self, family: &FontFamily, c: char) -> Option<Rc<Face>> {
        if let Some(f) = self.chosen.get(family).and_then(|m| m.get(&c)) {
            return f.clone();
        }
        let chain = self.definitions.families.get(family);
        let chain = chain.map(Vec::as_slice).unwrap_or_default();
        let mut found = None;
        if !invisible(c) {
            for name in chain {
                if let Some(f) = self.face(name).filter(|f| f.has(c)) {
                    found = Some(f);
                    break;
                }
            }
        }
        let found = found.or_else(|| chain.iter().find_map(|name| self.face(name)));
        let of_family = self.chosen.entry(family.clone()).or_default();
        of_family.insert(c, found.clone());
        found
    }

    pub fn shape(&mut self, surface: &mut Surface<'_>, shape: &Shape) {
        match shape {
            Shape::Vec(all) => all.iter().for_each(|s| self.shape(surface, s)),
            Shape::Rect(r) => {
                let w = r.stroke.width;
                let line = match r.stroke_kind {
                    StrokeKind::Inside => r.rect.shrink(w / 2.0),
                    StrokeKind::Middle => r.rect,
                    StrokeKind::Outside => r.rect.expand(w / 2.0),
                };
                draw(surface, rect_path(r.rect), r.fill, Stroke::NONE);
                draw(surface, rect_path(line), Color32::TRANSPARENT, r.stroke);
            }
            Shape::LineSegment { points, stroke } => {
                // Square ends, so that the lines of a table close at its corners.
                if let Some(line) = path(points, false) {
                    let f = fill(stroke.color);
                    surface.set_fill(None);
                    surface.set_stroke(Some(krilla::paint::Stroke {
                        paint: f.paint,
                        opacity: f.opacity,
                        width: stroke.width,
                        line_cap: krilla::paint::LineCap::Square,
                        ..Default::default()
                    }));
                    surface.draw_path(&line);
                    surface.set_stroke(None);
                }
            }
            Shape::Path(p) => {
                let epaint::ColorMode::Solid(color) = p.stroke.color else {
                    return;
                };
                let line = Stroke::new(p.stroke.width, color);
                draw(surface, path(&p.points, p.closed), p.fill, line);
            }
            Shape::Circle(c) => {
                draw(surface, circle(c.center, c.radius), c.fill, c.stroke);
            }
            Shape::Text(t) => {
                let rows = 0..t.galley.rows.len();
                if t.angle == 0.0 {
                    self.rows(surface, &t.galley, t.pos, rows);
                } else {
                    // The angle is clockwise on the page, as it is on the screen.
                    let turn = Transform::from_rotate_at(t.angle.to_degrees(), t.pos.x, t.pos.y);
                    surface.push_transform(&turn);
                    self.rows(surface, &t.galley, t.pos, rows);
                    surface.pop();
                }
            }
            // The page is drawn with none of the others.
            _ => {}
        }
    }

    /// Writes these rows of a galley; `at` is added to its coordinates.
    pub fn rows(
        &mut self,
        surface: &mut Surface<'_>,
        galley: &Galley,
        at: Pos2,
        rows: Range<usize>,
    ) {
        let job = &galley.job;
        // The byte each row starts at; a row has one glyph for each character.
        let mut chars = job.text.char_indices();
        for (n, row) in galley.rows.iter().enumerate().take(rows.end) {
            let mut bytes: Vec<usize> = chars
                .by_ref()
                .take(row.glyphs.len())
                .map(|(b, _)| b)
                .collect();
            if row.ends_with_newline {
                chars.next();
            }
            if n < rows.start || bytes.is_empty() {
                continue;
            }
            bytes.push(chars.clone().next().map_or(job.text.len(), |(b, _)| b));
            if row.ends_with_newline
                && let Some(end) = bytes.last_mut()
            {
                *end = (*end).saturating_sub(1).max(1);
            }
            let xs = places(row);
            let base = at + row.pos.to_vec2();
            let mut c = 0;
            while c + 1 < bytes.len() {
                // The characters of this row in one section.
                let section = job.sections.iter().find(|s| {
                    let r = s.byte_range.as_usize();
                    r.contains(&bytes[c])
                });
                let end = section.map_or(0, |s| s.byte_range.as_usize().end);
                let mut z = c + 1;
                while z + 1 < bytes.len() && bytes[z] < end {
                    z += 1;
                }
                if let Some(s) = section {
                    let line = Line {
                        text: &job.text,
                        bytes: &bytes[c..=z],
                        xs: &xs[c..=z],
                        glyph: &row.glyphs[c],
                        base,
                        format: &s.format,
                    };
                    self.line(surface, &line);
                }
                c = z;
            }
        }
    }

    fn line(&mut self, surface: &mut Surface<'_>, l: &Line<'_>) {
        let f = l.format;
        let (x0, x1) = (l.xs[0], l.xs[l.xs.len() - 1]);
        let y = l.base.y + l.glyph.pos.y;
        let top = y - l.glyph.font_ascent;
        let across =
            |a: f32, b: f32| Rect::from_min_max(pos2(l.base.x + x0, a), pos2(l.base.x + x1, b));
        if f.background.a() > 0 {
            let r = across(top, top + l.glyph.line_height);
            draw(surface, rect_path(r), f.background, Stroke::NONE);
        }
        // Runs of whole letters (with their marks) in one face.
        let text = &l.text[l.bytes[0]..l.bytes[l.bytes.len() - 1]];
        let mut runs: Vec<(Rc<Face>, Range<usize>)> = Vec::new();
        for (b, letter) in text.grapheme_indices(true) {
            let c = letter.chars().next().unwrap_or(' ');
            let c = if as_space(c) { ' ' } else { c };
            let Some(face) = self.face_of(&f.font_id.family, c) else {
                continue;
            };
            let end = b + letter.len();
            match runs.last_mut() {
                Some((last, r)) if Rc::ptr_eq(last, &face) && r.end == b => r.end = end,
                _ => runs.push((face, b..end)),
            }
        }
        surface.set_fill(Some(fill(f.color)));
        surface.set_stroke(None);
        let count = runs.len();
        for (n, (face, range)) in runs.into_iter().enumerate() {
            self.run(surface, l, &face, range, (n == 0, n + 1 == count));
        }
        // Lines under and through, as thick as the letters are large, not as the screen needs.
        let mark = |y: f32, s: Stroke, surface: &mut Surface<'_>| {
            if s != Stroke::NONE {
                let line = Stroke::new(f.font_id.size / 18.0, s.color);
                let points = [pos2(l.base.x + x0, y), pos2(l.base.x + x1, y)];
                draw(surface, path(&points, false), Color32::TRANSPARENT, line);
            }
        };
        mark(y + f.font_id.size * 0.12, f.underline, surface);
        let through = if f.strikethrough == Stroke::NONE {
            y
        } else {
            y - f.font_id.size * 0.26
        };
        mark(through, f.strikethrough, surface);
    }

    /// One run in one face: `range` in the text of the line.
    fn run(
        &mut self,
        surface: &mut Surface<'_>,
        l: &Line<'_>,
        face: &Face,
        range: Range<usize>,
        (first, last): (bool, bool),
    ) {
        let start = l.bytes[0];
        let source = &l.text[start + range.start..start + range.end];
        let spaced: String = source
            .chars()
            .map(|c| if as_space(c) { ' ' } else { c })
            .collect();
        // A tab or a narrow space may be longer than the space drawn for it.
        let mut at_source: Vec<(usize, usize)> = Vec::new();
        let mut b = 0;
        for (i, c) in source.char_indices() {
            at_source.push((b, i));
            b += if as_space(c) { 1 } else { c.len_utf8() };
        }
        let mut flags = BufferFlags::empty();
        flags.set(BufferFlags::BEGINNING_OF_TEXT, first);
        flags.set(BufferFlags::END_OF_TEXT, last);
        self.buffer.clear();
        self.buffer.set_flags(flags);
        self.buffer.push_str(&spaced);
        self.buffer.guess_segment_properties();
        let shaper = ShaperFont::new(&face.shaper);
        if harfrust::shape(&shaper, &mut self.buffer, ShapeOptions::new()).is_err() {
            return;
        }
        let infos = self.buffer.glyph_infos();
        let positions = self.buffer.glyph_positions();
        // The text a PDF reader finds: each letter composed, whatever way it was typed.
        let mut starts: Vec<usize> = infos.iter().map(|g| g.cluster as usize).collect();
        starts.sort_unstable();
        starts.dedup();
        let mut said = String::new();
        let mut words: HashMap<usize, Range<usize>> = HashMap::new();
        for (n, s) in starts.iter().enumerate() {
            let end = starts.get(n + 1).copied().unwrap_or(spaced.len());
            let from = said.len();
            said.extend(spaced.get(*s..end).unwrap_or_default().nfc());
            words.insert(*s, from..said.len());
        }
        // Where the character at a byte of the run stands on the line.
        let x_of = |byte: usize| -> f32 {
            let i = at_source.partition_point(|(b, _)| *b < byte);
            let src = at_source.get(i).map_or(source.len(), |(_, s)| *s);
            let c = l.bytes.partition_point(|b| *b < start + range.start + src);
            l.xs[c.min(l.xs.len() - 1)]
        };
        let size = l.format.font_id.size * face.scale;
        let em = size / face.pdf.units_per_em();
        let x0 = infos.first().map_or(0.0, |g| x_of(g.cluster as usize));
        let mut glyphs = Vec::with_capacity(infos.len());
        // The pen as the PDF has it, and where this letter's own glyphs are.
        let (mut pen, mut here) = (x0, x0);
        for (n, (g, p)) in infos.iter().zip(positions).enumerate() {
            if n == 0 || infos[n - 1].cluster != g.cluster {
                here = x_of(g.cluster as usize);
            }
            let next = match infos.get(n + 1) {
                Some(after) if after.cluster != g.cluster => x_of(after.cluster as usize),
                _ => here + p.x_advance as f32 * em,
            };
            let offset = here - pen + p.x_offset as f32 * em;
            glyphs.push(KrillaGlyph::new(
                GlyphId::new(g.glyph_id),
                (next - pen) / size,
                offset / size,
                p.y_offset as f32 / face.pdf.units_per_em(),
                0.0,
                words.get(&(g.cluster as usize)).cloned().unwrap_or(0..0),
                None,
            ));
            here += p.x_advance as f32 * em;
            pen = next;
        }
        if glyphs.is_empty() || size <= 0.0 {
            return;
        }
        let y = l.base.y + l.glyph.pos.y + face.y_offset * size;
        if l.format.italics {
            surface.push_transform(&Transform::from_row(1.0, 0.0, -LEAN, 1.0, LEAN * y, 0.0));
        }
        let from = Point::from_xy(l.base.x + x0, y);
        surface.draw_glyphs(from, &glyphs, face.pdf.clone(), &said, size, false);
        if l.format.italics {
            surface.pop();
        }
    }

    /// A picture in its box: the part left after cropping, flipped, then turned; a grey box if
    /// it cannot be read.
    pub fn picture(&mut self, surface: &mut Surface<'_>, img: &Image, rect: Rect) {
        let key = (img.data.as_ptr() as usize, img.data.len());
        let image = if self.broken.contains(&key) {
            None
        } else {
            let read = || {
                let data = img.data.to_vec().into();
                match img.kind {
                    ImageKind::Png => PdfImage::from_png(data, true).ok(),
                    ImageKind::Jpeg => PdfImage::from_jpeg(data, true).ok(),
                }
            };
            self.images.entry(key).or_insert_with(read).clone()
        };
        let turned = img.rotation % 180 == 90;
        let (w, h) = if turned {
            (rect.height(), rect.width())
        } else {
            (rect.width(), rect.height())
        };
        let [l, t, r, b] = img.crop;
        let whole = vec2(w / (1.0 - l - r).max(0.01), h / (1.0 - t - b).max(0.01));
        let size = Size::from_wh(whole.x, whole.y);
        let (Some(image), Some(size)) = (image, size) else {
            draw(
                surface,
                rect_path(rect),
                Color32::from_gray(200),
                Stroke::NONE,
            );
            return;
        };
        let Some(clip) = rect_path(rect) else { return };
        let c = rect.center();
        let flip = |on: bool| if on { -1.0 } else { 1.0 };
        surface.push_clip_path(&clip, &FillRule::NonZero);
        surface.push_transform(&Transform::from_translate(c.x, c.y));
        surface.push_transform(&Transform::from_rotate(f32::from(img.rotation)));
        surface.push_transform(&Transform::from_scale(flip(img.flip_h), flip(img.flip_v)));
        surface.push_transform(&Transform::from_translate(
            -w / 2.0 - l * whole.x,
            -h / 2.0 - t * whole.y,
        ));
        surface.draw_image(image, size);
        for _ in 0..5 {
            surface.pop();
        }
    }
}

/// Part of a row in one format.
struct Line<'a> {
    text: &'a str,
    /// Where each character starts in `text`, and where the last one ends.
    bytes: &'a [usize],
    /// Where each stands on the row, and where the last one ends.
    xs: &'a [f32],
    glyph: &'a epaint::text::Glyph,
    /// The row's top left corner.
    base: Pos2,
    format: &'a TextFormat,
}

/// Drawn as a space, as wide as the layout says.
fn as_space(c: char) -> bool {
    matches!(c, '\t' | '\u{2009}' | '\u{202F}')
}

/// Signs that steer text and show nothing.
fn invisible(c: char) -> bool {
    matches!(c, '\u{AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}')
}

fn circle(c: Pos2, r: f32) -> Option<Path> {
    // The usual handle length for a quarter circle.
    let k = r * 0.552_284_8;
    let mut b = PathBuilder::new();
    b.move_to(c.x + r, c.y);
    b.cubic_to(c.x + r, c.y + k, c.x + k, c.y + r, c.x, c.y + r);
    b.cubic_to(c.x - k, c.y + r, c.x - r, c.y + k, c.x - r, c.y);
    b.cubic_to(c.x - r, c.y - k, c.x - k, c.y - r, c.x, c.y - r);
    b.cubic_to(c.x + k, c.y - r, c.x + r, c.y - k, c.x + r, c.y);
    b.close();
    b.finish()
}
