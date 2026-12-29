//! Makes a document of the lines of a PDF: which lines are one paragraph, how it is aligned,
//! what repeats on every page (header, page number) and so is not text. A PDF does not say; the
//! places of the lines do.

use std::collections::HashMap;

use vw_doc::{
    Align, Base, Document, ListKind, NumberPlace, PageSetup, ParaProps, Settings, TextFormat,
};

use crate::pdf::{Line, PdfPage, Span, pdf_lines};
use crate::{ImportError, Kind, Opened};

/// Fonts whose names in a PDF ("ABCDEF+TimesNewRomanPS-BoldMT") are told apart.
const FONTS: [&str; 14] = [
    "Times New Roman",
    "Arial",
    "Calibri",
    "Cambria",
    "Tahoma",
    "Verdana",
    "Segoe UI",
    "Palatino Linotype",
    "Constantia",
    "Candara",
    "Corbel",
    "Be Vietnam Pro",
    "Courier New",
    "Georgia",
];

fn font_name(postscript: &str) -> Option<&'static str> {
    let name = postscript.split_once('+').map_or(postscript, |(_, n)| n);
    let plain = |s: &str| {
        let kept = s.chars().filter(|c| c.is_alphanumeric());
        kept.flat_map(char::to_lowercase).collect::<String>()
    };
    let name = plain(name);
    let mut known = FONTS.iter();
    known.find(|f| name.starts_with(&plain(f))).copied()
}

/// Lines on one baseline: one line of text, or the cells of a table row.
struct Row<'a> {
    page: usize,
    lines: Vec<&'a Line>,
}

impl Row<'_> {
    fn x0(&self) -> f32 {
        self.lines[0].x0
    }
    fn x1(&self) -> f32 {
        self.lines[self.lines.len() - 1].x1
    }
    fn y(&self) -> f32 {
        self.lines[0].y
    }
    fn size(&self) -> f32 {
        self.lines[0].size
    }
    /// How wide its first word is, about.
    fn first_word(&self) -> f32 {
        let l = self.lines[0];
        let all = l.text.chars().count().max(1);
        let word = l.text.split(' ').next().unwrap_or_default();
        (l.x1 - l.x0) * word.chars().count() as f32 / all as f32
    }
    fn text(&self) -> String {
        let parts: Vec<&str> = self.lines.iter().map(|l| l.text.trim()).collect();
        parts.join("\t")
    }
}

/// The edges of the text of a column, and how far apart its lines are.
#[derive(Clone, Copy)]
struct Column {
    left: f32,
    right: f32,
    /// Baseline to baseline in one paragraph, in ems.
    pitch: f32,
}

