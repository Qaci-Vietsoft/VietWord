//! Formatting by theme: openspec/changes/vietword-add-ai-plugin, WRD-F12.6 "Trợ lý định dạng tài
//! liệu theo chủ đề".

use serde_json::json;
use vw_agent::assist::{AssistError, Scope, Task, Tone, prompt};
use vw_agent::theme::{self, FONTS, ORNAMENTS, Theme, contrast};
use vw_doc::{Align, BlockId, BorderLine, Document};
use vw_engine::{Origin, Session};

/// "Báo cáo tổng kết năm" with the marks as separate characters (NFD).
const TITLE: &str = "Ba\u{301}o ca\u{301}o to\u{302}\u{309}ng ke\u{302}\u{301}t na\u{306}m";
const WHITE: [u8; 3] = [0xFF, 0xFF, 0xFF];
const BLACK: [u8; 3] = [0, 0, 0];

const CHRISTMAS: &str = r##"Đây là bộ "Giáng sinh ấm áp" 🎄: đỏ và xanh lá trên nền kem.
```dinh-dang
{
  "name": "Giáng sinh ấm áp",
  "body_font": "Cambria",
  "heading_font": "Palatino Linotype",
  "body_size": 13,
  "heading_color": "#B71C1C",
  "title_color": "#1B5E20",
  "page_color": "#FFF8E7",
  "border": {"style": "double", "color": "#1B5E20", "width": 1.5, "shadow": false},
  "ornament": "❄️"
}
```"##;

const STARS: &str = r##"```dinh-dang
{"name": "Đêm sao", "heading_color": "#1A237E", "page_color": null, "border": "none", "ornament": "★"}
```"##;

fn assistant() -> Origin {
    Origin::Assistant {
        model: "gpt-5-mini".into(),
    }
}

/// A report: its title (style Title, NFD), a heading and a paragraph of body text.
fn report() -> (Session, BlockId) {
    let mut doc = Document::with_seed(31);
    let title = doc.push_paragraph(TITLE, Some("Title"));
    doc.push_paragraph("Mở đầu", Some("Heading1"));
    doc.push_paragraph(
        "Năm qua, thư viện số phục vụ hơn mười nghìn lượt mượn.",
        None,
    );
    (Session::new(doc), title)
}

fn theme_of(answer: &str) -> Theme {
    theme::read(answer)
        .expect("a theme")
        .unwrap_or_else(|e| panic!("{}", e.message_vi()))
}

fn apply(s: &mut Session, answer: &str) {
    let calls = theme::calls(s.doc(), &theme_of(answer)).expect("commands");
    s.run_batch(&calls, &assistant(), false)
        .unwrap_or_else(|e| panic!("{}", e.error.message_vi()));
}

fn title_text(s: &Session, title: BlockId) -> String {
    s.doc()
        .paragraph(title)
        .expect("the title")
        .text()
        .to_owned()
}

// WRD-F12.6, Scenario: Định dạng theo chủ đề Giáng sinh ("thẻ trả lời hiện tên bộ, các màu và
// phông, không hiện chữ JSON"): the theme is read from its block, the emoji's presentation
// selector does not keep the ornament out, and what the model says stays without the block.
#[test]
fn a_theme_is_read_from_the_answer_and_its_words_kept_apart() {
    let t = theme_of(CHRISTMAS);
    assert_eq!(t.name, "Giáng sinh ấm áp");
    assert_eq!(
        (t.body_font.as_deref(), t.heading_font.as_deref()),
        (Some("Cambria"), Some("Palatino Linotype"))
    );
    assert_eq!(t.body_size, Some(13.0));
    assert_eq!(t.heading_color, Some([0xB7, 0x1C, 0x1C]));
    assert_eq!(t.page_color, Some(Some([0xFF, 0xF8, 0xE7])));
    let border = t.border.clone().flatten().expect("a border");
    assert_eq!((border.line.as_str(), border.width_pt), ("double", 1.5));
    assert_eq!(t.ornament, Some(Some('❄')));

    let words = theme::prose(CHRISTMAS);
    assert!(
        words.contains("Giáng sinh ấm áp") && words.contains('🎄'),
        "{words}"
    );
    assert!(!words.contains('{') && !words.contains("```"), "{words}");

    assert_eq!(theme::read("Chào bạn, mình giúp được gì?"), None);
}

