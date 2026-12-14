//! Masking personal data before it is sent, and putting it back.

use vs_ai_client::Shield;

fn mask(text: &str) -> (String, Shield) {
    let mut shield = Shield::new([text]);
    (shield.mask(text), shield)
}

/// AI-F06, "Che số CCCD": each kind of personal data is replaced, however it is written.
#[test]
fn personal_data_is_replaced_by_its_kind() {
    for (secret, label) in [
        ("an.nguyen@truong.edu.vn", "[EMAIL_1]"),
        ("0912345679", "[SDT_1]"),
        ("0912.345.678", "[SDT_1]"),
        ("0987 654 321", "[SDT_1]"),
        ("0987-654-321", "[SDT_1]"),
        ("+84 912 345 679", "[SDT_1]"),
        ("+84 (0) 912 345 679", "[SDT_1]"),
        ("024 3869 4242", "[SDT_1]"),
        ("001203004567", "[CCCD_1]"),
        ("001 203 004 567", "[CCCD_1]"),
        ("0100109106", "[MST_1]"),
        ("0100109106-001", "[MST_1]"),
        ("19034567890123", "[STK_1]"),
        ("1903 4567 8901 23", "[STK_1]"),
    ] {
        let text = format!("Liên hệ {secret}, gặp chị Hằng.");
        let (masked, shield) = mask(&text);
        assert_eq!(
            masked,
            format!("Liên hệ {label}, gặp chị Hằng."),
            "{secret}"
        );
        assert_eq!(shield.restore(&masked), text);
    }
}

/// AI-F06: a number after a list marker is still a number.
#[test]
fn numbered_lists_are_masked() {
    let (masked, _) = mask("1. 19034567890123\n2. 0912345678\n3) 001203004567");
    assert_eq!(masked, "1. [STK_1]\n2. [SDT_1]\n3) [CCCD_1]");
}

/// AI-F06: numbers that are not personal stay, or the model would work on a hollow text.
#[test]
fn ordinary_numbers_stay() {
    for text in [
        "Học phí 12.500.000 đồng một kỳ, cả khóa 100.000.000 ₫.",
        "Dân số 98.858.950 người.",
        "Ngày 14/12/2026, 14.12.2026, 2026-12-14, 14-12-2026.",
        "Giai đoạn 2020-2025 và 2019 - 2024.",
        "Mục 1.2.3.4.5.6.7.8 và Bảng 3.14.",
        "Sai số 0.12345678 so với 3.14159265.",
        "Mã số HD20261214 của đề tài.",
        "Vốn 1500000000 đồng.",
        "Lớp K65, phòng 1204, trang 12 345.",
    ] {
        assert_eq!(mask(text).0, text);
    }
}

/// AI-F06: the same value gets the same placeholder, so the model can tell people apart.
#[test]
fn one_value_has_one_placeholder() {
    let (masked, shield) = mask("Gọi 0912345678 hoặc 0987654321; nhắc lại: 0912345678.");
    assert_eq!(masked, "Gọi [SDT_1] hoặc [SDT_2]; nhắc lại: [SDT_1].");
    assert_eq!(shield.count(), 2);
}

/// AI-F06: text that already has a placeholder in it is not confused with the app's own.
#[test]
fn a_placeholder_written_by_the_author_is_kept() {
    let text = "Điền [SDT_1] vào mẫu. Số thật: 0912345678.";
    let (masked, shield) = mask(text);
    assert!(masked.contains("[SDT_1] vào mẫu") && !masked.contains("0912345678"));
    assert_eq!(shield.restore(&masked), text);
}

/// AI-F06, with text in the combining form.
#[test]
fn decomposed_vietnamese_text_is_masked_too() {
    let text = "Số điện thoại của chị Hằng: 0912345678, cảm ơn."; // NFD
    let (masked, shield) = mask(text);
    assert!(!masked.contains("0912345678"));
    assert_eq!(shield.restore(&masked), text);
}

/// AI-F06: an answer arrives in pieces, and a placeholder may be cut anywhere.
#[test]
fn a_placeholder_cut_between_pieces_is_restored() {
    let (_, shield) = mask("Số 001203004567");
    let answer = "Anh có số [CCCD_1] và ghi chú [1].";
    for cut in answer.char_indices().map(|(i, _)| i) {
        let mut stream = shield.stream();
        let mut out = stream.push(&answer[..cut]);
        assert!(!out.contains("CCCD_"), "cut at {cut}");
        out.push_str(&stream.push(&answer[cut..]));
        out.push_str(&stream.finish());
        assert_eq!(out, "Anh có số 001203004567 và ghi chú [1].");
    }
}
