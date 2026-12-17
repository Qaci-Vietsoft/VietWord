//! Numbers read out in Vietnamese words, for amounts in mail merge (WRD-F8.2): "12500000" is
//! "mười hai triệu năm trăm nghìn". The North reads a zero ten as "linh" and a thousand as
//! "nghìn"; the South says "lẻ" and "ngàn".

/// Which way of reading numbers: the North's (linh, nghìn) or the South's (lẻ, ngàn).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Region {
    #[default]
    North,
    South,
}

/// `n` in words, lower case: 105000 is "một trăm linh năm nghìn" in the North.
pub fn number_words(n: u64, region: Region) -> String {
    let _ = (n, region);
    String::new()
}

/// An amount of money in words, with a capital first letter and "đồng" after it:
/// 12500000 is "Mười hai triệu năm trăm nghìn đồng".
pub fn money_words(n: u64, region: Region) -> String {
    let _ = (n, region);
    String::new()
}

/// The whole number a cell of a list holds: "12500000", "12.500.000", "12,500,000",
/// "12 500 000", or "12500000.0" and "1.25E7" as a spreadsheet writes them. None for a blank,
/// a negative number, a fraction or text.
pub fn parse_amount(s: &str) -> Option<u64> {
    let _ = s;
    None
}
