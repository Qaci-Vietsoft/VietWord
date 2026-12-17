//! Behaviour of vs-text-vi, tied to the scenarios in openspec (vietword-add-core-authoring,
//! vietword-add-agent-ready-core).

use proptest::prelude::*;
use vs_text_vi::fold::fold_with;
use vs_text_vi::{Marks, collate, find, fold, letters, sort_key};

mod numwords;

const NFD_NGUYEN: &str = "Nguye\u{0302}\u{0303}n"; // "Nguyễn" decomposed

// "Tìm không dấu" (WRD-F1.4) and "Tìm không dấu" for agents (WRD-F14.3).
#[test]
fn search_without_diacritics_finds_accented_text_and_reports_original_ranges() {
    let doc = "Sinh viên Nguyễn Văn An và bạn nguyen van an.";
    let hits = find(doc, "nguyen van an", Marks::Drop);
    assert_eq!(hits.len(), 2);
    assert_eq!(&doc[hits[0].clone()], "Nguyễn Văn An");
    assert_eq!(&doc[hits[1].clone()], "nguyen van an");
}

// "Chữ dựng sẵn và chữ tổ hợp" (WRD-F1.4): NFC and NFD text match each other.
#[test]
fn precomposed_and_decomposed_text_match_each_other() {
    let doc = format!("Ông {NFD_NGUYEN} đến.");
    let by_nfc = find(&doc, "Nguyễn", Marks::Keep);
    assert_eq!(by_nfc.len(), 1);
    assert_eq!(
        &doc[by_nfc[0].clone()],
        NFD_NGUYEN,
        "the hit covers the marks of the last letter too"
    );
    assert_eq!(fold("Nguyễn").text(), fold(NFD_NGUYEN).text());
}

// "Phân biệt dấu" on: marks matter, case and NFC/NFD do not.
#[test]
fn keeping_marks_tells_letters_apart_but_ignores_case() {
    assert!(find("đề cương", "de cuong", Marks::Keep).is_empty());
    assert!(find("đề cương", "đề cương", Marks::Keep).len() == 1);
    assert!(find("ĐỀ CƯƠNG", "đề cương", Marks::Keep).len() == 1);
    assert!(
        find("ĐỀ CƯƠNG", "de cuong", Marks::Drop).len() == 1,
        "đ folds to d"
    );
}

#[test]
fn empty_needle_finds_nothing() {
    assert!(find("báo cáo", "", Marks::Drop).is_empty());
    assert!(
        find("báo cáo", "\u{0301}", Marks::Drop).is_empty(),
        "a lone mark folds to nothing"
    );
}

// "Sắp xếp bảng theo tiếng Việt" (WRD-F3.1): ă â đ ê ô ơ ư are letters, tones break ties.
#[test]
fn vietnamese_letters_sort_after_their_base_letter() {
    let mut words = vec![
        "đa", "ơn", "ân", "ăn", "an", "ôn", "on", "da", "ưng", "ung", "ên", "en", "dư",
    ];
    words.sort_by(|a, b| collate(a, b));
    assert_eq!(
        words,
        [
            "an", "ăn", "ân", "da", "dư", "đa", "en", "ên", "on", "ôn", "ơn", "ung", "ưng"
        ]
    );
}

#[test]
fn tones_order_ngang_huyen_hoi_nga_sac_nang() {
    let mut words = vec!["mạ", "má", "ma", "mã", "mà", "mả"];
    words.sort_by(|a, b| collate(a, b));
    assert_eq!(words, ["ma", "mà", "mả", "mã", "má", "mạ"]);
    // The letter decides before the tone does: every "a" word before every "ă" word.
    assert_eq!(collate("ạn", "ăn"), std::cmp::Ordering::Less);
}