pub fn read(bytes: &[u8]) -> Result<Opened, ImportError> {
    let pages = pdf_lines(bytes)?;
    if pages.iter().all(|p| p.lines.is_empty()) {
        return Err(ImportError::NoText);
    }
    let marginal = Marginal::find(&pages);
    // The rows in reading order, with the column each is in.
    let mut rows: Vec<(Row<'_>, Column)> = Vec::new();
    for (n, page) in pages.iter().enumerate() {
        let lines: Vec<&Line> = page
            .lines
            .iter()
            .filter(|l| !l.turned && !marginal.has(page, l))
            .collect();
        let columns = columns(page, lines);
        let only = columns.len() == 1;
        for column in columns {
            let mut about = measure(&column);
            // Text that wraps comes near the margin; short lines alone do not show where it is.
            let margin = page.width - about.left;
            if only && about.right < margin - 0.25 * page.width {
                about.right = margin;
            }
            for row in in_rows(n, column) {
                rows.push((row, about));
            }
        }
    }
    // A page with only short lines is as wide as the others.
    let edges: Vec<(f32, f32)> = rows.iter().map(|(_, c)| (c.left, c.right)).collect();
    for (_, c) in &mut rows {
        let same = edges
            .iter()
            .filter(|(left, _)| (left - c.left).abs() < 20.0);
        c.right = same.map(|(_, right)| *right).fold(c.right, f32::max);
    }
    let body = body_format(&pages);
    let mut doc = Document::with_seed(rows.len() as u64 + 1);
    let last_line = |n: usize| {
        let of_page = rows.iter().filter(|(r, _)| r.page == n);
        of_page.map(|(r, _)| r.y()).fold(0.0, f32::max)
    };
    let mut bottom: f32 = 0.0;
    for n in 0..pages.len() {
        bottom = bottom.max(last_line(n));
    }
    // A page that ends well above where text can go was ended by hand.
    let short: Vec<bool> = (0..pages.len())
        .map(|n| last_line(n) < bottom.max(pages[n].height * 0.88) - 5.0 * body.1)
        .collect();
    let mut from = 0;
    while from < rows.len() {
        let mut to = from + 1;
        while to < rows.len() && joins(&rows, from, to, &short) {
            to += 1;
        }
        let new_page = from > 0 && {
            let (before, now) = (rows[from - 1].0.page, rows[from].0.page);
            now > before && short[before]
        };
        paragraph(&mut doc, &rows[from..to], &body, new_page);
        from = to;
    }
    doc.set_settings(settings(&pages, &rows, &body, &marginal, bottom));
    let mut notes = Vec::new();
    let pictures: usize = pages.iter().map(|p| p.pictures).sum();
    if pictures > 0 {
        notes.push("ảnh".to_owned());
    }
    if pages.iter().any(|p| p.strokes > 0) {
        notes.push("khung bảng và hình vẽ".to_owned());
    }
    Ok(Opened {
        doc,
        kind: Kind::Pdf,
        notes,
    })
}

/// Lines at the top and bottom that repeat from page to page.
struct Marginal {
    /// Such a line's text without its digits, at the top or not, and in how many pages.
    repeated: HashMap<(String, bool), usize>,
    header: String,
    footer: String,
    number: Option<(NumberPlace, Align)>,
}

/// How much of the page's height the header, and the footer, may take.
const EDGE: f32 = 0.1;

fn no_digits(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_numeric())
        .collect::<String>()
        .trim()
        .to_owned()
}

impl Marginal {
    fn at_edge(page: &PdfPage, l: &Line) -> Option<bool> {
        if l.y < page.height * EDGE {
            Some(true)
        } else if l.y > page.height * (1.0 - EDGE) {
            Some(false)
        } else {
            None
        }
    }

    fn find(pages: &[PdfPage]) -> Marginal {
        let mut seen: HashMap<(String, bool), usize> = HashMap::new();
        for page in pages {
            let mut here: Vec<(String, bool)> = page
                .lines
                .iter()
                .filter(|l| !l.turned)
                .filter_map(|l| Some((no_digits(&l.text), Self::at_edge(page, l)?)))
                .collect();
            here.sort();
            here.dedup();
            for k in here {
                *seen.entry(k).or_default() += 1;
            }
        }
        // On most pages: the first may have none.
        let least = (pages.len() / 2 + 1).max(2);
        seen.retain(|_, n| *n >= least);
        let mut out = Marginal {
            repeated: seen,
            header: String::new(),
            footer: String::new(),
            number: None,
        };
        // As they are on the last page, where a first page of its own look is not in the way.
        let Some(page) = pages.last().filter(|_| !out.repeated.is_empty()) else {
            return out;
        };
        let edge: Vec<&Line> = page.lines.iter().filter(|l| out.has(page, l)).collect();
        for l in edge {
            let top = Self::at_edge(page, l) == Some(true);
            let number = pages.len().to_string();
            let text = l.text.trim();
            let bare: String = text.chars().filter(|c| c.is_alphanumeric()).collect();
            if bare == number {
                let middle = (l.x0 + l.x1) / 2.0 / page.width;
                let align = match middle {
                    m if m < 0.35 => Align::Left,
                    m if m > 0.65 => Align::Right,
                    _ => Align::Center,
                };
                let place = if top {
                    NumberPlace::Header
                } else {
                    NumberPlace::Footer
                };
                out.number = Some((place, align));
                continue;
            }
            let to = if top {
                &mut out.header
            } else {
                &mut out.footer
            };
            if !to.is_empty() {
                to.push('\n');
            }
            to.push_str(text);
        }
        out
    }

