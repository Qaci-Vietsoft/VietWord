//! Integration tests for `vw-layout`: page numbers without a window, for the agent's outline and
//! check (`vietword-add-agent-ready-core`, WRD-F14.2 and WRD-F14.5, design D6).

use vw_doc::{Document, ParaProps};
use vw_layout::Paginator;

/// A paragraph of Vietnamese text, the second sentence in combining marks (NFD).
const TEXT: &str = "Thư viện số giúp sinh viên tra cứu tài liệu ở mọi nơi, đặt trước sách và nhận thông báo khi sách được trả. Hệ thống ghi lại lượt mượn theo khoa để nhà trường lập kế hoạch mua sách cho năm học sau.";

fn report(paragraphs: usize) -> Document {
    let mut doc = Document::with_seed(5);
    for n in 0..paragraphs {
        if n % 6 == 0 {
            doc.push_paragraph(
                &format!("Chương {}. Phân tích yêu cầu", n / 6 + 1),
                Some("Heading1"),
            );
        } else {
            doc.push_paragraph(TEXT, None);
        }
    }
    doc
}

/// WRD-F14.5, "Tài liệu không có vấn đề": the page count comes from the layout, and grows with
/// the text.
#[test]
fn more_text_takes_more_pages() {
    let mut layout = Paginator::new();
    let short = layout.paginate(&report(3));
    let long = layout.paginate(&report(90));
    assert_eq!(short.count, 1);
    assert!(long.count > short.count, "{} pages", long.count);
    let ids: Vec<_> = report(90).paragraphs().map(|p| p.id()).collect();
    let starts: Vec<usize> = ids.iter().map(|id| long.page_of[id]).collect();
    assert!(starts.windows(2).all(|w| w[0] <= w[1]), "{starts:?}");
    assert_eq!(starts.first(), Some(&1));
    assert_eq!(starts.last(), Some(&long.count));
}

/// The page size comes from the document: the same text on smaller paper takes more pages.
#[test]
fn smaller_paper_takes_more_pages() {
    let mut layout = Paginator::new();
    let a4 = report(60);
    let mut a5 = a4.clone();
    let mut settings = a5.settings().clone();
    settings.page.width_mm = 148.0;
    settings.page.height_mm = 210.0;
    a5.set_settings(settings);
    assert!(layout.paginate(&a5).count > layout.paginate(&a4).count);
}

/// WRD-F14.2: a heading set to start a page starts the next page.
#[test]
fn a_page_break_before_starts_a_new_page() {
    let mut layout = Paginator::new();
    let mut doc = Document::with_seed(8);
    let first = doc.push_paragraph("Lời cảm ơn", Some("Heading1"));
    let second = doc.push_paragraph("Chương 1. Giới thiệu đề tài", Some("Heading1"));
    let props = ParaProps {
        page_break_before: true,
        ..doc.paragraph(second).expect("there").props().clone()
    };
    doc.set_props(second, props).expect("set");
    let pages = layout.paginate(&doc);
    assert_eq!(pages.count, 2);
    assert_eq!(pages.page_of[&first] + 1, pages.page_of[&second]);
}
