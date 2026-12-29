//! PDF files VietWord writes (WRD-F10.3), read back with other PDF programs' code: `lopdf` for
//! the structure, `hayro` (through `vw-import`) for the text and where it stands. Pages for
//! print: WRD-F10.7.

use std::sync::Arc;

use lopdf::{Object, ObjectId};
use unicode_normalization::UnicodeNormalization;
use vw_doc::{
    Align, BlockId, BorderLine, BorderPages, Document, Image, ImageKind, NumberPlace, PageBorder,
    ParaProps, TextFormat, Watermark, Wrap,
};
use vw_layout::Paginator;
use vw_pdf::{Options, PerSheet};

const TEXT: &str = "Thư viện số giúp sinh viên tra cứu tài liệu ở mọi nơi, đặt trước sách và nhận thông báo khi sách được trả.";

fn pdf(doc: &Document, options: &Options) -> Vec<u8> {
    let mut paginator = Paginator::new();
    let layout = paginator.layout(doc);
    vw_pdf::write(&mut paginator, doc, &layout, options).expect("a PDF")
}

/// Formats all the text of a paragraph.
fn style(doc: &mut Document, id: BlockId, change: impl Fn(&mut TextFormat)) {
    let len = doc.paragraph(id).expect("it").text().len();
    doc.format_text(id, 0, len, change).expect("formatted");
}

