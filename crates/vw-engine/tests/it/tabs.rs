//! Commands behind the Insert, Layout, References and Review tabs, from
//! openspec/changes/vietword-add-core-authoring (WRD-F2.2 Mục lục, WRD-F2.3 Chú thích hình,
//! WRD-F3.1 Bảng, WRD-F3.2 Hình ảnh, WRD-F4.1 Khổ giấy và lề, WRD-F4.2 Ngắt trang, WRD-F4.3 Đầu
//! trang và chân trang), vietword-add-page-design-fields (WRD-F7.5 Liên kết),
//! vietword-add-collab-versioning (WRD-F6.1 Theo dõi thay đổi, WRD-F6.2 Bình luận) and
//! openspec/specs/vietword (WRD-F7.1 Chú thích cuối trang).

use serde_json::{Value, json};
use vw_doc::{Block, BlockId, BorderLine, BorderPages, Document, NumberPlace, RevisionKind};
use vw_engine::{Origin, Session, encode_base64};

fn agent() -> Origin {
    Origin::Agent {
        name: "Claude Desktop".into(),
        session: 1,
    }
}

fn doc_of(texts: &[(&str, Option<&str>)]) -> (Session, Vec<BlockId>) {
    let mut doc = Document::with_seed(21);
    let ids = texts
        .iter()
        .map(|(t, st)| doc.push_paragraph(t, *st))
        .collect();
    (Session::new(doc), ids)
}

fn r(s: &Session, id: BlockId) -> String {
    s.doc().reference(id).expect("known")
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.run(command, &params, &Origin::User)
        .unwrap_or_else(|e| panic!("{command}: {}", e.message_vi()))
}

fn texts(s: &Session) -> Vec<String> {
    s.doc().paragraphs().map(|p| p.text().to_owned()).collect()
}

// ---- WRD-F4.1 Khổ giấy, hướng giấy và lề

#[test]
fn page_setup_changes_paper_and_margins_as_one_undo_step() {
    let (mut s, _) = doc_of(&[("Báo cáo", None)]);
    run(
        &mut s,
        "page.setup",
        json!({"size": "A4", "orientation": "landscape", "top": 15, "left": 25}),
    );
    let p = &s.doc().settings().page;
    assert_eq!((p.width_mm, p.height_mm), (297.0, 210.0));
    assert_eq!((p.top_mm, p.left_mm, p.right_mm), (15.0, 25.0, 20.0));
    assert!(s.undo());
    assert!(!s.doc().settings().page.landscape());
}

// Scenario: Lề không hợp lệ
#[test]
fn margins_wider_than_the_page_are_refused_with_the_largest_allowed() {
    let (mut s, _) = doc_of(&[("Báo cáo", None)]);
    let err = s
        .run(
            "page.setup",
            &json!({"left": 120, "right": 100}),
            &Origin::User,
        )
        .expect_err("refused");
    assert_eq!(err.code(), "invalid_params");
    let m = err.message_vi();
    assert!(m.contains("lớn hơn bề rộng trang"), "{m}");
    assert!(
        m.contains("109"),
        "the largest left margin with right 100 mm: {m}"
    );
    assert_eq!(s.doc().settings().page.left_mm, 30.0);
}

// ---- WRD-F4.3 Đầu trang và chân trang

#[test]
fn header_footer_and_page_numbers_are_one_command_the_person_runs() {
    let (mut s, _) = doc_of(&[("Báo cáo", None)]);
    run(
        &mut s,
        "page.header_footer",
        json!({"header": "Trường Đại học FPT", "numbers": "header", "number_align": "center"}),
    );
    let st = s.doc().settings();
    assert_eq!(st.header, "Trường Đại học FPT");
    assert_eq!(st.numbers, NumberPlace::Header);
    assert!(
        !st.number_first_page,
        "Decree 30: no number on page 1 unless asked"
    );
    let err = s
        .run("page.header_footer", &json!({"footer": "x"}), &agent())
        .expect_err("not trackable");
    assert_eq!(err.code(), "unsupported");
}

// ---- WRD-F4.4 Thiết kế trang: theme, watermark, màu và viền trang

