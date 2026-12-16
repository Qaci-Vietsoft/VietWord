//! Text a reader cannot see. It is left out of agent views so that it cannot carry instructions
//! the user never saw (WRD-F14.7, AGR-T3).

use std::ops::Range;

use vw_doc::{Paragraph, TextFormat};

/// Below this size text is unreadable at any zoom a reader would use.
const MIN_VISIBLE_PT: f32 = 2.0;
/// Below this contrast ratio text and background look the same.
const MIN_VISIBLE_CONTRAST: f64 = 1.5;
const WHITE: [u8; 3] = [255, 255, 255];

/// Byte ranges of a paragraph's text a reader cannot see. A file says so run by run, so one
/// hidden sentence can sit in a visible paragraph.
pub(crate) fn hidden_ranges(p: &Paragraph) -> Vec<Range<usize>> {
    let plain = TextFormat::default();
    let mut out: Vec<Range<usize>> = Vec::new();
    for (r, f) in p.spans() {
        // Text without a format of its own has the paragraph's.
        if !is_hidden(if *f == plain { p.format() } else { f }) {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.end == r.start => last.end = r.end,
            _ => out.push(r),
        }
    }
    out
}

/// Whether text with this format is invisible to a reader: marked hidden, tiny, or in a colour
/// close to its background (white when there is no shading or highlight).
pub fn is_hidden(f: &TextFormat) -> bool {
    if f.hidden || f.size_pt.is_some_and(|s| s < MIN_VISIBLE_PT) {
        return true;
    }
    match f.color {
        Some(fg) => contrast(fg, f.highlight.or(f.shading).unwrap_or(WHITE)) < MIN_VISIBLE_CONTRAST,
        None => false,
    }
}

/// Contrast ratio of two sRGB colours, from 1 (same) to 21 (black on white).
fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Relative luminance of an sRGB colour.
fn luminance([r, g, b]: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}
