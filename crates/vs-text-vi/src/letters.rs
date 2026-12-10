//! The Vietnamese letters with diacritics.

use unicode_normalization::UnicodeNormalization;

const VOWELS: &[&str] = &["a", "ă", "â", "e", "ê", "i", "o", "ô", "ơ", "u", "ư", "y"];
const TONES: &[char] = &['\u{0300}', '\u{0309}', '\u{0303}', '\u{0301}', '\u{0323}'];

/// The 134 Vietnamese letters with diacritics, lower case then upper case, each a single
/// precomposed (NFC) character: ă â đ ê ô ơ ư and the 60 toned vowels, in both cases.
///
/// A font that lacks any of them shows mixed fonts in Vietnamese text (PLT-NFR-VI-05).
pub fn letters() -> Vec<char> {
    let mut lower: Vec<char> = VOWELS
        .iter()
        .flat_map(|v| TONES.iter().map(move |t| format!("{v}{t}")))
        .chain(["ă", "â", "đ", "ê", "ô", "ơ", "ư"].map(String::from))
        .filter_map(|s| {
            let mut nfc = s.nfc();
            nfc.next().filter(|_| nfc.next().is_none())
        })
        .collect();
    lower.sort_unstable();
    let upper: Vec<char> = lower
        .iter()
        .filter_map(|c| c.to_uppercase().next())
        .collect();
    lower.extend(upper);
    lower
}

/// The Vietnamese letters for which `has_glyph` is false: the letters a font is missing.
pub fn missing(has_glyph: impl Fn(char) -> bool) -> Vec<char> {
    letters().into_iter().filter(|c| !has_glyph(*c)).collect()
}
