//! The property changes a .doc keeps for characters, paragraphs and sections: a code of two
//! bytes, then a value whose length the code tells (MS-DOC 2.2.5, 2.6).

use vw_doc::{Align, TextFormat, VertAlign};

use crate::bytes::{i16_at, part, u8_at, u16_at, u32_at};

/// Goes over the changes in `list`, each with its code and value.
pub fn each(list: &[u8]) -> impl Iterator<Item = (u16, &[u8])> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let code = u16_at(list, at)?;
        let value = at + 2;
        let (skip, len) = match code >> 13 {
            0 | 1 => (0, 1),
            2 | 4 | 5 => (0, 2),
            3 => (0, 4),
            7 => (0, 3),
            // The table definition counts its length in two bytes, one more than it has.
            _ if code == 0xD608 => (2, usize::from(u16_at(list, value)?).saturating_sub(1)),
            _ => (1, usize::from(u8_at(list, value)?)),
        };
        let out = part(list, value + skip, len)?;
        at = value + skip + len;
        Some((code, out))
    })
}

fn num(v: &[u8]) -> i32 {
    match v.len() {
        0 => 0,
        1 => i32::from(v[0]),
        2 | 3 => i32::from(i16_at(v, 0).unwrap_or(0)),
        _ => u32_at(v, 0).unwrap_or(0).cast_signed(),
    }
}

/// Twips (a twentieth of a point) as points.
fn pt(v: &[u8]) -> f32 {
    num(v) as f32 / 20.0
}

/// How characters look, all of it filled in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chp {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub hidden: bool,
    pub deleted: bool,
    pub vert: VertAlign,
    /// Which of the document's fonts.
    pub font: u16,
    pub size_pt: f32,
    pub color: Option<[u8; 3]>,
    pub highlight: Option<[u8; 3]>,
    /// Where the picture a picture sign stands for is in the data stream.
    pub picture: Option<u32>,
}

/// The sixteen colours a number stands for.
fn palette(n: u8) -> Option<[u8; 3]> {
    Some(match n {
        1 => [0, 0, 0],
        2 => [0, 0, 255],
        3 => [0, 255, 255],
        4 => [0, 255, 0],
        5 => [255, 0, 255],
        6 => [255, 0, 0],
        7 => [255, 255, 0],
        8 => [255, 255, 255],
        9 => [0, 0, 128],
        10 => [0, 128, 128],
        11 => [0, 128, 0],
        12 => [128, 0, 128],
        13 => [128, 0, 0],
        14 => [128, 128, 0],
        15 => [128, 128, 128],
        16 => [192, 192, 192],
        _ => return None,
    })
}

impl Chp {
    /// Applies changes; `style` is what a value "as the style" means.
    pub fn apply(&mut self, list: &[u8], style: &Chp) {
        for (code, v) in each(list) {
            let first = v.first().copied().unwrap_or(0);
            let toggle = |of_style: bool| match first {
                0x80 => of_style,
                0x81 => !of_style,
                n => n != 0,
            };
            match code {
                0x0835 => self.bold = toggle(style.bold),
                0x0836 => self.italic = toggle(style.italic),
                0x0837 | 0x2A53 => self.strike = toggle(style.strike),
                0x083C => self.hidden = toggle(style.hidden),
                0x0800 => self.deleted = first != 0,
                0x2A3E => self.underline = first != 0,
                0x2A48 => {
                    self.vert = match first {
                        1 => VertAlign::Super,
                        2 => VertAlign::Sub,
                        _ => VertAlign::Baseline,
                    }
                }
                0x4A43 => self.size_pt = (num(v) as f32 / 2.0).clamp(1.0, 1638.0),
                0x4A4F => self.font = num(v) as u16,
                0x2A42 => self.color = palette(first).filter(|c| *c != [0, 0, 0]),
                0x6870 => {
                    let auto = v.get(3).is_some_and(|a| *a != 0);
                    self.color = (!auto && v.len() == 4).then(|| [v[0], v[1], v[2]]);
                }
                0x2A0C => self.highlight = palette(first),
                0x6A03 => self.picture = u32_at(v, 0),
                _ => {}
            }
        }
    }

    /// This as a run's format, in text whose own font and size are `font` and `size`.
    pub fn format(&self, fonts: &[String], font: Option<&str>, size: f32) -> TextFormat {
        let on = |b: bool| b.then_some(true);
        let name = fonts.get(usize::from(self.font));
        TextFormat {
            hidden: self.hidden,
            size_pt: (self.size_pt != size).then_some(self.size_pt),
            color: self.color,
            bold: on(self.bold),
            italic: on(self.italic),
            underline: on(self.underline),
            strike: on(self.strike),
            vert: (self.vert != VertAlign::Baseline).then_some(self.vert),
            font: name.filter(|n| Some(n.as_str()) != font).cloned(),
            highlight: self.highlight,
            ..TextFormat::default()
        }
    }
}

