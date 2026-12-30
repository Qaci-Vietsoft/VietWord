//! What a laid-out page looks like: its paper, border, watermark, header, footer, page number,
//! table lines, pictures, text and footnotes, as shapes in document coordinates. The window and
//! the PDF writer both draw from here, so a page on paper is the page on the screen
//! (WRD-F10.3, WRD-F10.7).

use std::ops::Range;
use std::sync::Arc;

use epaint::emath::Align;
use epaint::text::LayoutJob;
use epaint::{Color32, FontId, Galley, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};
use vw_doc::{
    Align as ParaAlign, BlockId, BorderLine, Document, Image, NumberPlace, PageBorder, Settings,
};

use crate::fonts::Fonts;
use crate::page::{
    COMMENT_BG, DEFAULT_LINE, GRID, HEADER_FROM_EDGE, LINE_EM, Layer, Layout, MARKS, MM, PX_PER_PT,
    ParaView, rgb, text_format,
};
use crate::style::effective_format_in;

/// Lays out a piece of text with the fonts of a [`crate::Typeset`].
pub type Shaper<'a> = &'a mut dyn FnMut(LayoutJob) -> Arc<Galley>;

/// Something on a page, in document coordinates.
pub enum Item {
    /// Lines, boxes, and text outside the body: header, footer, watermark, footnotes.
    Shape(Shape),
    /// These rows of a paragraph; `at` is added to the galley's coordinates.
    Rows {
        galley: Arc<Galley>,
        at: Pos2,
        rows: Range<usize>,
    },
    Picture {
        img: Image,
        rect: Rect,
    },
}

/// The corners of a rectangle, round from the top left, back to the start.
fn corners(r: Rect) -> [Pos2; 5] {
    [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ]
}

/// A page border on the paper `page`, `px` pixels to the point: the line it is drawn with, its
/// shadow, at its space from the edge (WRD-F4.4). `hair`: the thinnest line that shows, one
/// pixel on a screen.
pub fn border(b: &PageBorder, page: Rect, px: f32, hair: f32) -> Vec<Shape> {
    let r = page.shrink(b.space_pt * px);
    let w = (b.width_pt * px).max(hair);
    let color = rgb(b.color);
    let ink = Stroke::new(w, color);
    let thin = Stroke::new((w / 3.0).max(hair), color);
    let frame = |r: Rect, s: Stroke| Shape::rect_stroke(r, 0, s, StrokeKind::Inside);
    let mut out = match b.line {
        BorderLine::Single => vec![frame(r, ink)],
        BorderLine::Dotted => Shape::dotted_line(
            &corners(r.shrink(w / 2.0)),
            color,
            (w * 2.5).max(3.0 * hair),
            w / 2.0,
        ),
        BorderLine::Dashed => Shape::dashed_line(
            &corners(r.shrink(w / 2.0)),
            ink,
            (w * 4.0).max(4.0 * hair),
            (w * 2.0).max(2.0 * hair),
        ),
        BorderLine::Double => vec![frame(r, ink), frame(r.shrink(w * 3.0), ink)],
        BorderLine::Triple => (0..3)
            .map(|k| frame(r.shrink(w * 2.0 * k as f32), ink))
            .collect(),
        BorderLine::ThickThin => vec![frame(r, ink), frame(r.shrink(w * 1.6), thin)],
        BorderLine::ThinThick => vec![frame(r, thin), frame(r.shrink(thin.width + w * 0.6), ink)],
        BorderLine::Wave => {
            // Along each side in turn, the line swings out and in.
            let amp = (w * 1.2).max(1.5 * hair);
            let period = (w * 7.0).max(8.0 * hair);
            let r = r.shrink(amp + w / 2.0);
            let mut points = Vec::new();
            let c = corners(r);
            for side in c.windows(2) {
                let (a, z) = (side[0], side[1]);
                let len = (z - a).length();
                let along = (z - a) / len.max(hair);
                let out = vec2(along.y, -along.x);
                let steps = (len / (2.0 * hair)).ceil().max(1.0) as usize;
                for s in 0..steps {
                    let t = s as f32 * len / steps as f32;
                    let swing = (t / period * std::f32::consts::TAU).sin() * amp;
                    points.push(a + along * t + out * swing);
                }
            }
            points.push(c[0]);
            vec![Shape::line(points, ink)]
        }
    };
    if b.shadow {
        // Below and to the right, as if the frame stood off the paper.
        let sh = (w * 2.0).max(2.0 * hair);
        let right = Rect::from_min_max(
            pos2(r.right(), r.top() + sh),
            pos2(r.right() + sh, r.bottom() + sh),
        );
        let bottom = Rect::from_min_max(
            pos2(r.left() + sh, r.bottom()),
            pos2(r.right() + sh, r.bottom() + sh),
        );
        out.push(Shape::rect_filled(right, 0, color));
        out.push(Shape::rect_filled(bottom, 0, color));
    }
    out
}