// WRD-F4.4, Scenario: Watermark "BẢN NHÁP": the watermark belongs to the whole document, typed
// with composed letters it is kept whole (NFC) so it shows with its marks; page colour, border
// and the theme (body font, size, heading colour) come from the same command, each one undo step.
#[test]
fn the_design_sets_a_watermark_page_colour_border_and_theme_each_as_one_undo_step() {
    let (mut s, _) = doc_of(&[("Báo cáo thực tập", Some("Heading1")), ("Nội dung", None)]);
    let draft: String = unicode_normalization::UnicodeNormalization::nfd("BẢN NHÁP").collect();
    run(
        &mut s,
        "design.set",
        json!({"watermark": draft, "watermark_layout": "diagonal"}),
    );
    let w = s
        .doc()
        .settings()
        .design
        .watermark
        .clone()
        .expect("a watermark");
    assert_eq!(w.text, "BẢN NHÁP");
    assert!(w.diagonal);

    run(
        &mut s,
        "design.set",
        json!({"page_color": "#FFF2CC", "border": "double", "border_color": "#1F3864", "border_width": 1.5}),
    );
    let d = &s.doc().settings().design;
    assert_eq!(d.page_color, Some([0xFF, 0xF2, 0xCC]));
    let b = d.border.expect("a border");
    assert_eq!(
        (b.line, b.color, b.width_pt),
        (BorderLine::Double, [0x1F, 0x38, 0x64], 1.5)
    );

    run(
        &mut s,
        "design.set",
        json!({"font": "Arial", "size": 12, "heading_color": "#2F5496"}),
    );
    let base = &s.doc().settings().base;
    assert_eq!(
        (base.font.as_deref(), base.size_pt, base.heading_color),
        (Some("Arial"), Some(12.0), Some([0x2F, 0x54, 0x96]))
    );

    assert!(s.undo());
    assert_eq!(s.doc().settings().base.font, None);
    assert!(s.undo());
    assert!(s.doc().settings().design.border.is_none());
    assert!(s.doc().settings().design.watermark.is_some());
    assert!(s.undo());
    assert!(s.doc().settings().design.watermark.is_none());
}

// WRD-F12.6, Scenario: Định dạng theo chủ đề Giáng sinh: the title and headings take a font of
// their own, apart from the body's; null gives them the body font again; each is one undo step.
#[test]
fn the_title_and_headings_take_a_font_of_their_own() {
    let (mut s, _) = doc_of(&[("Báo cáo thực tập", Some("Heading1")), ("Nội dung", None)]);
    run(
        &mut s,
        "design.set",
        json!({"font": "Cambria", "heading_font": "Palatino Linotype"}),
    );
    let base = s.doc().settings().base.clone();
    assert_eq!(
        (base.font.as_deref(), base.heading_font.as_deref()),
        (Some("Cambria"), Some("Palatino Linotype"))
    );
    run(&mut s, "design.set", json!({"heading_font": null}));
    let base = s.doc().settings().base.clone();
    assert_eq!(base.heading_font, None);
    assert_eq!(
        base.font.as_deref(),
        Some("Cambria"),
        "the body keeps its font"
    );
    assert!(s.undo());
    assert_eq!(
        s.doc().settings().base.heading_font.as_deref(),
        Some("Palatino Linotype")
    );
    let err = s
        .run("design.set", &json!({"heading_font": ""}), &Origin::User)
        .expect_err("an empty name is refused");
    assert_eq!(err.code(), "invalid_params");
}

