//! Writes the pages of a layout as a PDF (WRD-F10.3): the text as text one can find, copy and
//! read aloud, headings as bookmarks, links that work. Printing (WRD-F10.7) sends such a PDF,
//! with only the pages asked for, several to a sheet, or with the comments listed at the end.
//!
//! What is on a page comes from [`vw_layout::draw`], which the window paints from too.

mod ink;
mod range;

use std::collections::{HashMap, HashSet};

use epaint::{Pos2, Rect};
use krilla::Document as Pdf;
use krilla::action::LinkAction;
use krilla::annotation::{LinkAnnotation, Target};
use krilla::destination::XyzDestination;
use krilla::error::KrillaError;
use krilla::geom::{PathBuilder, Point, Transform};
use krilla::metadata::Metadata;
use krilla::outline::{Outline, OutlineNode};
use krilla::page::PageSettings;
use krilla::paint::FillRule;
use unicode_normalization::UnicodeNormalization;
use vw_doc::{BlockId, Document, ParaProps, Paragraph, Settings};
use vw_layout::Typeset;
use vw_layout::draw::{self, Item};
use vw_layout::page::Layout;

pub use range::page_range;

/// Pages on one sheet of paper.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PerSheet {
    #[default]
    One,
    Two,
    Four,
    Six,
    Nine,
}

impl PerSheet {
    pub const ALL: [PerSheet; 5] = [
        PerSheet::One,
        PerSheet::Two,
        PerSheet::Four,
        PerSheet::Six,
        PerSheet::Nine,
    ];

    pub fn count(self) -> usize {
        match self {
            PerSheet::One => 1,
            PerSheet::Two => 2,
            PerSheet::Four => 4,
            PerSheet::Six => 6,
            PerSheet::Nine => 9,
        }
    }

    /// The ways to set that many pages out, in columns and rows.
    fn grids(self) -> &'static [(usize, usize)] {
        match self {
            PerSheet::One => &[(1, 1)],
            PerSheet::Two => &[(1, 2), (2, 1)],
            PerSheet::Four => &[(2, 2)],
            PerSheet::Six => &[(2, 3), (3, 2)],
            PerSheet::Nine => &[(3, 3)],
        }
    }
}

/// What to write.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Which pages, from 0, in this order; None for all of them.
    pub pages: Option<Vec<usize>>,
    pub per_sheet: PerSheet,
    /// The paper to fit the pages on, width and height in millimetres, turned as the pages
    /// are; None for the document's own.
    pub paper_mm: Option<(f32, f32)>,
    /// Shade the text comments are about, and list the comments on pages of their own at the
    /// end.
    pub comments: bool,
    /// The document's name, shown by PDF readers in the title bar.
    pub title: String,
}

/// Why no PDF was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PdfError {
    /// None of the pages asked for is in the document.
    NoPages,
    /// A font of the document cannot be put into a PDF.
    Font(String),
    Other(String),
}

impl PdfError {
    /// What to tell the user.
    pub fn message_vi(&self) -> String {
        match self {
            PdfError::NoPages => "Không có trang nào để xuất.".into(),
            PdfError::Font(name) => format!(
                "Phông “{name}” không đưa được vào PDF. Hãy đổi sang phông khác rồi xuất lại."
            ),
            PdfError::Other(why) => format!("Không tạo được PDF: {why}"),
        }
    }
}

impl std::fmt::Display for PdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message_vi())
    }
}

impl std::error::Error for PdfError {}

/// Points on paper to one unit of a layout at 100 %.
const PT: f32 = 72.0 / 96.0;
/// Between pages on one sheet, and around them, in points.
const GUTTER: f32 = 12.0;

/// A document and its pages; the comments listed at the end are a second one.
struct Part<'a> {
    doc: &'a Document,
    layout: &'a Layout,
    comments: bool,
}

/// Where a page goes: which sheet, and how layout units become points on it.
#[derive(Clone, Copy)]
struct Place {
    sheet: usize,
    scale: f32,
    /// The page's top left corner on the sheet, in points.
    x: f32,
    y: f32,
    /// The page's top left corner in the layout.
    from: Pos2,
}

impl Place {
    fn point(&self, p: Pos2) -> Point {
        Point::from_xy(
            self.x + (p.x - self.from.x) * self.scale,
            self.y + (p.y - self.from.y) * self.scale,
        )
    }

    fn rect(&self, r: Rect) -> Option<krilla::geom::Rect> {
        let (a, b) = (self.point(r.min), self.point(r.max));
        krilla::geom::Rect::from_ltrb(a.x, a.y, b.x, b.y)
    }
}

/// The size of a sheet, and the scale and corners of the pages on it, in points.
struct Sheet {
    w: f32,
    h: f32,
    scale: f32,
    at: Vec<(f32, f32)>,
}