/// How a paragraph stands.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pap {
    pub align: Align,
    pub in_table: bool,
    /// The mark that ends a table row, not a paragraph of text.
    pub row_end: bool,
    pub page_break_before: bool,
    pub left_pt: f32,
    pub first_line_pt: f32,
    pub before_pt: f32,
    pub after_pt: f32,
    /// Lines apart, as a multiple of single.
    pub line: Option<f32>,
    /// The list it is in, from 1; 0 for none.
    pub list: u16,
    pub level: u8,
    /// Where a frame around it stands, as a page number may be: -4 in the middle, -8 at the
    /// right.
    pub frame_x: Option<i16>,
    /// Where the cells of the row end, in twips, and which carry on the cell above.
    pub cells: Vec<i16>,
    pub merged_down: Vec<bool>,
}

impl Pap {
    pub fn apply(&mut self, list: &[u8]) {
        for (code, v) in each(list) {
            let first = v.first().copied().unwrap_or(0);
            match code {
                0x2403 | 0x2461 => {
                    self.align = match first {
                        0 => Align::Left,
                        1 => Align::Center,
                        2 => Align::Right,
                        _ => Align::Justify,
                    }
                }
                0x2416 => self.in_table = first != 0,
                0x2417 => self.row_end = first != 0,
                0x2407 => self.page_break_before = first != 0,
                0x840F | 0x845E => self.left_pt = pt(v),
                0x8411 | 0x8460 => self.first_line_pt = pt(v),
                0xA413 => self.before_pt = f32::from(u16_at(v, 0).unwrap_or(0)) / 20.0,
                0xA414 => self.after_pt = f32::from(u16_at(v, 0).unwrap_or(0)) / 20.0,
                0x6412 => {
                    let (lines, times) = (i16_at(v, 0).unwrap_or(0), i16_at(v, 2).unwrap_or(0));
                    self.line = (times == 1 && lines > 0).then(|| f32::from(lines) / 240.0);
                }
                0x460B => self.list = u16_at(v, 0).unwrap_or(0),
                0x260A => self.level = first.min(8),
                0x8418 => self.frame_x = i16_at(v, 0),
                0xD608 => self.row(v),
                _ => {}
            }
        }
    }

    /// The cells of a row: their count, where each starts and the last ends, then 20 bytes on
    /// each.
    fn row(&mut self, v: &[u8]) {
        let count = usize::from(u8_at(v, 0).unwrap_or(0));
        self.cells = (0..=count).filter_map(|k| i16_at(v, 1 + 2 * k)).collect();
        let about = 1 + 2 * (count + 1);
        self.merged_down = (0..count)
            .map(|k| {
                let flags = u16_at(v, about + 20 * k).unwrap_or(0);
                // Vertically merged, and not the cell the merge starts with.
                flags & 0x20 != 0 && flags & 0x40 == 0
            })
            .collect();
    }
}

/// The page of a section.
#[derive(Debug, Clone, PartialEq)]
pub struct Sep {
    pub width_pt: f32,
    pub height_pt: f32,
    pub left_pt: f32,
    pub right_pt: f32,
    pub top_pt: f32,
    pub bottom_pt: f32,
    /// The first page has a header and footer of its own.
    pub title_page: bool,
    /// The section starts on the page the one before ends on.
    pub continuous: bool,
}

impl Default for Sep {
    fn default() -> Sep {
        Sep {
            width_pt: 612.0,
            height_pt: 792.0,
            left_pt: 90.0,
            right_pt: 90.0,
            top_pt: 72.0,
            bottom_pt: 72.0,
            title_page: false,
            continuous: false,
        }
    }
}

impl Sep {
    pub fn apply(&mut self, list: &[u8]) {
        for (code, v) in each(list) {
            match code {
                0xB01F => self.width_pt = pt(v),
                0xB020 => self.height_pt = pt(v),
                0xB021 => self.left_pt = pt(v),
                0xB022 => self.right_pt = pt(v),
                // Negative when the header may not push the text down.
                0x9023 => self.top_pt = pt(v).abs(),
                0x9024 => self.bottom_pt = pt(v).abs(),
                0x300A => self.title_page = num(v) != 0,
                0x3009 => self.continuous = num(v) == 0,
                _ => {}
            }
        }
    }
}