// WRD-F4.4: an empty watermark, "none" border and a null colour take them away; a colour that is
// not #RRGGBB or a watermark too long for a page is refused and changes nothing; agents are
// refused, as for the page setup, because a page design cannot be a tracked change.
#[test]
fn a_design_is_cleared_with_empty_values_and_bad_ones_are_refused() {
    let (mut s, _) = doc_of(&[("Công văn", None)]);
    run(
        &mut s,
        "design.set",
        json!({"watermark": "MẬT", "page_color": "#DEEAF6", "border": "single"}),
    );
    let before = s.doc().settings().clone();
    for bad in [
        json!({"page_color": "xanh"}),
        json!({"border": "zigzag"}),
        json!({"border_width": 40}),
        json!({"watermark": "Đ".repeat(200)}),
        json!({"watermark_layout": "upside"}),
    ] {
        let err = s
            .run("design.set", &bad, &Origin::User)
            .expect_err("refused");
        assert_eq!(err.code(), "invalid_params", "{bad}");
        assert_eq!(s.doc().settings(), &before, "nothing changed by {bad}");
    }
    let err = s
        .run("design.set", &json!({"watermark": "BẢN NHÁP"}), &agent())
        .expect_err("not trackable");
    assert_eq!(err.code(), "unsupported");

    run(
        &mut s,
        "design.set",
        json!({"watermark": "", "page_color": null, "border": "none"}),
    );
    let d = &s.doc().settings().design;
    assert!(d.watermark.is_none() && d.page_color.is_none() && d.border.is_none());
}

// ---- WRD-F4.2 Ngắt trang; WRD-F1.2 khoảng cách đoạn

#[test]
fn a_page_break_and_paragraph_spacing_are_paragraph_props() {
    let (mut s, ids) = doc_of(&[("Chương 1", None), ("Chương 2", None)]);
    let t = r(&s, ids[1]);
    run(
        &mut s,
        "para.set_props",
        json!({"target": t, "page_break_before": true, "space_before": 12, "space_after": 6}),
    );
    let p = s.doc().paragraph(ids[1]).expect("known").props().clone();
    assert!(p.page_break_before);
    assert_eq!((p.space_before, p.space_after), (Some(12.0), Some(6.0)));
    let bad = s.run(
        "para.set_props",
        &json!({"target": t, "space_after": 9000}),
        &Origin::User,
    );
    assert_eq!(bad.map_err(|e| e.code()), Err("invalid_params"));
}

// ---- WRD-F7.5 Liên kết

#[test]
fn a_link_is_a_text_format_and_only_web_and_mail_addresses_are_taken() {
    let (mut s, ids) = doc_of(&[("Xem trang trường", None)]);
    let t = r(&s, ids[0]);
    let end = "Xem trang trường".len();
    run(
        &mut s,
        "text.format",
        json!({"target": t, "start": 4, "end": end, "format": {"link": "https://fpt.edu.vn"}}),
    );
    let p = s.doc().paragraph(ids[0]).expect("known");
    assert_eq!(p.format_at(end).link.as_deref(), Some("https://fpt.edu.vn"));
    let bad = s.run(
        "text.format",
        &json!({"target": t, "start": 0, "end": 3, "format": {"link": "javascript:alert(1)"}}),
        &Origin::User,
    );
    assert_eq!(bad.map_err(|e| e.code()), Err("invalid_params"));
}

// ---- WRD-F3.1 Bảng

fn the_table(s: &Session) -> &vw_doc::Table {
    s.doc()
        .blocks()
        .iter()
        .find_map(|b| match b {
            Block::Table(t) => Some(t),
            Block::Para(_) => None,
        })
        .expect("has a table")
}

#[test]
fn tables_grow_and_shrink_by_commands_on_a_cell() {
    let (mut s, ids) = doc_of(&[("Danh sách", None), ("Hết", None)]);
    let first = r(&s, ids[0]);
    let out = run(
        &mut s,
        "table.insert",
        json!({"target": first, "rows": 2, "cols": 3}),
    );
    let tref = out["changes"][0]["target"]
        .as_str()
        .expect("a reference")
        .to_owned();
    assert!(tref.starts_with("t:"), "{tref}");
    let cell = the_table(&s).rows()[0][0].paragraphs()[0].id();
    let c = r(&s, cell);
    run(
        &mut s,
        "table.insert_row",
        json!({"target": c, "below": true}),
    );
    run(
        &mut s,
        "table.insert_col",
        json!({"target": c, "right": false}),
    );
    assert_eq!(the_table(&s).rows().len(), 3);
    assert_eq!(the_table(&s).cols(), 4);
    assert_eq!(s.doc().cell_of(cell).map(|(_, r, c)| (r, c)), Some((0, 1)));
    run(&mut s, "table.delete_col", json!({"target": c}));
    // That column held the cell; carry on from one that is still there.
    let c = r(&s, the_table(&s).rows()[0][0].paragraphs()[0].id());
    run(&mut s, "table.delete_row", json!({"target": c}));
    assert_eq!((the_table(&s).rows().len(), the_table(&s).cols()), (2, 3));
    run(&mut s, "table.delete", json!({"target": tref}));
    assert_eq!(texts(&s), ["Danh sách", "Hết"]);
    let err = s
        .run(
            "table.insert",
            &json!({"target": r(&s, ids[0]), "rows": 1, "cols": 1}),
            &agent(),
        )
        .expect_err("not trackable");
    assert_eq!(err.code(), "unsupported");
}

