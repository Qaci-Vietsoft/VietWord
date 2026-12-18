//! VietSoft: Vietnamese text handling shared by the VietSoft apps (ADR-0007, `vs-text-vi`).
//!
//! - [`fold`]: diacritic- and case-insensitive folding with a map back to the original text, so a
//!   search for `nguyen` finds `Nguyễn` and reports where it is in the unchanged text
//!   (WRD-F1.4 "Tìm không dấu", WRD-F14.3). Precomposed (NFC) and decomposed (NFD) text fold
//!   alike, and the source is never normalized in place (technical-design §3.1).
//! - [`collate`]: Vietnamese alphabetical order: `ă`, `â`, `đ`, `ê`, `ô`, `ơ`, `ư` are letters of
//!   their own, tones break ties in the order ngang, huyền, hỏi, ngã, sắc, nặng (CLDR `vi`,
//!   PLT-NFR-VI-04).
//! - [`letters`]: the 134 Vietnamese letters with diacritics, for font coverage checks
//!   (PLT-NFR-VI-05).
//! - [`numwords`]: numbers and amounts of money in Vietnamese words, the North's or the
//!   South's way (WRD-F8.2).
//!
//! Every function works on clusters: a base character and the combining marks after it.

pub mod collate;
pub mod fold;
pub mod letters;
pub mod numwords;

pub use collate::{SortKey, collate, sort_key};
pub use fold::{Folded, Marks, find, fold};
pub use numwords::{Region, money_words, number_words, parse_amount};

/// Splits `s` into clusters: a character and the combining marks that follow it. Yields the
/// byte range of each cluster. A combining mark at the very start forms a cluster of its own.
pub(crate) fn clusters(s: &str) -> impl Iterator<Item = std::ops::Range<usize>> + '_ {
    let mut chars = s.char_indices().peekable();
    std::iter::from_fn(move || {
        let (start, c) = chars.next()?;
        let mut end = start + c.len_utf8();
        while let Some(&(i, m)) = chars.peek() {
            if !unicode_normalization::char::is_combining_mark(m) {
                break;
            }
            end = i + m.len_utf8();
            chars.next();
        }
        Some(start..end)
    })
}
