//! Personal data is replaced on this computer before text is sent, and put back in what comes
//! back (AI-F06): citizen ids, phone numbers, e-mail addresses, tax codes, account numbers.
//!
//! Numbers are judged by their digits, however they are written ("0912.345.678",
//! "+84 912 345 678"). When in doubt a number is masked: the answer shows the real one again,
//! so masking too much costs the model a detail, masking too little costs the person theirs.

use std::collections::HashMap;
use std::ops::Range;

/// Characters that may stand between the digits of one number.
const SEPARATORS: [char; 8] = [' ', '.', '-', '(', ')', '\u{a0}', '\u{202f}', '\u{2011}'];
/// What follows an amount of money or a measure, not an account number.
const UNITS: [&str; 9] = ["đ", "₫", "vnd", "vnđ", "usd", "$", "%", "triệu", "tỷ"];

/// Replaces personal data by placeholders such as `[CCCD_1]`, the same one for the same text.
#[derive(Debug, Clone, Default)]
pub struct Shield {
    /// Placeholder and what it stands for.
    found: Vec<(String, String)>,
    counts: HashMap<&'static str, usize>,
    /// All text to be masked: a placeholder already in it is not used.
    texts: String,
}

impl Shield {
    /// A shield for these texts.
    pub fn new<'a>(texts: impl IntoIterator<Item = &'a str>) -> Shield {
        Shield {
            texts: texts.into_iter().filter(|t| t.contains('[')).collect(),
            ..Shield::default()
        }
    }

    /// How many different things were masked.
    pub fn count(&self) -> usize {
        self.found.len()
    }

    pub fn mask(&mut self, text: &str) -> String {
        let mut spots = emails(text);
        spots.extend(numbers(text, &spots));
        spots.sort_by_key(|(r, _)| r.start);
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        for (range, label) in spots {
            out.push_str(&text[at..range.start]);
            out.push_str(&self.placeholder(label, &text[range.clone()]));
            at = range.end;
        }
        out.push_str(&text[at..]);
        out
    }

    fn placeholder(&mut self, label: &'static str, original: &str) -> String {
        if let Some((p, _)) = self.found.iter().find(|(_, o)| o == original) {
            return p.clone();
        }
        let n = self.counts.entry(label).or_insert(0);
        let placeholder = loop {
            *n += 1;
            let p = format!("[{label}_{n}]");
            if !self.texts.contains(&p) {
                break p;
            }
        };
        self.found.push((placeholder.clone(), original.to_owned()));
        placeholder
    }

    /// Puts the real text back.
    pub fn restore(&self, text: &str) -> String {
        let mut out = text.to_owned();
        for (placeholder, original) in &self.found {
            if out.contains(placeholder.as_str()) {
                out = out.replace(placeholder, original);
            }
        }
        out
    }

    /// Puts the real text back in an answer that arrives piece by piece.
    pub fn stream(&self) -> Restorer<'_> {
        Restorer {
            shield: self,
            held: String::new(),
        }
    }
}

/// Restores a stream: the start of a placeholder is held until the rest of it is there.
pub struct Restorer<'a> {
    shield: &'a Shield,
    held: String,
}

impl Restorer<'_> {
    pub fn push(&mut self, piece: &str) -> String {
        self.held.push_str(piece);
        let cut = match self.held.rfind('[') {
            Some(i) if self.may_grow(&self.held[i..]) => i,
            _ => self.held.len(),
        };
        let rest = self.held.split_off(cut);
        let ready = std::mem::replace(&mut self.held, rest);
        self.shield.restore(&ready)
    }

    fn may_grow(&self, tail: &str) -> bool {
        let found = &self.shield.found;
        found
            .iter()
            .any(|(p, _)| p.len() > tail.len() && p.starts_with(tail))
    }

    /// What was held back, when the stream ends.
    pub fn finish(self) -> String {
        self.shield.restore(&self.held)
    }
}

type Spot = (Range<usize>, &'static str);

fn emails(text: &str) -> Vec<Spot> {
    let local = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
    let domain = |c: char| c.is_ascii_alphanumeric() || ".-".contains(c);
    let mut out: Vec<Spot> = Vec::new();
    for (at, _) in text.match_indices('@') {
        let start = text[..at]
            .char_indices()
            .rev()
            .take_while(|(_, c)| local(*c))
            .last()
            .map_or(at, |(i, _)| i);
        let host = &text[at + 1..];
        let host = &host[..host.find(|c| !domain(c)).unwrap_or(host.len())];
        let host = host.trim_end_matches(['.', '-']);
        if start < at && host.contains('.') && out.last().is_none_or(|(r, _)| r.end <= start) {
            out.push((start..at + 1 + host.len(), "EMAIL"));
        }
    }
    out
}

/// A group of digits in a number written in groups.
struct Group<'a> {
    range: Range<usize>,
    digits: &'a str,
    /// The separator before it, if any.
    before: Option<char>,
}