/// The page's own look from the Design tab: its border and its watermark, under the text.
/// `index`: which page it is, the first being 0.
pub fn design(
    shape: Shaper<'_>,
    fonts: &Fonts,
    st: &Settings,
    page: Rect,
    z: f32,
    hair: f32,
    index: usize,
) -> Vec<Shape> {
    let d = &st.design;
    let mut out = Vec::new();
    if let Some(b) = d.border.filter(|b| b.on_page(index)) {
        out.extend(border(&b, page, PX_PER_PT * z, hair));
    }
    if let Some(wm) = &d.watermark {
        let e = effective_format_in(&st.base, None, &vw_doc::TextFormat::default());
        let family = fonts.face(&e.font, true, false).family;
        let [r, g, b] = wm.color;
        let color = Color32::from_rgba_unmultiplied(r, g, b, 110);
        let mut line = |size: f32| {
            let font = FontId::new(size, family.clone());
            shape(LayoutJob::simple(
                wm.text.clone(),
                font,
                color,
                f32::INFINITY,
            ))
        };
        let probe = line(100.0);
        // Across most of the page, as Word fits it, but never taller than a quarter of it.
        let room = page.width() * if wm.diagonal { 0.85 } else { 0.75 };
        let size = (100.0 * room / probe.size().x.max(1.0)).min(page.height() * 0.25);
        let galley = line(size);
        // Word turns a diagonal watermark by 315°: rising to the right.
        let angle = if wm.diagonal {
            -std::f32::consts::FRAC_PI_4
        } else {
            0.0
        };
        let half = galley.size() / 2.0;
        let (sin, cos) = angle.sin_cos();
        let turned = vec2(half.x * cos - half.y * sin, half.x * sin + half.y * cos);
        out.push(
            epaint::TextShape::new(page.center() - turned, galley, color)
                .with_angle(angle)
                .into(),
        );
    }
    out
}

/// The header, footer and page number of page `k`, on the paper `page`.
pub fn header_footer(
    shape: Shaper<'_>,
    fonts: &Fonts,
    st: &Settings,
    layout: &Layout,
    page: Rect,
    k: usize,
) -> Vec<Shape> {
    let (geo, z) = (layout.geo, layout.zoom);
    let ink = Color32::from_gray(70);
    let e = effective_format_in(&st.base, None, &vw_doc::TextFormat::default());
    let mut f = text_format(&e, fonts, z, 1.0);
    f.font_id.size = 11.0 * PX_PER_PT * z;
    f.color = ink;
    let mut line = |text: &str| {
        let mut job = LayoutJob::default();
        job.append(text, 0.0, f.clone());
        shape(job)
    };
    let mut out = Vec::new();
    let numbered = st.number_first_page || k > 0;
    let number = (k + 1).to_string();
    let content = Rect::from_min_max(
        page.min + vec2(geo.left * z, 0.0),
        page.max - vec2(geo.right * z, 0.0),
    );
    for (text, place, top) in [
        (&st.header, NumberPlace::Header, true),
        (&st.footer, NumberPlace::Footer, false),
    ] {
        let mut lines: Vec<(String, Align)> = text
            .split('\n')
            .filter(|l| !l.trim().is_empty())
            .map(|l| (l.to_owned(), Align::Center))
            .collect();
        // A number at the side shares the line nearest the page edge; a centred one has its own.
        let mut side = None;
        if st.numbers == place && numbered {
            let a = match st.number_align {
                ParaAlign::Left => Align::LEFT,
                ParaAlign::Right => Align::RIGHT,
                ParaAlign::Center | ParaAlign::Justify => Align::Center,
            };
            if a == Align::Center || lines.is_empty() {
                lines.push((number.clone(), a));
            } else {
                side = Some(a);
            }
        }
        if lines.is_empty() {
            continue;
        }
        let galleys: Vec<(Arc<Galley>, Align)> =
            lines.into_iter().map(|(t, a)| (line(&t), a)).collect();
        let total: f32 = galleys.iter().map(|(g, _)| g.rect.height()).sum();
        let mut y = if top {
            page.min.y + HEADER_FROM_EDGE * z
        } else {
            page.max.y - HEADER_FROM_EDGE * z - total
        };
        let edge_y = if top {
            y
        } else {
            y + total - galleys.last().map_or(0.0, |(g, _)| g.rect.height())
        };
        if let Some(a) = side {
            let g = line(&number);
            let x = if a == Align::LEFT {
                content.min.x
            } else {
                content.max.x - g.rect.width()
            };
            out.push(Shape::galley(pos2(x, edge_y), g, ink));
        }
        for (g, a) in galleys {
            let x = match a {
                Align::Min => content.min.x,
                Align::Max => content.max.x - g.rect.width(),
                Align::Center => content.center().x - g.rect.width() / 2.0,
            };
            let h = g.rect.height();
            out.push(Shape::galley(pos2(x, y), g, ink));
            y += h;
        }
    }
    out
}