#[test]
fn a_table_of_zero_rows_is_refused() {
    let (mut s, ids) = doc_of(&[("x", None)]);
    let err = s
        .run(
            "table.insert",
            &json!({"target": r(&s, ids[0]), "rows": 0, "cols": 2}),
            &Origin::User,
        )
        .expect_err("refused");
    assert_eq!(err.code(), "bad_table_shape");
}

// ---- WRD-F3.2 Hình ảnh

const PNG_40X20: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0, 0,
    40, 0, 0, 0, 20, 8, 6, 0, 0, 0,
];

#[test]
fn an_image_goes_in_a_new_centred_paragraph_and_keeps_its_aspect() {
    let (mut s, ids) = doc_of(&[("Sơ đồ hệ thống:", None), ("Sau hình", None)]);
    let first = r(&s, ids[0]);
    let out = run(
        &mut s,
        "image.insert",
        json!({"target": first, "data": encode_base64(PNG_40X20), "width": 200}),
    );
    let pic = out["changes"][0]["target"].as_str().expect("a reference");
    let pic = BlockId::parse_reference(pic).expect("parses");
    assert_eq!(s.doc().index_of(pic), Ok(1));
    let p = s.doc().paragraph(pic).expect("known");
    let img = p.image().expect("has the image");
    assert_eq!((img.width_pt, img.height_pt), (200.0, 100.0));
    assert_eq!(p.props().align, vw_doc::Align::Center);

    let pr = r(&s, pic);
    run(&mut s, "image.resize", json!({"target": pr, "width": 100}));
    let img = s
        .doc()
        .paragraph(pic)
        .expect("known")
        .image()
        .cloned()
        .expect("image");
    assert_eq!((img.width_pt, img.height_pt), (100.0, 50.0));

    let bad = s.run(
        "image.insert",
        &json!({"target": r(&s, ids[0]), "data": encode_base64(b"GIF89a....")}),
        &Origin::User,
    );
    assert_eq!(bad.map_err(|e| e.code()), Err("invalid_params"));
}

fn picture(s: &Session, id: BlockId) -> vw_doc::Image {
    s.doc()
        .paragraph(id)
        .expect("known")
        .image()
        .cloned()
        .expect("a picture")
}

fn with_picture() -> (Session, Vec<BlockId>, BlockId) {
    let (mut s, ids) = doc_of(&[("Sơ đồ khối:", None), ("Hệ thống gồm ba phần.", None)]);
    let first = r(&s, ids[0]);
    let out = run(
        &mut s,
        "image.insert",
        json!({"target": first, "data": encode_base64(PNG_40X20), "width": 200}),
    );
    let pic = out["changes"][0]["target"].as_str().expect("a reference");
    let pic = BlockId::parse_reference(pic).expect("parses");
    (s, ids, pic)
}