// WRD-F12.6, Scenario: Định dạng theo chủ đề Giáng sinh ("phông thân bài, phông và màu đề mục,
// màu trang và viền trang đổi theo bộ đó, dòng tiêu đề có hoa văn hai bên và căn giữa; một lần
// Hoàn tác đưa tài liệu về như trước").
#[test]
fn a_theme_goes_in_as_one_undo_step_with_ornaments_around_the_title() {
    let (mut s, title) = report();
    let before = s.doc().clone();
    apply(&mut s, CHRISTMAS);

    let settings = s.doc().settings();
    assert_eq!(settings.base.font.as_deref(), Some("Cambria"));
    assert_eq!(
        settings.base.heading_font.as_deref(),
        Some("Palatino Linotype")
    );
    assert_eq!(settings.base.size_pt, Some(13.0));
    assert_eq!(settings.base.heading_color, Some([0xB7, 0x1C, 0x1C]));
    assert_eq!(settings.design.page_color, Some([0xFF, 0xF8, 0xE7]));
    let b = settings.design.border.expect("a border");
    assert_eq!((b.line, b.color), (BorderLine::Double, [0x1B, 0x5E, 0x20]));

    assert_eq!(title_text(&s, title), format!("❄ {TITLE} ❄"));
    let p = s.doc().paragraph(title).expect("the title");
    assert_eq!(p.props().align, Align::Center);
    assert!(
        p.spans()
            .iter()
            .all(|(_, f)| f.color == Some([0x1B, 0x5E, 0x20])),
        "the title in the title colour"
    );
    let body = s.doc().paragraphs().nth(2).expect("body text");
    assert_eq!(
        body.text(),
        before.paragraphs().nth(2).expect("body").text()
    );

    assert!(s.undo());
    assert_eq!(s.doc().settings(), before.settings());
    assert_eq!(title_text(&s, title), TITLE);
}