/// The footnotes at the foot of page `k`, under their short line.
pub fn notes(layout: &Layout, page: Rect, hair: f32, k: usize) -> Vec<Shape> {
    let (geo, z) = (layout.geo, layout.zoom);
    let Some(n) = layout.notes.get(k).filter(|n| !n.galleys.is_empty()) else {
        return Vec::new();
    };
    let mut y = page.max.y - geo.bottom * z - n.height;
    let x = page.min.x + geo.left * z;
    let mut out = vec![Shape::line_segment(
        [pos2(x, y + 4.0 * z), pos2(x + 48.0 * MM * z, y + 4.0 * z)],
        Stroke::new(hair, Color32::from_gray(60)),
    )];
    y += 10.0 * z;
    for g in &n.galleys {
        out.push(Shape::galley(pos2(x, y), g.clone(), Color32::BLACK));
        y += g.rect.height() + 2.0 * z;
    }
    out
}

/// The lines around a table cell; see [`Layout::cells`].
pub fn cell_lines(cell: Rect, down: bool, last: bool, hair: f32) -> Vec<Shape> {
    let line = Stroke::new(hair, GRID);
    let mut out = Vec::new();
    if !down {
        out.push(Shape::hline(cell.x_range(), cell.top(), line));
    }
    if last {
        out.push(Shape::hline(cell.x_range(), cell.bottom(), line));
    }
    out.push(Shape::vline(cell.left(), cell.y_range(), line));
    out.push(Shape::vline(cell.right(), cell.y_range(), line));
    out
}

/// The dots and the page number at the end of a table of contents entry; `origin` is where
/// document coordinates start.
pub fn toc_number(
    shape: Shaper<'_>,
    fonts: &Fonts,
    layout: &Layout,
    v: &ParaView,
    heading: BlockId,
    origin: Pos2,
) -> Vec<Shape> {
    let (geo, z) = (layout.geo, layout.zoom);
    let (Some(page), Some(f), Some(row)) = (
        layout.page_of.get(&heading),
        v.frags.last(),
        v.galley.rows.last(),
    ) else {
        return Vec::new();
    };
    let e = effective_format_in(&layout.base, None, &vw_doc::TextFormat::default());
    let mut tf = text_format(&e, fonts, z, 1.0);
    tf.font_id.size = row.rect().height() / LINE_EM / DEFAULT_LINE;
    let mut job = LayoutJob::default();
    job.append(&(page + 1).to_string(), 0.0, tf);
    let g = shape(job);
    let bottom = origin.y + f.offset.y + row.rect().max.y;
    let x_num = origin.x + (geo.w - geo.right) * z - g.rect.width();
    let mut x = origin.x + f.offset.x + row.rect().max.x + 4.0 * z;
    let mut out = Vec::new();
    while x < x_num - 6.0 * z {
        out.push(Shape::circle_filled(
            pos2(x, bottom - 4.0 * z),
            0.8 * z,
            Color32::from_gray(60),
        ));
        x += 5.0 * z;
    }
    let at = pos2(x_num, bottom - g.rect.height());
    out.push(Shape::galley(at, g, Color32::BLACK));
    out
}

