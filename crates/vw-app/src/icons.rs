//! Line icons drawn with the painter on a 20×20 grid, so they stay sharp at any scale.

use eframe::egui::{Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, pos2};

use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Undo,
    Redo,
    Paste,
    Cut,
    Copy,
    FormatPainter,
    Bold,
    Italic,
    Underline,
    Strike,
    Superscript,
    Subscript,
    FontColor,
    Highlight,
    ClearFormat,
    Grow,
    Shrink,
    Bullets,
    Numbering,
    IndentLess,
    IndentMore,
    AlignLeft,
    AlignCenter,
    AlignRight,
    Justify,
    LineSpacing,
    Find,
    Replace,
    SelectAll,
    New,
    Open,
    Save,
    SaveAs,
    Pdf,
    Print,
    Close,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Chevron,
    PageBreak,
    Table,
    Picture,
    Link,
    Symbol,
    Date,
    Header,
    Footer,
    PageNumber,
    Margins,
    Orientation,
    PaperSize,
    Toc,
    TocUpdate,
    Footnote,
    Caption,
    WordCount,
    Track,
    Accept,
    Reject,
    Comment,
    CommentDelete,
    NavPane,
    Marks,
    OnePage,
    PageWidth,
    RowAdd,
    ColAdd,
    RowDelete,
    ColDelete,
    TableDelete,
    Comments,
    Ai,
    Rewrite,
    Summary,
    Outline,
    Pack,
    Agent,
    Plug,
    Label,
    Gear,
}

struct Pen<'a> {
    p: &'a Painter,
    rect: Rect,
    stroke: Stroke,
    color: Color32,
    flip: bool,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        let s = self.rect.width() / 20.0;
        let x = if self.flip { 20.0 - x } else { x };
        pos2(self.rect.min.x + x * s, self.rect.min.y + y * s)
    }
    fn scale(&self) -> f32 {
        self.rect.width() / 20.0
    }
    fn line(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.p.add(Shape::line(pts, self.stroke));
    }
    fn closed(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.p.add(Shape::closed_line(pts, self.stroke));
    }
    fn filled(&self, pts: &[(f32, f32)], fill: Color32) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.p.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
    }
    fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.closed(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
    }
    fn bar(&self, x0: f32, y0: f32, x1: f32, y1: f32, fill: Color32) {
        self.filled(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], fill);
    }
    fn circle(&self, x: f32, y: f32, r: f32) {
        self.p
            .circle_stroke(self.at(x, y), r * self.scale(), self.stroke);
    }
    fn dot(&self, x: f32, y: f32, r: f32) {
        self.p
            .circle_filled(self.at(x, y), r * self.scale(), self.color);
    }
    fn text(&self, x: f32, y: f32, size: f32, family: FontFamily, s: &str) {
        self.p.text(
            self.at(x, y),
            Align2::CENTER_CENTER,
            s,
            FontId::new(size * self.scale(), family),
            self.color,
        );
    }
    fn arc(&self, cx: f32, cy: f32, r: f32, from_deg: f32, to_deg: f32) {
        let steps = 16;
        let pts: Vec<(f32, f32)> = (0..=steps)
            .map(|i| {
                let t = from_deg + (to_deg - from_deg) * i as f32 / steps as f32;
                let a = t.to_radians();
                (cx + r * a.cos(), cy + r * a.sin())
            })
            .collect();
        self.line(&pts);
    }
    fn lines(&self, rows: &[(f32, f32, f32)]) {
        for &(y, x0, x1) in rows {
            self.line(&[(x0, y), (x1, y)]);
        }
    }
}