// WRD-F3.2 "cắt, xoay, đổi kích thước giữ tỷ lệ … thêm văn bản thay thế": cropping keeps the
// scale, so the picture shown gets smaller; one side can be stretched; a turn of 90° swaps the
// room it takes; reset brings the picture back as it came. Each is one undo step.
#[test]
fn a_picture_is_cropped_stretched_turned_flipped_described_and_reset() {
    let (mut s, _, pic) = with_picture();
    let pr = r(&s, pic);
    let before = picture(&s, pic);
    run(
        &mut s,
        "image.crop",
        json!({"target": pr, "left": 0.25, "top": 0.0, "right": 0.25, "bottom": 0.0}),
    );
    let cut = picture(&s, pic);
    assert_eq!(cut.crop, [0.25, 0.0, 0.25, 0.0]);
    assert!(
        (cut.width_pt - before.width_pt / 2.0).abs() < 0.01,
        "same scale, half shown"
    );
    assert_eq!(cut.height_pt, before.height_pt);
    assert!(s.undo());
    assert_eq!(picture(&s, pic), before);
    assert!(s.redo());

    run(&mut s, "image.resize", json!({"target": pr, "height": 50}));
    let kept = picture(&s, pic);
    assert!((kept.width_pt / kept.height_pt - cut.width_pt / cut.height_pt).abs() < 0.01);
    run(
        &mut s,
        "image.resize",
        json!({"target": pr, "width": 120, "height": 40}),
    );
    let stretched = picture(&s, pic);
    assert_eq!((stretched.width_pt, stretched.height_pt), (120.0, 40.0));

    let alt = "Sơ đồ khối của hệ thống quản lý thư viện";
    let nfd: String = unicode_normalization::UnicodeNormalization::nfd(alt).collect();
    run(
        &mut s,
        "image.set",
        json!({"target": pr, "rotation": 90, "flip_h": true, "alt": nfd}),
    );
    let turned = picture(&s, pic);
    assert_eq!(
        (turned.rotation, turned.flip_h, turned.flip_v),
        (90, true, false)
    );
    assert_eq!(
        turned.box_size(),
        (40.0, 120.0),
        "a quarter turn swaps the room"
    );
    assert_eq!(turned.alt, alt, "kept composed (NFC)");

    run(&mut s, "image.reset", json!({"target": pr}));
    let reset = picture(&s, pic);
    assert_eq!(reset.crop, [0.0; 4]);
    assert_eq!((reset.rotation, reset.flip_h), (0, false));
    assert_eq!(
        (reset.width_pt, reset.height_pt),
        (30.0, 15.0),
        "40×20 px at 96 dpi"
    );
    assert_eq!(reset.alt, alt, "the description stays");

    for bad in [
        json!({"target": pr, "left": 0.6, "top": 0.0, "right": 0.5, "bottom": 0.0}),
        json!({"target": pr, "left": -0.1, "top": 0.0, "right": 0.0, "bottom": 0.0}),
    ] {
        let e = s
            .run("image.crop", &bad, &Origin::User)
            .map_err(|e| e.code());
        assert_eq!(e.err(), Some("invalid_params"), "{bad}");
    }
    let e = s.run(
        "image.set",
        &json!({"target": pr, "rotation": 45}),
        &Origin::User,
    );
    assert_eq!(e.map_err(|e| e.code()).err(), Some("invalid_params"));
}

// WRD-F3.2, Scenario: Ảnh bao chữ vuông. A picture is set to square wrapping and dragged to the
// right; an inline picture dragged elsewhere moves with its paragraph, keeping its id.
#[test]
fn a_picture_wraps_moves_and_is_dragged_to_another_place() {
    let (mut s, ids, pic) = with_picture();
    let pr = r(&s, pic);
    run(
        &mut s,
        "image.set",
        json!({"target": pr, "wrap": "square", "x": 250, "y": 12}),
    );
    let p = picture(&s, pic);
    assert_eq!(p.wrap, vw_doc::Wrap::Square);
    assert_eq!(p.offset, [250.0, 12.0]);
    let e = s.run(
        "image.set",
        &json!({"target": pr, "wrap": "sát"}),
        &Origin::User,
    );
    assert_eq!(e.map_err(|e| e.code()).err(), Some("invalid_params"));

    let after = r(&s, ids[1]);
    run(&mut s, "image.move", json!({"target": pr, "after": after}));
    assert_eq!(
        s.doc().index_of(pic),
        Ok(2),
        "now after the second paragraph"
    );
    assert_eq!(texts(&s), ["Sơ đồ khối:", "Hệ thống gồm ba phần.", ""]);
    assert!(s.undo());
    assert_eq!(s.doc().index_of(pic), Ok(1));

    for (command, params) in [
        (
            "image.crop",
            json!({"target": pr, "left": 0.1, "top": 0.0, "right": 0.0, "bottom": 0.0}),
        ),
        ("image.set", json!({"target": pr, "rotation": 90})),
        ("image.move", json!({"target": pr, "after": after})),
        ("image.reset", json!({"target": pr})),
    ] {
        let e = s.run(command, &params, &agent()).map_err(|e| e.code());
        assert_eq!(
            e.err(),
            Some("unsupported"),
            "{command}: not yet tracked for agents"
        );
    }
}