    fn has(&self, page: &PdfPage, l: &Line) -> bool {
        Self::at_edge(page, l)
            .is_some_and(|top| self.repeated.contains_key(&(no_digits(&l.text), top)))
    }
}

/// Splits a page into columns of text to read one after the other; one if it has none. Cells of
/// a table stand side by side too, but do not fill their columns as running text does.
fn columns<'a>(page: &PdfPage, lines: Vec<&'a Line>) -> Vec<Vec<&'a Line>> {
    if lines.len() < 10 {
        return vec![lines];
    }
    let crossing = |x: f32| lines.iter().filter(|l| l.x0 < x && l.x1 > x).count();
    let steps = (0..=30).map(|k| page.width * (0.35 + 0.01 * k as f32));
    let Some(gutter) =
        steps.min_by_key(|x| (crossing(*x), ((x / page.width - 0.5).abs() * 100.0) as i32))
    else {
        return vec![lines];
    };
    if crossing(gutter) * 3 > lines.len() {
        return vec![lines];
    }
    let mut out: Vec<Vec<&Line>> = Vec::new();
    let mut whole: Vec<&Line> = Vec::new();
    let mut sides: [Vec<&Line>; 2] = Default::default();
    let mut close = |whole: &mut Vec<&'a Line>, sides: &mut [Vec<&'a Line>; 2]| {
        let running = |side: &[&Line], width: f32| {
            let mut wide: Vec<f32> = side.iter().map(|l| l.x1 - l.x0).collect();
            wide.sort_by(f32::total_cmp);
            side.len() >= 5 && wide[wide.len() / 2] > 0.6 * width
        };
        let width = |side: &[&Line]| {
            let left = side.iter().map(|l| l.x0).fold(f32::MAX, f32::min);
            let right = side.iter().map(|l| l.x1).fold(0.0, f32::max);
            // A narrow run of short cells is no column of text.
            (right - left).max(page.width * 0.25)
        };
        let [left, right] = std::mem::take(sides);
        if running(&left, width(&left)) && running(&right, width(&right)) {
            if !whole.is_empty() {
                out.push(std::mem::take(whole));
            }
            out.push(left);
            out.push(right);
        } else {
            whole.extend(left);
            whole.extend(right);
        }
    };
    for l in lines {
        if l.x0 < gutter && l.x1 > gutter {
            close(&mut whole, &mut sides);
            whole.push(l);
        } else {
            sides[usize::from(l.x0 >= gutter)].push(l);
        }
    }
    close(&mut whole, &mut sides);
    if !whole.is_empty() {
        out.push(whole);
    }
    out
}

fn in_rows(page: usize, mut lines: Vec<&Line>) -> Vec<Row<'_>> {
    lines.sort_by(|a, b| a.y.total_cmp(&b.y));
    let mut out: Vec<Row<'_>> = Vec::new();
    for l in lines {
        match out.last_mut() {
            Some(r) if l.y - r.y() < 0.3 * l.size.max(r.size()) => r.lines.push(l),
            _ => out.push(Row {
                page,
                lines: vec![l],
            }),
        }
    }
    for r in &mut out {
        r.lines.sort_by(|a, b| a.x0.total_cmp(&b.x0));
    }
    out
}

/// The value in the middle.
fn median(mut all: Vec<f32>) -> Option<f32> {
    all.sort_by(f32::total_cmp);
    all.get(all.len() / 2).copied()
}

fn measure(lines: &[&Line]) -> Column {
    let left = lines.iter().map(|l| l.x0).fold(f32::MAX, f32::min);
    let right = lines.iter().map(|l| l.x1).fold(0.0, f32::max);
    let mut by_y: Vec<&&Line> = lines.iter().collect();
    by_y.sort_by(|a, b| a.y.total_cmp(&b.y));
    let steps = by_y.windows(2).map(|w| (w[1].y - w[0].y) / w[1].size);
    let steps: Vec<f32> = steps.filter(|s| (0.8..3.5).contains(s)).collect();
    Column {
        left,
        right,
        pitch: median(steps).unwrap_or(1.2),
    }
}

