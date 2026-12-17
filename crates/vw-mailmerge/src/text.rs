//! Text lists: encodings and comma-, semicolon- or tab-separated values.

use unicode_normalization::UnicodeNormalization as _;

use crate::{Encoding, List, ListError};

/// Windows-1258 bytes 0x80–0xFF as Unicode; 0 where the code page has no character. Tones are
/// combining marks (0xCC grave, 0xD2 hook, 0xDE tilde, 0xEC acute, 0xF2 dot below), so text is
/// made precomposed after decoding.
const CP1258_HIGH: [u16; 128] = [
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, // 0x80
    0x02C6, 0x2030, 0, 0x2039, 0x0152, 0, 0, 0, // 0x88
    0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, // 0x90
    0x02DC, 0x2122, 0, 0x203A, 0x0153, 0, 0, 0x0178, // 0x98
    0x00A0, 0x00A1, 0x00A2, 0x00A3, 0x00A4, 0x00A5, 0x00A6, 0x00A7, // 0xA0
    0x00A8, 0x00A9, 0x00AA, 0x00AB, 0x00AC, 0x00AD, 0x00AE, 0x00AF, // 0xA8
    0x00B0, 0x00B1, 0x00B2, 0x00B3, 0x00B4, 0x00B5, 0x00B6, 0x00B7, // 0xB0
    0x00B8, 0x00B9, 0x00BA, 0x00BB, 0x00BC, 0x00BD, 0x00BE, 0x00BF, // 0xB8
    0x00C0, 0x00C1, 0x00C2, 0x0102, 0x00C4, 0x00C5, 0x00C6, 0x00C7, // 0xC0
    0x00C8, 0x00C9, 0x00CA, 0x00CB, 0x0300, 0x00CD, 0x00CE, 0x00CF, // 0xC8
    0x0110, 0x00D1, 0x0309, 0x00D3, 0x00D4, 0x01A0, 0x00D6, 0x00D7, // 0xD0
    0x00D8, 0x00D9, 0x00DA, 0x00DB, 0x00DC, 0x01AF, 0x0303, 0x00DF, // 0xD8
    0x00E0, 0x00E1, 0x00E2, 0x0103, 0x00E4, 0x00E5, 0x00E6, 0x00E7, // 0xE0
    0x00E8, 0x00E9, 0x00EA, 0x00EB, 0x0301, 0x00ED, 0x00EE, 0x00EF, // 0xE8
    0x0111, 0x00F1, 0x0323, 0x00F3, 0x00F4, 0x01A1, 0x00F6, 0x00F7, // 0xF0
    0x00F8, 0x00F9, 0x00FA, 0x00FB, 0x00FC, 0x01B0, 0x20AB, 0x00FF, // 0xF8
];

fn decode_1258(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| match b {
            0..=0x7F => char::from(b),
            _ => {
                let u = CP1258_HIGH[usize::from(b - 0x80)];
                char::from_u32(u32::from(u))
                    .filter(|_| u != 0)
                    .unwrap_or('\u{FFFD}')
            }
        })
        .collect()
}

fn decode_utf16(bytes: &[u8], little: bool) -> String {
    let units = bytes.as_chunks::<2>().0.iter().map(|&p| {
        if little {
            u16::from_le_bytes(p)
        } else {
            u16::from_be_bytes(p)
        }
    });
    char::decode_utf16(units)
        .map(|c| c.unwrap_or('\u{FFFD}'))
        .collect()
}

/// The text of `bytes` and the encoding it was read in.
fn decode(bytes: &[u8], encoding: Option<Encoding>) -> (String, Encoding) {
    let boms: [(&[u8], Encoding); 3] = [
        (b"\xEF\xBB\xBF", Encoding::Utf8),
        (b"\xFF\xFE", Encoding::Utf16Le),
        (b"\xFE\xFF", Encoding::Utf16Be),
    ];
    let (bytes, encoding) = match boms.iter().find(|(bom, _)| bytes.starts_with(bom)) {
        Some((bom, found)) if encoding.is_none_or(|e| e == *found) => (&bytes[bom.len()..], *found),
        _ => {
            let guess = if std::str::from_utf8(bytes).is_ok() {
                Encoding::Utf8
            } else {
                Encoding::Windows1258
            };
            (bytes, encoding.unwrap_or(guess))
        }
    };
    let text = match encoding {
        Encoding::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
        Encoding::Utf16Le => decode_utf16(bytes, true),
        Encoding::Utf16Be => decode_utf16(bytes, false),
        Encoding::Windows1258 => decode_1258(bytes),
    };
    (text, encoding)
}

/// The separator the first line uses most, outside quotes: comma, semicolon or tab.
fn separator(text: &str) -> char {
    let mut counts = [(',', 0usize), (';', 0), ('\t', 0)];
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '\n' | '\r' if !quoted => break,
            _ if !quoted => {
                if let Some(n) = counts.iter_mut().find(|(s, _)| *s == c) {
                    n.1 += 1;
                }
            }
            _ => {}
        }
    }
    counts
        .iter()
        .max_by_key(|(_, n)| *n)
        .filter(|(_, n)| *n > 0)
        .map_or(',', |(s, _)| *s)
}

/// Rows of values: quotes may hold separators, doubled quotes and line breaks.
fn rows(text: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut value = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted => {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    value.push('"');
                } else {
                    quoted = false;
                }
            }
            '"' if value.is_empty() => quoted = true,
            _ if quoted => value.push(c),
            '\r' | '\n' => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut value));
                rows.push(std::mem::take(&mut row));
            }
            _ if c == sep => row.push(std::mem::take(&mut value)),
            _ => value.push(c),
        }
    }
    if !value.is_empty() || !row.is_empty() {
        row.push(value);
        rows.push(row);
    }
    rows
}

/// Makes a list of rows whose first names the columns: blank rows go, values become
/// precomposed (NFC), and each row gets one value per column.
pub(crate) fn table(rows: Vec<Vec<String>>, encoding: Option<Encoding>) -> Result<List, ListError> {
    let mut rows = rows
        .into_iter()
        .map(|r| r.into_iter().map(|v| v.nfc().collect::<String>()))
        .map(Iterator::collect::<Vec<String>>)
        .filter(|r| r.iter().any(|v| !v.trim().is_empty()));
    let mut columns: Vec<String> = rows
        .next()
        .ok_or(ListError::Empty)?
        .into_iter()
        .map(|c| c.trim().to_owned())
        .collect();
    while columns.last().is_some_and(String::is_empty) {
        columns.pop();
    }
    if columns.is_empty() {
        return Err(ListError::Empty);
    }
    let rows = rows
        .map(|mut r| {
            r.resize(columns.len(), String::new());
            r
        })
        .collect();
    Ok(List {
        columns,
        rows,
        encoding,
    })
}

pub(crate) fn read_csv(bytes: &[u8], encoding: Option<Encoding>) -> Result<List, ListError> {
    let (text, encoding) = decode(bytes, encoding);
    table(rows(&text, separator(&text)), Some(encoding))
}