// ---- WRD-F2.2 Mục lục tự động

#[test]
fn a_table_of_contents_lists_the_headings_and_updates_with_one_command() {
    let (mut s, ids) = doc_of(&[
        ("Lời mở đầu", None),
        ("Chương 1. Tổng quan", Some("Heading1")),
        ("1.1 Bối cảnh", Some("Heading2")),
        ("Chương 2. Phương pháp", Some("Heading1")),
    ]);
    let first = r(&s, ids[0]);
    run(&mut s, "toc.insert", json!({"target": first}));
    let entries: Vec<(String, Option<BlockId>)> = s
        .doc()
        .paragraphs()
        .filter(|p| p.props().toc.is_some())
        .map(|p| (p.text().to_owned(), p.props().toc))
        .collect();
    assert_eq!(
        entries,
        [
            ("Chương 1. Tổng quan".to_owned(), Some(ids[1])),
            ("1.1 Bối cảnh".to_owned(), Some(ids[2])),
            ("Chương 2. Phương pháp".to_owned(), Some(ids[3])),
        ]
    );
    assert!(texts(&s).contains(&"Mục lục".to_owned()));

    // Scenario: Thêm chương mới
    let last = *ids.last().expect("has paragraphs");
    let new = s.doc().paragraph(last).map(|_| ()).ok();
    assert!(new.is_some());
    let at = r(&s, last);
    let out = run(
        &mut s,
        "para.split",
        json!({"target": at, "at": "Chương 2. Phương pháp".len()}),
    );
    let ch3 = out["changes"][0]["target"]
        .as_str()
        .expect("ref")
        .to_owned();
    run(
        &mut s,
        "text.insert",
        json!({"target": ch3, "text": "Chương 3. Kết quả"}),
    );
    run(&mut s, "toc.update", json!({}));
    let n = s
        .doc()
        .paragraphs()
        .filter(|p| p.props().toc.is_some())
        .count();
    assert_eq!(n, 4);
}

// Scenario: Tài liệu chưa có tiêu đề
#[test]
fn a_table_of_contents_without_headings_says_how_to_make_one() {
    let (mut s, ids) = doc_of(&[("Chỉ có nội dung", None)]);
    let first = r(&s, ids[0]);
    run(&mut s, "toc.insert", json!({"target": first}));
    assert!(
        texts(&s).contains(&"Áp dụng kiểu Tiêu đề 1–3 cho các đề mục để tạo mục lục".to_owned()),
        "{:?}",
        texts(&s)
    );
}

// WRD-F2.2, Scenario: Con trỏ ở đầu đề mục. With `before`, the table of contents
// goes right before the target, also when the target is the first paragraph.
#[test]
fn a_table_of_contents_can_go_before_the_target() {
    let (mut s, ids) = doc_of(&[
        ("Chương 1. Tổng quan", Some("Heading1")),
        ("Nội dung nghiên cứu", None),
    ]);
    let first = r(&s, ids[0]);
    run(
        &mut s,
        "toc.insert",
        json!({"target": first, "before": true}),
    );
    let all = texts(&s);
    let title = all.iter().position(|t| t == "Mục lục").expect("a title");
    let heading = s
        .doc()
        .paragraphs()
        .position(|p| p.id() == ids[0])
        .expect("the heading");
    let entry = s
        .doc()
        .paragraphs()
        .position(|p| p.props().toc == Some(ids[0]))
        .expect("an entry");
    assert!(title < entry && entry < heading, "{all:?}");
}

