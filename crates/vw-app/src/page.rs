//! The page view: lays paragraphs out on A4 pages with the margins of Decree 30/2020, paints
//! them with the caret and selection, and turns keys, the mouse and the input method into
//! [`Editor`] calls. It never changes the document itself.

use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, CursorIcon, Event, EventFilter, FontId, Galley, ImeEvent, Key, Modifiers,
    Painter, Pos2, Rect, Sense, Shadow, Stroke, StrokeKind, Ui, Vec2, pos2,
    text::{CCursor, CharIndex, LayoutJob},
    vec2,
};
use vw_doc::{Align as ParaAlign, BlockId, Document, ListKind, Paragraph, VertAlign};
use vw_engine::{CmdError, Session};

use crate::editor::{Editor, Effective, Move, Pos, effective_format, style_of};
use crate::theme::{self, Fonts};

/// Screen pixels per point at 100 %.
pub const PX_PER_PT: f32 = 96.0 / 72.0;
const MM: f32 = 96.0 / 25.4;
const TWIP: f32 = 96.0 / 1440.0;
const PAGE_W: f32 = 210.0 * MM;
const PAGE_H: f32 = 297.0 * MM;
/// Margins as the file writer sets them (Decree 30/2020: 2 cm, 3 cm left, 2 cm, 2 cm).
const M_TOP: f32 = 1134.0 * TWIP;
const M_BOTTOM: f32 = 1134.0 * TWIP;
const M_LEFT: f32 = 1701.0 * TWIP;
const M_RIGHT: f32 = 1134.0 * TWIP;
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

/// A run of a paragraph's rows on one page.
struct Frag {
    page: usize,
    rows: Range<usize>,
    /// Added to galley coordinates to get document coordinates.
    offset: Vec2,
}

struct ParaView {
    id: BlockId,
    text: String,
    galley: Arc<Galley>,
    frags: Vec<Frag>,
    marker: Option<(Arc<Galley>, Vec2)>,
}

impl ParaView {
    fn y_range(&self, f: &Frag) -> Option<(f32, f32)> {
        let first = self.galley.rows.get(f.rows.start)?;
        let last = self.galley.rows.get(f.rows.end.checked_sub(1)?)?;
        Some((
            first.rect().min.y + f.offset.y,
            last.rect().max.y + f.offset.y,
        ))
    }

    fn frag_of_row(&self, row: usize) -> Option<&Frag> {
        self.frags
            .iter()
            .find(|f| f.rows.contains(&row))
            .or(self.frags.last())
    }

    fn cursor(&self, offset: usize) -> CCursor {
        CCursor {
            index: CharIndex(byte_to_char(&self.text, offset)),
            prefer_next_row: true,
        }
    }

    fn pos(&self, c: CCursor) -> Pos {
        Pos {
            para: self.id,
            offset: char_to_byte(&self.text, c.index.0),
        }
    }
}

