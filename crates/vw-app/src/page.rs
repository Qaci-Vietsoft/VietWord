//! The page view: lays the document out on pages of the size and margins its settings give,
//! with tables, pictures, header and footer, page numbers, footnotes, tracked changes and
//! comments; paints it with the caret and selection; and turns keys, the mouse and the input
//! method into [`Editor`] calls. It never changes the document itself.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, CursorIcon, Event, EventFilter, FontId, Galley, ImeEvent, Key, Modifiers,
    Painter, Pos2, Rect, Response, Sense, Shadow, Stroke, StrokeKind, TextureHandle, Ui, Vec2,
    pos2,
    text::{CCursor, CharIndex, LayoutJob},
    vec2,
};
use vw_doc::{
    Align as ParaAlign, Base, Block, BlockId, BorderLine, Document, Footnote, FromTop, Image,
    ListKind, NumberPlace, Paragraph, VertAlign, Wrap,
};
use vw_engine::{CmdError, Session};

use crate::editor::{
    Editor, Effective, Mark, Move, Pos, ai_spans, effective_format, effective_format_in, mark_at,
    style_of,
};
use crate::picture;
use crate::theme::{self, Fonts};

/// Screen pixels per point at 100 %.
pub const PX_PER_PT: f32 = 96.0 / 72.0;
const MM: f32 = 96.0 / 25.4;
const GAP: f32 = 24.0;
const PAD: f32 = 28.0;
/// Space after each paragraph, in points, as the file writer's defaults.
const AFTER_PT: f32 = 6.0;
const DEFAULT_LINE: f32 = 1.15;
/// A font's natural line height, in ems.
const LINE_EM: f32 = 1.15;
const INDENT_STEP: f32 = 48.0;
const LIST_MARKER_X: f32 = 12.0;
const LIST_TEXT_X: f32 = 36.0;
/// Room kept at the right of a table of contents entry for its page number.
const TOC_NUMBER_W: f32 = 40.0;
/// Padding inside a table cell.
const CELL_PAD: f32 = 5.0;
/// Where the header and footer sit from the page edge.
const HEADER_FROM_EDGE: f32 = 10.0 * MM;
const NOTE_PT: f32 = 10.0;

const LINK: Color32 = Color32::from_rgb(0x05, 0x63, 0xC1);
const INSERTED: Color32 = Color32::from_rgb(0xB4, 0x23, 0x18);
const INSERTED_AI: Color32 = Color32::from_rgb(0x70, 0x30, 0xA0);
/// Behind text written by AI, and its tag in the margin.
const AI_BG: Color32 = Color32::from_rgb(0xF5, 0xEE, 0xFA);
const COMMENT_BG: Color32 = Color32::from_rgba_premultiplied(0x60, 0x50, 0x00, 0x30);
const MARKS: Color32 = Color32::from_rgb(0x8E, 0x8E, 0x93);
const GRID: Color32 = Color32::from_rgb(0x55, 0x55, 0x5A);

/// The page at 100 %, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geo {
    pub w: f32,
    pub h: f32,
    top: f32,
    bottom: f32,
    left: f32,
    right: f32,
}

impl Geo {
    fn of(doc: &Document) -> Geo {
        let p = &doc.settings().page;
        Geo {
            w: p.width_mm * MM,
            h: p.height_mm * MM,
            top: p.top_mm * MM,
            bottom: p.bottom_mm * MM,
            left: p.left_mm * MM,
            right: p.right_mm * MM,
        }
    }

    fn content_w(&self) -> f32 {
        (self.w - self.left - self.right).max(20.0)
    }

    fn content_h(&self) -> f32 {
        (self.h - self.top - self.bottom).max(20.0)
    }
}

/// A run of a paragraph's rows on one page.
struct Frag {
    page: usize,
    rows: Range<usize>,
    /// Added to galley coordinates to get document coordinates.
    offset: Vec2,
}

/// Where a picture is painted: in the flow of text, behind it or in front of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    Flow,
    Behind,
    Front,
}

/// A picture as laid out: its box in document coordinates.
struct PicView {
    img: Image,
    rect: Rect,
    layer: Layer,
}

struct ParaView {
    id: BlockId,
    text: String,
    galley: Arc<Galley>,
    frags: Vec<Frag>,
    marker: Option<(Arc<Galley>, Vec2)>,
    /// Text shown but not in the paragraph (a caption's number, footnote marks): at which
    /// source byte, and how many characters.
    virt: Vec<(usize, usize)>,
    /// A picture and where it is, in document coordinates.
    image: Option<PicView>,
    /// The heading a table of contents entry points at.
    toc: Option<BlockId>,
    /// The table cell it sits in: table, row, column.
    cell: Option<(BlockId, usize, usize)>,
    revised: bool,
    page_break: bool,
}

impl ParaView {
    fn y_range(&self, f: &Frag) -> Option<(f32, f32)> {
        let first = self.galley.rows.get(f.rows.start)?;
        let last = self.galley.rows.get(f.rows.end.checked_sub(1)?)?;
        let (mut y0, mut y1) = (
            first.rect().min.y + f.offset.y,
            last.rect().max.y + f.offset.y,
        );
        if let (Some(pv), true) = (&self.image, f.rows.start == 0)
            && pv.layer == Layer::Flow
        {
            y0 = y0.min(pv.rect.min.y);
            y1 = y1.max(pv.rect.max.y);
        }
        Some((y0, y1))
    }

    fn frag_of_row(&self, row: usize) -> Option<&Frag> {
        self.frags
            .iter()
            .find(|f| f.rows.contains(&row))
            .or(self.frags.last())
    }

    /// The display character a source byte offset is at: after any shown text at it.
    fn disp(&self, byte: usize) -> usize {
        byte_to_char(&self.text, byte)
            + self
                .virt
                .iter()
                .filter(|(at, _)| *at <= byte)
                .map(|(_, n)| n)
                .sum::<usize>()
    }

    /// The source byte offset of a display character; inside shown text, its anchor.
    fn src(&self, c: usize) -> usize {
        let mut extra = 0;
        for &(at, n) in &self.virt {
            let start = byte_to_char(&self.text, at) + extra;
            if c < start {
                break;
            }
            if c < start + n {
                return at;
            }
            extra += n;
        }
        char_to_byte(&self.text, c.saturating_sub(extra))
    }

    fn cursor(&self, offset: usize) -> CCursor {
        CCursor {
            index: CharIndex(self.disp(offset)),
            prefer_next_row: true,
        }
    }

    fn pos(&self, c: CCursor) -> Pos {
        Pos {
            para: self.id,
            offset: self.src(c.index.0),
        }
    }
}

/// A table cell being laid out: its column, the columns it spans, whether it carries on the
/// cell above, and its paragraphs with their height so far and alignment anchor.
type ShownCell = (usize, f32, bool, Vec<(ParaView, f32, f32)>);

/// Footnotes at the foot of one page.
#[derive(Default)]
struct PageNotes {
    galleys: Vec<Arc<Galley>>,
    height: f32,
}

/// Every paragraph laid out and placed on pages, in document coordinates: page `k` starts at
/// `y = k * (page height + gap)`, `x = 0` is the page's left edge.
struct Layout {
    geo: Geo,
    paras: Vec<ParaView>,
    pages: usize,
    zoom: f32,
    /// Table cells, in document coordinates; whether each carries on the cell above (its top
    /// edge is not drawn) and is in the last row (its bottom edge is; others get theirs from
    /// the cell below).
    cells: Vec<(Rect, bool, bool)>,
    notes: Vec<PageNotes>,
    /// The page (from 0) each paragraph starts on.
    page_of: HashMap<BlockId, usize>,
    /// The document's body font and size.
    base: Base,
    /// Boxes of pictures with square wrapping, by page: text goes beside them.
    floats: Vec<(usize, Rect)>,
}

fn byte_to_char(text: &str, b: usize) -> usize {
    text.get(..b).map_or(0, |t| t.chars().count())
}

fn char_to_byte(text: &str, c: usize) -> usize {
    text.char_indices().nth(c).map_or(text.len(), |(b, _)| b)
}

fn text_format(e: &Effective, fonts: &Fonts, z: f32, spacing: f32) -> egui::TextFormat {
    let base = e.size_pt * PX_PER_PT * z;
    let small = e.vert != VertAlign::Baseline;
    let size = if small { base * 0.65 } else { base };
    let face = fonts.face(&e.font, e.bold, e.italic);
    let color = e.color.map_or(Color32::BLACK, theme::rgb);
    let deco = Stroke::new((size / 16.0).max(1.0), color);
    egui::TextFormat {
        font_id: FontId::new(size, face.family),
        line_height: (!small).then_some(base * LINE_EM * spacing),
        color,
        background: e.highlight.map_or(Color32::TRANSPARENT, theme::rgb),
        expand_bg: 0.0,
        italics: face.fake_italic,
        underline: if e.underline { deco } else { Stroke::NONE },
        strikethrough: if e.strike { deco } else { Stroke::NONE },
        valign: if e.vert == VertAlign::Super {
            Align::TOP
        } else {
            Align::BOTTOM
        },
        ..Default::default()
    }
}