impl Sheet {
    /// Fits pages of `w` × `h` points on `paper`, turned if they come out larger so. One page
    /// to a sheet has its own margins and needs no room around it.
    fn new(w: f32, h: f32, per: PerSheet, paper: (f32, f32)) -> Sheet {
        let gutter = if per == PerSheet::One { 0.0 } else { GUTTER };
        let mut best: Option<Sheet> = None;
        for (sw, sh) in [paper, (paper.1, paper.0)] {
            for &(cols, rows) in per.grids() {
                let cell_w = (sw - gutter) / cols as f32;
                let cell_h = (sh - gutter) / rows as f32;
                let scale = ((cell_w - gutter) / w).min((cell_h - gutter) / h);
                if best.as_ref().is_some_and(|b| b.scale >= scale) {
                    continue;
                }
                let at = (0..cols * rows)
                    .map(|k| {
                        let (c, r) = ((k % cols) as f32, (k / cols) as f32);
                        (
                            gutter / 2.0 + cell_w * c + (cell_w - w * scale) / 2.0,
                            gutter / 2.0 + cell_h * r + (cell_h - h * scale) / 2.0,
                        )
                    })
                    .collect();
                best = Some(Sheet {
                    w: sw,
                    h: sh,
                    scale,
                    at,
                });
            }
        }
        best.unwrap_or(Sheet {
            w,
            h,
            scale: 1.0,
            at: vec![(0.0, 0.0)],
        })
    }
}

/// Writes the pages of `layout`, made from `doc` with the same `type_`, as a PDF.
pub fn write(
    type_: &mut dyn Typeset,
    doc: &Document,
    layout: &Layout,
    options: &Options,
) -> Result<Vec<u8>, PdfError> {
    let listed = (options.comments && !doc.comments().is_empty()).then(|| {
        let list = comment_list(doc, layout);
        let fonts = type_.fonts().clone();
        let layout = Layout::build(&mut |job| type_.shape(job), &list, &fonts, 1.0);
        (list, layout)
    });
    let mut parts = vec![Part {
        doc,
        layout,
        comments: options.comments,
    }];
    if let Some((doc, layout)) = &listed {
        parts.push(Part {
            doc,
            layout,
            comments: false,
        });
    }
    // Every page to write: its part and its number there.
    let chosen = match &options.pages {
        Some(p) => p.iter().copied().filter(|k| *k < layout.pages).collect(),
        None => (0..layout.pages).collect::<Vec<_>>(),
    };
    if chosen.is_empty() {
        return Err(PdfError::NoPages);
    }
    let mut pages: Vec<(usize, usize)> = chosen.into_iter().map(|k| (0, k)).collect();
    if let Some((_, l)) = &listed {
        pages.extend((0..l.pages).map(|k| (1, k)));
    }
    // A picture that turns out broken is only found at the end: write again without it.
    let mut broken = HashSet::new();
    let definitions = type_.definitions().clone();
    loop {
        let mut ink = ink::Ink::new(&definitions, broken.clone());
        match write_once(type_, &parts, &pages, options, &mut ink).finish() {
            Ok(bytes) => return Ok(bytes),
            Err(KrillaError::Image(image, ..)) => {
                if !ink.key_of(&image).is_some_and(|k| broken.insert(k)) {
                    return Err(PdfError::Other("có ảnh bị hỏng".into()));
                }
            }
            Err(KrillaError::Font(font, _)) => {
                return Err(PdfError::Font(ink.name_of(&font).unwrap_or_default()));
            }
            Err(e) => return Err(PdfError::Other(format!("{e:?}"))),
        }
    }
}