// ---- WRD-F2.3 Chú thích hình, bảng

#[test]
fn a_caption_is_a_paragraph_with_a_label_and_the_number_is_counted() {
    let (mut s, ids) = doc_of(&[("Hình ở trên", None)]);
    let first = r(&s, ids[0]);
    let out = run(
        &mut s,
        "caption.insert",
        json!({"target": first, "label": "Hình", "text": "Sơ đồ hệ thống"}),
    );
    let c = out["changes"][0]["target"].as_str().expect("ref");
    let c = BlockId::parse_reference(c).expect("parses");
    let p = s.doc().paragraph(c).expect("known");
    assert_eq!(p.style(), Some("Caption"));
    assert_eq!(p.props().caption.as_deref(), Some("Hình"));
    assert_eq!(p.text(), "Sơ đồ hệ thống");
}

// ---- WRD-F7.1 Chú thích cuối trang; WRD-F6.2 Bình luận

#[test]
fn footnotes_are_added_edited_and_removed_by_id() {
    let (mut s, ids) = doc_of(&[("Theo Nguyễn (2020).", None)]);
    let t = r(&s, ids[0]);
    let out = run(
        &mut s,
        "note.insert",
        json!({"target": t, "at": "Theo Nguyễn".len(), "text": "Nguyễn, 2020."}),
    );
    let id = out["changes"][0]["new"]["id"].as_u64().expect("note id");
    run(
        &mut s,
        "note.edit",
        json!({"id": id, "text": "Nguyễn, 2020, tr. 3."}),
    );
    assert_eq!(s.doc().notes()[0].text, "Nguyễn, 2020, tr. 3.");
    run(&mut s, "note.delete", json!({"id": id}));
    assert!(s.doc().notes().is_empty());
    assert!(s.undo());
    assert_eq!(s.doc().notes().len(), 1);
}

#[test]
fn an_agent_may_comment_under_its_own_name() {
    let (mut s, ids) = doc_of(&[("Phương pháp định tính", None)]);
    let t = r(&s, ids[0]);
    let out = s
        .run(
            "comment.add",
            &json!({"target": t, "start": 0, "end": "Phương pháp".len(), "text": "Nêu cỡ mẫu"}),
            &agent(),
        )
        .expect("adds");
    let c = &s.doc().comments()[0];
    assert_eq!(c.author, "AI (Claude Desktop)");
    let id = out["changes"][0]["new"]["id"].as_u64().expect("id");
    run(&mut s, "comment.delete", json!({"id": id}));
    assert!(s.doc().comments().is_empty());
}

// ---- WRD-F6.1 Theo dõi thay đổi

#[test]
fn with_tracking_on_deleting_marks_the_text_and_review_decides() {
    let (mut s, ids) = doc_of(&[("Kết quả rất tốt.", None), ("Đoạn hai bị xóa.", None)]);
    s.set_tracking(true);
    let (a, b) = (r(&s, ids[0]), r(&s, ids[1]));
    run(
        &mut s,
        "text.delete",
        json!({"target": a, "start": "Kết quả ".len(), "end": "Kết quả rất ".len()}),
    );
    run(
        &mut s,
        "text.delete",
        json!({"target": b, "start": 0, "end": "Đoạn hai".len()}),
    );
    assert_eq!(texts(&s), ["Kết quả rất tốt.", "Đoạn hai bị xóa."]);
    let kinds: Vec<RevisionKind> = s
        .doc()
        .paragraphs()
        .flat_map(|p| p.revisions().iter().map(|r| r.kind.clone()))
        .collect();
    assert!(
        kinds
            .iter()
            .all(|k| matches!(k, RevisionKind::Delete { .. }))
    );

    // Formatting while tracking is applied directly (not tracked yet), not refused.
    run(
        &mut s,
        "text.format",
        json!({"target": a, "start": 0, "end": "Kết".len(), "format": {"bold": true}}),
    );
    run(&mut s, "review.accept", json!({"target": a}));
    assert_eq!(texts(&s), ["Kết quả tốt.", "Đoạn hai bị xóa."]);
    run(&mut s, "review.reject", json!({}));
    assert_eq!(texts(&s), ["Kết quả tốt.", "Đoạn hai bị xóa."]);
    assert!(s.doc().paragraphs().all(|p| p.revisions().is_empty()));
    let err = s
        .run("review.accept", &json!({}), &agent())
        .expect_err("the person decides");
    assert_eq!(err.code(), "user_only");
}