/// The text of each page, as another program reads it: words with one space between.
fn pages(pdf: &[u8]) -> Vec<String> {
    let pages = vw_import::pdf_lines(pdf).expect("read back");
    pages
        .iter()
        .map(|p| {
            let lines: Vec<&str> = p.lines.iter().map(|l| l.text.as_str()).collect();
            let all = lines.join(" ");
            all.split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .collect()
}

fn report(paragraphs: usize) -> Document {
    let mut doc = Document::with_seed(5);
    for n in 0..paragraphs {
        doc.push_paragraph(&format!("Đoạn {}. {TEXT}", n + 1), None);
    }
    doc
}

fn picture(w: u32, h: u32) -> Arc<[u8]> {
    let img = image::RgbImage::from_fn(w, h, |x, _| {
        image::Rgb(if x < w / 2 {
            [200, 30, 30]
        } else {
            [30, 30, 200]
        })
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    img.write_to(&mut bytes, image::ImageFormat::Png)
        .expect("a PNG");
    bytes.into_inner().into()
}

// WRD-F10.3, Scenario: Tìm chữ có dấu trong PDF đã xuất
#[test]
fn vietnamese_text_is_found_and_copied_from_the_pdf() {
    let mut doc = report(1);
    doc.push_paragraph("Chương này nêu phương pháp nghiên cứu.", None);
    let combining: String = "Quyết định nghỉ học của sinh viên Nguyễn Đức Ước"
        .nfd()
        .collect();
    doc.push_paragraph(&combining, None);
    let bold = doc.push_paragraph(
        "Hiệu lực từ ngày ký, phí 5.000 ₫ → nộp ở phòng tài vụ ✓",
        None,
    );
    style(&mut doc, bold, |f| {
        f.bold = Some(true);
        f.italic = Some(true);
    });
    let text = pages(&pdf(&doc, &Options::default())).join(" ");
    assert!(text.contains(TEXT), "{text}");
    assert!(text.contains("phương pháp nghiên cứu"), "{text}");
    assert!(
        text.contains("Quyết định nghỉ học của sinh viên Nguyễn Đức Ước"),
        "combining marks are found by the composed letters: {text}"
    );
    assert!(
        text.contains("Hiệu lực từ ngày ký, phí 5.000 ₫ →"),
        "{text}"
    );
}

fn titles(pdf: &lopdf::Document, first: ObjectId) -> Vec<(String, usize, Vec<String>)> {
    let page_of = |id: ObjectId| pdf.get_pages().values().position(|p| *p == id);
    let text = |o: &Object| lopdf::decode_text_string(o).expect("a title");
    let mut out = Vec::new();
    let mut next = Some(first);
    while let Some(id) = next {
        let d = pdf.get_dictionary(id).expect("an entry");
        let dest = d.get_deref(b"Dest", pdf).and_then(Object::as_array);
        let page = dest.expect("a place")[0].as_reference().expect("a page");
        let below = d.get(b"First").and_then(Object::as_reference).ok();
        let below = below.map(|f| titles(pdf, f)).unwrap_or_default();
        out.push((
            text(d.get(b"Title").expect("a title")),
            page_of(page).expect("one of the pages"),
            below.into_iter().map(|b| b.0).collect(),
        ));
        next = d.get(b"Next").and_then(Object::as_reference).ok();
    }
    out
}

/// The links of a page: the address, or the page (from 0) inside the document.
fn links(pdf: &lopdf::Document, page: usize) -> Vec<Result<String, usize>> {
    let pages: Vec<ObjectId> = pdf.get_pages().into_values().collect();
    let annotations = pdf.get_page_annotations(pages[page]).expect("annotations");
    let target = |a: &&lopdf::Dictionary| -> Option<Result<String, usize>> {
        let action = a.get_deref(b"A", pdf).and_then(Object::as_dict);
        if let Ok(uri) = action.and_then(|a| a.get(b"URI")).and_then(Object::as_str) {
            return Some(Ok(String::from_utf8_lossy(uri).into_owned()));
        }
        let dest = a.get_deref(b"Dest", pdf).ok()?.as_array().ok()?;
        let to = dest[0].as_reference().ok()?;
        pages.iter().position(|p| *p == to).map(Err)
    };
    annotations.iter().filter_map(target).collect()
}

// WRD-F10.3, Scenario: Bookmark và liên kết mục lục
#[test]
fn headings_become_bookmarks_and_the_table_of_contents_links_to_them() {
    let mut doc = Document::with_seed(9);
    let contents: Vec<_> = (1..=5)
        .map(|n| doc.push_paragraph(&format!("Chương {n}. Nội dung"), Some("TOC1")))
        .collect();
    for (n, entry) in contents.iter().enumerate() {
        let n = n + 1;
        let h = doc.push_paragraph(&format!("Chương {n}. Nội dung"), Some("Heading1"));
        let new_page = ParaProps {
            page_break_before: true,
            ..Default::default()
        };
        doc.set_props(h, new_page).expect("a new page");
        let toc = ParaProps {
            toc: Some(h),
            ..Default::default()
        };
        doc.set_props(*entry, toc).expect("an entry");
        doc.push_paragraph(TEXT, None);
        doc.push_paragraph(&format!("{n}.1. Kết quả"), Some("Heading2"));
    }
    let link = doc.push_paragraph("Xem thư viện của trường", None);
    style(&mut doc, link, |f| {
        f.link = Some("https://thuvien.example.vn/tim?q=a".into());
    });
    let bytes = pdf(&doc, &Options::default());
    let read = lopdf::Document::load_mem(&bytes).expect("well formed");
    let outlines = read.catalog().and_then(|c| c.get(b"Outlines"));
    let outlines = outlines.and_then(Object::as_reference).expect("bookmarks");
    let first = read.get_dictionary(outlines).and_then(|o| o.get(b"First"));
    let marks = titles(&read, first.and_then(Object::as_reference).expect("one"));
    assert_eq!(marks.len(), 5);
    for (n, (title, page, below)) in marks.iter().enumerate() {
        assert_eq!(*title, format!("Chương {}. Nội dung", n + 1));
        assert_eq!(*page, n + 1, "{title}");
        assert_eq!(*below, [format!("{}.1. Kết quả", n + 1)]);
    }
    let toc: Vec<_> = links(&read, 0);
    assert_eq!(toc, [Err(1), Err(2), Err(3), Err(4), Err(5)]);
    assert_eq!(
        links(&read, 5),
        [Ok("https://thuvien.example.vn/tim?q=a".to_owned())]
    );
}

/// WRD-F10.3, Scenario: Giữ nguyên bố cục — the pages of the PDF are the pages of the layout,
/// and tables, pictures and text stay inside the margins.
#[test]
fn pages_tables_and_pictures_stay_where_the_layout_has_them() {
    let mut doc = report(40);
    let after = doc.paragraphs().next().expect("one").id();
    let table = doc.insert_table_after(after, 3, 3).expect("a table");
    let cells: Vec<_> = doc
        .table(table)
        .expect("it")
        .rows()
        .iter()
        .flatten()
        .collect();
    let ids: Vec<_> = cells.iter().map(|c| c.paragraphs()[0].id()).collect();
    for (n, id) in ids.iter().enumerate() {
        let text = format!("Ô {} có chữ dài hơn bề rộng của ô bảng", n + 1);
        doc.insert_text(*id, 0, &text).expect("typed");
    }
    // Wider than the text: it is scaled down to it.
    let id = doc.push_paragraph("", None);
    let img = Image::new(picture(80, 40), ImageKind::Png, 900.0, 450.0);
    doc.set_image(id, Some(img)).expect("a picture");
    for (n, align) in [Align::Center, Align::Right, Align::Justify]
        .into_iter()
        .enumerate()
    {
        let id = doc.push_paragraph(&format!("Căn lề {n}. {TEXT} {TEXT}"), None);
        let props = ParaProps {
            align,
            ..Default::default()
        };
        doc.set_props(id, props).expect("aligned");
    }
    let mut paginator = Paginator::new();
    let layout = paginator.layout(&doc);
    let bytes = vw_pdf::write(&mut paginator, &doc, &layout, &Options::default()).expect("a PDF");
    let read = vw_import::pdf_lines(&bytes).expect("read back");
    assert_eq!(read.len(), layout.pages);
    assert!(layout.pages > 1);
    let page = &doc.settings().page;
    let pt = |mm: f32| mm * 72.0 / 25.4;
    for (n, p) in read.iter().enumerate() {
        assert!((p.width - pt(page.width_mm)).abs() < 0.5, "{}", p.width);
        assert!((p.height - pt(page.height_mm)).abs() < 0.5);
        for l in &p.lines {
            assert!(l.x0 >= pt(page.left_mm) - 1.0, "page {n}: {l:?}");
            assert!(
                l.x1 <= pt(page.width_mm - page.right_mm) + 1.0,
                "page {n}: {l:?}"
            );
            assert!(l.y >= pt(page.top_mm) && l.y <= pt(page.height_mm - page.bottom_mm));
        }
    }
    let all: Vec<_> = read.iter().flat_map(|p| &p.lines).collect();
    let right = pt(page.width_mm - page.right_mm);
    let left = pt(page.left_mm);
    let first = |start: &str| all.iter().find(|l| l.text.starts_with(start)).expect("it");
    let (centred, right_line, just) = (first("Căn lề 0"), first("Căn lề 1"), first("Căn lề 2"));
    assert!(
        ((centred.x0 - left) - (right - centred.x1)).abs() < 3.0,
        "{centred:?}"
    );
    assert!((right_line.x1 - right).abs() < 4.0, "{right_line:?}");
    assert!(
        (just.x0 - left).abs() < 1.0 && (just.x1 - right).abs() < 1.5,
        "{just:?}"
    );
    // The picture, seen: red on its left half, blue on its right, inside the margins.
    let last = read.len() - 1;
    let of_picture = layout.page_of[&id];
    let seen = vw_pdf::render(&bytes, of_picture, 400).expect("a picture of the page");
    assert!(of_picture <= last);
    let red: Vec<usize> = columns(&seen, |[r, g, b, _]| r > 150 && g < 80 && b < 80);
    let blue: Vec<usize> = columns(&seen, |[r, g, b, _]| b > 150 && r < 80 && g < 80);
    assert!(!red.is_empty() && !blue.is_empty(), "the picture is drawn");
    assert!(red.iter().max() <= blue.iter().min().map(|x| *x + 1).as_ref());
    let scale = seen.width as f32 / pt(page.width_mm);
    assert!(red[0] as f32 >= left * scale - 1.5);
    assert!(blue[blue.len() - 1] as f32 <= right * scale + 1.5);
}

/// The columns of a picture with a pixel like this, from left to right.
fn columns(seen: &vw_pdf::Rendered, like: impl Fn([u8; 4]) -> bool) -> Vec<usize> {
    (0..seen.width)
        .filter(|x| {
            (0..seen.height).any(|y| {
                let i = (y * seen.width + x) * 4;
                let p = &seen.rgba[i..i + 4];
                like([p[0], p[1], p[2], p[3]])
            })
        })
        .collect()
}

/// WRD-F10.3, Scenario: Giữ nguyên bố cục — header, footer, page numbers, footnotes, lists.
/// vietword-add-page-design-fields, "Watermark "BẢN NHÁP"": xuất PDF vẫn có watermark.
#[test]
fn the_pages_look_comes_along() {
    let mut doc = report(30);
    let first = doc.paragraphs().next().expect("one").id();
    doc.add_note(first, "Đoạn 1".len(), "Theo số liệu của phòng Đào tạo.")
        .expect("a note");
    let mut st = doc.settings().clone();
    st.header = "Trường Đại học FPT".into();
    st.numbers = NumberPlace::Footer;
    st.number_first_page = false;
    st.design.watermark = Some(Watermark {
        text: "BẢN NHÁP".into(),
        color: [192, 192, 192],
        diagonal: true,
    });
    st.design.page_color = Some([0xFF, 0xF2, 0xCC]);
    st.design.border = Some(PageBorder {
        line: BorderLine::Double,
        color: [200, 0, 0],
        pages: BorderPages::All,
        ..PageBorder::default()
    });
    doc.set_settings(st);
    let bytes = pdf(&doc, &Options::default());
    let text = pages(&bytes);
    assert!(text.len() > 1);
    for (n, t) in text.iter().enumerate() {
        assert!(t.contains("Trường Đại học FPT"), "page {n}: {t}");
        assert!(t.contains("BẢN NHÁP"), "page {n}: {t}");
        assert_eq!(t.ends_with(&(n + 1).to_string()), n > 0, "page {n}: {t}");
    }
    assert!(text[0].contains("Theo số liệu của phòng Đào tạo."));
    let seen = vw_pdf::render(&bytes, 0, 400).expect("a picture of the page");
    assert_eq!(seen.rgba[..4], [0xFF, 0xF2, 0xCC, 0xFF], "the paper");
    let red = columns(&seen, |[r, g, b, _]| r > 150 && g < 90 && b < 90);
    assert!(
        red.len() > seen.width * 3 / 4,
        "the border goes round the page"
    );
}

/// A cropped, turned and mirrored picture in the PDF is as on the screen.
#[test]
fn a_cropped_turned_picture_shows_the_same_part() {
    let mut doc = Document::with_seed(3);
    let id = doc.push_paragraph("", None);
    let mut img = Image::new(picture(80, 40), ImageKind::Png, 150.0, 150.0);
    // Only the red half is left, less a little.
    img.crop = [0.0, 0.0, 0.55, 0.0];
    img.rotation = 90;
    img.flip_h = true;
    img.wrap = Wrap::Front;
    doc.set_image(id, Some(img)).expect("a picture");
    let bytes = pdf(&doc, &Options::default());
    let seen = vw_pdf::render(&bytes, 0, 400).expect("a picture of the page");
    assert!(!columns(&seen, |[r, _, b, _]| r > 150 && b < 80).is_empty());
    assert!(columns(&seen, |[r, _, b, _]| b > 150 && r < 80).is_empty());
}

// WRD-F10.7, Scenario: In khoảng trang
#[test]
fn only_the_pages_asked_for_are_written() {
    let mut doc = Document::with_seed(4);
    for n in 1..=40 {
        let id = doc.push_paragraph(&format!("Nội dung của trang số {n}."), None);
        let props = ParaProps {
            page_break_before: n > 1,
            ..Default::default()
        };
        doc.set_props(id, props).expect("a new page");
    }
    let picked = vw_pdf::page_range("1-3, 10", 40).expect("a range");
    assert_eq!(picked, [0, 1, 2, 9]);
    let options = Options {
        pages: Some(picked),
        ..Default::default()
    };
    let text = pages(&pdf(&doc, &options));
    assert_eq!(
        text,
        [1, 2, 3, 10].map(|n| format!("Nội dung của trang số {n}."))
    );
    assert_eq!(vw_pdf::page_range("", 3), Ok(vec![0, 1, 2]), "empty is all");
    assert_eq!(
        vw_pdf::page_range(" 2 ; 2-3", 3),
        Ok(vec![1, 2]),
        "once each"
    );
}

// WRD-F10.7, Scenario: Khoảng trang sai
#[test]
fn a_wrong_range_is_refused_in_vietnamese() {
    for wrong in [
        "5-2",
        "50",
        "0",
        "1-",
        "-3",
        "a",
        "1--3",
        "1-41",
        "99999999999999999999",
    ] {
        let why = vw_pdf::page_range(wrong, 40).expect_err(wrong);
        assert!(why.contains("Khoảng trang không hợp lệ"), "{wrong}: {why}");
    }
}

// WRD-F10.7: in nhiều trang trên một tờ
#[test]
fn several_pages_go_on_one_sheet() {
    let mut doc = Document::with_seed(4);
    for n in 1..=5 {
        let id = doc.push_paragraph(&format!("Trang số {n}."), None);
        let props = ParaProps {
            page_break_before: n > 1,
            ..Default::default()
        };
        doc.set_props(id, props).expect("a new page");
    }
    let one = vw_import::pdf_lines(&pdf(&doc, &Options::default())).expect("read back");
    for (per_sheet, sheets) in [(PerSheet::Two, 3), (PerSheet::Four, 2), (PerSheet::Six, 1)] {
        let options = Options {
            per_sheet,
            ..Default::default()
        };
        let bytes = pdf(&doc, &options);
        let read = vw_import::pdf_lines(&bytes).expect("read back");
        assert_eq!(read.len(), sheets, "{per_sheet:?}");
        let all = pages(&bytes).join(" ");
        assert!(
            (1..=5).all(|n| all.contains(&format!("Trang số {n}."))),
            "{all}"
        );
        for p in &read {
            // The same paper, turned or not.
            assert!((p.width * p.height - one[0].width * one[0].height).abs() < 5.0);
            assert!(
                p.lines
                    .iter()
                    .all(|l| l.x0 > 0.0 && l.x1 < p.width && l.y < p.height)
            );
        }
        // Read from left to right, then down.
        let (a, b) = (&read[0].lines[0], &read[0].lines[1]);
        assert!(a.text.contains('1') && b.text.contains('2'), "{a:?} {b:?}");
        assert!(a.size < one[0].lines[0].size, "smaller");
    }
}

// WRD-F10.7, Scenario: Chọn khổ giấy và nhiều trang trên một tờ
#[test]
fn pages_are_fitted_on_the_paper_chosen_for_printing() {
    let mut doc = Document::with_seed(4);
    doc.push_paragraph("Bản thu nhỏ để phát tay.", None);
    let line = |bytes: &[u8]| {
        let read = vw_import::pdf_lines(bytes).expect("read back");
        (read[0].width, read[0].height, read[0].lines[0].clone())
    };
    let mm = 72.0 / 25.4;
    let (w, h, normal) = line(&pdf(&doc, &Options::default()));
    // Half the area: every length comes down as the paper does.
    let options = Options {
        paper_mm: Some((148.0, 210.0)),
        ..Default::default()
    };
    let small = pdf(&doc, &options);
    let (sw, sh, shrunk) = line(&small);
    assert!((sw - 148.0 * mm).abs() < 0.5 && (sh - 210.0 * mm).abs() < 0.5);
    assert!(shrunk.size < normal.size && shrunk.x1 < sw);
    assert!(
        (shrunk.x0 / sw - normal.x0 / w).abs() < 0.01
            && (shrunk.y / sh - normal.y / h).abs() < 0.01
    );
    let (pw, ph) = vw_pdf::page_size(&small).expect("a page");
    assert!((pw - sw).abs() < 0.5 && (ph - sh).abs() < 0.5);
    // The document's own paper changes nothing.
    let options = Options {
        paper_mm: Some((210.0, 297.0)),
        ..Default::default()
    };
    let (_, _, same) = line(&pdf(&doc, &options));
    assert!((same.size - normal.size).abs() < 0.05 && (same.x0 - normal.x0).abs() < 0.5);
}

// WRD-F10.7: in kèm hoặc không kèm bình luận
#[test]
fn comments_are_listed_only_when_asked_for() {
    let mut doc = report(2);
    let id = doc.paragraphs().next().expect("one").id();
    doc.add_comment(id, 0, 12, "Cô Hoa", "Nêu rõ nguồn số liệu.")
        .expect("a comment");
    let plain = pages(&pdf(&doc, &Options::default()));
    assert!(!plain.join(" ").contains("Nêu rõ nguồn số liệu."));
    let options = Options {
        comments: true,
        ..Default::default()
    };
    let with = pages(&pdf(&doc, &options));
    assert_eq!(with.len(), plain.len() + 1);
    assert_eq!(with[0], plain[0], "the text itself is the same");
    let list = &with[plain.len()];
    for part in ["Bình luận", "Cô Hoa", "Nêu rõ nguồn số liệu.", "Trang 1"] {
        assert!(list.contains(part), "{part} in {list}");
    }
}

/// PLT-LEG-20: a PDF of a text AI wrote says so in its metadata; another does not.
#[test]
fn text_written_by_ai_is_labelled_in_the_metadata() {
    let mut doc = report(1);
    let info = |doc: &Document| {
        let options = Options {
            title: "Báo cáo nhóm 3".into(),
            ..Default::default()
        };
        let bytes = pdf(doc, &options);
        assert!(bytes.windows(9).any(|w| w == b"<?xpacket"), "XMP is there");
        let read = lopdf::Document::load_mem(&bytes).expect("well formed");
        let info = read.trailer.get(b"Info").and_then(Object::as_reference);
        let info = read
            .get_dictionary(info.expect("info"))
            .expect("a dictionary");
        let text = |key: &[u8]| {
            info.get(key)
                .ok()
                .map(|o| lopdf::decode_text_string(o).expect("text"))
        };
        (text(b"Title"), text(b"Keywords"))
    };
    assert_eq!(info(&doc), (Some("Báo cáo nhóm 3".into()), None));
    let id = doc.push_paragraph("Đoạn do mô hình viết.", None);
    style(&mut doc, id, |f| f.ai = Some("qwen2.5:7b".into()));
    let keywords = info(&doc).1.expect("a label");
    assert!(keywords.contains("Nội dung do AI tạo"), "{keywords}");
    assert!(keywords.contains("qwen2.5:7b"), "{keywords}");
}

/// Reports saved by Microsoft Word, whole: every word of the text is in the PDF.
#[test]
fn word_reports_lose_no_text() {
    let fixtures = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../vw-docx/tests/fixtures/interop"
    );
    for name in [
        "word/bao-cao-do-an.docx",
        "word/cong-van-thong-bao.docx",
        "word/chu-to-hop-ngang.docx",
        "google/google-docs-ke-hoach.docx",
    ] {
        let bytes = std::fs::read(format!("{fixtures}/{name}")).expect("a fixture");
        let doc = vw_docx::read(&bytes).expect("opened").doc;
        let text = pages(&pdf(&doc, &Options::default())).join(" ");
        for p in doc.paragraphs() {
            for word in p.text().split_whitespace() {
                let word: String = word.nfc().collect();
                assert!(text.contains(&word), "{name}: {word} in {text}");
            }
        }
    }
}