fn write_once(
    type_: &mut dyn Typeset,
    parts: &[Part<'_>],
    pages: &[(usize, usize)],
    options: &Options,
    ink: &mut ink::Ink,
) -> Pdf {
    let geo = parts[0].layout.geo;
    let (w, h) = (geo.w * PT, geo.h * PT);
    let mm = 72.0 / 25.4;
    let paper = options.paper_mm.map_or((w, h), |p| (p.0 * mm, p.1 * mm));
    let sheet = Sheet::new(w, h, options.per_sheet, paper);
    let per = sheet.at.len();
    let places: HashMap<(usize, usize), Place> = pages
        .iter()
        .enumerate()
        .map(|(n, &(part, k))| {
            let layout = parts[part].layout;
            let (x, y) = sheet.at[n % per];
            let place = Place {
                sheet: n / per,
                scale: PT * sheet.scale / layout.zoom,
                x,
                y,
                from: draw::paper(layout, k).min,
            };
            ((part, k), place)
        })
        .collect();
    let fonts = type_.fonts().clone();
    let mut pdf = Pdf::new();
    for on_sheet in pages.chunks(per) {
        let settings = PageSettings::from_wh(sheet.w, sheet.h).unwrap_or_default();
        let mut page = pdf.start_page_with(settings);
        let mut surface = page.surface();
        for key in on_sheet {
            let (part, place) = (&parts[key.0], &places[key]);
            let paper = draw::paper(part.layout, key.1);
            let Some(clip) = ink::rect_path(paper) else {
                continue;
            };
            surface.push_transform(&Transform::from_row(
                place.scale,
                0.0,
                0.0,
                place.scale,
                place.x - place.from.x * place.scale,
                place.y - place.from.y * place.scale,
            ));
            surface.push_clip_path(&clip, &FillRule::NonZero);
            let items = draw::page(
                &mut |job| type_.shape(job),
                &fonts,
                part.doc,
                part.layout,
                key.1,
                part.comments,
            );
            for item in &items {
                match item {
                    Item::Shape(s) => ink.shape(&mut surface, s),
                    Item::Rows { galley, at, rows } => {
                        ink.rows(&mut surface, galley, *at, rows.clone());
                    }
                    Item::Picture { img, rect } => ink.picture(&mut surface, img, *rect),
                }
            }
            surface.pop();
            surface.pop();
        }
        surface.finish();
        for key in on_sheet {
            for link in links(&parts[key.0], *key, &places) {
                page.add_annotation(link.into());
            }
        }
        page.finish();
    }
    pdf.set_outline(outline(&parts[0], &places));
    pdf.set_metadata(metadata(parts[0].doc, options));
    pdf
}

/// The place a paragraph starts at, if its page is one of those written.
fn destination(
    part: &Part<'_>,
    id: BlockId,
    places: &HashMap<(usize, usize), Place>,
) -> Option<XyzDestination> {
    let (_, view) = part.layout.find(id)?;
    let frag = view.frags.first()?;
    let place = places.get(&(0, frag.page))?;
    let (top, _) = view.y_range(frag)?;
    let at = place.point(Pos2::new(place.from.x, top));
    Some(XyzDestination::new(place.sheet, at))
}

/// Addresses a PDF reader may open; anything else (a script, a file on this computer) stays
/// plain text.
fn opens(link: &str) -> bool {
    let scheme = link.split(':').next().unwrap_or_default();
    link.contains(':')
        && ["http", "https", "mailto"]
            .iter()
            .any(|s| scheme.eq_ignore_ascii_case(s))
}

/// The links on a page: web addresses, and table of contents lines to their headings.
fn links(
    part: &Part<'_>,
    key: (usize, usize),
    places: &HashMap<(usize, usize), Place>,
) -> Vec<LinkAnnotation> {
    let (layout, place) = (part.layout, &places[&key]);
    let paper = draw::paper(layout, key.1);
    let mut out = Vec::new();
    for v in &layout.paras {
        if !v.frags.iter().any(|f| f.page == key.1) {
            continue;
        }
        let Ok(p) = part.doc.paragraph(v.id) else {
            continue;
        };
        for (range, f) in p.spans() {
            let Some(uri) = f.link.as_deref().filter(|l| opens(l)) else {
                continue;
            };
            for r in layout.range_rects(v.id, range.clone(), false) {
                if let (true, Some(r)) = (paper.contains(r.center()), place.rect(r)) {
                    let to = Target::Action(LinkAction::new(uri.to_owned()).into());
                    out.push(LinkAnnotation::new(r, to));
                }
            }
        }
        let to = v.toc.and_then(|h| destination(part, h, places));
        let Some(to) = to.filter(|_| key.0 == 0) else {
            continue;
        };
        for f in v.frags.iter().filter(|f| f.page == key.1) {
            let Some((top, bottom)) = v.y_range(f) else {
                continue;
            };
            let (geo, z) = (layout.geo, layout.zoom);
            let line = Rect::from_x_y_ranges(geo.left * z..=(geo.w - geo.right) * z, top..=bottom);
            if let Some(r) = place.rect(line) {
                out.push(LinkAnnotation::new(
                    r,
                    Target::Destination(to.clone().into()),
                ));
            }
        }
    }
    out
}

/// The headings as bookmarks, each under the last one of a higher level.
fn outline(part: &Part<'_>, places: &HashMap<(usize, usize), Place>) -> Outline {
    // The headings whose entries are still open, outermost first.
    let mut open: Vec<(u8, OutlineNode)> = Vec::new();
    let mut out = Outline::new();
    let mut close = |open: &mut Vec<(u8, OutlineNode)>, level: u8| {
        while open.last().is_some_and(|(l, _)| *l >= level) {
            let Some((_, node)) = open.pop() else { break };
            match open.last_mut() {
                Some((_, parent)) => parent.push_child(node),
                None => out.push_child(node),
            }
        }
    };
    for p in part.doc.paragraphs() {
        let Some(level) = p.heading_level() else {
            continue;
        };
        let title: String = p.text().split_whitespace().collect::<Vec<_>>().join(" ");
        let (false, Some(to)) = (title.is_empty(), destination(part, p.id(), places)) else {
            continue;
        };
        close(&mut open, level);
        open.push((level, OutlineNode::new(title.nfc().collect(), to)));
    }
    close(&mut open, 0);
    out
}

fn metadata(doc: &Document, options: &Options) -> Metadata {
    let mut m = Metadata::new()
        .language("vi-VN".into())
        .creator("VietWord".into())
        .producer("VietWord".into());
    let title = options.title.trim();
    if !title.is_empty() {
        m = m.title(title.nfc().collect());
    }
    // PLT-LEG-20: text AI wrote is labelled so that a program can tell.
    let mut models: Vec<&str> = doc
        .paragraphs()
        .flat_map(Paragraph::spans)
        .filter_map(|(_, f)| f.ai.as_deref())
        .collect();
    models.sort_unstable();
    models.dedup();
    if !models.is_empty() {
        let label = format!("Nội dung do AI tạo ({})", models.join(", "));
        m = m.keywords(vec![label]);
    }
    m
}

/// The comments as a document of their own: page, author, the words it is about, the comment.
fn comment_list(doc: &Document, layout: &Layout) -> Document {
    let mut out = Document::with_seed(1);
    out.set_settings(Settings {
        base: doc.settings().base.clone(),
        page: doc.settings().page.clone(),
        ..Settings::default()
    });
    out.push_paragraph("Bình luận", Some("Heading1"));
    let order: HashMap<BlockId, usize> = doc
        .paragraphs()
        .enumerate()
        .map(|(n, p)| (p.id(), n))
        .collect();
    let mut comments: Vec<_> = doc.comments().iter().collect();
    comments.sort_by_key(|c| (order.get(&c.para).copied(), c.start));
    for c in comments {
        let page = layout.page_of.get(&c.para).map_or(1, |p| p + 1);
        let about = doc
            .paragraph(c.para)
            .ok()
            .and_then(|p| p.text().get(c.start..c.end))
            .unwrap_or_default();
        let head = format!("Trang {page}, {}", c.author);
        let line = if about.is_empty() {
            head.clone()
        } else {
            format!("{head}: “{about}”")
        };
        let id = out.push_paragraph(&line, None);
        // These cannot fail: the paragraph was just made and the ranges are its own.
        let _ = out.format_text(id, 0, head.len(), |f| f.bold = Some(true));
        let id = out.push_paragraph(&c.text, None);
        let _ = out.set_props(
            id,
            ParaProps {
                space_after: Some(12.0),
                ..ParaProps::default()
            },
        );
    }
    out
}

/// A picture of a page.
pub struct Rendered {
    pub width: usize,
    pub height: usize,
    /// Red, green, blue and opacity of each pixel, row by row; the paper is white.
    pub rgba: Vec<u8>,
}

/// Draws page `page` (from 0) of a PDF, `width` pixels wide: the preview before printing shows
/// the very file the printer gets.
pub fn render(pdf: &[u8], page: usize, width: usize) -> Option<Rendered> {
    use hayro::hayro_interpret::InterpreterSettings;
    use hayro::hayro_syntax::Pdf;
    use hayro::vello_cpu::color::palette::css::WHITE;
    use hayro::{PixmapSettings, RenderCache, RenderSettings};

    let pdf = Pdf::new(pdf.to_vec()).ok()?;
    let page = pdf.pages().get(page)?;
    let (w, _) = page.render_dimensions();
    // Wide enough that rounding down does not lose the last pixel.
    let scale = (width.clamp(1, 8000) as f32 + 0.01) / w.max(1.0);
    let seen = hayro::render(
        page,
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale: scale,
            y_scale: scale,
            bg_color: WHITE,
        },
    );
    Some(Rendered {
        width: usize::from(seen.width()),
        height: usize::from(seen.height()),
        rgba: seen.data_as_u8_slice().to_vec(),
    })
}

/// How many pages a PDF has.
pub fn page_count(pdf: &[u8]) -> Option<usize> {
    let pdf = hayro::hayro_syntax::Pdf::new(pdf.to_vec()).ok()?;
    Some(pdf.pages().len())
}

fn path(points: &[Pos2], closed: bool) -> Option<krilla::geom::Path> {
    let mut b = PathBuilder::new();
    let mut points = points.iter();
    let first = points.next()?;
    b.move_to(first.x, first.y);
    for p in points {
        b.line_to(p.x, p.y);
    }
    if closed {
        b.close();
    }
    b.finish()
}

/// The width and height of a PDF's first page, in points.
pub fn page_size(pdf: &[u8]) -> Option<(f32, f32)> {
    let pdf = hayro::hayro_syntax::Pdf::new(pdf.to_vec()).ok()?;
    Some(pdf.pages().first()?.render_dimensions())
}
