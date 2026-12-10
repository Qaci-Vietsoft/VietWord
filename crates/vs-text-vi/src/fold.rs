//! Folding for search: lower case, and (by default) without diacritics, with a map from every
//! byte of the folded text back to the cluster of the original it came from.

use std::ops::Range;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::clusters;

/// What folding does with diacritics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Marks {
    /// Drop them: `Nguyễn` folds to `nguyen`, `đ` to `d`. The default for search.
    #[default]
    Drop,
    /// Keep them, in canonical order, so only case and NFC/NFD differences are ignored:
    /// `Ế` (NFC) and `e` + U+0302 + U+0301 (NFD) fold alike, `ê` and `e` do not.
    Keep,
}

/// Folded text and the way back to the original.
#[derive(Debug, Clone)]
pub struct Folded<'a> {
    source: &'a str,
    text: String,
    /// For each byte of `text`, the byte range of the original cluster it came from.
    origin: Vec<Range<usize>>,
}

impl<'a> Folded<'a> {
    /// The folded text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The text that was folded.
    pub fn source(&self) -> &'a str {
        self.source
    }

    /// Maps a byte range of the folded text to the byte range of the original that produced
    /// it, widened to whole clusters (a base letter and its marks).
    ///
    /// Returns `None` when the range is empty, out of bounds, or does not fall on character
    /// boundaries of the folded text.
    pub fn to_source(&self, folded: Range<usize>) -> Option<Range<usize>> {
        if folded.start >= folded.end
            || folded.end > self.text.len()
            || !self.text.is_char_boundary(folded.start)
            || !self.text.is_char_boundary(folded.end)
        {
            return None;
        }
        Some(self.origin[folded.start].start..self.origin[folded.end - 1].end)
    }

    /// Every non-overlapping occurrence of `needle` in this text, compared the same way the
    /// text was folded, as byte ranges of the original.
    pub fn find(&self, needle: &str, marks: Marks) -> Vec<Range<usize>> {
        let needle = fold_with(needle, marks);
        if needle.text.is_empty() {
            return Vec::new();
        }
        self.text
            .match_indices(needle.text.as_str())
            .filter_map(|(at, m)| self.to_source(at..at + m.len()))
            // A needle that ends inside a cluster of the original (`a` in `ã` when marks are
            // kept) widens to the cluster; two hits widened into one cluster are reported once.
            .fold(Vec::new(), |mut hits: Vec<Range<usize>>, r| {
                if hits.last().is_none_or(|last| last.end <= r.start) {
                    hits.push(r);
                }
                hits
            })
    }
}

/// Folds `s` for diacritic- and case-insensitive search.
pub fn fold(s: &str) -> Folded<'_> {
    fold_with(s, Marks::Drop)
}

/// Folds `s`, keeping or dropping diacritics.
pub fn fold_with(s: &str, marks: Marks) -> Folded<'_> {
    let mut text = String::with_capacity(s.len());
    let mut origin = Vec::with_capacity(s.len());
    for cluster in clusters(s) {
        let before = text.len();
        for c in s[cluster.clone()].nfd() {
            if marks == Marks::Drop && is_combining_mark(c) {
                continue;
            }
            match c {
                // `đ` has no decomposition: its stroke is part of the letter.
                'đ' | 'Đ' if marks == Marks::Drop => text.push('d'),
                _ => text.extend(
                    c.to_lowercase()
                        .filter(|l| marks == Marks::Keep || !is_combining_mark(*l)),
                ),
            }
        }
        if marks == Marks::Keep {
            // Lower-casing can put marks out of canonical order again (rare); restore it.
            let folded: String = text[before..].nfd().collect();
            text.truncate(before);
            text.push_str(&folded);
        }
        origin.resize(text.len(), cluster);
    }
    Folded {
        source: s,
        text,
        origin,
    }
}

/// Every non-overlapping occurrence of `needle` in `haystack`, ignoring case and, with
/// [`Marks::Drop`], diacritics; as byte ranges of `haystack`.
pub fn find(haystack: &str, needle: &str, marks: Marks) -> Vec<Range<usize>> {
    fold_with(haystack, marks).find(needle, marks)
}