#[test]
fn deleting_ones_own_fresh_tracked_insert_really_deletes_it() {
    let (mut s, ids) = doc_of(&[("Kết luận.", None)]);
    s.set_tracking(true);
    let t = r(&s, ids[0]);
    run(
        &mut s,
        "text.insert",
        json!({"target": t, "at": 0, "text": "Tóm lại, "}),
    );
    run(
        &mut s,
        "text.delete",
        json!({"target": t, "start": 0, "end": "Tóm".len()}),
    );
    assert_eq!(texts(&s), [" lại, Kết luận."]);
}

#[test]
fn an_agents_deletion_is_tracked_and_keeps_the_text() {
    let (mut s, ids) = doc_of(&[("Câu thừa. Câu giữ.", None)]);
    let t = r(&s, ids[0]);
    s.run(
        "text.delete",
        &json!({"target": t, "start": 0, "end": "Câu thừa. ".len()}),
        &agent(),
    )
    .expect("an agent may delete: the deletion is tracked");
    let p = s.doc().paragraph(ids[0]).expect("known");
    assert_eq!(p.text(), "Câu thừa. Câu giữ.");
    assert_eq!(p.revisions()[0].author, "AI (Claude Desktop)");
    s.run(
        "agent.session.reject",
        &json!({"session": 1}),
        &Origin::User,
    )
    .expect("the person rejects");
    assert!(
        s.doc()
            .paragraph(ids[0])
            .expect("known")
            .revisions()
            .is_empty()
    );
}

// WRD-F4.4, Scenario: Viền trang tùy chỉnh: every kind of line, the shadow, the space from the
// edge and the pages are set by one command; values it does not know change nothing.
#[test]
fn a_custom_page_border_takes_every_choice() {
    let (mut s, _) = doc_of(&[("Khóa luận tốt nghiệp", None)]);
    run(
        &mut s,
        "design.set",
        json!({"border": "wave", "border_color": "#1F3864", "border_width": 1.5,
               "border_shadow": true, "border_space": 18, "border_pages": "first"}),
    );
    let b = s.doc().settings().design.border.expect("a border");
    assert_eq!(
        (b.line, b.color, b.width_pt, b.shadow, b.space_pt, b.pages),
        (
            BorderLine::Wave,
            [0x1F, 0x38, 0x64],
            1.5,
            true,
            18.0,
            BorderPages::FirstOnly
        )
    );
    let names = [
        "single",
        "dotted",
        "dashed",
        "double",
        "triple",
        "thick_thin",
        "thin_thick",
        "wave",
    ];
    for (name, line) in names.into_iter().zip(BorderLine::ALL) {
        run(&mut s, "design.set", json!({"border": name}));
        let b = s.doc().settings().design.border.expect("a border");
        assert_eq!(b.line, line, "{name}");
        assert_eq!(b.pages, BorderPages::FirstOnly, "the rest stays as it was");
    }
    run(&mut s, "design.set", json!({"border_pages": "not_first"}));
    let b = s.doc().settings().design.border.expect("a border");
    assert_eq!(b.pages, BorderPages::AllButFirst);

    let before = s.doc().settings().clone();
    for bad in [
        json!({"border_pages": "odd"}),
        json!({"border_space": 40}),
        json!({"border_shadow": "có"}),
    ] {
        let err = s
            .run("design.set", &bad, &Origin::User)
            .expect_err("refused");
        assert_eq!(err.code(), "invalid_params", "{bad}");
        assert_eq!(s.doc().settings(), &before, "nothing changed by {bad}");
    }
}
