//! Numbers in Vietnamese words for mail merge: `vietword-add-files-templates-mailmerge`,
//! requirement "Trường đọc số thành chữ trong trộn thư" (WRD-F8.2).

use proptest::prelude::*;
use vs_text_vi::{Region, money_words, number_words, parse_amount};

// WRD-F8.2 "Giấy báo học phí": the amount of the scenario, as an accountant writes it.
#[test]
fn a_tuition_amount_reads_as_an_accountant_writes_it() {
    assert_eq!(
        money_words(12_500_000, Region::North),
        "Mười hai triệu năm trăm nghìn đồng"
    );
}

// WRD-F8.2 "Cách đọc miền Nam".
#[test]
fn the_south_says_le_and_ngan() {
    assert_eq!(
        money_words(105_000, Region::South),
        "Một trăm lẻ năm ngàn đồng"
    );
    assert_eq!(
        number_words(105_000, Region::North),
        "một trăm linh năm nghìn"
    );
}

// WRD-F8.2: the rules a reader of Vietnamese numbers follows (mốt, tư, lăm, mười, linh,
// không trăm), checked on the numbers where each one shows.
#[test]
fn each_reading_rule_shows_where_it_should() {
    let cases = [
        (0, "không"),
        (5, "năm"),
        (10, "mười"),
        (11, "mười một"),
        (14, "mười bốn"),
        (15, "mười lăm"),
        (20, "hai mươi"),
        (21, "hai mươi mốt"),
        (24, "hai mươi tư"),
        (25, "hai mươi lăm"),
        (41, "bốn mươi mốt"),
        (100, "một trăm"),
        (101, "một trăm linh một"),
        (110, "một trăm mười"),
        (115, "một trăm mười lăm"),
        (1_000, "một nghìn"),
        (1_005, "một nghìn không trăm linh năm"),
        (1_050, "một nghìn không trăm năm mươi"),
        (3_000_014, "ba triệu không trăm mười bốn"),
        (1_000_000, "một triệu"),
        (2_000_000_000, "hai tỷ"),
        (1_000_000_000_000, "một nghìn tỷ"),
        (1_000_000_005, "một tỷ không trăm linh năm"),
    ];
    for (n, words) in cases {
        assert_eq!(number_words(n, Region::North), words, "{n}");
    }
}

// WRD-F8.2: amounts as a list holds them.
#[test]
fn amounts_are_read_the_ways_lists_write_them() {
    for s in [
        "12500000",
        "12.500.000",
        "12,500,000",
        " 12 500 000 ",
        "12500000.0",
        "1.25E7",
    ] {
        assert_eq!(parse_amount(s), Some(12_500_000), "{s:?}");
    }
    for s in ["", "   ", "mười", "-5", "12.5", "12,5"] {
        assert_eq!(parse_amount(s), None, "{s:?}");
    }
}

proptest! {
    // WRD-F8.2 "Cách đọc miền Nam": the South reads the same words but for linh and nghìn.
    #[test]
    fn the_south_differs_from_the_north_only_in_linh_and_nghin(n in 0u64..10_000_000_000_000) {
        let north = number_words(n, Region::North);
        let south = number_words(n, Region::South);
        prop_assert_eq!(north.replace("linh", "lẻ").replace("nghìn", "ngàn"), south);
    }

    // WRD-F8.2: a reading is words with one space between them, and the amount puts a capital
    // on it and "đồng" after it.
    #[test]
    fn a_reading_is_clean_words_and_an_amount_wraps_it(n in 0u64..10_000_000_000_000) {
        let words = number_words(n, Region::North);
        prop_assert!(!words.is_empty());
        prop_assert!(!words.contains("  ") && words.trim() == words);
        let money = money_words(n, Region::North);
        prop_assert!(money.ends_with(" đồng"));
        prop_assert_eq!(money.to_lowercase(), format!("{words} đồng"));
        prop_assert!(money.chars().next().is_some_and(char::is_uppercase));
    }

    // WRD-F8.2: an amount written plainly reads back as itself.
    #[test]
    fn a_plain_amount_reads_back(n in 0u64..10_000_000_000_000) {
        prop_assert_eq!(parse_amount(&n.to_string()), Some(n));
    }
}