fn numbers(text: &str, taken: &[Spot]) -> Vec<Spot> {
    let mut out = Vec::new();
    let free = |i: usize| !taken.iter().any(|(r, _)| r.contains(&i));
    let mut groups: Vec<Group<'_>> = Vec::new();
    let mut gap: Option<(char, usize)> = None;
    let mut i = 0;
    while let Some(c) = text[i..].chars().next() {
        if c.is_ascii_digit() && free(i) {
            let len = text[i..].bytes().take_while(u8::is_ascii_digit).count();
            // "." then a space ends a sentence or a list marker; it does not split a number.
            let near = gap.is_some_and(|(c, n)| n == 1 || n == 2 && c != '.');
            if !groups.is_empty() && !near {
                judge(text, &groups, &mut out);
                groups.clear();
            }
            groups.push(Group {
                range: i..i + len,
                digits: &text[i..i + len],
                before: gap.filter(|_| near).map(|(c, _)| c),
            });
            i += len;
            gap = None;
            continue;
        }
        if !groups.is_empty() {
            gap = match gap {
                _ if !SEPARATORS.contains(&c) => {
                    judge(text, &groups, &mut out);
                    groups.clear();
                    None
                }
                None => Some((c, 1)),
                Some((first, n)) => Some((first, n + 1)),
            };
        }
        i += c.len_utf8();
    }
    judge(text, &groups, &mut out);
    out
}

/// Finds the numbers to mask in a run of digit groups.
fn judge(text: &str, groups: &[Group<'_>], out: &mut Vec<Spot>) {
    let mut i = 0;
    let mut plain = false;
    while i < groups.len() {
        // What follows in an amount or a date is still part of it.
        plain = plain || plain_number(text, &groups[i..]);
        let plus = text[..groups[i].range.start].ends_with('+');
        let mut digits = String::new();
        let mut best: Option<(usize, &'static str)> = None;
        for (j, g) in groups.iter().enumerate().skip(i) {
            digits.push_str(g.digits);
            if digits.len() > 19 {
                break;
            }
            if let Some(label) = known(&digits, plus, &groups[i..=j]) {
                best = Some((j, label));
            }
        }
        let marker =
            groups[i].digits.len() <= 2 && groups.get(i + 1).is_some_and(|g| g.before == Some(')'));
        if best.is_none() && !plain && !marker {
            let mut n = 0;
            let fits = groups[i..].iter().take_while(|g| {
                n += g.digits.len();
                n <= 19
            });
            let count = fits.count();
            let total: usize = groups[i..i + count].iter().map(|g| g.digits.len()).sum();
            if total >= 8 {
                best = Some((i + count - 1, "STK"));
            }
        }
        match best {
            Some((j, label)) => {
                let start = groups[i].range.start - usize::from(plus);
                out.push((start..groups[j].range.end, label));
                i = j + 1;
            }
            None => i += 1,
        }
    }
}

/// What a number is when its digits say so.
fn known(digits: &str, plus: bool, groups: &[Group<'_>]) -> Option<&'static str> {
    let mobile = |d: &str| d.len() == 9 && d.starts_with(['3', '5', '7', '8', '9']);
    let landline = |d: &str| d.len() == 10 && d.starts_with('2');
    let national = digits
        .strip_prefix("0084")
        .or_else(|| digits.strip_prefix("84"))
        .or_else(|| digits.strip_prefix('0'));
    if let Some(d) = national {
        let d = d.strip_prefix('0').filter(|_| d.len() > 9).unwrap_or(d);
        if mobile(d) || landline(d) {
            return Some("SDT");
        }
    }
    if plus && (8..=15).contains(&digits.len()) {
        return Some("SDT");
    }
    if digits.len() == 12 && digits.starts_with('0') {
        return Some("CCCD");
    }
    let branch = groups.len() > 1
        && groups
            .last()
            .is_some_and(|g| g.digits.len() == 3 && g.before == Some('-'));
    if digits.len() == 10 && tax_code(digits)
        || digits.len() == 13 && branch && tax_code(&digits[..10])
    {
        return Some("MST");
    }
    None
}

/// The check digit of a Vietnamese tax code.
fn tax_code(d: &str) -> bool {
    const WEIGHTS: [u32; 9] = [31, 29, 23, 19, 17, 13, 7, 5, 3];
    let n: Vec<u32> = d.chars().filter_map(|c| c.to_digit(10)).collect();
    let sum: u32 = n.iter().zip(WEIGHTS).map(|(a, b)| a * b).sum();
    n.len() == 10 && sum > 0 && 10 - sum % 11 == n[9]
}

/// Whether a run of 8 digits or more is clearly not an account number: an amount, a date, a
/// decimal, years, or a section number.
fn plain_number(text: &str, groups: &[Group<'_>]) -> bool {
    let (Some(first), Some(last)) = (groups.first(), groups.last()) else {
        return true;
    };
    if text[..first.range.start]
        .chars()
        .next_back()
        .is_some_and(char::is_alphabetic)
    {
        return true; // part of a code such as HD20261214
    }
    let after = text[last.range.end..].trim_start().to_lowercase();
    if UNITS.iter().any(|u| after.starts_with(u)) {
        return true;
    }
    let lens: Vec<usize> = groups.iter().map(|g| g.digits.len()).collect();
    let all_by = |c: char| groups.iter().skip(1).all(|g| g.before == Some(c));
    let rest = &groups[1..];
    if rest.is_empty() {
        return false;
    }
    let year = |g: &Group<'_>| {
        g.digits.len() == 4 && (g.digits.starts_with("19") || g.digits.starts_with("20"))
    };
    let thousands = all_by('.')
        && lens[0] <= 3
        && !first.digits.starts_with('0')
        && lens[1..].iter().all(|n| *n == 3);
    let decimal = all_by('.') && lens.len() == 2 && lens[0] <= 3;
    let date =
        (all_by('.') || all_by('-')) && matches!(lens[..], [1..=2, 1..=2, 4] | [4, 1..=2, 1..=2]);
    let short = lens.iter().all(|n| *n <= 2);
    thousands || decimal || date || short || groups.iter().all(year)
}