/// Every paragraph laid out and placed on pages, in document coordinates: page `k` starts at
/// `y = k * (page height + gap)`, `x = 0` is the page's left edge.
struct Layout {
    paras: Vec<ParaView>,
    pages: usize,
    zoom: f32,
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

fn para_job(p: &Paragraph, fonts: &Fonts, z: f32, width: f32) -> LayoutJob {
    let spacing = p.props().line_spacing.unwrap_or(DEFAULT_LINE);
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    job.keep_trailing_whitespace = true;
    match p.props().align {
        ParaAlign::Left => {}
        ParaAlign::Center => job.halign = Align::Center,
        ParaAlign::Right => job.halign = Align::RIGHT,
        ParaAlign::Justify => job.justify = true,
    }
    let spans = p.spans();
    if spans.is_empty() {
        let e = effective_format(p.style(), p.format());
        job.append("", 0.0, text_format(&e, fonts, z, spacing));
    }
    for (r, f) in spans {
        let e = effective_format(p.style(), f);
        let text = p.text().get(r).unwrap_or_default();
        job.append(text, 0.0, text_format(&e, fonts, z, spacing));
    }
    job
}

impl Layout {
    fn build(painter: &Painter, doc: &Document, fonts: &Fonts, z: f32) -> Layout {
        let content_w = (PAGE_W - M_LEFT - M_RIGHT) * z;
        let content_h = (PAGE_H - M_TOP - M_BOTTOM) * z;
        let page_span = (PAGE_H + GAP) * z;
        let mut page = 0;
        let mut y = 0.0;
        let mut counters = [0u32; 9];
        let mut paras = Vec::new();
        for p in doc.paragraphs() {
            let props = p.props();
            let level = usize::from(props.indent.min(8));
            let indent = f32::from(props.indent) * INDENT_STEP;
            let list_pad = if props.list.is_some() {
                LIST_TEXT_X
            } else {
                0.0
            };
            let left = (indent + list_pad) * z;
            let width = (content_w - left).max(40.0 * z);
            let galley = painter.layout_job(para_job(p, fonts, z, width));
            let before = style_of(p.style()).map_or(0.0, |s| s.before_pt) * PX_PER_PT * z;
            if y > 0.0 {
                y += before;
            }
            let anchor = match props.align {
                ParaAlign::Left | ParaAlign::Justify => 0.0,
                ParaAlign::Center => width / 2.0,
                ParaAlign::Right => width,
            };
            let x = M_LEFT * z + left + anchor;
            let top =
                |page: usize, y0: f32, base: f32| page as f32 * page_span + M_TOP * z + y0 - base;
            let mut frags = Vec::new();
            let mut start = 0;
            let mut y0 = y;
            let mut base = galley.rows.first().map_or(0.0, |r| r.rect().min.y);
            for (i, row) in galley.rows.iter().enumerate() {
                let r = row.rect();
                if y0 + (r.max.y - base) > content_h && (i > start || y0 > 0.0) {
                    if i > start {
                        frags.push(Frag {
                            page,
                            rows: start..i,
                            offset: vec2(x, top(page, y0, base)),
                        });
                    }
                    page += 1;
                    start = i;
                    y0 = 0.0;
                    base = r.min.y;
                }
            }
            frags.push(Frag {
                page,
                rows: start..galley.rows.len(),
                offset: vec2(x, top(page, y0, base)),
            });
            let bottom = galley.rows.last().map_or(0.0, |r| r.rect().max.y);
            y = y0 + (bottom - base) + AFTER_PT * PX_PER_PT * z;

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
                    counters = [0; 9];
                    None
                }
            };
            let marker = label.and_then(|label| {
                let f = frags.first()?;
                let row = galley.rows.get(f.rows.start)?;
                let e = effective_format(p.style(), &p.format_at(0));
                let spacing = props.line_spacing.unwrap_or(DEFAULT_LINE);
                let mut job = LayoutJob::default();
                job.append(&label, 0.0, text_format(&e, fonts, z, spacing));
                let g = painter.layout_job(job);
                let at = vec2(
                    M_LEFT * z + (indent + LIST_MARKER_X) * z,
                    f.offset.y + row.rect().min.y,
                );
                Some((g, at))
            });
            paras.push(ParaView {
                id: p.id(),
                text: p.text().to_owned(),
                galley,
                frags,
                marker,
            });
        }
        Layout {
            paras,
            pages: page + 1,
            zoom: z,
        }
    }

    fn page_span(&self) -> f32 {
        (PAGE_H + GAP) * self.zoom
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
        let mut best: Option<(bool, f32, &ParaView, &Frag)> = None;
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
                let other_page = f.page != page;
                if best.is_none_or(|(o, bd, _, _)| (other_page, d) < (o, bd)) {
                    best = Some((other_page, d, v, f));
                }
            }
        }
        let (_, _, v, f) = best?;
        let (y0, y1) = v.y_range(f)?;
        let y = p.y.clamp(y0 + 0.5, (y1 - 0.5).max(y0 + 0.5)) - f.offset.y;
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

    /// One row up or down, keeping the column `x` (document coordinates).
    fn vertical(&self, pos: Pos, down: bool, x: Option<f32>) -> Option<(Pos, f32)> {
        let (i, v) = self.find(pos.para)?;
        let (caret, _) = self.caret(pos)?;
        let x = x.unwrap_or(caret.center().x);
        let row = v.galley.layout_from_cursor(v.cursor(pos.offset)).row;
        let target = if down {
            if row + 1 < v.galley.rows.len() {
                Some((i, row + 1))
            } else {
                self.paras.get(i + 1).map(|_| (i + 1, 0))
            }
        } else if row > 0 {
            Some((i, row - 1))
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
}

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
        }
    }
}