/// A sign or number a list item starts with.
fn starts_item(text: &str) -> bool {
    let first = text.split_whitespace().next().unwrap_or_default();
    if matches!(
        first,
        "•" | "▪" | "■" | "●" | "○" | "–" | "-" | "+" | "*" | "✓" | "➢"
    ) {
        return true;
    }
    let numbered = first.strip_suffix(['.', ')']).unwrap_or_default();
    (1..=3).contains(&numbered.len())
        && (numbered.chars().all(|c| c.is_ascii_digit())
            || (numbered.len() == 1 && numbered.chars().all(char::is_alphabetic)))
}

/// Whether row `n` goes on with the paragraph that started with row `from`: the row before it
/// is full, that is, had no room for this one's first word.
fn joins(rows: &[(Row<'_>, Column)], from: usize, n: usize, short: &[bool]) -> bool {
    let ((first, _), (above, column), (row, own)) = (&rows[from], &rows[n - 1], &rows[n]);
    if above.lines.len() > 1 || row.lines.len() > 1 {
        return false;
    }
    let size = row.size();
    if (above.size() - size).abs() > 0.1 * size || starts_item(&row.lines[0].text) {
        return false;
    }
    let room = column.right - above.x1();
    if room > row.first_word() + 0.35 * size {
        return false;
    }
    let same_column = above.page == row.page && row.y() > above.y();
    if same_column {
        if row.y() - above.y() > column.pitch * 1.25 * size {
            return false;
        }
    } else if above.page != row.page && short[above.page] {
        return false;
    }
    // A first line further in than the lines of this paragraph starts the next one.
    let item = starts_item(&first.lines[0].text);
    let inward = (row.x0() - own.left) - (above.x0() - column.left).min(first.x0() - column.left);
    item || inward < 0.8 * size
}

/// The font and size most of the text has.
fn body_format(pages: &[PdfPage]) -> (Option<&'static str>, f32) {
    let mut sizes: HashMap<i32, usize> = HashMap::new();
    let mut fonts: HashMap<Option<&'static str>, usize> = HashMap::new();
    let lines = pages.iter().flat_map(|p| &p.lines);
    for s in lines.flat_map(|l| &l.spans) {
        let n = s.text.chars().count();
        *sizes.entry(half_points(s.size)).or_default() += n;
        *fonts.entry(font_name(&s.font)).or_default() += n;
    }
    let size = sizes.into_iter().max_by_key(|(k, n)| (*n, *k));
    let font = fonts.into_iter().max_by_key(|(k, n)| (*n, *k));
    (
        font.and_then(|f| f.0),
        size.map_or(13.0, |(k, _)| k as f32 / 2.0),
    )
}

fn half_points(size: f32) -> i32 {
    (size * 2.0).round().clamp(2.0, 3000.0) as i32
}

fn format(s: &Span, body: &(Option<&'static str>, f32)) -> TextFormat {
    let size = half_points(s.size) as f32 / 2.0;
    let on = |b: bool| b.then_some(true);
    TextFormat {
        size_pt: (size != body.1).then_some(size),
        bold: on(s.bold),
        italic: on(s.italic),
        font: font_name(&s.font)
            .filter(|f| Some(*f) != body.0)
            .map(str::to_owned),
        ..TextFormat::default()
    }
}

fn paragraph(
    doc: &mut Document,
    rows: &[(Row<'_>, Column)],
    body: &(Option<&'static str>, f32),
    new_page: bool,
) {
    let (first, column) = &rows[0];
    let size = first.size();
    let left = first.x0() - column.left;
    let right = column.right - first.x1();
    let middle = |r: &(Row<'_>, Column)| {
        let (l, t) = (r.0.x0() - r.1.left, r.1.right - r.0.x1());
        l > 1.5 * size && (l - t).abs() < 0.6 * size
    };
    let cells = first.lines.len() > 1;
    let align = if cells {
        Align::Left
    } else if rows.iter().all(middle) {
        Align::Center
    } else if right < 0.3 * size && left > 0.3 * (column.right - column.left) {
        Align::Right
    } else if rows.len() > 1
        && rows[..rows.len() - 1]
            .iter()
            .all(|(r, c)| c.right - r.x1() < 0.25 * size)
    {
        Align::Justify
    } else {
        Align::Left
    };
    let text: String = first.text();
    let bullet = !cells && {
        let sign = text.split_whitespace().next().unwrap_or_default();
        matches!(sign, "•" | "▪" | "■" | "●" | "○" | "➢") && text.trim().len() > sign.len()
    };
    let next = rows.get(1).map_or(column.left, |(r, _)| r.x0());
    let indent = first.x0() - next;
    let id = doc.push_paragraph("", None);
    let props = ParaProps {
        align,
        list: bullet.then_some(ListKind::Bullet),
        page_break_before: new_page,
        first_line_pt: (indent > 0.5 * size
            && indent < 6.0 * size
            && matches!(align, Align::Left | Align::Justify)
            && !bullet
            && !cells)
            .then(|| (indent * 2.0).round() / 2.0),
        ..ParaProps::default()
    };
    // Neither can fail: the paragraph was just made, and text goes to its own end.
    let _ = doc.set_props(id, props);
    let mut at = 0;
    let mut put = |text: &str, f: &TextFormat| {
        if doc.insert_text_with(id, at, text, f.clone()).is_ok() {
            at += text.len();
        }
    };
    let mut skip_sign = bullet;
    let mut before = TextFormat::default();
    for (n, (row, _)) in rows.iter().enumerate() {
        for (k, l) in row.lines.iter().enumerate() {
            if k > 0 {
                put("\t", &before);
            } else if n > 0 {
                put(" ", &before);
            }
            for s in &l.spans {
                let mut text = s.text.as_str();
                if skip_sign {
                    text = text.trim_start();
                    let mut rest = text.chars();
                    if rest.next().is_some() {
                        text = rest.as_str();
                        skip_sign = false;
                    }
                }
                if at_start(bullet, n, k) && before == TextFormat::default() {
                    text = text.trim_start();
                }
                before = format(s, body);
                put(text, &before);
            }
        }
    }
}

fn at_start(bullet: bool, row: usize, line: usize) -> bool {
    bullet && row == 0 && line == 0
}

fn settings(
    pages: &[PdfPage],
    rows: &[(Row<'_>, Column)],
    body: &(Option<&'static str>, f32),
    marginal: &Marginal,
    bottom: f32,
) -> Settings {
    let page = &pages[0];
    let mm = |pt: f32| pt * 25.4 / 72.0;
    let margin = |pt: f32| mm(pt).clamp(5.0, 60.0);
    let left = rows.iter().map(|(_, c)| c.left).fold(page.width, f32::min);
    let right = rows.iter().map(|(_, c)| c.right).fold(0.0, f32::max);
    let top = rows
        .iter()
        .map(|(r, _)| r.y() - r.size())
        .fold(page.height, f32::min);
    let (numbers, number_align) = marginal.number.unwrap_or_default();
    Settings {
        base: Base {
            font: body.0.map(str::to_owned),
            size_pt: Some(body.1),
            ..Base::default()
        },
        page: PageSetup {
            width_mm: mm(page.width).clamp(50.0, 1000.0),
            height_mm: mm(page.height).clamp(50.0, 1000.0),
            top_mm: margin(top),
            // Room is left where the last page is not full.
            bottom_mm: margin(page.height - bottom).min(25.0),
            left_mm: margin(left),
            right_mm: margin(page.width - right).min(30.0),
        },
        header: marginal.header.clone(),
        footer: marginal.footer.clone(),
        numbers,
        number_align,
        number_first_page: true,
        ..Settings::default()
    }
}
