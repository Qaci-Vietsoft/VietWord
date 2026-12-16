//! Pictures on the page: how one is painted (cropped, flipped, then turned), the handles around
//! a picked one, and what dragging a handle does to its size or to its crop.

use eframe::egui::{
    Color32, Mesh, Painter, Pos2, Rect, Stroke, StrokeKind, TextureId, Vec2, epaint::Vertex, pos2,
    vec2,
};
use vw_doc::{Image, Wrap};

use crate::theme;

/// Whether a picture takes room in the flow of text: its paragraph's lines go below it.
pub fn flows(img: &Image) -> bool {
    matches!(img.wrap, Wrap::Inline | Wrap::TopBottom)
}

/// The picture's pixels in `rect`: the part left after cropping, flipped, then turned clockwise.
pub fn mesh(texture: TextureId, rect: Rect, img: &Image) -> Mesh {
    let [l, t, r, b] = img.crop;
    let (mut u0, mut u1, mut v0, mut v1) = (l, 1.0 - r, t, 1.0 - b);
    if img.flip_h {
        std::mem::swap(&mut u0, &mut u1);
    }
    if img.flip_v {
        std::mem::swap(&mut v0, &mut v1);
    }
    // Corners clockwise from the top-left, before the turn.
    let uv = [pos2(u0, v0), pos2(u1, v0), pos2(u1, v1), pos2(u0, v1)];
    let at = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    // A quarter turn clockwise brings the bottom-left corner to the top-left.
    let k = usize::from(img.rotation / 90) % 4;
    let mut mesh = Mesh::with_texture(texture);
    for (i, pos) in at.into_iter().enumerate() {
        mesh.vertices.push(Vertex {
            pos,
            uv: uv[(i + 4 - k) % 4],
            color: Color32::WHITE,
        });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    mesh
}

/// The size of a handle, in pixels.
const HANDLE: f32 = 8.0;
/// How far from a handle a press still takes it.
const REACH: f32 = 7.0;

/// The eight handles of a box, clockwise from the top-left corner: corners are even.
pub fn handles(r: Rect) -> [Pos2; 8] {
    [
        r.left_top(),
        r.center_top(),
        r.right_top(),
        r.right_center(),
        r.right_bottom(),
        r.center_bottom(),
        r.left_bottom(),
        r.left_center(),
    ]
}

/// The handle under a point, if any.
pub fn handle_at(r: Rect, p: Pos2) -> Option<usize> {
    handles(r)
        .iter()
        .position(|h| Rect::from_center_size(*h, Vec2::splat(HANDLE + 2.0 * REACH)).contains(p))
}

/// Which sides a handle moves: left, top, right, bottom.
fn sides(handle: usize) -> [bool; 4] {
    match handle {
        0 => [true, true, false, false],
        1 => [false, true, false, false],
        2 => [false, true, true, false],
        3 => [false, false, true, false],
        4 => [false, false, true, true],
        5 => [false, false, false, true],
        6 => [true, false, false, true],
        _ => [true, false, false, false],
    }
}

/// The smallest a picture is made by dragging, in pixels.
const MIN_PX: f32 = 8.0;

/// The box that dragging a handle by `d` makes of `r`. A corner keeps the shape and the opposite
/// corner stays put; a side handle stretches one way.
pub fn resized(r: Rect, handle: usize, d: Vec2) -> Rect {
    let [l, t, right, b] = sides(handle);
    let (mut min, mut max) = (r.min, r.max);
    if l {
        min.x = (min.x + d.x).min(max.x - MIN_PX);
    }
    if right {
        max.x = (max.x + d.x).max(min.x + MIN_PX);
    }
    if t {
        min.y = (min.y + d.y).min(max.y - MIN_PX);
    }
    if b {
        max.y = (max.y + d.y).max(min.y + MIN_PX);
    }
    if handle % 2 == 1 || r.width() <= 0.0 || r.height() <= 0.0 {
        return Rect::from_min_max(min, max);
    }
    let s = ((max.x - min.x) / r.width()).max((max.y - min.y) / r.height());
    let size = vec2(r.width() * s, r.height() * s);
    let fixed = handles(r)[(handle + 4) % 8];
    let x0 = if l { fixed.x - size.x } else { fixed.x };
    let y0 = if t { fixed.y - size.y } else { fixed.y };
    Rect::from_min_size(pos2(x0, y0), size)
}

/// The box shown while a crop handle is dragged: the sides it moves follow the pointer.
pub fn crop_box(r: Rect, handle: usize, d: Vec2) -> Rect {
    let [l, t, right, b] = sides(handle);
    let (mut min, mut max) = (r.min, r.max);
    if l {
        min.x = (min.x + d.x).clamp(r.min.x - r.width(), max.x - MIN_PX);
    }
    if right {
        max.x = (max.x + d.x).clamp(min.x + MIN_PX, r.max.x + r.width());
    }
    if t {
        min.y = (min.y + d.y).clamp(r.min.y - r.height(), max.y - MIN_PX);
    }
    if b {
        max.y = (max.y + d.y).clamp(min.y + MIN_PX, r.max.y + r.height());
    }
    Rect::from_min_max(min, max)
}

/// The side of the picture itself (left 0, top 1, right 2, bottom 3) that shows as side `side`
/// of its box, after it was flipped and turned.
pub fn source_side(side: usize, img: &Image) -> usize {
    // A quarter turn clockwise brings the picture's left side to the top.
    let k = usize::from(img.rotation / 90) % 4;
    let mut s = (side + 4 - k) % 4;
    if img.flip_h && s.is_multiple_of(2) {
        s = 2 - s;
    }
    if img.flip_v && !s.is_multiple_of(2) {
        s = 4 - s;
    }
    s
}

/// The most cropping may take from two opposite sides together.
const MAX_CROP: f32 = 0.9;

/// The crop that dragging a crop handle by `d` makes, for a picture whose box is `r`.
pub fn cropped(img: &Image, r: Rect, handle: usize, d: Vec2) -> [f32; 4] {
    let [l, t, right, b] = sides(handle);
    let mut crop = img.crop;
    // How far each side of the box moves inwards, and the length it cuts across.
    let moves = [
        (l, d.x, r.width()),
        (t, d.y, r.height()),
        (right, -d.x, r.width()),
        (b, -d.y, r.height()),
    ];
    for (side, (on, inward, across)) in moves.into_iter().enumerate() {
        if !on || across <= 0.0 {
            continue;
        }
        let s = source_side(side, img);
        let other = (s + 2) % 4;
        let shown = 1.0 - crop[s] - crop[other];
        crop[s] = (crop[s] + inward / across * shown).clamp(0.0, MAX_CROP - crop[other]);
    }
    crop
}

/// The frame and handles of the picked picture; black bars at the edges while cropping.
pub fn paint_frame(p: &Painter, r: Rect, cropping: bool) {
    p.rect_stroke(r, 0, Stroke::new(1.0, theme::PRIMARY), StrokeKind::Outside);
    for (i, h) in handles(r).into_iter().enumerate() {
        if cropping {
            let bar = 4.0;
            let arm = 14.0;
            let [l, t, right, b] = sides(i);
            let mut out = Vec::new();
            if l || right {
                let x = if l { h.x } else { h.x - bar };
                let y = if i % 2 == 1 {
                    h.y - arm / 2.0
                } else if t {
                    h.y
                } else {
                    h.y - arm
                };
                out.push(Rect::from_min_size(pos2(x, y), vec2(bar, arm)));
            }
            if t || b {
                let y = if t { h.y } else { h.y - bar };
                let x = if i % 2 == 1 {
                    h.x - arm / 2.0
                } else if l {
                    h.x
                } else {
                    h.x - arm
                };
                out.push(Rect::from_min_size(pos2(x, y), vec2(arm, bar)));
            }
            for r in out {
                p.rect_filled(r, 0, Color32::BLACK);
            }
        } else {
            let sq = Rect::from_center_size(h, Vec2::splat(HANDLE));
            p.rect(
                sq,
                2,
                Color32::WHITE,
                Stroke::new(1.0, theme::PRIMARY),
                StrokeKind::Middle,
            );
        }
    }
}

/// The outline of where a dragged picture will go.
pub fn paint_preview(p: &Painter, r: Rect) {
    p.rect_stroke(
        r,
        0,
        Stroke::new(1.0, theme::PRIMARY.gamma_multiply(0.8)),
        StrokeKind::Middle,
    );
    p.rect_filled(r, 0, theme::PRIMARY.gamma_multiply(0.08));
}