/// Paints `icon` in `rect` (square). `accent` colours the bar of the colour icons; `bg` is the
/// button's fill, used to hide what lies behind a front shape.
pub fn paint(p: &Painter, rect: Rect, icon: Icon, color: Color32, accent: Color32, bg: Color32) {
    let stroke = Stroke::new((rect.width() / 20.0 * 1.6).max(1.0), color);
    let pen = Pen {
        p,
        rect,
        stroke,
        color,
        flip: matches!(icon, Icon::Redo),
    };
    let ui = || FontFamily::Name(theme::UI_FONT.into());
    match icon {
        Icon::Undo | Icon::Redo => {
            pen.arc(11.0, 11.5, 5.5, 180.0, 405.0);
            pen.line(&[(3.0, 8.5), (5.5, 11.8), (8.3, 8.8)]);
        }
        Icon::Paste => {
            pen.closed(&[(4.5, 4.0), (15.5, 4.0), (15.5, 18.0), (4.5, 18.0)]);
            pen.bar(7.5, 2.5, 12.5, 6.0, bg);
            pen.rect(7.5, 2.5, 12.5, 6.0);
        }
        Icon::Cut => {
            pen.circle(6.0, 15.0, 2.5);
            pen.circle(14.0, 15.0, 2.5);
            pen.line(&[(7.5, 13.0), (14.0, 2.5)]);
            pen.line(&[(12.5, 13.0), (6.0, 2.5)]);
        }
        Icon::Copy => {
            pen.rect(3.5, 3.5, 12.5, 12.5);
            pen.bar(7.5, 7.5, 16.5, 16.5, bg);
            pen.rect(7.5, 7.5, 16.5, 16.5);
        }
        Icon::FormatPainter => {
            pen.rect(3.0, 3.0, 14.0, 8.0);
            pen.line(&[
                (14.0, 5.5),
                (17.0, 5.5),
                (17.0, 11.0),
                (10.0, 11.0),
                (10.0, 18.0),
            ]);
        }
        Icon::Bold => pen.text(10.0, 10.0, 15.0, theme::bold_ui(), "B"),
        Icon::Italic => pen.text(10.0, 10.0, 15.0, theme::italic_ui(), "I"),
        Icon::Underline => {
            pen.text(10.0, 9.0, 14.0, ui(), "U");
            pen.line(&[(5.0, 17.0), (15.0, 17.0)]);
        }
        Icon::Strike => {
            pen.text(10.0, 10.0, 14.0, ui(), "S");
            pen.line(&[(4.0, 10.5), (16.0, 10.5)]);
        }
        Icon::Superscript => {
            pen.text(8.0, 11.5, 14.0, ui(), "x");
            pen.text(15.0, 5.5, 9.0, ui(), "2");
        }
        Icon::Subscript => {
            pen.text(8.0, 9.5, 14.0, ui(), "x");
            pen.text(15.0, 15.0, 9.0, ui(), "2");
        }
        Icon::FontColor => {
            pen.text(10.0, 8.0, 14.0, ui(), "A");
            pen.bar(3.0, 15.0, 17.0, 18.5, accent);
        }
        Icon::Highlight => {
            pen.closed(&[(6.0, 11.5), (12.5, 3.5), (16.0, 6.5), (9.5, 14.0)]);
            pen.line(&[(6.0, 11.5), (5.0, 13.5), (7.5, 14.5), (9.5, 14.0)]);
            pen.bar(3.0, 16.0, 17.0, 18.8, accent);
        }
        Icon::ClearFormat => {
            pen.text(8.0, 9.0, 14.0, ui(), "A");
            pen.line(&[(12.0, 12.0), (17.0, 17.0)]);
            pen.line(&[(17.0, 12.0), (12.0, 17.0)]);
        }
        Icon::Grow => {
            pen.text(8.0, 11.0, 15.0, ui(), "A");
            pen.line(&[(13.5, 7.0), (15.5, 4.5), (17.5, 7.0)]);
        }
        Icon::Shrink => {
            pen.text(8.0, 11.5, 11.0, ui(), "A");
            pen.line(&[(13.5, 4.5), (15.5, 7.0), (17.5, 4.5)]);
        }
        Icon::Bullets => {
            for y in [5.0, 10.0, 15.0] {
                pen.dot(4.0, y, 1.4);
                pen.line(&[(8.0, y), (17.0, y)]);
            }
        }
        Icon::Numbering => {
            for (y, n) in [(5.0, "1"), (10.0, "2"), (15.0, "3")] {
                pen.text(4.0, y, 6.5, theme::bold_ui(), n);
                pen.line(&[(8.0, y), (17.0, y)]);
            }
        }
        Icon::IndentLess | Icon::IndentMore => {
            pen.lines(&[
                (4.0, 3.0, 17.0),
                (8.0, 9.0, 17.0),
                (12.0, 9.0, 17.0),
                (16.0, 3.0, 17.0),
            ]);
            if icon == Icon::IndentMore {
                pen.filled(&[(3.0, 7.5), (6.5, 10.0), (3.0, 12.5)], color);
            } else {
                pen.filled(&[(6.5, 7.5), (3.0, 10.0), (6.5, 12.5)], color);
            }
        }
        Icon::AlignLeft => pen.lines(&[
            (4.0, 3.0, 17.0),
            (8.0, 3.0, 12.0),
            (12.0, 3.0, 17.0),
            (16.0, 3.0, 12.0),
        ]),
        Icon::AlignCenter => pen.lines(&[
            (4.0, 3.0, 17.0),
            (8.0, 6.0, 14.0),
            (12.0, 3.0, 17.0),
            (16.0, 6.0, 14.0),
        ]),
        Icon::AlignRight => pen.lines(&[
            (4.0, 3.0, 17.0),
            (8.0, 8.0, 17.0),
            (12.0, 3.0, 17.0),
            (16.0, 8.0, 17.0),
        ]),
        Icon::Justify => pen.lines(&[
            (4.0, 3.0, 17.0),
            (8.0, 3.0, 17.0),
            (12.0, 3.0, 17.0),
            (16.0, 3.0, 17.0),
        ]),
        Icon::LineSpacing => {
            pen.lines(&[(5.0, 9.0, 17.0), (10.0, 9.0, 17.0), (15.0, 9.0, 17.0)]);
            pen.line(&[(4.0, 3.0), (4.0, 17.0)]);
            pen.line(&[(2.0, 5.5), (4.0, 3.0), (6.0, 5.5)]);
            pen.line(&[(2.0, 14.5), (4.0, 17.0), (6.0, 14.5)]);
        }
        Icon::Find | Icon::ZoomIn | Icon::ZoomOut | Icon::ZoomReset => {
            pen.circle(8.5, 8.5, 5.5);
            pen.line(&[(12.5, 12.5), (17.0, 17.0)]);
            match icon {
                Icon::ZoomIn => {
                    pen.line(&[(6.0, 8.5), (11.0, 8.5)]);
                    pen.line(&[(8.5, 6.0), (8.5, 11.0)]);
                }
                Icon::ZoomOut => pen.line(&[(6.0, 8.5), (11.0, 8.5)]),
                Icon::ZoomReset => pen.text(8.5, 8.5, 6.0, theme::bold_ui(), "1:1"),
                _ => {}
            }
        }
        Icon::Replace => {
            pen.line(&[(3.0, 7.0), (15.5, 7.0)]);
            pen.line(&[(12.5, 4.0), (15.5, 7.0), (12.5, 10.0)]);
            pen.line(&[(17.0, 13.5), (4.5, 13.5)]);
            pen.line(&[(7.5, 10.5), (4.5, 13.5), (7.5, 16.5)]);
        }
        Icon::SelectAll => {
            for (a, b) in [
                ((3.0, 3.0), (7.0, 3.0)),
                ((9.0, 3.0), (11.0, 3.0)),
                ((13.0, 3.0), (17.0, 3.0)),
                ((3.0, 17.0), (7.0, 17.0)),
                ((9.0, 17.0), (11.0, 17.0)),
                ((13.0, 17.0), (17.0, 17.0)),
                ((3.0, 3.0), (3.0, 7.0)),
                ((3.0, 9.0), (3.0, 11.0)),
                ((3.0, 13.0), (3.0, 17.0)),
                ((17.0, 3.0), (17.0, 7.0)),
                ((17.0, 9.0), (17.0, 11.0)),
                ((17.0, 13.0), (17.0, 17.0)),
            ] {
                pen.line(&[a, b]);
            }
            pen.lines(&[(8.0, 6.5, 13.5), (12.0, 6.5, 13.5)]);
        }
        Icon::New | Icon::Pdf => {
            pen.closed(&[
                (4.5, 2.0),
                (12.0, 2.0),
                (16.0, 6.0),
                (16.0, 18.0),
                (4.5, 18.0),
            ]);
            pen.line(&[(12.0, 2.0), (12.0, 6.0), (16.0, 6.0)]);
            if icon == Icon::Pdf {
                pen.text(10.2, 12.5, 5.5, theme::bold_ui(), "PDF");
            }
        }
        Icon::Open => {
            pen.closed(&[
                (2.0, 5.0),
                (7.5, 5.0),
                (9.5, 7.0),
                (18.0, 7.0),
                (18.0, 16.0),
                (2.0, 16.0),
            ]);
            pen.line(&[(2.0, 10.0), (18.0, 10.0)]);
        }
        Icon::Save | Icon::SaveAs => {
            pen.closed(&[
                (3.0, 3.0),
                (14.5, 3.0),
                (17.0, 5.5),
                (17.0, 17.0),
                (3.0, 17.0),
            ]);
            pen.rect(6.0, 3.0, 13.0, 7.5);
            pen.rect(6.0, 11.0, 14.0, 17.0);
            if icon == Icon::SaveAs {
                pen.bar(12.0, 10.0, 19.5, 19.5, bg);
                pen.line(&[
                    (12.5, 18.5),
                    (13.0, 16.0),
                    (17.5, 11.5),
                    (19.0, 13.0),
                    (14.5, 17.5),
                    (12.5, 18.5),
                ]);
            }
        }
        Icon::Print => {
            pen.rect(6.0, 2.5, 14.0, 7.5);
            pen.rect(2.5, 7.5, 17.5, 14.0);
            pen.bar(6.0, 11.5, 14.0, 17.5, bg);
            pen.rect(6.0, 11.5, 14.0, 17.5);
        }
        Icon::Close => {
            pen.line(&[(5.0, 5.0), (15.0, 15.0)]);
            pen.line(&[(15.0, 5.0), (5.0, 15.0)]);
        }
        Icon::Chevron => pen.line(&[(6.0, 8.0), (10.0, 12.0), (14.0, 8.0)]),
        Icon::PageBreak => {
            pen.line(&[(4.0, 2.0), (4.0, 7.0), (16.0, 7.0), (16.0, 2.0)]);
            pen.line(&[(4.0, 18.0), (4.0, 13.0), (16.0, 13.0), (16.0, 18.0)]);
            for x in [2.0, 6.0, 10.0, 14.0] {
                pen.line(&[(x, 10.0), (x + 2.0, 10.0)]);
            }
        }
        Icon::Table
        | Icon::RowAdd
        | Icon::ColAdd
        | Icon::RowDelete
        | Icon::ColDelete
        | Icon::TableDelete => {
            pen.rect(2.5, 3.5, 17.5, 16.5);
            pen.line(&[(2.5, 8.0), (17.5, 8.0)]);
            pen.line(&[(2.5, 12.3), (17.5, 12.3)]);
            pen.line(&[(7.5, 3.5), (7.5, 16.5)]);
            pen.line(&[(12.5, 3.5), (12.5, 16.5)]);
            let badge = |pen: &Pen<'_>, plus: bool| {
                pen.bar(11.0, 11.0, 19.8, 19.8, bg);
                pen.circle(15.4, 15.4, 4.0);
                pen.line(&[(13.3, 15.4), (17.5, 15.4)]);
                if plus {
                    pen.line(&[(15.4, 13.3), (15.4, 17.5)]);
                }
            };
            match icon {
                Icon::RowAdd | Icon::ColAdd => badge(&pen, true),
                Icon::RowDelete | Icon::ColDelete | Icon::TableDelete => badge(&pen, false),
                _ => {}
            }
            match icon {
                Icon::RowAdd | Icon::RowDelete => pen.bar(2.5, 8.0, 11.0, 12.3, accent),
                Icon::ColAdd | Icon::ColDelete => pen.bar(7.5, 3.5, 12.5, 11.0, accent),
                _ => {}
            }
        }
        Icon::Picture => {
            pen.rect(2.5, 4.0, 17.5, 16.0);
            pen.line(&[
                (2.5, 14.0),
                (7.5, 9.0),
                (11.0, 12.5),
                (13.5, 10.0),
                (17.5, 14.0),
            ]);
            pen.circle(13.5, 7.0, 1.3);
        }
        Icon::Link => {
            pen.closed(&[
                (3.0, 10.0),
                (6.0, 7.0),
                (9.0, 7.0),
                (9.0, 9.0),
                (6.5, 9.0),
                (5.0, 10.5),
                (6.5, 12.0),
                (9.0, 12.0),
                (9.0, 14.0),
                (6.0, 14.0),
            ]);
            pen.closed(&[
                (17.0, 10.0),
                (14.0, 7.0),
                (11.0, 7.0),
                (11.0, 9.0),
                (13.5, 9.0),
                (15.0, 10.5),
                (13.5, 12.0),
                (11.0, 12.0),
                (11.0, 14.0),
                (14.0, 14.0),
            ]);
            pen.line(&[(7.5, 10.5), (12.5, 10.5)]);
        }
        Icon::Symbol => pen.text(10.0, 10.0, 15.0, ui(), "Ω"),
        Icon::Date => {
            pen.rect(3.0, 4.5, 17.0, 17.0);
            pen.line(&[(3.0, 8.5), (17.0, 8.5)]);
            pen.line(&[(6.5, 2.5), (6.5, 6.0)]);
            pen.line(&[(13.5, 2.5), (13.5, 6.0)]);
            for (x, y) in [
                (7.0, 12.0),
                (10.0, 12.0),
                (13.0, 12.0),
                (7.0, 14.8),
                (10.0, 14.8),
            ] {
                pen.dot(x, y, 0.9);
            }
        }
        Icon::Header | Icon::Footer => {
            pen.closed(&[(4.0, 2.0), (16.0, 2.0), (16.0, 18.0), (4.0, 18.0)]);
            let y = if icon == Icon::Header { 3.5 } else { 13.5 };
            pen.bar(5.5, y, 14.5, y + 3.0, accent);
            let rows: &[(f32, f32, f32)] = if icon == Icon::Header {
                &[(10.0, 6.5, 13.5), (13.0, 6.5, 13.5), (16.0, 6.5, 11.0)]
            } else {
                &[(5.0, 6.5, 13.5), (8.0, 6.5, 13.5), (11.0, 6.5, 11.0)]
            };
            pen.lines(rows);
        }
        Icon::PageNumber => {
            pen.closed(&[(4.0, 2.0), (16.0, 2.0), (16.0, 18.0), (4.0, 18.0)]);
            pen.text(10.0, 13.5, 7.5, theme::bold_ui(), "1");
            pen.lines(&[(5.5, 6.5, 13.5), (8.0, 6.5, 13.5)]);
        }
        Icon::Margins => {
            pen.rect(3.5, 2.0, 16.5, 18.0);
            pen.closed(&[(6.5, 5.0), (13.5, 5.0), (13.5, 15.0), (6.5, 15.0)]);
        }
        Icon::Orientation => {
            pen.rect(2.5, 6.0, 15.0, 15.0);
            pen.bar(8.0, 2.0, 18.0, 16.0, bg);
            pen.rect(8.0, 2.0, 17.5, 16.0);
        }
        Icon::PaperSize => {
            pen.rect(3.0, 6.0, 12.0, 18.0);
            pen.bar(8.0, 2.0, 17.0, 14.0, bg);
            pen.rect(8.0, 2.0, 17.0, 14.0);
        }
        Icon::Toc | Icon::TocUpdate => {
            pen.lines(&[(4.0, 3.0, 12.0), (8.5, 5.0, 12.0), (13.0, 5.0, 12.0)]);
            for y in [4.0, 8.5, 13.0] {
                pen.dot(16.0, y, 1.0);
            }
            if icon == Icon::TocUpdate {
                pen.bar(10.0, 11.0, 19.8, 19.8, bg);
                pen.arc(15.0, 15.5, 3.5, 200.0, 470.0);
                pen.line(&[(11.0, 13.0), (11.5, 15.5), (14.0, 14.5)]);
            } else {
                pen.lines(&[(17.0, 3.0, 12.0)]);
            }
        }
        Icon::Footnote => {
            pen.text(8.0, 7.5, 12.0, ui(), "ab");
            pen.text(15.5, 4.0, 7.0, ui(), "1");
            pen.line(&[(3.0, 13.5), (9.0, 13.5)]);
            pen.lines(&[(16.5, 3.0, 17.0)]);
        }
        Icon::Caption => {
            pen.rect(3.0, 2.5, 17.0, 11.5);
            pen.lines(&[(14.5, 3.0, 17.0), (17.5, 6.0, 14.0)]);
        }
        Icon::WordCount => {
            pen.text(10.0, 7.0, 7.5, theme::bold_ui(), "ABC");
            pen.text(10.0, 14.5, 7.5, theme::bold_ui(), "123");
        }
        Icon::Track => {
            pen.closed(&[
                (3.0, 17.0),
                (4.0, 13.0),
                (13.5, 3.5),
                (16.5, 6.5),
                (7.0, 16.0),
            ]);
            pen.line(&[(11.5, 5.5), (14.5, 8.5)]);
            pen.bar(10.0, 16.0, 18.0, 18.0, accent);
        }
        Icon::Accept => {
            pen.rect(2.5, 3.0, 13.0, 14.0);
            pen.bar(9.0, 9.0, 19.8, 19.8, bg);
            pen.line(&[(10.5, 14.5), (13.0, 17.5), (18.5, 10.5)]);
        }
        Icon::Reject => {
            pen.rect(2.5, 3.0, 13.0, 14.0);
            pen.bar(9.0, 9.0, 19.8, 19.8, bg);
            pen.line(&[(11.0, 11.0), (18.0, 18.0)]);
            pen.line(&[(18.0, 11.0), (11.0, 18.0)]);
        }
        Icon::Comment | Icon::CommentDelete | Icon::Comments => {
            pen.closed(&[
                (2.5, 3.5),
                (17.5, 3.5),
                (17.5, 13.0),
                (8.0, 13.0),
                (4.5, 16.5),
                (4.5, 13.0),
                (2.5, 13.0),
            ]);
            match icon {
                Icon::Comment => {
                    pen.line(&[(10.0, 5.5), (10.0, 11.0)]);
                    pen.line(&[(7.2, 8.3), (12.8, 8.3)]);
                }
                Icon::CommentDelete => {
                    pen.line(&[(7.5, 6.0), (12.5, 10.5)]);
                    pen.line(&[(12.5, 6.0), (7.5, 10.5)]);
                }
                _ => pen.lines(&[(6.5, 5.5, 14.5), (9.8, 5.5, 12.0)]),
            }
        }
        Icon::NavPane => {
            pen.rect(2.5, 3.0, 17.5, 17.0);
            pen.line(&[(8.0, 3.0), (8.0, 17.0)]);
            pen.lines(&[(6.5, 4.0, 6.5), (9.5, 4.0, 6.5), (12.5, 4.0, 6.5)]);
        }
        Icon::Marks => pen.text(10.0, 10.0, 15.0, ui(), "¶"),
        Icon::OnePage => {
            pen.rect(5.0, 2.0, 15.0, 18.0);
            pen.lines(&[(6.0, 7.5, 12.5), (9.0, 7.5, 12.5), (12.0, 7.5, 12.5)]);
        }
        Icon::Ai => {
            // A speech bubble with a star in it: something to talk with.
            pen.closed(&[
                (3.0, 4.0),
                (17.0, 4.0),
                (17.0, 14.0),
                (10.5, 14.0),
                (7.0, 17.5),
                (7.0, 14.0),
                (3.0, 14.0),
            ]);
            pen.line(&[(10.0, 6.2), (10.0, 11.8)]);
            pen.line(&[(7.2, 9.0), (12.8, 9.0)]);
            pen.line(&[(8.3, 7.3), (11.7, 10.7)]);
            pen.line(&[(11.7, 7.3), (8.3, 10.7)]);
        }
        Icon::Rewrite => {
            pen.lines(&[(4.5, 3.0, 13.0), (9.0, 3.0, 9.0), (13.5, 3.0, 7.0)]);
            pen.closed(&[
                (8.5, 17.0),
                (9.3, 13.6),
                (15.2, 7.7),
                (17.8, 10.3),
                (11.9, 16.2),
            ]);
        }
        Icon::Summary => {
            pen.lines(&[(3.5, 3.0, 17.0), (6.8, 3.0, 17.0)]);
            pen.line(&[(7.0, 9.5), (10.0, 12.2), (13.0, 9.5)]);
            pen.lines(&[(16.0, 6.0, 14.0)]);
        }
        Icon::Outline => {
            pen.lines(&[
                (4.5, 3.0, 12.0),
                (8.5, 6.5, 17.0),
                (12.5, 6.5, 17.0),
                (16.5, 9.5, 17.0),
            ]);
            pen.line(&[(4.0, 6.5), (4.0, 12.5), (5.0, 12.5)]);
        }
        Icon::Pack => {
            pen.closed(&[
                (10.0, 2.5),
                (17.0, 6.0),
                (17.0, 14.0),
                (10.0, 17.5),
                (3.0, 14.0),
                (3.0, 6.0),
            ]);
            pen.line(&[(3.0, 6.0), (10.0, 9.5), (17.0, 6.0)]);
            pen.line(&[(10.0, 9.5), (10.0, 17.5)]);
        }
        Icon::Agent => {
            pen.rect(3.5, 6.5, 16.5, 16.5);
            pen.line(&[(10.0, 6.5), (10.0, 3.5)]);
            pen.dot(10.0, 2.8, 1.3);
            pen.dot(7.3, 11.0, 1.2);
            pen.dot(12.7, 11.0, 1.2);
            pen.line(&[(1.5, 10.0), (1.5, 13.0)]);
            pen.line(&[(18.5, 10.0), (18.5, 13.0)]);
        }
        Icon::Plug => {
            pen.closed(&[
                (5.0, 7.5),
                (15.0, 7.5),
                (15.0, 10.5),
                (12.5, 13.5),
                (7.5, 13.5),
                (5.0, 10.5),
            ]);
            pen.line(&[(7.5, 7.5), (7.5, 3.0)]);
            pen.line(&[(12.5, 7.5), (12.5, 3.0)]);
            pen.line(&[(10.0, 13.5), (10.0, 18.0)]);
        }
        Icon::Label => {
            pen.closed(&[
                (3.0, 4.5),
                (10.5, 4.5),
                (17.0, 10.5),
                (10.5, 17.0),
                (3.0, 10.5),
            ]);
            pen.circle(6.7, 8.0, 1.3);
        }
        Icon::Gear => {
            pen.circle(10.0, 10.0, 2.6);
            pen.circle(10.0, 10.0, 5.6);
            for k in 0..8 {
                let a = (k as f32 * 45.0).to_radians();
                let (c, s) = (a.cos(), a.sin());
                pen.line(&[
                    (10.0 + 5.6 * c, 10.0 + 5.6 * s),
                    (10.0 + 8.0 * c, 10.0 + 8.0 * s),
                ]);
            }
        }
        Icon::PageWidth => {
            pen.rect(5.0, 2.0, 15.0, 18.0);
            pen.line(&[(1.5, 10.0), (18.5, 10.0)]);
            pen.line(&[(3.5, 8.0), (1.5, 10.0), (3.5, 12.0)]);
            pen.line(&[(16.5, 8.0), (18.5, 10.0), (16.5, 12.0)]);
        }
    }
}