impl PageView {
    /// Asks for the caret to be scrolled into view next frame.
    pub fn reveal_caret(&mut self) {
        self.scroll_to_caret = true;
    }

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
        let z = *zoom;
        egui::ScrollArea::both()
            .auto_shrink(false)
            .id_salt("page-scroll")
            .show(ui, |ui| {
                let mut layout = Layout::build(ui.painter(), s.doc(), fonts, z);
                let page_w = PAGE_W * z;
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
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::Text);
                }
                let (pressed, down, pointer, shift) = ui.input(|i| {
                    (
                        i.pointer.primary_pressed(),
                        i.pointer.primary_down(),
                        i.pointer.interact_pos(),
                        i.modifiers.shift,
                    )
                });
                if interactive
                    && pressed
                    && resp.hovered()
                    && let Some(p) = pointer.and_then(|p| layout.hit(to_doc(p)))
                {
                    resp.request_focus();
                    ed.move_to(s.doc(), p, shift);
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
                if interactive && resp.triple_clicked() {
                    ed.select_paragraph(s.doc());
                } else if interactive && resp.double_clicked() {
                    ed.select_word(s.doc());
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

                // Paint
                let painter = ui.painter().clone();
                let clip = ui.clip_rect();
                for k in 0..layout.pages {
                    let r = Rect::from_min_size(
                        origin + vec2(0.0, k as f32 * layout.page_span()),
                        vec2(page_w, PAGE_H * z),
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
                    painter.rect_filled(r, 4, theme::CARD);
                    painter.rect_stroke(r, 4, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
                }
                self.paint_selection(&painter, &layout, s.doc(), ed, origin);
                for v in &layout.paras {
                    for f in &v.frags {
                        let Some((y0, y1)) = v.y_range(f) else {
                            continue;
                        };
                        let page_left = origin.x;
                        let band = Rect::from_x_y_ranges(
                            page_left..=page_left + page_w,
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
                    }
                    if let Some((g, at)) = &v.marker {
                        painter.galley(origin + *at, g.clone(), Color32::BLACK);
                    }
                }
                if let Some((caret, page)) = layout.caret(ed.sel.head) {
                    out.caret_page = page;
                    let screen = caret.translate(origin.to_vec2());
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
            });
        out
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
            Key::Enter => ed.enter(s)?,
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
        if ed.sel.is_empty() {
            return;
        }
        let spans = ed.spans(doc);
        let last = spans.len().saturating_sub(1);
        for (n, (id, r)) in spans.iter().enumerate() {
            let Some((_, v)) = layout.find(*id) else {
                continue;
            };
            let (ca, cb) = (byte_to_char(&v.text, r.start), byte_to_char(&v.text, r.end));
            let mut first_char = 0;
            let rows = v.galley.rows.len();
            for (ri, row) in v.galley.rows.iter().enumerate() {
                let count = row.char_count_including_newline().0;
                let (a, b) = (ca.max(first_char), cb.min(first_char + count));
                let mark = n < last && ri + 1 == rows;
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
                        x1 += 5.0 * layout.zoom;
                    }
                    if let Some(f) = v.frag_of_row(ri) {
                        let y = row.rect().y_range();
                        let r = Rect::from_x_y_ranges(x0..=x1, y).translate(f.offset);
                        painter.rect_filled(r.translate(origin.to_vec2()), 0, theme::SELECTION);
                    }
                }
                first_char += count;
            }
        }
    }
}
