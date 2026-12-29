//! Where every piece of a document goes on its pages: line breaks, page breaks, tables,
//! pictures, header and footer room, footnotes, the table of contents' page numbers. Coordinates
//! are in points at the zoom given, from the top-left of the first page; the window adds its
//! own offset and paints, an agent reads the page numbers.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use epaint::emath::Align;
use epaint::text::cursor::CCursor;
use epaint::text::{CharIndex, LayoutJob, TextFormat};
use epaint::{Color32, FontId, Galley, Pos2, Rect, Stroke, Vec2, pos2, vec2};
use vw_doc::{
    Align as ParaAlign, Base, Block, BlockId, Document, Footnote, FromTop, Image, ListKind,
    Paragraph, VertAlign, Wrap,
};

use crate::fonts::Fonts;
use crate::justify::{forget_old, justify};
use crate::style::{
    Effective, Mark, Pos, effective_format, effective_format_in, mark_at, style_of,
};

/// A colour from document bytes.
pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Whether a picture takes room in the flow of text: its paragraph's lines go below it.
pub fn flows(img: &Image) -> bool {
    matches!(img.wrap, Wrap::Inline | Wrap::TopBottom)
}

/// Screen pixels per point at 100 %.
pub const PX_PER_PT: f32 = 96.0 / 72.0;
pub const MM: f32 = 96.0 / 25.4;
pub const GAP: f32 = 24.0;
pub const PAD: f32 = 28.0;
/// Space after each paragraph, in points, as the file writer's defaults.
pub const AFTER_PT: f32 = 6.0;
pub const DEFAULT_LINE: f32 = 1.15;
/// A font's natural line height, in ems.
pub const LINE_EM: f32 = 1.15;
pub const INDENT_STEP: f32 = 48.0;
pub const LIST_MARKER_X: f32 = 12.0;
pub const LIST_TEXT_X: f32 = 36.0;
/// Room kept at the right of a table of contents entry for its page number.
pub const TOC_NUMBER_W: f32 = 40.0;
/// Padding inside a table cell.
pub const CELL_PAD: f32 = 5.0;
/// Where the header and footer sit from the page edge.
pub const HEADER_FROM_EDGE: f32 = 10.0 * MM;
pub const NOTE_PT: f32 = 10.0;

pub const LINK: Color32 = Color32::from_rgb(0x05, 0x63, 0xC1);
pub const INSERTED: Color32 = Color32::from_rgb(0xB4, 0x23, 0x18);
pub const INSERTED_AI: Color32 = Color32::from_rgb(0x70, 0x30, 0xA0);
/// Behind text written by AI, and its tag in the margin.
pub const AI_BG: Color32 = Color32::from_rgb(0xF5, 0xEE, 0xFA);
pub const COMMENT_BG: Color32 = Color32::from_rgba_premultiplied(0x60, 0x50, 0x00, 0x30);
pub const MARKS: Color32 = Color32::from_rgb(0x8E, 0x8E, 0x93);
pub const GRID: Color32 = Color32::from_rgb(0x55, 0x55, 0x5A);

/// The page at 100 %, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geo {
    pub w: f32,
    pub h: f32,
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

impl Geo {
    pub fn of(doc: &Document) -> Geo {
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

    pub fn content_w(&self) -> f32 {
        (self.w - self.left - self.right).max(20.0)
    }

    pub fn content_h(&self) -> f32 {
        (self.h - self.top - self.bottom).max(20.0)
    }
}

/// A run of a paragraph's rows on one page.
pub struct Frag {
    pub page: usize,
    pub rows: Range<usize>,
    /// Added to galley coordinates to get document coordinates.
    pub offset: Vec2,
}

/// Where a picture is painted: in the flow of text, behind it or in front of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Flow,
    Behind,
    Front,
}

/// A picture as laid out: its box in document coordinates.
pub struct PicView {
    pub img: Image,
    pub rect: Rect,
    pub layer: Layer,
}

pub struct ParaView {
    pub id: BlockId,
    pub text: String,
    pub galley: Arc<Galley>,
    pub frags: Vec<Frag>,
    pub marker: Option<(Arc<Galley>, Vec2)>,
    /// Text shown but not in the paragraph (a caption's number, footnote marks): at which
    /// source byte, and how many characters.
    pub virt: Vec<(usize, usize)>,
    /// A picture and where it is, in document coordinates.
    pub image: Option<PicView>,
    /// The heading a table of contents entry points at.
    pub toc: Option<BlockId>,
    /// The table cell it sits in: table, row, column.
    pub cell: Option<(BlockId, usize, usize)>,
    pub revised: bool,
    pub page_break: bool,
}

