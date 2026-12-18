//! Numbers read out in Vietnamese words, for amounts in mail merge (WRD-F8.2): "12500000" is
//! "mười hai triệu năm trăm nghìn". The North reads a zero ten as "linh" and a thousand as
//! "nghìn"; the South says "lẻ" and "ngàn".
//!
//! A number is read in groups of three digits, from the left: units, "nghìn", "triệu", then
//! "tỷ" over again for what is above a billion ("một nghìn tỷ"). A group of zeros is not read.
//! A group after the first is read in full, so 1005 is "một nghìn không trăm linh năm".

/// Which way of reading numbers: the North's (linh, nghìn) or the South's (lẻ, ngàn).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Region {
    #[default]
    North,
    South,
}

impl Region {
    fn zero_ten(self) -> &'static str {
        match self {
            Region::North => "linh",
            Region::South => "lẻ",
        }
    }

    fn thousand(self) -> &'static str {
        match self {
            Region::North => "nghìn",
            Region::South => "ngàn",
        }
    }
}

const DIGITS: [&str; 10] = [
    "không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín",
];

const BILLION: u64 = 1_000_000_000;

/// `n` in words, lower case: 105000 is "một trăm linh năm nghìn" in the North.
pub fn number_words(n: u64, region: Region) -> String {
    if n == 0 {
        return DIGITS[0].to_owned();
    }
    let mut words = Vec::new();
    read(n, region, false, &mut words);
    words.join(" ")
}

/// Reads `n` (above zero) into `words`; `full` reads a leading group of less than a hundred
/// with its "không trăm", as when it follows a larger part.
fn read(n: u64, region: Region, full: bool, words: &mut Vec<&'static str>) {
    let (above, below) = (n / BILLION, n % BILLION);
    let mut full = full;
    if above > 0 {
        read(above, region, full, words);
        words.push("tỷ");
        full = true;
    }
    let groups = [
        (below / 1_000_000, Some("triệu")),
        (below / 1_000 % 1_000, Some(region.thousand())),
        (below % 1_000, None),
    ];
    for (group, unit) in groups {
        if group == 0 {
            continue;
        }
        group_words(group, region, full, words);
        words.extend(unit);
        full = true;
    }
}

/// Reads a group of three digits (1–999).
fn group_words(group: u64, region: Region, full: bool, words: &mut Vec<&'static str>) {
    let digit = |d: u64| DIGITS[usize::try_from(d).unwrap_or(0) % 10];
    let (h, t, u) = (group / 100, group / 10 % 10, group % 10);
    if h > 0 || full {
        words.push(digit(h));
        words.push("trăm");
    }
    match t {
        0 if u > 0 && (h > 0 || full) => words.push(region.zero_ten()),
        0 => {}
        1 => words.push("mười"),
        _ => {
            words.push(digit(t));
            words.push("mươi");
        }
    }
    match u {
        0 => {}
        1 if t >= 2 => words.push("mốt"),
        4 if t >= 2 => words.push("tư"),
        5 if t >= 1 => words.push("lăm"),
        _ => words.push(digit(u)),
    }
}

/// An amount of money in words, with a capital first letter and "đồng" after it:
/// 12500000 is "Mười hai triệu năm trăm nghìn đồng".
pub fn money_words(n: u64, region: Region) -> String {
    let words = number_words(n, region);
    let mut chars = words.chars();
    let first = chars.next().map(|c| c.to_uppercase().collect::<String>());
    format!("{}{} đồng", first.unwrap_or_default(), chars.as_str())
}

/// The whole number a cell of a list holds: "12500000", "12.500.000", "12,500,000",
/// "12 500 000", or "12500000.0" and "1.25E7" as a spreadsheet writes them. None for a blank,
/// a negative number, a fraction or text.
pub fn parse_amount(s: &str) -> Option<u64> {
    let s: String = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{a0}')
        .collect();
    if s.is_empty() {
        return None;
    }
    if s.bytes().all(|b| b.is_ascii_digit()) {
        return s.parse().ok();
    }
    if let Some(n) = grouped(&s) {
        return Some(n);
    }
    let x: f64 = s.parse().ok()?;
    // Below 2^53 a float holds every whole number exactly.
    let whole = x.is_finite() && x >= 0.0 && x.fract() == 0.0 && x < 9_007_199_254_740_992.0;
    // The check above keeps the cast exact.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    whole.then_some(x as u64)
}

/// Digits in groups of three split by dots or by commas, all the same: "12.500.000".
fn grouped(s: &str) -> Option<u64> {
    let sep = s.chars().find(|c| matches!(c, '.' | ','))?;
    let mut parts = s.split(sep);
    let head = parts.next()?;
    let ok_head = (1..=3).contains(&head.len()) && head.bytes().all(|b| b.is_ascii_digit());
    let tail: Vec<&str> = parts.collect();
    let ok_tail = !tail.is_empty()
        && tail
            .iter()
            .all(|p| p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit()));
    if !(ok_head && ok_tail) {
        return None;
    }
    s.chars()
        .filter(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .ok()
}
