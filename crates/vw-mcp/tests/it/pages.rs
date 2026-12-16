//! Page numbers for an agent when no window is open (D6: `page_count` from `vw-layout`).

use serde_json::{Value, json};
use vw_doc::Document;
use vw_mcp::tools;

use crate::Desk;

const TEXT: &str = "Thư viện số giúp sinh viên tra cứu tài liệu ở mọi nơi, đặt trước sách và nhận thông báo khi sách được trả. Hệ thống ghi lại lượt mượn theo khoa để nhà trường lập kế hoạch mua sách cho năm học sau.";

fn long_report() -> Document {
    let mut doc = Document::with_seed(3);
    for chapter in 1..=4 {
        doc.push_paragraph(
            &format!("Chương {chapter}. Thiết kế hệ thống"),
            Some("Heading1"),
        );
        for _ in 0..14 {
            doc.push_paragraph(TEXT, None);
        }
    }
    doc
}

/// WRD-F14.5, "Tài liệu không có vấn đề", and WRD-F14.2 "trang bắt đầu": with no window, the
/// check has the page count and the outline the page each chapter starts on.
#[test]
fn with_no_window_the_agent_still_gets_page_numbers() {
    let mut desk = Desk::new(&long_report());
    let check = desk.call(tools::CHECK, json!({})).expect("a check");
    let count = check["page_count"].as_u64().expect("a page count");
    assert!(count > 1, "{check}");
    assert!(!check["not_checked"].to_string().contains("page_count"));

    let outline = desk.call(tools::OUTLINE, json!({})).expect("an outline");
    let starts: Vec<u64> = outline["headings"]
        .as_array()
        .expect("headings")
        .iter()
        .map(|h: &Value| h["page"].as_u64().expect("a start page"))
        .collect();
    assert_eq!(starts.len(), 4);
    assert_eq!(starts[0], 1);
    assert!(starts.windows(2).all(|w| w[0] < w[1]), "{starts:?}");
    assert!(starts[3] <= count);
}