/// The page's own look from the Design tab: its border and its watermark, under the text.
fn paint_design(painter: &Painter, fonts: &Fonts, st: &vw_doc::Settings, page: Rect, z: f32) {
    let d = &st.design;
    if let Some(b) = d.border {
        // As Word draws it: 24 pt in from the edge of the paper.
        let inset = 24.0 * PX_PER_PT * z;
        let w = (b.width_pt * PX_PER_PT * z).max(1.0);
        let ink = Stroke::new(w, theme::rgb(b.color));
        let r = page.shrink(inset);
        painter.rect_stroke(r, 0, ink, StrokeKind::Inside);
        if b.line == BorderLine::Double {
            painter.rect_stroke(r.shrink(w * 3.0), 0, ink, StrokeKind::Inside);
        }
    }
    if let Some(wm) = &d.watermark {
        let e = effective_format_in(&st.base, None, &vw_doc::TextFormat::default());
        let family = fonts.face(&e.font, true, false).family;
        let [r, g, b] = wm.color;
        let color = Color32::from_rgba_unmultiplied(r, g, b, 110);
        let probe =
            painter.layout_no_wrap(wm.text.clone(), FontId::new(100.0, family.clone()), color);
        // Across most of the page, as Word fits it, but never taller than a quarter of it.
        let room = page.width() * if wm.diagonal { 0.85 } else { 0.75 };
        let size = (100.0 * room / probe.size().x.max(1.0)).min(page.height() * 0.25);
        let galley = painter.layout_no_wrap(wm.text.clone(), FontId::new(size, family), color);
        // Word turns a diagonal watermark by 315°: rising to the right.
        let angle = if wm.diagonal {
            -std::f32::consts::FRAC_PI_4
        } else {
            0.0
        };
        let half = galley.size() / 2.0;
        let (sin, cos) = angle.sin_cos();
        let turned = vec2(half.x * cos - half.y * sin, half.x * sin + half.y * cos);
        painter.add(
            egui::epaint::TextShape::new(page.center() - turned, galley, color).with_angle(angle),
        );
    }
}

/// Text shown in a paragraph that is not part of it.
struct Extra {
    at: usize,
    text: String,
    format: egui::TextFormat,
}

fn author_color(author: &str) -> Color32 {
    if author.starts_with("AI (") {
        INSERTED_AI
    } else {
        INSERTED
    }
}

fn para_job(
    p: &Paragraph,
    base: &Base,
    fonts: &Fonts,
    z: f32,
    width: f32,
    extras: &[Extra],
) -> LayoutJob {
    let spacing = p.props().line_spacing.unwrap_or(DEFAULT_LINE);
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    // The first line starts further in (a hanging first line is laid out flush).
    let mut lead = p
        .props()
        .first_line_pt
        .filter(|pt| *pt > 0.0 && p.props().list.is_none())
        .map_or(0.0, |pt| pt * PX_PER_PT * z);
    job.keep_trailing_whitespace = true;
    if !p.image().is_some_and(picture::flows) {
        match p.props().align {
            ParaAlign::Left => {}
            ParaAlign::Center => job.halign = Align::Center,
            ParaAlign::Right => job.halign = Align::RIGHT,
            ParaAlign::Justify => job.justify = true,
        }
    }
    let spans = p.spans();
    let len = p.text().len();
    let mut points: Vec<usize> = vec![0, len];
    points.extend(spans.iter().flat_map(|(r, _)| [r.start, r.end]));
    points.extend(
        p.revisions()
            .iter()
            .filter_map(|r| r.kind.range())
            .flat_map(|r| [r.start, r.end]),
    );
    points.extend(extras.iter().map(|x| x.at));
    points.retain(|x| *x <= len && p.text().is_char_boundary(*x));
    points.sort_unstable();
    points.dedup();
    let push_extras = |job: &mut LayoutJob, at: usize, lead: &mut f32| {
        for x in extras.iter().filter(|x| x.at == at) {
            job.append(&x.text, std::mem::take(lead), x.format.clone());
        }
    };
    if len == 0 {
        push_extras(&mut job, 0, &mut lead);
        let e = effective_format_in(base, p.style(), p.format());
        job.append("", lead, text_format(&e, fonts, z, spacing));
        return job;
    }
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        push_extras(&mut job, a, &mut lead);
        let f = spans
            .iter()
            .find(|(r, _)| r.contains(&a))
            .map(|(_, f)| (*f).clone())
            .unwrap_or_default();
        let e = effective_format_in(base, p.style(), &f);
        let mut tf = text_format(&e, fonts, z, spacing);
        if f.link.is_some() {
            tf.color = LINK;
            tf.underline = Stroke::new(1.0, LINK);
        }
        match mark_at(p, &(a..b)) {
            Some((Mark::Removed, author)) => {
                tf.color = author_color(author);
                tf.strikethrough = Stroke::new(1.0, tf.color);
            }
            Some((Mark::Added, author)) => {
                tf.color = author_color(author);
                tf.underline = Stroke::new(1.0, tf.color);
            }
            // The new format shows as it will be; the bar in the margin tells of the change.
            Some((Mark::Restyled, _)) | None => {}
        }
        job.append(
            p.text().get(a..b).unwrap_or_default(),
            std::mem::take(&mut lead),
            tf,
        );
    }
    push_extras(&mut job, len, &mut lead);
    job
}

/// What the layout needs from the document beyond each paragraph.
struct Numbers<'a> {
    /// Each paragraph's footnotes in order, with their numbers.
    notes: HashMap<BlockId, Vec<(usize, &'a Footnote)>>,
    captions: HashMap<String, u32>,
}

