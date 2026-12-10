//! Vietnamese collation (CLDR `vi`, PLT-NFR-VI-04).
//!
//! Three levels, compared in turn over the whole string:
//!
//! 1. **Letter.** The alphabet is a ă â b c d đ e ê g h i k l m n o ô ơ p q r s t u ư v x y, with
//!    f j w z in their Latin places. Digraphs (ch, gi, ng, nh, ph, th, tr…) are not letters of
//!    their own. Spaces and punctuation sort before digits, digits before letters, other
//!    scripts after Latin by code point.
//! 2. **Tone.** ngang < huyền < hỏi < ngã < sắc < nặng (`ma` < `mà` < `mả` < `mã` < `má` < `mạ`).
//!    Marks that are not Vietnamese tones (é in a loanword is a tone here; ü is not) come after.
//! 3. **Case.** Lower case before upper case.
//!
//! NFC and NFD spellings of the same word get the same key.

use std::cmp::Ordering;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::clusters;

/// The Vietnamese alphabet with f, j, w, z in their Latin places, as `(base, letter mark)`:
/// the letter mark is the breve, circumflex or horn that makes `ă`, `â`, `ê`, `ô`, `ơ`, `ư`.
const ALPHABET: &[(char, Option<char>)] = &[
    ('a', None),
    ('a', Some(BREVE)),
    ('a', Some(CIRCUMFLEX)),
    ('b', None),
    ('c', None),
    ('d', None),
    ('đ', None),
    ('e', None),
    ('e', Some(CIRCUMFLEX)),
    ('f', None),
    ('g', None),
    ('h', None),
    ('i', None),
    ('j', None),
    ('k', None),
    ('l', None),
    ('m', None),
    ('n', None),
    ('o', None),
    ('o', Some(CIRCUMFLEX)),
    ('o', Some(HORN)),
    ('p', None),
    ('q', None),
    ('r', None),
    ('s', None),
    ('t', None),
    ('u', None),
    ('u', Some(HORN)),
    ('v', None),
    ('w', None),
    ('x', None),
    ('y', None),
    ('z', None),
];

const BREVE: char = '\u{0306}';
const CIRCUMFLEX: char = '\u{0302}';
const HORN: char = '\u{031B}';

/// Tones in collation order after ngang (no mark).
const TONES: &[char] = &[
    '\u{0300}', // huyền
    '\u{0309}', // hỏi
    '\u{0303}', // ngã
    '\u{0301}', // sắc
    '\u{0323}', // nặng
];

// Primary classes, high byte of a primary weight.
const CLASS_OTHER: u32 = 1 << 24;
const CLASS_DIGIT: u32 = 2 << 24;
const CLASS_LETTER: u32 = 3 << 24;
const CLASS_SCRIPT: u32 = 4 << 24;

/// A sort key: compare keys instead of strings when sorting many times.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SortKey {
    // Field order is comparison order.
    letters: Vec<u32>,
    tones: Vec<u16>,
    cases: Vec<u8>,
}

/// The Vietnamese sort key of `s`.
pub fn sort_key(s: &str) -> SortKey {
    let mut key = SortKey {
        letters: Vec::new(),
        tones: Vec::new(),
        cases: Vec::new(),
    };
    for cluster in clusters(s) {
        let decomposed: Vec<char> = s[cluster].nfd().collect();
        let Some(base) = decomposed.iter().copied().find(|c| !is_combining_mark(*c)) else {
            continue; // a stray mark with no letter: ignorable
        };
        let marks: Vec<char> = decomposed
            .iter()
            .copied()
            .filter(|c| is_combining_mark(*c))
            .collect();
        let lower = base.to_lowercase().next().unwrap_or(base);
        let letter_mark = marks
            .iter()
            .copied()
            .find(|m| [BREVE, CIRCUMFLEX, HORN].contains(m));
        // The letter mark counts as part of the letter only where Vietnamese uses it on this
        // base (ơ, not ŏ); otherwise the letter sorts with its base and the mark as a diacritic.
        let vietnamese_letter = ALPHABET
            .iter()
            .position(|&(b, m)| b == lower && m == letter_mark);
        let letter_mark = vietnamese_letter.and(letter_mark);
        let primary = match vietnamese_letter.or_else(|| {
            ALPHABET
                .iter()
                .position(|&(b, m)| b == lower && m.is_none())
        }) {
            Some(i) => CLASS_LETTER + i as u32,
            None if base.is_ascii_digit() => CLASS_DIGIT + base as u32,
            None if base.is_alphanumeric() => CLASS_SCRIPT + lower as u32,
            None => CLASS_OTHER + base as u32,
        };
        let tone = marks
            .iter()
            .filter(|m| Some(**m) != letter_mark)
            .map(|m| match TONES.iter().position(|t| t == m) {
                Some(i) => i as u16 + 1,
                None => 0x100 + (*m as u32 & 0xFF) as u16,
            })
            .max()
            .unwrap_or(0);
        key.letters.push(primary);
        key.tones.push(tone);
        key.cases.push(u8::from(base != lower));
    }
    key
}

/// Compares two strings in Vietnamese alphabetical order.
pub fn collate(a: &str, b: &str) -> Ordering {
    sort_key(a).cmp(&sort_key(b))
}
