//! Integration tests for `vw-layout`: page numbers without a window, for the agent's outline and
//! check (`vietword-add-agent-ready-core`, WRD-F14.2 and WRD-F14.5, design D6).

use vw_doc::{Align, Document, ParaProps};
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

// ---- WRD-F12.6 Trợ lý định dạng tài liệu theo chủ đề

/// The system's font folder on Windows.
fn windows_fonts() -> std::path::PathBuf {
    std::env::var_os("WINDIR")
        .map_or_else(|| r"C:\Windows".into(), std::path::PathBuf::from)
        .join("Fonts")
}

// WRD-F12.6, Scenario: Định dạng theo chủ đề Giáng sinh: the title and headings show in the
// headings' font, body text in the body's, and a run's own font stays its own.
#[test]
fn the_title_and_headings_show_in_their_own_font() {
    use vw_doc::{Base, TextFormat};
    use vw_layout::style::effective_format_in;
    let base = Base {
        font: Some("Cambria".into()),
        heading_font: Some("Palatino Linotype".into()),
        ..Base::default()
    };
    let plain = TextFormat::default();
    let font = |style: Option<&str>| effective_format_in(&base, style, &plain).font;
    for heading in ["Title", "Heading1", "Heading2", "Subtitle"] {
        assert_eq!(font(Some(heading)), "Palatino Linotype", "{heading}");
    }
    assert_eq!(font(None), "Cambria");
    assert_eq!(font(Some("Normal")), "Cambria");
    let own = TextFormat {
        font: Some("Arial".into()),
        ..TextFormat::default()
    };
    assert_eq!(
        effective_format_in(&base, Some("Heading1"), &own).font,
        "Arial"
    );
}

// WRD-F12.6, Scenario: Emoji hiện đúng hình ("ký tự đó được vẽ bằng phông emoji, không thành ô
// vuông"): with the system's emoji font, every document font and the interface font draw them.
#[test]
fn emoji_are_drawn_with_the_systems_emoji_font() {
    use epaint::FontId;
    use epaint::text::{Fonts as Text, TextOptions};
    let emoji_font = [
        windows_fonts().join("seguiemj.ttf"),
        "/System/Library/Fonts/Apple Color Emoji.ttc".into(),
        "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf".into(),
    ]
    .iter()
    .any(|f| f.exists());
    if !emoji_font {
        return; // the scenario is about a computer that has one
    }
    let (defs, fonts) = vw_layout::fonts::definitions();
    let mut text = Text::new(TextOptions::default(), defs);
    let mut families = vec![FontId::proportional(13.0)];
    for name in fonts.names() {
        for (bold, italic) in [(false, false), (true, false), (false, true)] {
            families.push(FontId::new(13.0, fonts.face(name, bold, italic).family));
        }
    }
    for id in families {
        assert!(text.has_glyphs(&id, "🎄❄🎁⭐🌸"), "{id:?}");
    }
}

// WRD-F12.6, Scenario: Định dạng theo chủ đề Giáng sinh: the fonts a theme can pick that have
// every Vietnamese letter are on the page when the system has them.
#[test]
fn more_fonts_with_vietnamese_letters_can_be_used() {
    let (_, fonts) = vw_layout::fonts::definitions();
    for (name, file) in [
        ("Palatino Linotype", "pala.ttf"),
        ("Constantia", "constan.ttf"),
        ("Candara", "Candara.ttf"),
        ("Corbel", "corbel.ttf"),
    ] {
        if windows_fonts().join(file).exists() {
            assert!(fonts.has(name), "{name}");
            assert!(fonts.names().iter().any(|n| n == name), "{name}");
        }
    }
}

// WRD-F10.3, Scenario: Giữ nguyên bố cục: a report in Times New Roman has its own letters, bold
// and italic too, on each system: Windows, macOS, and Linux with a font of the same widths.
#[test]
fn reports_have_their_times_new_roman_on_every_system() {
    let there = [
        windows_fonts().join("times.ttf"),
        "/System/Library/Fonts/Supplemental/Times New Roman.ttf".into(),
        "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf".into(),
    ]
    .iter()
    .any(|f| f.exists());
    if !there {
        return; // the scenario is about a computer that has one
    }
    let (_, fonts) = vw_layout::fonts::definitions();
    for name in ["Times New Roman", "Arial"] {
        assert!(fonts.has(name), "{name}");
        let mut faces: Vec<_> = [(false, false), (true, false), (false, true), (true, true)]
            .map(|(bold, italic)| fonts.face(name, bold, italic))
            .map(|f| (format!("{:?}", f.family), f.fake_italic))
            .into();
        assert!(faces.iter().all(|(_, slanted)| !slanted), "{faces:?}");
        faces.dedup();
        assert_eq!(faces.len(), 4, "{faces:?}");
    }
}

/// Justified body text with an indented first line, as Decree 30 documents have (WRD-F1.2,
/// "Đoạn văn báo cáo theo mẫu"): the indent shows, and every full line ends at the margin.
#[test]
fn a_justified_paragraph_keeps_its_first_line_indent_and_ends_at_the_margin() {
    let text = "Thư viện số giúp sinh viên tra cứu tài liệu ở mọi nơi, đặt trước sách và nhận \
                thông báo khi sách được trả. Kết quả khảo sát cho thấy phần lớn sinh viên dùng \
                thư viện vào kỳ thi, và mong được mượn sách từ xa trong cả học kỳ.";
    let mut doc = Document::with_seed(3);
    let id = doc.push_paragraph(text, None);
    let props = ParaProps {
        align: Align::Justify,
        first_line_pt: Some(28.35),
        ..Default::default()
    };
    doc.set_props(id, props).expect("set");
    // Part of the first line has a format of its own.
    let part = text.find("tra cứu").expect("there");
    doc.format_text(id, part, part + "tra cứu".len(), |f| {
        f.underline = Some(true)
    })
    .expect("underlined");
    let layout = Paginator::new().layout(&doc);
    let rows = &layout.paras[0].galley.rows;
    assert!(rows.len() > 2);
    let width = layout.geo.content_w();
    for (n, row) in rows.iter().enumerate() {
        let start = row.pos.x + row.glyphs[0].pos.x;
        let indent = if n == 0 {
            28.35 * vw_layout::page::PX_PER_PT
        } else {
            0.0
        };
        assert!((start - indent).abs() <= 1.0, "line {n} starts at {start}");
        let seen = row.glyphs.iter().rev().find(|g| !g.chr.is_whitespace());
        let end = seen.map_or(0.0, |g| row.pos.x + g.pos.x + g.advance_width);
        if n + 1 < rows.len() {
            assert!(
                (end - width).abs() <= 1.5,
                "line {n} ends at {end} of {width}"
            );
        }
        // What is painted is where the letters are.
        let ink = row.visuals.mesh_bounds.translate(row.pos.to_vec2());
        assert!(
            (ink.min.x - start).abs() < 4.0 && (ink.max.x - end).abs() < 4.0,
            "{ink:?}"
        );
        // In order, none over another.
        for pair in row.glyphs.windows(2) {
            assert!(pair[1].pos.x + 1.0 >= pair[0].pos.x + pair[0].advance_width);
        }
    }
}