impl<'a> Numbers<'a> {
    fn of(doc: &'a Document) -> Numbers<'a> {
        let mut notes: HashMap<BlockId, Vec<(usize, &Footnote)>> = HashMap::new();
        for (i, n) in doc.notes_in_order().into_iter().enumerate() {
            notes.entry(n.para).or_default().push((i + 1, n));
        }
        Numbers {
            notes,
            captions: HashMap::new(),
        }
    }

    fn notes_of(&self, id: BlockId) -> &[(usize, &'a Footnote)] {
        self.notes.get(&id).map_or(&[], Vec::as_slice)
    }
}

impl Layout {
    fn build(painter: &Painter, doc: &Document, fonts: &Fonts, z: f32) -> Layout {
        let geo = Geo::of(doc);
        let mut numbers = Numbers::of(doc);
        let mut l = Layout {
            geo,
            paras: Vec::new(),
            pages: 1,
            zoom: z,
            cells: Vec::new(),
            notes: vec![PageNotes::default()],
            page_of: HashMap::new(),
            base: doc.settings().base.clone(),
            floats: Vec::new(),
        };
        let mut page = 0;
        let mut y = 0.0;
        let mut counters = [0u32; 9];
        for b in doc.blocks() {
            match b {
                Block::Para(p) => {
                    l.body_para(
                        painter,
                        fonts,
                        p,
                        &mut numbers,
                        &mut counters,
                        &mut page,
                        &mut y,
                    );
                }
                Block::Table(t) => {
                    counters = [0; 9];
                    let cols = t.cols().max(1);
                    let col_w = geo.content_w() * z / cols as f32;
                    let content_h = geo.content_h() * z;
                    for (r, row) in t.rows().iter().enumerate() {
                        let mut cells: Vec<ShownCell> = Vec::new();
                        let mut row_h: f32 = 0.0;
                        for (c, cell) in row.iter().enumerate() {
                            if cell.span() == 0 {
                                continue;
                            }
                            let span = f32::from(cell.span());
                            let mut stack = Vec::new();
                            let mut h = 0.0;
                            for p in cell.paragraphs() {
                                let width = (col_w * span - 2.0 * CELL_PAD * z).max(10.0);
                                let (extras, virt) = extras_of(p, &l.base, fonts, z, &mut numbers);
                                let galley = painter
                                    .layout_job(para_job(p, &l.base, fonts, z, width, &extras));
                                let gh = galley
                                    .rect
                                    .height()
                                    .max(galley.rows.first().map_or(0.0, |r| r.rect().height()));
                                let anchor = match p.props().align {
                                    ParaAlign::Left | ParaAlign::Justify => 0.0,
                                    ParaAlign::Center => width / 2.0,
                                    ParaAlign::Right => width,
                                };
                                let v = ParaView {
                                    id: p.id(),
                                    text: p.text().to_owned(),
                                    galley,
                                    frags: Vec::new(),
                                    marker: None,
                                    virt,
                                    image: None,
                                    toc: None,
                                    cell: Some((t.id(), r, c)),
                                    revised: !p.revisions().is_empty(),
                                    page_break: false,
                                };
                                stack.push((v, h, anchor));
                                h += gh;
                            }
                            row_h = row_h.max(h + 2.0 * CELL_PAD * z);
                            cells.push((c, span, cell.merged_down(), stack));
                        }
                        if y > 0.0 && y + row_h > content_h - l.notes_h(page) {
                            page += 1;
                            y = 0.0;
                        }
                        let top = page as f32 * l.page_span() + geo.top * z + y;
                        for (c, span, down, stack) in cells {
                            let x0 = geo.left * z + c as f32 * col_w;
                            l.cells.push((
                                Rect::from_min_size(pos2(x0, top), vec2(col_w * span, row_h)),
                                down,
                                r + 1 == t.rows().len(),
                            ));
                            for (mut v, dy, anchor) in stack {
                                let base = v.galley.rows.first().map_or(0.0, |r| r.rect().min.y);
                                v.frags.push(Frag {
                                    page,
                                    rows: 0..v.galley.rows.len(),
                                    offset: vec2(
                                        x0 + CELL_PAD * z + anchor,
                                        top + CELL_PAD * z + dy - base,
                                    ),
                                });
                                l.page_of.insert(v.id, page);
                                l.cell_notes(painter, fonts, z, v.id, page, &numbers);
                                l.paras.push(v);
                            }
                        }
                        y += row_h;
                    }
                    y += AFTER_PT * PX_PER_PT * z;
                }
            }
        }
        l.pages = page + 1;
        while l.notes.len() < l.pages {
            l.notes.push(PageNotes::default());
        }
        l
    }

    fn notes_h(&self, page: usize) -> f32 {
        self.notes.get(page).map_or(0.0, |n| n.height)
    }

    fn note_galley(
        painter: &Painter,
        fonts: &Fonts,
        z: f32,
        width: f32,
        n: usize,
        text: &str,
    ) -> Arc<Galley> {
        let e = effective_format(Some("FootnoteText"), &vw_doc::TextFormat::default());
        let mut job = LayoutJob::default();
        job.wrap.max_width = width;
        let mut sup = text_format(&e, fonts, z, 1.0);
        sup.font_id.size *= 0.7;
        sup.valign = Align::TOP;
        job.append(&n.to_string(), 0.0, sup);
        let mut f = text_format(&e, fonts, z, 1.0);
        f.font_id.size = NOTE_PT * PX_PER_PT * z;
        job.append(&format!(" {text}"), 0.0, f);
        painter.layout_job(job)
    }

    fn add_note(&mut self, page: usize, g: Arc<Galley>, z: f32) {
        while self.notes.len() <= page {
            self.notes.push(PageNotes::default());
        }
        let n = &mut self.notes[page];
        if n.galleys.is_empty() {
            n.height += 10.0 * z;
        }
        n.height += g.rect.height() + 2.0 * z;
        n.galleys.push(g);
    }

    #[allow(clippy::too_many_arguments)]
    fn cell_notes(
        &mut self,
        painter: &Painter,
        fonts: &Fonts,
        z: f32,
        id: BlockId,
        page: usize,
        numbers: &Numbers<'_>,
    ) {
        let width = self.geo.content_w() * z;
        for (k, n) in numbers.notes_of(id) {
            let g = Self::note_galley(painter, fonts, z, width, *k, &n.text);
            self.add_note(page, g, z);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn body_para(
        &mut self,
        painter: &Painter,
        fonts: &Fonts,
        p: &Paragraph,
        numbers: &mut Numbers<'_>,
        counters: &mut [u32; 9],
        page: &mut usize,
        y: &mut f32,
    ) {
        let z = self.zoom;
        let geo = self.geo;
        let content_w = geo.content_w() * z;
        let content_h = geo.content_h() * z;
        let page_span = self.page_span();
        let props = p.props();
        if props.page_break_before && *y > 0.0 {
            *page += 1;
            *y = 0.0;
        }
        let level = usize::from(props.indent.min(8));
        let indent = f32::from(props.indent) * INDENT_STEP;
        let list_pad = if props.list.is_some() {
            LIST_TEXT_X
        } else {
            0.0
        };
        let toc_indent = match p.style() {
            Some("TOC2") => 24.0,
            Some("TOC3") => 48.0,
            _ => 0.0,
        };
        let left = (indent + list_pad + toc_indent) * z;
        let reserve = if props.toc.is_some() {
            TOC_NUMBER_W * z
        } else {
            0.0
        };
        let width = (content_w - left - reserve).max(40.0 * z);
        // A picture out of the flow of text sits where it was put; text goes beside a square one.
        let space = if *y > 0.0 {
            props
                .space_before
                .unwrap_or_else(|| style_of(p.style()).map_or(0.0, |s| s.before_pt))
                * PX_PER_PT
                * z
        } else {
            0.0
        };
        let para_top = *page as f32 * page_span + geo.top * z + *y + space;
        let float = p.image().filter(|i| !picture::flows(i)).map(|img| {
            let (bw, bh) = img.box_size();
            let from = match img.from_top {
                FromTop::Paragraph => para_top,
                FromTop::Page => *page as f32 * page_span,
            };
            let rect = Rect::from_min_size(
                pos2(
                    geo.left * z + img.offset[0] * PX_PER_PT * z,
                    from + img.offset[1] * PX_PER_PT * z,
                ),
                vec2(bw * PX_PER_PT * z, bh * PX_PER_PT * z),
            );
            if img.wrap == Wrap::Square {
                self.floats.push((*page, rect));
            }
            let layer = if img.wrap == Wrap::Behind {
                Layer::Behind
            } else {
                Layer::Front
            };
            PicView {
                img: img.clone(),
                rect,
                layer,
            }
        });
        let (left, width) = self.beside_floats(*page, para_top, left, width);
        let (extras, virt) = extras_of(p, &self.base, fonts, z, numbers);
        let galley = painter.layout_job(para_job(p, &self.base, fonts, z, width, &extras));
        let before_pt = props
            .space_before
            .unwrap_or_else(|| style_of(p.style()).map_or(0.0, |s| s.before_pt));
        if *y > 0.0 {
            *y += before_pt * PX_PER_PT * z;
        }
        // A picture in the flow: scaled down to the text width, aligned like the paragraph, or
        // where it was dragged across the line when text stops above and below it.
        let mut image = None;
        let mut img_h = 0.0;
        let mut img_w = 0.0;
        let flow = p.image().filter(|i| picture::flows(i));
        if let Some(img) = flow {
            let (bw, bh) = img.box_size();
            let (mut w, mut h) = (bw * PX_PER_PT * z, bh * PX_PER_PT * z);
            if w > content_w - left {
                h *= (content_w - left) / w;
                w = content_w - left;
            }
            if *y > 0.0 && *y + h > content_h - self.notes_h(*page) {
                *page += 1;
                *y = 0.0;
            }
            let room = content_w - left - w;
            let x = geo.left * z
                + left
                + if img.wrap == Wrap::TopBottom {
                    (img.offset[0] * PX_PER_PT * z).clamp(0.0, room.max(0.0))
                } else {
                    match props.align {
                        ParaAlign::Left | ParaAlign::Justify => 0.0,
                        ParaAlign::Center => room / 2.0,
                        ParaAlign::Right => room,
                    }
                };
            let top = *page as f32 * page_span + geo.top * z + *y;
            image = Some(PicView {
                img: img.clone(),
                rect: Rect::from_min_size(pos2(x, top), vec2(w, h)),
                layer: Layer::Flow,
            });
            img_h = h;
            img_w = x + w;
        }
        let image = image.or(float);
        let anchor = if flow.is_some() {
            0.0
        } else {
            match props.align {
                ParaAlign::Left | ParaAlign::Justify => 0.0,
                ParaAlign::Center => width / 2.0,
                ParaAlign::Right => width,
            }
        };
        let mut x = geo.left * z + left + anchor;
        let top =
            |page: usize, y0: f32, base: f32| page as f32 * page_span + geo.top * z + y0 - base;
        let mut frags = Vec::new();
        let mut start = 0;
        let mut y0 = *y;
        if flow.is_some() {
            if p.text().is_empty() {
                // The caret sits at the picture's bottom right.
                let row_h = galley.rows.first().map_or(0.0, |r| r.rect().height());
                y0 += (img_h - row_h).max(0.0);
                x = img_w + 2.0 * z;
            } else {
                y0 += img_h;
            }
        }
        // Footnotes marked in each row go to the foot of the page the row is on.
        let width_notes = content_w;
        let mut row_notes: Vec<Vec<Arc<Galley>>> = vec![Vec::new(); galley.rows.len()];
        let view_for_disp = |b: usize| {
            byte_to_char(p.text(), b)
                + virt
                    .iter()
                    .filter(|(at, _)| *at <= b)
                    .map(|(_, n)| n)
                    .sum::<usize>()
        };
        for (k, n) in numbers.notes_of(p.id()) {
            let c = view_for_disp(n.at).saturating_sub(1);
            let row = galley
                .layout_from_cursor(CCursor {
                    index: CharIndex(c),
                    prefer_next_row: false,
                })
                .row
                .min(galley.rows.len().saturating_sub(1));
            if let Some(slot) = row_notes.get_mut(row) {
                slot.push(Self::note_galley(
                    painter,
                    fonts,
                    z,
                    width_notes,
                    *k,
                    &n.text,
                ));
            }
        }
        let mut base = galley.rows.first().map_or(0.0, |r| r.rect().min.y);
        for (i, row) in galley.rows.iter().enumerate() {
            let r = row.rect();
            let extra: f32 = row_notes[i]
                .iter()
                .map(|g| g.rect.height() + 2.0 * z)
                .sum::<f32>()
                + if row_notes[i].is_empty()
                    || !self.notes.get(*page).is_none_or(|n| n.galleys.is_empty())
                {
                    0.0
                } else {
                    10.0 * z
                };
            if y0 + (r.max.y - base) + self.notes_h(*page) + extra > content_h
                && (i > start || y0 > 0.0)
            {
                if i > start {
                    frags.push(Frag {
                        page: *page,
                        rows: start..i,
                        offset: vec2(x, top(*page, y0, base)),
                    });
                }
                *page += 1;
                start = i;
                y0 = 0.0;
                base = r.min.y;
            }
            for g in std::mem::take(&mut row_notes[i]) {
                self.add_note(*page, g, z);
            }
        }
        frags.push(Frag {
            page: *page,
            rows: start..galley.rows.len(),
            offset: vec2(x, top(*page, y0, base)),
        });
        let bottom = galley.rows.last().map_or(0.0, |r| r.rect().max.y);
        let after_pt = props.space_after.unwrap_or(AFTER_PT);
        *y = y0 + (bottom - base) + after_pt * PX_PER_PT * z;

        let label = match props.list {
            Some(ListKind::Number) => {
                counters[level] += 1;
                counters.iter_mut().skip(level + 1).for_each(|c| *c = 0);
                Some(format!("{}.", counters[level]))
            }
            Some(ListKind::Bullet) => {
                counters.iter_mut().skip(level + 1).for_each(|c| *c = 0);
                Some(["•", "◦", "▪"][level % 3].to_owned())
            }
            None => {
                *counters = [0; 9];
                None
            }
        };
        let marker = label.and_then(|label| {
            let f = frags.first()?;
            let row = galley.rows.get(f.rows.start)?;
            let e = effective_format_in(&self.base, p.style(), &p.format_at(0));
            let spacing = props.line_spacing.unwrap_or(DEFAULT_LINE);
            let mut job = LayoutJob::default();
            job.append(&label, 0.0, text_format(&e, fonts, z, spacing));
            let g = painter.layout_job(job);
            let at = vec2(
                geo.left * z + (indent + LIST_MARKER_X) * z,
                f.offset.y + row.rect().min.y,
            );
            Some((g, at))
        });
        if let Some(f) = frags.first() {
            self.page_of.insert(p.id(), f.page);
        }
        self.paras.push(ParaView {
            id: p.id(),
            text: p.text().to_owned(),
            galley,
            frags,
            marker,
            virt,
            image,
            toc: props.toc,
            cell: None,
            revised: !p.revisions().is_empty(),
            page_break: props.page_break_before,
        });
    }

    /// Narrows a paragraph whose top is beside a picture with square wrapping: the text goes
    /// on the side of the picture with more room. Takes and gives the left indent and width.
    fn beside_floats(&self, page: usize, top: f32, left: f32, width: f32) -> (f32, f32) {
        let z = self.zoom;
        let x0 = self.geo.left * z;
        // Word keeps about 9 pt between the picture and the text beside it.
        let gap = 9.0 * PX_PER_PT * z;
        let (mut l, mut r) = (x0 + left, x0 + left + width);
        for (p, f) in &self.floats {
            if *p != page || top < f.min.y - 1.0 || top >= f.max.y {
                continue;
            }
            if f.min.x - gap - l >= r - (f.max.x + gap) {
                r = r.min(f.min.x - gap);
            } else {
                l = l.max(f.max.x + gap);
            }
        }
        if r - l < 40.0 * z {
            return (left, width);
        }
        (l - x0, r - l)
    }

    /// The picture under a point in document coordinates, the one in front first, and its box.
    fn picture_at(&self, p: Pos2) -> Option<(BlockId, Rect)> {
        [Layer::Front, Layer::Flow, Layer::Behind]
            .into_iter()
            .find_map(|layer| {
                self.paras.iter().rev().find_map(|v| {
                    let pv = v.image.as_ref()?;
                    (pv.layer == layer && pv.rect.contains(p)).then_some((v.id, pv.rect))
                })
            })
    }

    fn picture_rect(&self, id: BlockId) -> Option<Rect> {
        self.find(id)?.1.image.as_ref().map(|pv| pv.rect)
    }

    fn page_span(&self) -> f32 {
        (self.geo.h + GAP) * self.zoom
    }

    fn height(&self) -> f32 {
        self.pages as f32 * self.page_span() - GAP * self.zoom
    }

    fn find(&self, id: BlockId) -> Option<(usize, &ParaView)> {
        self.paras.iter().enumerate().find(|(_, v)| v.id == id)
    }

    /// The caret's rectangle in document coordinates, and its page.
    fn caret(&self, pos: Pos) -> Option<(Rect, usize)> {
        let (_, v) = self.find(pos.para)?;
        let c = v.cursor(pos.offset);
        let r = v.galley.pos_from_cursor(c);
        let row = v.galley.layout_from_cursor(c).row;
        let f = v.frag_of_row(row)?;
        Some((r.translate(f.offset), f.page))
    }

    /// The caret position nearest a point in document coordinates.
    fn hit(&self, p: Pos2) -> Option<Pos> {
        let page = ((p.y / self.page_span()).floor().max(0.0) as usize).min(self.pages - 1);
        let mut best: Option<(bool, f32, f32, &ParaView, &Frag)> = None;
        for v in &self.paras {
            for f in &v.frags {
                let Some((y0, y1)) = v.y_range(f) else {
                    continue;
                };
                let d = if p.y < y0 {
                    y0 - p.y
                } else if p.y > y1 {
                    p.y - y1
                } else {
                    0.0
                };
                // In a table, the cell under the pointer wins over one beside it.
                let dx = match v.cell {
                    Some(_) => {
                        let (x0, x1) = (
                            f.offset.x - 2.0 * CELL_PAD,
                            f.offset.x + v.galley.rect.width().max(8.0),
                        );
                        if p.x < x0 {
                            x0 - p.x
                        } else if p.x > x1 {
                            (p.x - x1) * 0.1
                        } else {
                            0.0
                        }
                    }
                    None => 0.0,
                };
                let other_page = f.page != page;
                if best.is_none_or(|(o, bd, bx, _, _)| (other_page, d + dx) < (o, bd + bx)) {
                    best = Some((other_page, d, dx, v, f));
                }
            }
        }
        let (_, _, _, v, f) = best?;
        let first = v.galley.rows.get(f.rows.start)?.rect().min.y + f.offset.y;
        let last = v.galley.rows.get(f.rows.end.checked_sub(1)?)?.rect().max.y + f.offset.y;
        let y = p.y.clamp(first + 0.5, (last - 0.5).max(first + 0.5)) - f.offset.y;
        let c = v.galley.cursor_from_pos(vec2(p.x - f.offset.x, y));
        Some(v.pos(c))
    }

    fn row_edge(&self, pos: Pos, end: bool) -> Option<Pos> {
        let (_, v) = self.find(pos.para)?;
        let c = v.cursor(pos.offset);
        let c = if end {
            v.galley.cursor_end_of_row(&c)
        } else {
            v.galley.cursor_begin_of_row(&c)
        };
        Some(v.pos(c))
    }

    /// The paragraph to go to from a table cell's edge: the cell above or below, or out of
    /// the table.
    fn cell_neighbour(&self, i: usize, down: bool) -> Option<usize> {
        let (t, r, c) = self.paras.get(i)?.cell?;
        let want = if down { r + 1 } else { r.checked_sub(1)? };
        let in_cell: Vec<usize> = self
            .paras
            .iter()
            .enumerate()
            .filter(|(_, v)| v.cell == Some((t, want, c)))
            .map(|(k, _)| k)
            .collect();
        if down {
            in_cell.first().copied()
        } else {
            in_cell.last().copied()
        }
    }

    /// One row up or down, keeping the column `x` (document coordinates).
    fn vertical(&self, pos: Pos, down: bool, x: Option<f32>) -> Option<(Pos, f32)> {
        let (i, v) = self.find(pos.para)?;
        let (caret, _) = self.caret(pos)?;
        let x = x.unwrap_or(caret.center().x);
        let row = v.galley.layout_from_cursor(v.cursor(pos.offset)).row;
        let leave_cell = |down: bool| -> Option<usize> {
            let (t, ..) = v.cell?;
            match self.cell_neighbour(i, down) {
                Some(k) => Some(k),
                None => {
                    // Out of the table: the paragraph before or after it.
                    if down {
                        self.paras
                            .iter()
                            .enumerate()
                            .skip(i + 1)
                            .find(|(_, w)| w.cell.is_none_or(|(u, ..)| u != t))
                            .map(|(k, _)| k)
                    } else {
                        self.paras
                            .iter()
                            .enumerate()
                            .take(i)
                            .rev()
                            .find(|(_, w)| w.cell.is_none_or(|(u, ..)| u != t))
                            .map(|(k, _)| k)
                    }
                }
            }
        };
        let target = if down {
            if row + 1 < v.galley.rows.len() {
                Some((i, row + 1))
            } else if v.cell.is_some() && self.paras.get(i + 1).is_none_or(|w| w.cell != v.cell) {
                leave_cell(true).map(|k| (k, 0))
            } else {
                self.paras.get(i + 1).map(|_| (i + 1, 0))
            }
        } else if row > 0 {
            Some((i, row - 1))
        } else if v.cell.is_some()
            && i.checked_sub(1)
                .and_then(|j| self.paras.get(j))
                .is_none_or(|w| w.cell != v.cell)
        {
            leave_cell(false)
                .and_then(|k| Some((k, self.paras.get(k)?.galley.rows.len().checked_sub(1)?)))
        } else {
            i.checked_sub(1)
                .and_then(|j| Some((j, self.paras.get(j)?.galley.rows.len().checked_sub(1)?)))
        };
        let Some((j, row)) = target else {
            let edge = if down { v.text.len() } else { 0 };
            return Some((
                Pos {
                    para: v.id,
                    offset: edge,
                },
                x,
            ));
        };
        let w = self.paras.get(j)?;
        let f = w.frag_of_row(row)?;
        let r = w.galley.rows.get(row)?.rect();
        let c = w.galley.cursor_from_pos(vec2(x - f.offset.x, r.center().y));
        Some((w.pos(c), x))
    }

    /// Rectangles covering bytes `range` of a paragraph, in document coordinates; with
    /// `mark_end`, a little past the end of its last row (a selected paragraph break).
    fn range_rects(&self, id: BlockId, range: Range<usize>, mark_end: bool) -> Vec<Rect> {
        let Some((_, v)) = self.find(id) else {
            return Vec::new();
        };
        let (ca, cb) = (v.disp(range.start), v.disp(range.end));
        let mut first_char = 0;
        let rows = v.galley.rows.len();
        let mut out = Vec::new();
        for (ri, row) in v.galley.rows.iter().enumerate() {
            let count = row.char_count_including_newline().0;
            let (a, b) = (ca.max(first_char), cb.min(first_char + count));
            let mark = mark_end && ri + 1 == rows;
            if a < b || (mark && a <= b && cb >= first_char) {
                let x0 = v
                    .galley
                    .pos_from_cursor(CCursor {
                        index: CharIndex(a),
                        prefer_next_row: true,
                    })
                    .min
                    .x;
                let mut x1 = v
                    .galley
                    .pos_from_cursor(CCursor {
                        index: CharIndex(b),
                        prefer_next_row: false,
                    })
                    .min
                    .x;
                if mark {
                    x1 += 5.0 * self.zoom;
                }
                if let Some(f) = v.frag_of_row(ri) {
                    let y = row.rect().y_range();
                    out.push(Rect::from_x_y_ranges(x0..=x1, y).translate(f.offset));
                }
            }
            first_char += count;
        }
        out
    }

    /// Where each heading starts, as page numbers from 1.
    fn heading_pages(&self, doc: &Document) -> HashMap<BlockId, u32> {
        doc.paragraphs()
            .filter(|p| p.heading_level().is_some())
            .filter_map(|p| Some((p.id(), *self.page_of.get(&p.id())? as u32 + 1)))
            .collect()
    }
}

/// Shown-only text of a paragraph: a caption's label and number, footnote marks.
fn extras_of(
    p: &Paragraph,
    base: &Base,
    fonts: &Fonts,
    z: f32,
    numbers: &mut Numbers<'_>,
) -> (Vec<Extra>, Vec<(usize, usize)>) {
    let mut extras = Vec::new();
    if let Some(label) = &p.props().caption {
        let n = numbers.captions.entry(label.clone()).or_insert(0);
        *n += 1;
        let e = effective_format_in(base, p.style(), &p.format_at(0));
        let mut f = text_format(&e, fonts, z, p.props().line_spacing.unwrap_or(DEFAULT_LINE));
        f.font_id = FontId::new(f.font_id.size, fonts.face(&e.font, true, e.italic).family);
        extras.push(Extra {
            at: 0,
            text: format!("{label} {n}. "),
            format: f,
        });
    }
    for (k, n) in numbers.notes_of(p.id()) {
        let e = effective_format_in(base, p.style(), &p.format_at(n.at));
        let mut f = text_format(&e, fonts, z, p.props().line_spacing.unwrap_or(DEFAULT_LINE));
        f.font_id.size *= 0.65;
        f.valign = Align::TOP;
        f.line_height = None;
        f.color = LINK;
        extras.push(Extra {
            at: n.at,
            text: k.to_string(),
            format: f,
        });
    }
    extras.sort_by_key(|x| x.at);
    let virt = extras
        .iter()
        .map(|x| (x.at, x.text.chars().count()))
        .collect();
    (extras, virt)
}

/// What the page reports to the window each frame.
#[derive(Debug, Default)]
pub struct Output {
    pub error: Option<String>,
    /// A mouse selection just ended with something selected (for the format painter).
    pub mouse_selected: bool,
    pub caret_page: usize,
    pub pages: usize,
    pub escape: bool,
    /// The header or footer was double-clicked.
    pub edit_header: bool,
    /// The page itself, for a menu on it.
    pub response: Option<Response>,
    /// The size of the visible area, and of a page at 100 %, for the zoom to fit.
    pub view: Vec2,
    pub page_px: Vec2,
    /// Where the caret is on screen, when it is in sight.
    pub caret_rect: Option<Rect>,
}

/// Said when a link is not a web or mail address.
pub const NOT_OPENED: &str = "Chỉ mở được liên kết web hoặc thư điện tử.";

enum Outcome {
    None,
    Moved,
    Edited,
}

/// State of the page view between frames.
pub struct PageView {
    pub id: egui::Id,
    want_x: Option<f32>,
    dragging: bool,
    preedit: String,
    last_input: f64,
    scroll_to_caret: bool,
    /// Pictures decoded for display, by the address and length of their bytes.
    textures: HashMap<(usize, usize), Option<TextureHandle>>,
    /// Where each heading starts, from the last layout: for the table of contents in a file.
    pub heading_pages: HashMap<BlockId, u32>,
    /// The page, from 1, each paragraph starts on, from the last layout.
    pub para_pages: HashMap<BlockId, usize>,
    /// Show paragraph marks and page breaks.
    pub show_marks: bool,
    /// Show which text was written by AI.
    pub show_ai: bool,
    /// The picture picked with a click (its paragraph), and whether it is being cropped.
    pub picked: Option<BlockId>,
    pub cropping: bool,
    grab: Option<Grab>,
}

/// A picture held with the mouse: by a handle or by itself, where the press was, and its box
/// on screen then.
#[derive(Debug, Clone, Copy)]
struct Grab {
    id: BlockId,
    handle: Option<usize>,
    from: Pos2,
    rect: Rect,
}

impl Grab {
    /// The box shown while the picture is dragged by `d`.
    fn preview(&self, d: Vec2, cropping: bool) -> Rect {
        match self.handle {
            Some(h) if cropping => picture::crop_box(self.rect, h, d),
            Some(h) => picture::resized(self.rect, h, d),
            None => self.rect.translate(d),
        }
    }
}

impl Default for PageView {
    fn default() -> Self {
        PageView {
            id: egui::Id::unique("vietword-page"),
            want_x: None,
            dragging: false,
            preedit: String::new(),
            last_input: 0.0,
            scroll_to_caret: true,
            textures: HashMap::new(),
            heading_pages: HashMap::new(),
            para_pages: HashMap::new(),
            show_marks: false,
            show_ai: true,
            picked: None,
            cropping: false,
            grab: None,
        }
    }
}

/// The selected text, in document coordinates.
fn selection_rects(layout: &Layout, doc: &Document, ed: &Editor) -> Vec<Rect> {
    if ed.sel.is_empty() {
        return Vec::new();
    }
    let spans = ed.spans(doc);
    let last = spans.len().saturating_sub(1);
    let rects = spans.into_iter().enumerate();
    rects
        .flat_map(|(n, (id, r))| layout.range_rects(id, r, n < last))
        .collect()
}

fn link_at(doc: &Document, pos: Pos) -> Option<String> {
    let p = doc.paragraph(pos.para).ok()?;
    p.spans()
        .into_iter()
        .find(|(r, _)| r.contains(&pos.offset))
        .and_then(|(_, f)| f.link.clone())
}

impl PageView {
    /// What a released drag does to the picture it held: a handle resizes or crops it; the
    /// picture itself moves, an inline one to the paragraph it was dropped on.
    fn drop_picture(
        &mut self,
        s: &mut Session,
        ed: &mut Editor,
        layout: &Layout,
        g: Grab,
        d: Vec2,
        at: Pos2,
    ) -> Result<(), CmdError> {
        let Some(img) = s
            .doc()
            .paragraph(g.id)
            .ok()
            .and_then(|p| p.image().cloned())
        else {
            return Ok(());
        };
        let px = PX_PER_PT * layout.zoom;
        match g.handle {
            Some(h) if self.cropping => {
                let c = picture::cropped(&img, g.rect, h, d);
                ed.picture(
                    s,
                    g.id,
                    "image.crop",
                    serde_json::json!({"left": c[0], "top": c[1], "right": c[2], "bottom": c[3]}),
                )?;
            }
            Some(h) => {
                // The box shown may be scaled down to the text width: sizes follow its change.
                let r = picture::resized(g.rect, h, d);
                let (bw, bh) = img.box_size();
                let (w, hh) = (
                    bw * r.width() / g.rect.width().max(1.0),
                    bh * r.height() / g.rect.height().max(1.0),
                );
                let (w, hh) = if img.rotation % 180 == 90 {
                    (hh, w)
                } else {
                    (w, hh)
                };
                ed.picture(
                    s,
                    g.id,
                    "image.resize",
                    serde_json::json!({"width": w.clamp(1.0, 2000.0), "height": hh.clamp(1.0, 2000.0)}),
                )?;
            }
            None if img.wrap == Wrap::Inline => {
                if let Some(pos) = layout.hit(at).filter(|pos| pos.para != g.id) {
                    let after = s.doc().reference(pos.para).map_err(CmdError::Doc)?;
                    ed.picture(s, g.id, "image.move", serde_json::json!({"after": after}))?;
                    if s.doc().paragraph(g.id).is_ok_and(|p| p.image().is_none()) {
                        self.picked = None;
                    }
                }
            }
            None => {
                let x = img.offset[0] + d.x / px;
                let y = if img.wrap == Wrap::TopBottom {
                    img.offset[1]
                } else {
                    img.offset[1] + d.y / px
                };
                ed.picture(s, g.id, "image.set", serde_json::json!({"x": x, "y": y}))?;
            }
        }
        Ok(())
    }

    /// Keys for the picked picture: Delete or Backspace takes it away, Esc lets it go (or stops
    /// cropping), Enter ends cropping. Typing lets it go and goes to the text.
    fn picture_key(
        &mut self,
        ev: &Event,
        s: &mut Session,
        ed: &mut Editor,
        out: &mut Output,
    ) -> bool {
        let Some(id) = self.picked else {
            return false;
        };
        match ev {
            Event::Key {
                key: Key::Delete | Key::Backspace,
                pressed: true,
                ..
            } => {
                self.picked = None;
                self.cropping = false;
                if let Err(e) = ed.delete_picture(s, id) {
                    out.error = Some(e.message_vi());
                }
                true
            }
            Event::Key {
                key: Key::Escape,
                pressed: true,
                ..
            } => {
                if self.cropping {
                    self.cropping = false;
                } else {
                    self.picked = None;
                }
                true
            }
            Event::Key {
                key: Key::Enter,
                pressed: true,
                ..
            } if self.cropping => {
                self.cropping = false;
                true
            }
            Event::Text(_) => {
                self.picked = None;
                self.cropping = false;
                false
            }
            _ => false,
        }
    }

    /// Paints one picture: its pixels, or a grey box while they cannot be shown.
    fn paint_picture(&mut self, painter: &Painter, ctx: &egui::Context, pv: &PicView, at: Rect) {
        match self.texture(ctx, &pv.img.data) {
            Some(t) => {
                painter.add(egui::Shape::mesh(picture::mesh(t, at, &pv.img)));
            }
            None => {
                painter.rect_filled(at, 0, theme::MUTED);
            }
        }
    }

    /// Asks for the caret to be scrolled into view next frame.
    pub fn reveal_caret(&mut self) {
        self.scroll_to_caret = true;
    }

    fn texture(&mut self, ctx: &egui::Context, data: &Arc<[u8]>) -> Option<egui::TextureId> {
        let key = (Arc::as_ptr(data).cast::<u8>() as usize, data.len());
        let entry = self.textures.entry(key).or_insert_with(|| {
            let img = image::load_from_memory(data).ok()?.to_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            let ci = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
            Some(ctx.load_texture(
                format!("vw-image-{}", key.0),
                ci,
                egui::TextureOptions::LINEAR,
            ))
        });
        entry.as_ref().map(TextureHandle::id)
    }

    #[allow(clippy::too_many_lines)]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        s: &mut Session,
        ed: &mut Editor,
        fonts: &Fonts,
        zoom: &mut f32,
        interactive: bool,
    ) -> Output {
        let mut out = Output::default();
        if !interactive {
            self.dragging = false;
        }
        if interactive && ui.rect_contains_pointer(ui.max_rect()) {
            let zd = ui.input(|i| i.zoom_delta());
            if zd != 1.0 {
                *zoom = (*zoom * zd).clamp(0.3, 4.0);
            }
        }
        out.view = ui.available_size();
        let z = *zoom;
        egui::ScrollArea::both()
            .auto_shrink(false)
            .id_salt("page-scroll")
            .show(ui, |ui| {
                let mut layout = Layout::build(ui.painter(), s.doc(), fonts, z);
                let geo = layout.geo;
                out.page_px = vec2(geo.w, geo.h);
                let page_w = geo.w * z;
                let size = vec2(
                    (page_w + 2.0 * PAD).max(ui.available_width()),
                    layout.height() + 2.0 * PAD,
                );
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let resp = ui.interact(rect, self.id, Sense::click_and_drag());
                let origin = pos2(rect.center().x - page_w / 2.0, rect.min.y + PAD);
                let to_doc = |p: Pos2| pos2(p.x - origin.x, p.y - origin.y);
                let now = ui.input(|i| i.time);

                // Mouse
                let (pressed, down, pointer, mods) = ui.input(|i| {
                    (
                        i.pointer.primary_pressed(),
                        i.pointer.primary_down(),
                        i.pointer.interact_pos(),
                        i.modifiers,
                    )
                });
                let link_under = pointer
                    .filter(|_| resp.hovered())
                    .and_then(|p| layout.hit(to_doc(p)))
                    .and_then(|p| link_at(s.doc(), p));
                let hovered_link = link_under.clone().filter(|_| mods.command);
                if resp.hovered() {
                    let icon = if hovered_link.is_some() {
                        CursorIcon::PointingHand
                    } else {
                        CursorIcon::Text
                    };
                    ui.ctx().set_cursor_icon(icon);
                }
                let in_margin_band = |p: Pos2| {
                    let d = to_doc(p);
                    let y = d.y.rem_euclid(layout.page_span());
                    y < geo.top * z || y > (geo.h - geo.bottom) * z
                };
                if interactive && resp.double_clicked() && pointer.is_some_and(in_margin_band) {
                    out.edit_header = true;
                }
                // Pictures: a press picks one; its handles resize or crop it; dragged, it moves.
                let mut on_picture = false;
                if interactive
                    && pressed
                    && resp.hovered()
                    && let Some(at) = pointer
                {
                    let shift = origin.to_vec2();
                    let by_handle = self
                        .picked
                        .and_then(|id| Some((id, layout.picture_rect(id)?.translate(shift))))
                        .and_then(|(id, r)| Some((id, Some(picture::handle_at(r, at)?), r)));
                    let held = by_handle.or_else(|| {
                        layout
                            .picture_at(to_doc(at))
                            .map(|(id, r)| (id, None, r.translate(shift)))
                    });
                    match held {
                        Some((id, handle, rect)) => {
                            if self.picked != Some(id) {
                                self.cropping = false;
                            }
                            self.picked = Some(id);
                            self.grab = Some(Grab {
                                id,
                                handle,
                                from: at,
                                rect,
                            });
                            on_picture = true;
                            self.dragging = false;
                            resp.request_focus();
                            ed.move_to(
                                s.doc(),
                                Pos {
                                    para: id,
                                    offset: 0,
                                },
                                false,
                            );
                        }
                        None => {
                            self.picked = None;
                            self.cropping = false;
                        }
                    }
                }
                if let Some(g) = self.grab {
                    let d = pointer.unwrap_or(g.from) - g.from;
                    if !down {
                        self.grab = None;
                        if d.length() > 3.0 {
                            let at = pointer.map_or(g.from, to_doc);
                            if let Err(e) = self.drop_picture(s, ed, &layout, g, d, at) {
                                out.error = Some(e.message_vi());
                            }
                            layout = Layout::build(ui.painter(), s.doc(), fonts, z);
                        }
                    }
                }
                if resp.hovered()
                    && let Some(at) = pointer
                {
                    let shift = origin.to_vec2();
                    let handle = self
                        .picked
                        .and_then(|id| layout.picture_rect(id))
                        .and_then(|r| picture::handle_at(r.translate(shift), at));
                    let icon = match handle {
                        Some(0 | 4) => Some(CursorIcon::ResizeNwSe),
                        Some(2 | 6) => Some(CursorIcon::ResizeNeSw),
                        Some(1 | 5) => Some(CursorIcon::ResizeVertical),
                        Some(_) => Some(CursorIcon::ResizeHorizontal),
                        None => layout.picture_at(to_doc(at)).map(|_| CursorIcon::Move),
                    };
                    if let Some(icon) = icon.or(self.grab.map(|_| CursorIcon::Grabbing)) {
                        ui.ctx().set_cursor_icon(icon);
                    }
                }
                if on_picture {
                    // Taken by the picture.
                } else if interactive
                    && pressed
                    && resp.hovered()
                    && let Some(url) = &hovered_link
                {
                    if vw_engine::valid_link(url) {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                    } else {
                        out.error = Some(NOT_OPENED.to_owned());
                    }
                } else if interactive
                    && pressed
                    && resp.hovered()
                    && let Some(p) = pointer.and_then(|p| layout.hit(to_doc(p)))
                {
                    resp.request_focus();
                    ed.move_to(s.doc(), p, mods.shift);
                    self.dragging = true;
                    self.want_x = None;
                    self.last_input = now;
                }
                if self.dragging {
                    if down {
                        if let Some(p) = pointer.and_then(|p| layout.hit(to_doc(p))) {
                            ed.move_to(s.doc(), p, true);
                        }
                        if let Some(p) = pointer {
                            ui.scroll_to_rect(Rect::from_center_size(p, vec2(8.0, 8.0)), None);
                        }
                    } else {
                        self.dragging = false;
                        out.mouse_selected = !ed.sel.is_empty();
                    }
                }
                // The menu is about the selection, so a click elsewhere takes it along.
                if interactive
                    && resp.secondary_clicked()
                    && let Some(p) = pointer.map(to_doc)
                    && !selection_rects(&layout, s.doc(), ed)
                        .iter()
                        .any(|r| r.contains(p))
                    && let Some(p) = layout.hit(p)
                {
                    ed.move_to(s.doc(), p, false);
                    self.want_x = None;
                }
                if self.picked.is_some() {
                    // A click on a picture picks it; it does not select words.
                } else if interactive && resp.triple_clicked() {
                    ed.select_paragraph(s.doc());
                } else if interactive && resp.double_clicked() && !out.edit_header {
                    ed.select_word(s.doc());
                }
                // The real address shows on hover, whatever the linked text says (WRD-F7.5).
                if let Some(url) = &link_under {
                    resp.clone()
                        .on_hover_text(format!("{url}\nCtrl+bấm để mở liên kết"));
                }

                // Keyboard and input method
                if interactive && resp.has_focus() {
                    ui.memory_mut(|m| {
                        m.set_focus_lock_filter(
                            self.id,
                            EventFilter {
                                tab: true,
                                horizontal_arrows: true,
                                vertical_arrows: true,
                                escape: false,
                            },
                        );
                    });
                    let events = ui.input(|i| i.events.clone());
                    let view_h = ui.clip_rect().height();
                    let mut stale = false;
                    for ev in events {
                        if stale && matches!(ev, Event::Key { .. }) {
                            layout = Layout::build(ui.painter(), s.doc(), fonts, z);
                            stale = false;
                        }
                        if self.picture_key(&ev, s, ed, &mut out) {
                            stale = true;
                            continue;
                        }
                        let done = self.event(ev, s, ed, &layout, view_h, ui, &mut out);
                        match done {
                            Ok(Outcome::None) => {}
                            Ok(Outcome::Moved) => {
                                self.scroll_to_caret = true;
                                self.last_input = now;
                            }
                            Ok(Outcome::Edited) => {
                                self.scroll_to_caret = true;
                                self.last_input = now;
                                stale = true;
                            }
                            Err(e) => {
                                out.error = Some(e.message_vi());
                                stale = true;
                            }
                        }
                    }
                    if stale {
                        layout = Layout::build(ui.painter(), s.doc(), fonts, z);
                    }
                }
                ed.fix(s.doc());
                self.heading_pages = layout.heading_pages(s.doc());
                self.para_pages = layout.page_of.iter().map(|(id, p)| (*id, p + 1)).collect();

                // Paint
                let painter = ui.painter().clone();
                let clip = ui.clip_rect();
                let settings = s.doc().settings().clone();
                for k in 0..layout.pages {
                    let r = Rect::from_min_size(
                        origin + vec2(0.0, k as f32 * layout.page_span()),
                        vec2(page_w, geo.h * z),
                    );
                    if !clip.intersects(r) {
                        continue;
                    }
                    painter.add(
                        Shadow {
                            offset: [0, 8],
                            blur: 24,
                            spread: 0,
                            color: Color32::from_black_alpha(16),
                        }
                        .as_shape(r, 4),
                    );
                    painter.add(
                        Shadow {
                            offset: [0, 1],
                            blur: 2,
                            spread: 0,
                            color: Color32::from_black_alpha(10),
                        }
                        .as_shape(r, 4),
                    );
                    let paper = settings.design.page_color.map_or(theme::CARD, theme::rgb);
                    painter.rect_filled(r, 4, paper);
                    painter.rect_stroke(r, 4, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
                    paint_design(&painter, fonts, &settings, r, z);
                    self.paint_header_footer(
                        &painter,
                        fonts,
                        &settings,
                        geo,
                        z,
                        r,
                        k,
                        layout.pages,
                    );
                    self.paint_notes(&painter, &layout, geo, z, r, k);
                }
                for (c, down, last) in &layout.cells {
                    let rr = c.translate(origin.to_vec2());
                    if clip.intersects(rr) {
                        let line = Stroke::new(1.0, GRID);
                        if !down {
                            painter.hline(rr.x_range(), rr.top(), line);
                        }
                        if *last {
                            painter.hline(rr.x_range(), rr.bottom(), line);
                        }
                        painter.vline(rr.left(), rr.y_range(), line);
                        painter.vline(rr.right(), rr.y_range(), line);
                    }
                }
                if self.show_ai {
                    Self::paint_ai(&painter, &layout, s.doc(), origin, &resp);
                }
                // Comments: a soft band under the text they are about.
                for c in s.doc().comments() {
                    for r in layout.range_rects(c.para, c.start..c.end.max(c.start), false) {
                        painter.rect_filled(r.translate(origin.to_vec2()), 0, COMMENT_BG);
                    }
                }
                self.paint_selection(&painter, &layout, s.doc(), ed, origin);
                let ctx = ui.ctx().clone();
                let shift = origin.to_vec2();
                let pictures = |layer: Layer| {
                    layout
                        .paras
                        .iter()
                        .filter_map(move |v| v.image.as_ref().filter(|pv| pv.layer == layer))
                        .map(move |pv| (pv, pv.rect.translate(shift)))
                        .filter(|(_, r)| clip.intersects(*r))
                };
                for (pv, r) in pictures(Layer::Behind) {
                    self.paint_picture(&painter, &ctx, pv, r);
                }
                for v in &layout.paras {
                    if let Some(pv) = v.image.as_ref().filter(|pv| pv.layer == Layer::Flow) {
                        let r = pv.rect.translate(shift);
                        if clip.intersects(r) {
                            self.paint_picture(&painter, &ctx, pv, r);
                        }
                    }
                    for f in &v.frags {
                        let Some((y0, y1)) = v.y_range(f) else {
                            continue;
                        };
                        let band = Rect::from_x_y_ranges(
                            origin.x..=origin.x + page_w,
                            origin.y + y0..=origin.y + y1,
                        );
                        if !clip.intersects(band) {
                            continue;
                        }
                        painter.with_clip_rect(band.intersect(clip)).galley(
                            origin + f.offset,
                            v.galley.clone(),
                            Color32::BLACK,
                        );
                        if v.revised {
                            let x = origin.x + geo.left * z - 10.0 * z;
                            painter.line_segment(
                                [pos2(x, origin.y + y0), pos2(x, origin.y + y1)],
                                Stroke::new(1.5, MARKS),
                            );
                        }
                    }
                    if let Some((g, at)) = &v.marker {
                        painter.galley(origin + *at, g.clone(), Color32::BLACK);
                    }
                    if let Some(h) = v.toc {
                        self.paint_toc_number(&painter, fonts, &layout, v, h, origin, geo, z);
                    }
                    if self.show_marks {
                        Self::paint_marks(&painter, fonts, v, origin, z);
                    }
                }
                for (pv, r) in pictures(Layer::Front) {
                    self.paint_picture(&painter, &ctx, pv, r);
                }
                if let Some(r) = self
                    .picked
                    .and_then(|id| layout.picture_rect(id))
                    .map(|r| r.translate(shift))
                {
                    picture::paint_frame(&painter, r, self.cropping);
                }
                if let Some(g) = self.grab
                    && let Some(at) = pointer
                    && (at - g.from).length() > 3.0
                {
                    picture::paint_preview(&painter, g.preview(at - g.from, self.cropping));
                }
                if let Some((caret, page)) = layout.caret(ed.sel.head) {
                    out.caret_page = page;
                    let screen = caret.translate(origin.to_vec2());
                    if ui.clip_rect().contains_rect(screen) {
                        out.caret_rect = Some(screen);
                    }
                    if resp.has_focus() {
                        let mut caret_x = screen.min.x;
                        if !self.preedit.is_empty() {
                            let e = ed.effective(s.doc());
                            let mut f = text_format(&e, fonts, z, DEFAULT_LINE);
                            f.background = theme::PRIMARY_SOFT;
                            f.underline = Stroke::new(1.0, Color32::BLACK);
                            let mut job = LayoutJob::default();
                            job.append(&self.preedit, 0.0, f);
                            let g = painter.layout_job(job);
                            caret_x += g.rect.width();
                            painter.galley(screen.min, g, Color32::BLACK);
                        }
                        let since = now - self.last_input;
                        if since % 1.0 < 0.55 {
                            painter.rect_filled(
                                Rect::from_min_size(
                                    pos2(caret_x, screen.min.y),
                                    vec2((1.2 * z).max(1.0), screen.height()),
                                ),
                                0,
                                Color32::BLACK,
                            );
                        }
                        ui.ctx()
                            .request_repaint_after(std::time::Duration::from_millis(500));
                        let to_global = ui
                            .ctx()
                            .layer_transform_to_global(ui.layer_id())
                            .unwrap_or_default();
                        ui.output_mut(|o| {
                            o.ime = Some(egui::output::IMEOutput {
                                purpose: egui::IMEPurpose::Normal,
                                rect: to_global * rect,
                                cursor_rect: to_global * screen,
                                should_interrupt_composition: false,
                            });
                        });
                    }
                    if self.scroll_to_caret {
                        ui.scroll_to_rect(screen.expand(32.0), None);
                        self.scroll_to_caret = false;
                    }
                }
                out.pages = layout.pages;
                out.response = Some(resp);
            });
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_header_footer(
        &self,
        painter: &Painter,
        fonts: &Fonts,
        st: &vw_doc::Settings,
        geo: Geo,
        z: f32,
        page: Rect,
        k: usize,
        _pages: usize,
    ) {
        let e = effective_format_in(&st.base, None, &vw_doc::TextFormat::default());
        let mut f = text_format(&e, fonts, z, 1.0);
        f.font_id.size = 11.0 * PX_PER_PT * z;
        f.color = Color32::from_gray(70);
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
            let mut lines: Vec<(String, egui::Align)> = text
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
            let galleys: Vec<(Arc<Galley>, Align)> = lines
                .into_iter()
                .map(|(t, a)| {
                    let mut job = LayoutJob::default();
                    job.append(&t, 0.0, f.clone());
                    (painter.layout_job(job), a)
                })
                .collect();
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
                let mut job = LayoutJob::default();
                job.append(&number, 0.0, f.clone());
                let g = painter.layout_job(job);
                let x = if a == Align::LEFT {
                    content.min.x
                } else {
                    content.max.x - g.rect.width()
                };
                painter.galley(pos2(x, edge_y), g, Color32::from_gray(70));
            }
            for (g, a) in galleys {
                let x = match a {
                    Align::Min => content.min.x,
                    Align::Max => content.max.x - g.rect.width(),
                    Align::Center => content.center().x - g.rect.width() / 2.0,
                };
                let h = g.rect.height();
                painter.galley(pos2(x, y), g, Color32::from_gray(70));
                y += h;
            }
        }
    }

    fn paint_notes(
        &self,
        painter: &Painter,
        layout: &Layout,
        geo: Geo,
        z: f32,
        page: Rect,
        k: usize,
    ) {
        let Some(n) = layout.notes.get(k) else {
            return;
        };
        if n.galleys.is_empty() {
            return;
        }
        let bottom = page.max.y - geo.bottom * z;
        let mut y = bottom - n.height;
        let x = page.min.x + geo.left * z;
        painter.line_segment(
            [pos2(x, y + 4.0 * z), pos2(x + 48.0 * MM * z, y + 4.0 * z)],
            Stroke::new(1.0, Color32::from_gray(60)),
        );
        y += 10.0 * z;
        for g in &n.galleys {
            let h = g.rect.height();
            painter.galley(pos2(x, y), g.clone(), Color32::BLACK);
            y += h + 2.0 * z;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_toc_number(
        &self,
        painter: &Painter,
        fonts: &Fonts,
        layout: &Layout,
        v: &ParaView,
        heading: BlockId,
        origin: Pos2,
        geo: Geo,
        z: f32,
    ) {
        let Some(page) = layout.page_of.get(&heading) else {
            return;
        };
        let (Some(f), Some(row)) = (v.frags.last(), v.galley.rows.last()) else {
            return;
        };
        let e = effective_format_in(&layout.base, None, &vw_doc::TextFormat::default());
        let mut tf = text_format(&e, fonts, z, 1.0);
        tf.font_id.size = row.rect().height() / LINE_EM / DEFAULT_LINE;
        let mut job = LayoutJob::default();
        job.append(&(page + 1).to_string(), 0.0, tf);
        let g = painter.layout_job(job);
        let right = origin.x + (geo.w - geo.right) * z;
        let y = origin.y + f.offset.y + row.rect().max.y - g.rect.height();
        let x_num = right - g.rect.width();
        let x_text = origin.x + f.offset.x + row.rect().max.x + 4.0 * z;
        let dots_y = origin.y + f.offset.y + row.rect().max.y - 4.0 * z;
        let mut x = x_text;
        while x < x_num - 6.0 * z {
            painter.circle_filled(pos2(x, dots_y), 0.8 * z.max(0.6), Color32::from_gray(60));
            x += 5.0 * z;
        }
        painter.galley(pos2(x_num, y), g, Color32::BLACK);
    }

    fn paint_marks(painter: &Painter, fonts: &Fonts, v: &ParaView, origin: Pos2, z: f32) {
        let (Some(f), Some(row)) = (v.frags.last(), v.galley.rows.last()) else {
            return;
        };
        let e = effective_format(None, &vw_doc::TextFormat::default());
        let mut tf = text_format(&e, fonts, z, 1.0);
        tf.color = MARKS;
        let mut job = LayoutJob::default();
        job.append("¶", 0.0, tf.clone());
        let g = painter.layout_job(job);
        let at =
            origin + f.offset + vec2(row.rect().max.x + 1.0, row.rect().max.y - g.rect.height());
        painter.galley(at, g, MARKS);
        if v.page_break
            && let Some(first) = v.frags.first()
        {
            let y =
                origin.y + first.offset.y + v.galley.rows.first().map_or(0.0, |r| r.rect().min.y)
                    - 4.0 * z;
            let x0 = origin.x;
            let mut job = LayoutJob::default();
            tf.font_id.size *= 0.7;
            job.append("Ngắt trang trước đoạn này", 0.0, tf);
            let g = painter.layout_job(job);
            painter.galley(pos2(x0 + 6.0, y - g.rect.height()), g, MARKS);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn event(
        &mut self,
        ev: Event,
        s: &mut Session,
        ed: &mut Editor,
        layout: &Layout,
        view_h: f32,
        ui: &Ui,
        out: &mut Output,
    ) -> Result<Outcome, CmdError> {
        match ev {
            Event::Text(t) => {
                ed.type_text(s, &t)?;
                Ok(Outcome::Edited)
            }
            Event::Paste(t) => {
                ed.type_text(s, &t)?;
                Ok(Outcome::Edited)
            }
            Event::Copy => {
                if !ed.sel.is_empty() {
                    ui.ctx().copy_text(ed.selected_text(s.doc()));
                }
                Ok(Outcome::None)
            }
            Event::Cut => {
                if ed.sel.is_empty() {
                    return Ok(Outcome::None);
                }
                ui.ctx().copy_text(ed.selected_text(s.doc()));
                ed.delete_selection(s)?;
                Ok(Outcome::Edited)
            }
            Event::Ime(ImeEvent::Preedit { text, .. }) => {
                self.preedit = text;
                Ok(Outcome::Moved)
            }
            Event::Ime(ImeEvent::Commit(t)) => {
                self.preedit.clear();
                ed.type_text(s, &t)?;
                Ok(Outcome::Edited)
            }
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => self.key(key, modifiers, s, ed, layout, view_h, out),
            _ => Ok(Outcome::None),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn key(
        &mut self,
        key: Key,
        m: Modifiers,
        s: &mut Session,
        ed: &mut Editor,
        layout: &Layout,
        view_h: f32,
        out: &mut Output,
    ) -> Result<Outcome, CmdError> {
        let head = ed.sel.head;
        let word = m.command;
        let target = {
            let doc = s.doc();
            let (start, end) = ed.sel.ordered(doc);
            let collapse = !m.shift && !ed.sel.is_empty();
            match key {
                Key::ArrowLeft if collapse => Some(start),
                Key::ArrowRight if collapse => Some(end),
                Key::ArrowLeft => Some(Editor::step(
                    doc,
                    head,
                    if word { Move::WordLeft } else { Move::Left },
                )),
                Key::ArrowRight => Some(Editor::step(
                    doc,
                    head,
                    if word { Move::WordRight } else { Move::Right },
                )),
                Key::ArrowUp | Key::ArrowDown => {
                    let v = layout.vertical(head, key == Key::ArrowDown, self.want_x);
                    v.map(|(p, x)| {
                        self.want_x = Some(x);
                        p
                    })
                }
                Key::Home if word => Some(Editor::step(doc, head, Move::DocStart)),
                Key::End if word => Some(Editor::step(doc, head, Move::DocEnd)),
                Key::Home => layout.row_edge(head, false),
                Key::End => layout.row_edge(head, true),
                Key::PageUp | Key::PageDown => layout.caret(head).and_then(|(c, _)| {
                    let dy = if key == Key::PageDown {
                        view_h
                    } else {
                        -view_h
                    };
                    layout.hit(c.center() + vec2(0.0, dy))
                }),
                _ => None,
            }
        };
        if let Some(p) = target {
            if !matches!(key, Key::ArrowUp | Key::ArrowDown) {
                self.want_x = None;
            }
            ed.move_to(s.doc(), p, m.shift);
            return Ok(Outcome::Moved);
        }
        match key {
            Key::Backspace => ed.backspace(s, word)?,
            Key::Delete => ed.delete(s, word)?,
            Key::Enter if m.command => ed.page_break(s)?,
            Key::Enter => ed.enter(s)?,
            Key::Tab if ed.cell(s.doc()).is_some() => ed.next_cell(s, m.shift)?,
            Key::Tab => {
                let list_start = ed.sel.is_empty()
                    && head.offset == 0
                    && s.doc()
                        .paragraph(head.para)
                        .is_ok_and(|p| p.props().list.is_some());
                if list_start || !ed.sel.is_empty() && ed.sel.anchor.para != head.para {
                    ed.change_indent(s, if m.shift { -1 } else { 1 })?;
                } else if !m.shift {
                    ed.type_text(s, "\t")?;
                } else {
                    return Ok(Outcome::None);
                }
            }
            Key::Escape => {
                out.escape = true;
                return Ok(Outcome::None);
            }
            _ => return Ok(Outcome::None),
        }
        self.want_x = None;
        Ok(Outcome::Edited)
    }

    fn paint_selection(
        &self,
        painter: &Painter,
        layout: &Layout,
        doc: &Document,
        ed: &Editor,
        origin: Pos2,
    ) {
        for rect in selection_rects(layout, doc, ed) {
            painter.rect_filled(rect.translate(origin.to_vec2()), 0, theme::SELECTION);
        }
    }

    /// Text written by AI: a soft band under it, a tag in the margin, and who wrote it when
    /// the pointer is on it (AI-F08, PLT-LEG-20).
    fn paint_ai(painter: &Painter, layout: &Layout, doc: &Document, origin: Pos2, resp: &Response) {
        let z = layout.zoom;
        let clip = painter.clip_rect();
        let pointer = resp.hover_pos();
        for p in doc.paragraphs() {
            for (n, (range, by)) in ai_spans(p).into_iter().enumerate() {
                let rects = layout.range_rects(p.id(), range, false);
                let Some(first) = rects.first() else {
                    continue;
                };
                for r in &rects {
                    let r = r.translate(origin.to_vec2());
                    if clip.intersects(r) {
                        painter.rect_filled(r, 0, AI_BG);
                    }
                    if pointer.is_some_and(|p| r.contains(p)) {
                        resp.clone().on_hover_text(format!("Do AI tạo: {by}"));
                    }
                }
                if n > 0 {
                    continue;
                }
                let at = pos2(
                    origin.x + (layout.geo.left - 16.0).max(14.0) * z,
                    origin.y + first.center().y,
                );
                let tag = Rect::from_center_size(at - vec2(8.0 * z, 0.0), vec2(20.0, 14.0) * z);
                if clip.intersects(tag) {
                    painter.rect_filled(tag, 3, AI_BG);
                    painter.text(
                        tag.center(),
                        egui::Align2::CENTER_CENTER,
                        "AI",
                        FontId::new(9.5 * z, theme::bold_ui()),
                        INSERTED_AI,
                    );
                }
            }
        }
    }
}