/// The bar in the margin beside rows with a tracked change, `y0` to `y1`.
pub fn change_bar(layout: &Layout, origin: Pos2, hair: f32, y0: f32, y1: f32) -> Shape {
    let z = layout.zoom;
    let x = origin.x + layout.geo.left * z - 10.0 * z;
    Shape::line_segment(
        [pos2(x, origin.y + y0), pos2(x, origin.y + y1)],
        Stroke::new(1.5 * hair, MARKS),
    )
}

/// The paper of page `k`, in document coordinates.
pub fn paper(layout: &Layout, k: usize) -> Rect {
    let (geo, z) = (layout.geo, layout.zoom);
    Rect::from_min_size(
        pos2(0.0, k as f32 * layout.page_span()),
        vec2(geo.w * z, geo.h * z),
    )
}

/// Everything on page `k` that goes on paper, from the back to the front: what the window
/// shows without the selection, the caret, hidden marks and AI tags. With `comments`, the text
/// a comment is about is shaded.
pub fn page(
    shape: Shaper<'_>,
    fonts: &Fonts,
    doc: &Document,
    layout: &Layout,
    k: usize,
    comments: bool,
) -> Vec<Item> {
    let paper = paper(layout, k);
    let st = doc.settings();
    let origin = Pos2::ZERO;
    // A thin line on paper is as thin at every zoom.
    let hair = layout.zoom;
    let mut shapes = Vec::new();
    if let Some(c) = st.design.page_color {
        shapes.push(Shape::rect_filled(paper, 0, rgb(c)));
    }
    shapes.extend(design(shape, fonts, st, paper, layout.zoom, hair, k));
    shapes.extend(header_footer(shape, fonts, st, layout, paper, k));
    shapes.extend(notes(layout, paper, hair, k));
    for (c, down, last) in &layout.cells {
        if paper.contains(c.center()) {
            shapes.extend(cell_lines(*c, *down, *last, hair));
        }
    }
    if comments {
        for c in doc.comments() {
            for r in layout.range_rects(c.para, c.start..c.end.max(c.start), false) {
                if paper.contains(r.center()) {
                    shapes.push(Shape::rect_filled(r, 0, COMMENT_BG));
                }
            }
        }
    }
    let mut out: Vec<Item> = shapes.into_iter().map(Item::Shape).collect();
    let pictures = |layer: Layer| {
        let views = layout.paras.iter().filter_map(|v| v.image.as_ref());
        views
            .filter(move |pv| pv.layer == layer && paper.contains(pv.rect.left_top()))
            .map(|pv| Item::Picture {
                img: pv.img.clone(),
                rect: pv.rect,
            })
    };
    out.extend(pictures(Layer::Behind));
    out.extend(pictures(Layer::Flow));
    for v in &layout.paras {
        for f in v.frags.iter().filter(|f| f.page == k) {
            out.push(Item::Rows {
                galley: v.galley.clone(),
                at: origin + f.offset,
                rows: f.rows.clone(),
            });
            if let (true, Some((y0, y1))) = (v.revised, v.y_range(f)) {
                out.push(Item::Shape(change_bar(layout, origin, hair, y0, y1)));
            }
        }
        if let Some((g, at)) = &v.marker
            && v.frags.first().is_some_and(|f| f.page == k)
        {
            let marker = Shape::galley(origin + *at, g.clone(), Color32::BLACK);
            out.push(Item::Shape(marker));
        }
        if let Some(h) = v.toc
            && v.frags.last().is_some_and(|f| f.page == k)
        {
            let number = toc_number(shape, fonts, layout, v, h, origin);
            out.extend(number.into_iter().map(Item::Shape));
        }
    }
    out.extend(pictures(Layer::Front));
    out
}