impl ParaView {
    pub fn y_range(&self, f: &Frag) -> Option<(f32, f32)> {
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

    pub fn frag_of_row(&self, row: usize) -> Option<&Frag> {
        self.frags
            .iter()
            .find(|f| f.rows.contains(&row))
            .or(self.frags.last())
    }

    /// The display character a source byte offset is at: after any shown text at it.
    pub fn disp(&self, byte: usize) -> usize {
        byte_to_char(&self.text, byte)
            + self
                .virt
                .iter()
                .filter(|(at, _)| *at <= byte)
                .map(|(_, n)| n)
                .sum::<usize>()
    }

    /// The source byte offset of a display character; inside shown text, its anchor.
    pub fn src(&self, c: usize) -> usize {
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

    pub fn cursor(&self, offset: usize) -> CCursor {
        CCursor {
            index: CharIndex(self.disp(offset)),
            prefer_next_row: true,
        }
    }

    pub fn pos(&self, c: CCursor) -> Pos {
        Pos {
            para: self.id,
            offset: self.src(c.index.0),
        }
    }
}

/// A table cell being laid out: its column, the columns it spans, whether it carries on the
/// cell above, and its paragraphs with their height so far and alignment anchor.
pub type ShownCell = (usize, f32, bool, Vec<(ParaView, f32, f32)>);

/// Footnotes at the foot of one page.
#[derive(Default)]
pub struct PageNotes {
    pub galleys: Vec<Arc<Galley>>,
    pub height: f32,
}

/// Every paragraph laid out and placed on pages, in document coordinates: page `k` starts at
/// `y = k * (page height + gap)`, `x = 0` is the page's left edge.
pub struct Layout {
    pub geo: Geo,
    pub paras: Vec<ParaView>,
    pub pages: usize,
    pub zoom: f32,
    /// Table cells, in document coordinates; whether each carries on the cell above (its top
    /// edge is not drawn) and is in the last row (its bottom edge is; others get theirs from
    /// the cell below).
    pub cells: Vec<(Rect, bool, bool)>,
    pub notes: Vec<PageNotes>,
    /// The page (from 0) each paragraph starts on.
    pub page_of: HashMap<BlockId, usize>,
    /// The document's body font and size.
    pub base: Base,
    /// Boxes of pictures with square wrapping, by page: text goes beside them.
    pub floats: Vec<(usize, Rect)>,
}

pub fn byte_to_char(text: &str, b: usize) -> usize {
    text.get(..b).map_or(0, |t| t.chars().count())
}

pub fn char_to_byte(text: &str, c: usize) -> usize {
    text.char_indices().nth(c).map_or(text.len(), |(b, _)| b)
}

pub fn text_format(e: &Effective, fonts: &Fonts, z: f32, spacing: f32) -> TextFormat {
    let base = e.size_pt * PX_PER_PT * z;
    let small = e.vert != VertAlign::Baseline;
    let size = if small { base * 0.65 } else { base };
    let face = fonts.face(&e.font, e.bold, e.italic);
    let color = e.color.map_or(Color32::BLACK, rgb);
    let deco = Stroke::new((size / 16.0).max(1.0), color);
    TextFormat {
        font_id: FontId::new(size, face.family),
        line_height: (!small).then_some(base * LINE_EM * spacing),
        color,
        background: e.highlight.map_or(Color32::TRANSPARENT, rgb),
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

/// Text shown in a paragraph that is not part of it.
pub struct Extra {
    pub at: usize,
    pub text: String,
    pub format: TextFormat,
}

pub fn author_color(author: &str) -> Color32 {
    if author.starts_with("AI (") {
        INSERTED_AI
    } else {
        INSERTED
    }
}

pub fn para_job(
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
    if !p.image().is_some_and(flows) {
        match p.props().align {
            // Justified lines are spread once laid out: see `justify`.
            ParaAlign::Left | ParaAlign::Justify => {}
            ParaAlign::Center => job.halign = Align::Center,
            ParaAlign::Right => job.halign = Align::RIGHT,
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

fn spread_if_justified(p: &Paragraph, galley: Arc<Galley>, width: f32) -> Arc<Galley> {
    if p.props().align == ParaAlign::Justify && !p.image().is_some_and(flows) {
        justify(galley, width)
    } else {
        galley
    }
}

/// What the layout needs from the document beyond each paragraph.
pub struct Numbers<'a> {
    /// Each paragraph's footnotes in order, with their numbers.
    pub notes: HashMap<BlockId, Vec<(usize, &'a Footnote)>>,
    pub captions: HashMap<String, u32>,
}

impl<'a> Numbers<'a> {
    pub fn of(doc: &'a Document) -> Numbers<'a> {
        let mut notes: HashMap<BlockId, Vec<(usize, &Footnote)>> = HashMap::new();
        for (i, n) in doc.notes_in_order().into_iter().enumerate() {
            notes.entry(n.para).or_default().push((i + 1, n));
        }
        Numbers {
            notes,
            captions: HashMap::new(),
        }
    }

    pub fn notes_of(&self, id: BlockId) -> &[(usize, &'a Footnote)] {
        self.notes.get(&id).map_or(&[], Vec::as_slice)
    }
}

impl Layout {
    pub fn build(
        shape: &mut dyn FnMut(LayoutJob) -> Arc<Galley>,
        doc: &Document,
        fonts: &Fonts,
        z: f32,
    ) -> Layout {
        forget_old();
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
                        shape,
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
                                let galley = shape(para_job(p, &l.base, fonts, z, width, &extras));
                                let galley = spread_if_justified(p, galley, width);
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
                                l.cell_notes(shape, fonts, z, v.id, page, &numbers);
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

    pub fn notes_h(&self, page: usize) -> f32 {
        self.notes.get(page).map_or(0.0, |n| n.height)
    }

    pub fn note_galley(
        shape: &mut dyn FnMut(LayoutJob) -> Arc<Galley>,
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
        shape(job)
    }

    pub fn add_note(&mut self, page: usize, g: Arc<Galley>, z: f32) {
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
    pub fn cell_notes(
        &mut self,
        shape: &mut dyn FnMut(LayoutJob) -> Arc<Galley>,
        fonts: &Fonts,
        z: f32,
        id: BlockId,
        page: usize,
        numbers: &Numbers<'_>,
    ) {
        let width = self.geo.content_w() * z;
        for (k, n) in numbers.notes_of(id) {
            let g = Self::note_galley(shape, fonts, z, width, *k, &n.text);
            self.add_note(page, g, z);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn body_para(
        &mut self,
        shape: &mut dyn FnMut(LayoutJob) -> Arc<Galley>,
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
        let float = p.image().filter(|i| !flows(i)).map(|img| {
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
        let galley = shape(para_job(p, &self.base, fonts, z, width, &extras));
        let galley = spread_if_justified(p, galley, width);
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
        let flow = p.image().filter(|i| flows(i));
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
                slot.push(Self::note_galley(shape, fonts, z, width_notes, *k, &n.text));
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
            let g = shape(job);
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
    pub fn beside_floats(&self, page: usize, top: f32, left: f32, width: f32) -> (f32, f32) {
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
    pub fn picture_at(&self, p: Pos2) -> Option<(BlockId, Rect)> {
        [Layer::Front, Layer::Flow, Layer::Behind]
            .into_iter()
            .find_map(|layer| {
                self.paras.iter().rev().find_map(|v| {
                    let pv = v.image.as_ref()?;
                    (pv.layer == layer && pv.rect.contains(p)).then_some((v.id, pv.rect))
                })
            })
    }

    pub fn picture_rect(&self, id: BlockId) -> Option<Rect> {
        self.find(id)?.1.image.as_ref().map(|pv| pv.rect)
    }

    pub fn page_span(&self) -> f32 {
        (self.geo.h + GAP) * self.zoom
    }

    pub fn height(&self) -> f32 {
        self.pages as f32 * self.page_span() - GAP * self.zoom
    }

    pub fn find(&self, id: BlockId) -> Option<(usize, &ParaView)> {
        self.paras.iter().enumerate().find(|(_, v)| v.id == id)
    }

    /// The caret's rectangle in document coordinates, and its page.
    pub fn caret(&self, pos: Pos) -> Option<(Rect, usize)> {
        let (_, v) = self.find(pos.para)?;
        let c = v.cursor(pos.offset);
        let r = v.galley.pos_from_cursor(c);
        let row = v.galley.layout_from_cursor(c).row;
        let f = v.frag_of_row(row)?;
        Some((r.translate(f.offset), f.page))
    }

    /// The caret position nearest a point in document coordinates.
    pub fn hit(&self, p: Pos2) -> Option<Pos> {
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

    pub fn row_edge(&self, pos: Pos, end: bool) -> Option<Pos> {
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
    pub fn cell_neighbour(&self, i: usize, down: bool) -> Option<usize> {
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
    pub fn vertical(&self, pos: Pos, down: bool, x: Option<f32>) -> Option<(Pos, f32)> {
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
    pub fn range_rects(&self, id: BlockId, range: Range<usize>, mark_end: bool) -> Vec<Rect> {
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
    pub fn heading_pages(&self, doc: &Document) -> HashMap<BlockId, u32> {
        doc.paragraphs()
            .filter(|p| p.heading_level().is_some())
            .filter_map(|p| Some((p.id(), *self.page_of.get(&p.id())? as u32 + 1)))
            .collect()
    }
}

/// Shown-only text of a paragraph: a caption's label and number, footnote marks.
pub fn extras_of(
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
