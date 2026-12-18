//! The page view: lays the document out on pages of the size and margins its settings give,
//! with tables, pictures, header and footer, page numbers, footnotes, tracked changes and
//! comments; paints it with the caret and selection; and turns keys, the mouse and the input
//! method into [`Editor`] calls. It never changes the document itself.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, CursorIcon, Event, EventFilter, FontId, Galley, ImeEvent, Key, Modifiers,
    Painter, Pos2, Rect, Response, Sense, Shadow, Stroke, StrokeKind, TextureHandle, Ui, Vec2,
    pos2, text::LayoutJob, vec2,
};
use vw_doc::{Align as ParaAlign, BlockId, BorderLine, Document, NumberPlace, PageBorder, Wrap};
use vw_engine::{CmdError, Session};

use crate::editor::{Editor, Move, Pos, ai_spans, effective_format, effective_format_in};
use crate::picture;
use crate::theme::{self, Fonts};

pub use vw_layout::page::PX_PER_PT;
use vw_layout::page::{
    AI_BG, COMMENT_BG, DEFAULT_LINE, GRID, Geo, HEADER_FROM_EDGE, INSERTED_AI, LINE_EM, Layer,
    Layout, MARKS, MM, PAD, ParaView, PicView, text_format,
};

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
/// shadow, at its space from the edge (WRD-F4.4).
pub fn paint_border(painter: &Painter, b: &PageBorder, page: Rect, px: f32) {
    let r = page.shrink(b.space_pt * px);
    let w = (b.width_pt * px).max(1.0);
    let color = theme::rgb(b.color);
    let ink = Stroke::new(w, color);
    let thin = Stroke::new((w / 3.0).max(1.0), color);
    let frame = |r: Rect, s: Stroke| {
        painter.rect_stroke(r, 0, s, StrokeKind::Inside);
    };
    match b.line {
        BorderLine::Single => frame(r, ink),
        BorderLine::Dotted => {
            let spacing = (w * 2.5).max(3.0);
            painter.extend(egui::Shape::dotted_line(
                &corners(r.shrink(w / 2.0)),
                color,
                spacing,
                w / 2.0,
            ));
        }
        BorderLine::Dashed => {
            painter.extend(egui::Shape::dashed_line(
                &corners(r.shrink(w / 2.0)),
                ink,
                (w * 4.0).max(4.0),
                (w * 2.0).max(2.0),
            ));
        }
        BorderLine::Double => {
            frame(r, ink);
            frame(r.shrink(w * 3.0), ink);
        }
        BorderLine::Triple => {
            for k in 0..3 {
                frame(r.shrink(w * 2.0 * k as f32), ink);
            }
        }
        BorderLine::ThickThin => {
            frame(r, ink);
            frame(r.shrink(w * 1.6), thin);
        }
        BorderLine::ThinThick => {
            frame(r, thin);
            frame(r.shrink(thin.width + w * 0.6), ink);
        }
        BorderLine::Wave => {
            // Along each side in turn, the line swings out and in.
            let amp = (w * 1.2).max(1.5);
            let period = (w * 7.0).max(8.0);
            let r = r.shrink(amp + w / 2.0);
            let mut points = Vec::new();
            let c = corners(r);
            for side in c.windows(2) {
                let (a, z) = (side[0], side[1]);
                let len = (z - a).length();
                let along = (z - a) / len.max(1.0);
                let out = vec2(along.y, -along.x);
                let steps = (len / 2.0).ceil().max(1.0) as usize;
                for s in 0..steps {
                    let t = s as f32 * len / steps as f32;
                    let swing = (t / period * std::f32::consts::TAU).sin() * amp;
                    points.push(a + along * t + out * swing);
                }
            }
            points.push(c[0]);
            painter.add(egui::Shape::line(points, ink));
        }
    }
    if b.shadow {
        // Below and to the right, as if the frame stood off the paper.
        let sh = (w * 2.0).max(2.0);
        let right = Rect::from_min_max(
            pos2(r.right(), r.top() + sh),
            pos2(r.right() + sh, r.bottom() + sh),
        );
        let bottom = Rect::from_min_max(
            pos2(r.left() + sh, r.bottom()),
            pos2(r.right() + sh, r.bottom() + sh),
        );
        painter.rect_filled(right, 0, color);
        painter.rect_filled(bottom, 0, color);
    }
}

/// The page's own look from the Design tab: its border and its watermark, under the text.
/// `index`: which page it is, the first being 0.
fn paint_design(
    painter: &Painter,
    fonts: &Fonts,
    st: &vw_doc::Settings,
    page: Rect,
    z: f32,
    index: usize,
) {
    let d = &st.design;
    if let Some(b) = d.border.filter(|b| b.on_page(index)) {
        paint_border(painter, &b, page, PX_PER_PT * z);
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
                let mut layout =
                    Layout::build(&mut |job| ui.painter().layout_job(job), s.doc(), fonts, z);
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
                            layout = Layout::build(
                                &mut |job| ui.painter().layout_job(job),
                                s.doc(),
                                fonts,
                                z,
                            );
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
                            layout = Layout::build(
                                &mut |job| ui.painter().layout_job(job),
                                s.doc(),
                                fonts,
                                z,
                            );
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
                        layout = Layout::build(
                            &mut |job| ui.painter().layout_job(job),
                            s.doc(),
                            fonts,
                            z,
                        );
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
                    paint_design(&painter, fonts, &settings, r, z, k);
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