/// The VietWord logo from the VietSoft design system (assets/brand/VietWord.svg), drawn on its
/// 64×64 grid: a blue tile, a white page with a folded corner and two lines, and a pen.
pub fn paint_logo(p: &Painter, rect: Rect) {
    let k = rect.width().min(rect.height()) / 64.0;
    let at = |x: f32, y: f32| pos2(rect.min.x + x * k, rect.min.y + y * k);
    let blue = theme::PRIMARY;
    p.rect_filled(rect, 14.0 * k, blue);
    // Rounded corners as short arcs around their centres.
    let arc = |out: &mut Vec<Pos2>, cx: f32, cy: f32, r: f32, from: f32, to: f32| {
        for i in 0..=6 {
            let t = (from + (to - from) * i as f32 / 6.0).to_radians();
            out.push(at(cx + r * t.cos(), cy + r * t.sin()));
        }
    };
    let mut page = vec![at(38.0, 9.0), at(48.0, 19.0), at(48.0, 54.0)];
    arc(&mut page, 18.0, 51.0, 3.0, 90.0, 180.0);
    arc(&mut page, 18.0, 12.0, 3.0, 180.0, 270.0);
    p.add(Shape::convex_polygon(page, Color32::WHITE, Stroke::NONE));
    let line = Stroke::new(3.6 * k, blue);
    p.add(Shape::line(
        vec![at(37.0, 9.0), at(37.0, 21.0), at(49.0, 21.0)],
        line,
    ));
    p.line_segment([at(22.0, 29.0), at(39.0, 29.0)], line);
    p.line_segment([at(22.0, 36.0), at(33.0, 36.0)], line);
    let mut pen = vec![at(31.0, 49.0), at(33.0, 40.0), at(48.0, 24.0)];
    arc(&mut pen, 49.5, 25.3, 2.0, 220.0, 320.0);
    pen.push(at(55.0, 28.0));
    arc(&mut pen, 53.7, 29.5, 2.0, 310.0, 410.0);
    pen.push(at(39.0, 47.0));
    p.add(Shape::convex_polygon(
        pen,
        Color32::from_rgb(0x9D, 0xE3, 0xFF),
        Stroke::new(2.8 * k, blue),
    ));
}