#[test]
fn given_names_sort_as_a_vietnamese_class_list() {
    let expected = [
        "An", "Ánh", "Ân", "Bảo", "Bình", "Chi", "Cường", "Dũng", "Dương", "Đạt", "Đức", "Giang",
        "Hà", "Hải", "Hùng", "Khoa", "Lâm", "Long", "Minh", "Nam", "Ngọc", "Nhung", "Oanh", "Phúc",
        "Quang", "Sơn", "Tâm", "Thảo", "Trang", "Tuấn", "Uyên", "Vân", "Xuân", "Yến",
    ];
    let mut names = expected.to_vec();
    names.reverse();
    names.rotate_left(7);
    names.sort_by_key(|n| sort_key(n));
    assert_eq!(names, expected);
}

#[test]
fn collation_ignores_normalization_form_and_puts_lower_case_first() {
    assert_eq!(sort_key("Nguyễn"), sort_key(NFD_NGUYEN));
    assert_eq!(collate("an", "An"), std::cmp::Ordering::Less);
    assert_eq!(
        collate("An", "ăn"),
        std::cmp::Ordering::Less,
        "case only breaks ties"
    );
    assert_eq!(
        collate("2 chương", "Chương 1"),
        std::cmp::Ordering::Less,
        "digits before letters"
    );
}

// Font coverage (WRD-F1.1 "Phông không đủ dấu tiếng Việt", PLT-NFR-VI-05).
#[test]
fn there_are_134_distinct_precomposed_vietnamese_letters_with_diacritics() {
    let all = letters::letters();
    let mut unique = all.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 134);
    assert_eq!(all.len(), 134);
    assert!(
        all.iter()
            .all(|c| fold(&c.to_string()).text() != c.to_string()),
        "each has a diacritic"
    );
    let basic_latin_font = letters::missing(|c| c.is_ascii());
    assert_eq!(basic_latin_font.len(), 134);
}

fn vietnamese_text() -> impl Strategy<Value = String> {
    // Letters, NFD marks, spaces and punctuation, mixed freely (marks may even come first).
    let pieces = prop::sample::select(vec![
        "a", "ă", "â", "đ", "Đ", "ê", "ô", "ơ", "ư", "Ư", "n", "g", "h", "y", " ", ".", "1",
        "\u{0301}", "\u{0302}", "\u{0303}", "\u{0323}", "\u{031B}", "ễ", "Ỹ", "ạ", "ò",
    ]);
    prop::collection::vec(pieces, 0..40).prop_map(|v| v.concat())
}

proptest! {
    // The offset map (design D1 of vietword-add-core-authoring): every hit maps to a slice of
    // the original on character boundaries, that slice folds to the needle, and hits don't
    // overlap.
    #[test]
    fn hits_map_back_to_slices_that_fold_to_the_needle(
        text in vietnamese_text(),
        needle in vietnamese_text(),
        keep in any::<bool>(),
    ) {
        let marks = if keep { Marks::Keep } else { Marks::Drop };
        let folded_needle = fold_with(&needle, marks).text().to_string();
        let hits = find(&text, &needle, marks);
        for pair in hits.windows(2) {
            prop_assert!(pair[0].end <= pair[1].start);
        }
        for hit in hits {
            prop_assert!(text.is_char_boundary(hit.start) && text.is_char_boundary(hit.end));
            prop_assert!(fold_with(&text[hit], marks).text().contains(&folded_needle));
        }
    }

    // Any piece of the text cut at cluster boundaries is found again.
    #[test]
    fn a_piece_of_the_text_is_found_in_it(text in vietnamese_text(), a in 0usize..40, b in 0usize..40) {
        let bounds: Vec<usize> = fold(&text).text().char_indices().map(|(i, _)| i).chain([fold(&text).text().len()]).collect();
        let (a, b) = (bounds[a % bounds.len()], bounds[b % bounds.len()]);
        let (a, b) = (a.min(b), a.max(b));
        let folded = fold(&text);
        prop_assume!(a < b);
        let source = folded.to_source(a..b).expect("char boundaries");
        let piece = &text[source];
        prop_assert!(!find(&text, piece, Marks::Drop).is_empty());
    }

    #[test]
    fn collation_is_a_total_order(a in vietnamese_text(), b in vietnamese_text()) {
        prop_assert_eq!(collate(&a, &b), collate(&b, &a).reverse());
    }
}
