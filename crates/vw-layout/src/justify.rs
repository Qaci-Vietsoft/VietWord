//! Justified text: every full line of a paragraph ends at the right margin, and the first keeps
//! its indent. The text engine's own way loses the indent and counts the space at the end of a
//! line, so lines are laid out flush left and spread here.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use epaint::Galley;
use epaint::text::Row;

/// Text as it was laid out, and spread.
type Spread = (Arc<Galley>, Arc<Galley>);

thread_local! {
    /// What was spread before, by the text's place in memory and the width. The window lays
    /// the pages out for every frame and the text engine gives it the same text back, so only
    /// what changed is spread again.
    static SPREAD: RefCell<HashMap<(usize, u32), Spread>> = RefCell::default();
}

/// Forgets the text nobody else holds any more.
pub fn forget_old() {
    SPREAD.with_borrow_mut(|all| all.retain(|_, (from, _)| Arc::strong_count(from) > 1));
}

/// Spreads the lines of `galley`, laid out flush left, to `width`: all but the last one and
/// those ended by hand.
pub fn justify(galley: Arc<Galley>, width: f32) -> Arc<Galley> {
    // The text is held here with what was made of it, so its place is not used again.
    let key = (Arc::as_ptr(&galley) as usize, width.to_bits());
    if let Some(done) = SPREAD.with_borrow(|all| all.get(&key).map(|(_, to)| Arc::clone(to))) {
        return done;
    }
    let done = spread_lines(Arc::clone(&galley), width);
    if !Arc::ptr_eq(&done, &galley) {
        SPREAD.with_borrow_mut(|all| all.insert(key, (galley, Arc::clone(&done))));
    }
    done
}

fn spread_lines(mut galley: Arc<Galley>, width: f32) -> Arc<Galley> {
    let full = |k: usize, g: &Galley| k + 1 < g.rows.len() && !g.rows[k].ends_with_newline;
    if !(0..galley.rows.len()).any(|k| full(k, &galley)) {
        return galley;
    }
    let g = Arc::make_mut(&mut galley);
    let pixels = g.pixels_per_point;
    for k in 0..g.rows.len() {
        if full(k, g) {
            let row = &mut g.rows[k];
            let to = width - row.pos.x;
            spread(Arc::make_mut(&mut row.row), to, pixels);
            g.mesh_bounds |= row.visuals.mesh_bounds.translate(row.pos.to_vec2());
        }
    }
    g.rect.max.x = g.rect.max.x.max(width);
    galley
}

/// Shares the room left before `width` out among the spaces between the words of a line.
fn spread(row: &mut Row, width: f32, pixels: f32) {
    let space = |c: char| c.is_whitespace();
    let first = row.glyphs.iter().position(|g| !space(g.chr));
    let last = row.glyphs.iter().rposition(|g| !space(g.chr));
    let (Some(first), Some(last)) = (first, last) else {
        return;
    };
    let words = &row.glyphs[first..last];
    let spaces = words.iter().filter(|g| space(g.chr)).count();
    let room = width - row.glyphs[last].max_x();
    if spaces == 0 || room <= 0.0 {
        return;
    }
    // How far each letter moves, to whole pixels of the screen; and where each stood.
    let mut passed = 0;
    let mut moves = Vec::with_capacity(row.glyphs.len());
    for (i, g) in row.glyphs.iter().enumerate() {
        let by = room * passed as f32 / spaces as f32;
        moves.push((g.pos.x, (by * pixels).round() / pixels));
        if (first..last).contains(&i) && space(g.chr) {
            passed += 1;
        }
    }
    let visuals = &mut row.visuals;
    let letters = visuals.glyph_vertex_range.clone();
    for (i, g) in row.glyphs.iter().enumerate() {
        let from = g.first_vertex as usize;
        let next = row.glyphs.get(i + 1);
        let to = next.map_or(letters.end, |n| n.first_vertex as usize);
        for v in visuals.mesh.vertices.get_mut(from..to).unwrap_or_default() {
            v.pos.x += moves[i].1;
        }
    }
    // Backgrounds and lines under the text start and end where some letter does.
    let near = |x: f32| {
        let i = moves.partition_point(|(at, _)| *at < x);
        let close = |k: usize| moves.get(k).map(|(at, by)| ((at - x).abs(), *by));
        let (a, b) = (i.checked_sub(1).and_then(close), close(i));
        match (a, b) {
            (Some(a), Some(b)) => {
                if a.0 < b.0 {
                    a.1
                } else {
                    b.1
                }
            }
            (Some((_, by)), None) | (None, Some((_, by))) => by,
            (None, None) => 0.0,
        }
    };
    for (n, v) in visuals.mesh.vertices.iter_mut().enumerate() {
        if !letters.contains(&n) {
            v.pos.x += near(v.pos.x);
        }
    }
    for (g, (_, by)) in row.glyphs.iter_mut().zip(&moves) {
        g.pos.x += by;
    }
    visuals.mesh_bounds = visuals.mesh.calc_bounds();
    row.size.x = width;
}
