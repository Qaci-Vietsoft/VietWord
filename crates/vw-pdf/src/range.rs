//! Which pages to write or print, as people type it: "1-5, 8, 11-13" (WRD-F10.7).

/// The pages (from 0) of `text` in a document of `count` pages, each once, in reading order;
/// empty for all of them. The error says in Vietnamese what is wrong.
pub fn page_range(text: &str, count: usize) -> Result<Vec<usize>, String> {
    if text.trim().is_empty() {
        return Ok((0..count).collect());
    }
    let wrong = |part: &str, why: &str| {
        Err(format!(
            "Khoảng trang không hợp lệ: “{part}” {why}. Ví dụ: 1-5, 8, 11-13."
        ))
    };
    let mut on = vec![false; count];
    for part in text.split([',', ';']).map(str::trim) {
        if part.is_empty() {
            continue;
        }
        // An en dash is what Vietnamese typing often makes of a hyphen.
        let mut ends = part.split(['-', '–']).map(|n| n.trim().parse::<usize>());
        let (a, b) = match (ends.next(), ends.next(), ends.next()) {
            (Some(Ok(a)), None, _) => (a, a),
            (Some(Ok(a)), Some(Ok(b)), None) => (a, b),
            _ => return wrong(part, "không phải số trang"),
        };
        if a > b {
            return wrong(part, "có trang đầu lớn hơn trang cuối");
        }
        if a == 0 || b > count {
            return wrong(part, &format!("nằm ngoài tài liệu ({count} trang)"));
        }
        on[a - 1..b].fill(true);
    }
    let pages: Vec<usize> = (0..count).filter(|k| on[*k]).collect();
    if pages.is_empty() {
        return wrong(text.trim(), "không có trang nào");
    }
    Ok(pages)
}
