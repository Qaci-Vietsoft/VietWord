//! Numbers at a place in a file; None past its end.

pub fn u8_at(b: &[u8], at: usize) -> Option<u8> {
    b.get(at).copied()
}

pub fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    let s = b.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

pub fn i16_at(b: &[u8], at: usize) -> Option<i16> {
    u16_at(b, at).map(u16::cast_signed)
}

pub fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    let s = b.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// `len` bytes at `at`.
pub fn part(b: &[u8], at: usize, len: usize) -> Option<&[u8]> {
    b.get(at..at.checked_add(len)?)
}

/// A UTF-16 text of `chars` units at `at`.
pub fn utf16_at(b: &[u8], at: usize, chars: usize) -> Option<String> {
    let raw = part(b, at, chars.checked_mul(2)?)?;
    let units = raw.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c));
    Some(
        char::decode_utf16(units)
            .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect(),
    )
}