// WRD-F12.6, Scenario: Chỉ thêm viền ("phông, màu đề mục và màu trang giữ nguyên").
#[test]
fn a_border_alone_changes_only_the_border() {
    let (mut s, title) = report();
    let mine = json!({"font": "Arial", "heading_color": "#2F5496", "page_color": "#F2F2F2"});
    s.run("design.set", &mine, &Origin::User)
        .expect("my design");
    let before = s.doc().settings().clone();
    apply(
        &mut s,
        r##"```dinh-dang
{"name": "Viền thanh lịch", "border": {"style": "single", "color": "#1F3864", "width": 1}}
```"##,
    );
    let after = s.doc().settings();
    assert_eq!(after.base, before.base);
    assert_eq!(after.design.page_color, before.design.page_color);
    let b = after.design.border.expect("a border");
    assert_eq!((b.line, b.width_pt), (BorderLine::Single, 1.0));
    assert_eq!(title_text(&s, title), TITLE, "the title as it was");
}

// WRD-F12.6, Scenario: Thử kiểu khác thay bộ trước ("tiêu đề có ★ hai bên và không còn ❄, chữ của
// tiêu đề giữ nguyên"); the same theme twice changes nothing more.
#[test]
fn another_theme_replaces_the_ornaments_of_the_one_before() {
    let (mut s, title) = report();
    apply(&mut s, CHRISTMAS);
    apply(&mut s, CHRISTMAS);
    assert_eq!(title_text(&s, title), format!("❄ {TITLE} ❄"));

    apply(&mut s, STARS);
    assert_eq!(title_text(&s, title), format!("★ {TITLE} ★"));
    let d = &s.doc().settings().design;
    assert_eq!((d.page_color, d.border), (None, None));
    let p = s.doc().paragraph(title).expect("the title");
    assert!(
        p.spans().iter().all(|(_, f)| f.color.is_none()),
        "the title takes the headings' colour again"
    );
}

// WRD-F12.6: without a Title, a first line that is a Heading 1 is the title.
#[test]
fn a_first_heading_is_the_title_when_there_is_none() {
    let mut doc = Document::with_seed(32);
    let first = doc.push_paragraph("Kế hoạch năm học", Some("Heading1"));
    doc.push_paragraph("Nội dung", None);
    let mut s = Session::new(doc);
    apply(&mut s, CHRISTMAS);
    assert_eq!(title_text(&s, first), "❄ Kế hoạch năm học ❄");
}

// WRD-F12.6, Scenario: Màu khó đọc được sửa ("màu trang được làm sáng và màu đề mục được làm đậm
// tới khi tương phản với nền từ 4,5:1; phông không có trong danh sách được thay bằng phông mặc
// định, hoa văn không nằm trong danh sách bị bỏ").
#[test]
fn colours_hard_to_read_are_fixed_and_unknown_fonts_and_ornaments_left_out() {
    let (s, _) = report();
    let purple = [0x4A, 0x14, 0x8C];
    let t = theme_of(
        r##"```dinh-dang
{"name": "Thử", "body_font": "Comic Sans MS", "heading_font": "papyrus", "heading_color": "#FFF59D",
 "title_color": "#FFFFFF", "page_color": "#4A148C", "ornament": "🐱",
 "border": {"style": "zigzag", "color": "#FAFAFA", "width": 40}}
```"##,
    );
    assert_eq!(t.body_font.as_deref(), Some("Times New Roman"));
    assert_eq!(t.heading_font.as_deref(), Some("Times New Roman"));
    assert_eq!(t.ornament, Some(None));

    let f = t.fitted(s.doc());
    let page = f.page_color.flatten().expect("a page colour");
    assert!(contrast(page, WHITE) < contrast(purple, WHITE), "lighter");
    assert!(
        contrast(BLACK, page) >= 12.0,
        "body text stays easy to read"
    );
    let heading = f.heading_color.expect("a heading colour");
    assert!(contrast(heading, page) >= 4.5, "{heading:?} on {page:?}");
    let title = f.title_color.expect("a title colour");
    assert!(contrast(title, page) >= 4.5, "{title:?} on {page:?}");
    let border = f.border.flatten().expect("a border");
    assert!(contrast(border.color, page) >= 3.0, "the border shows");
    assert!(border.width_pt <= 6.0);
    assert!(theme::calls(s.doc(), &t).is_ok(), "goes in as fitted");

    // Fonts are known whatever their case; the ornament list is what can be drawn.
    let t = theme_of("```dinh-dang\n{\"heading_font\": \"palatino linotype\"}\n```");
    assert_eq!(t.heading_font.as_deref(), Some("Palatino Linotype"));
    assert!(ORNAMENTS.contains('❄') && !ORNAMENTS.contains('🐱'));
}

// WRD-F12.6, Scenario: Câu trả lời không phải bộ định dạng.
#[test]
fn a_theme_block_that_cannot_be_read_says_so() {
    for broken in [
        "```dinh-dang\n{\"name\": \"Giáng sinh\", \"page_color\": \n```",
        "```dinh-dang\n{\"tieu_de\": \"không có gì để đổi\"}\n```",
    ] {
        assert_eq!(
            theme::read(broken),
            Some(Err(AssistError::NoTheme)),
            "{broken}"
        );
    }
    assert_eq!(
        AssistError::NoTheme.message_vi(),
        "Câu trả lời không đọc được thành bộ định dạng. Hãy thử lại."
    );
}

// WRD-F12.6: a request in the person's own words tells the model how to answer with a theme,
// which fonts and ornaments it can use and how the document looks now; other tasks do not.
#[test]
fn asking_the_assistant_tells_the_model_how_to_answer_with_a_theme() {
    let (mut s, _) = report();
    s.run("design.set", &json!({"font": "Arial"}), &Origin::User)
        .expect("a body font");
    let doc = s.doc();
    let p = prompt(
        doc,
        &Task::Ask,
        &Scope::None,
        "format theme giáng sinh cho tôi",
    )
    .expect("a prompt");
    assert!(p.system.contains("```dinh-dang"), "{}", p.system);
    for font in FONTS {
        assert!(p.system.contains(font), "{font}");
    }
    assert!(p.system.contains('❄'));
    assert!(p.system.contains("Arial"), "the design now");

    let selection = Scope::Document;
    let rewrite = prompt(doc, &Task::Rewrite(Tone::Concise), &selection, "").expect("a prompt");
    assert!(!rewrite.system.contains("dinh-dang"));
}
