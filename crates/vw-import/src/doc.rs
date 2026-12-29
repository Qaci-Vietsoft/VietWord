//! Reads a .doc of Word 97 to 2003 (Microsoft's published format description, MS-DOC): the
//! text through its piece table, then the changes to paragraphs and characters, styles,
//! sections, tables, pictures, footnotes, header and footer.

use std::io::{Cursor, Read};

use vw_doc::{
    Align, Base, BlockId, Document, Image, ImageKind, NumberPlace, PageSetup, ParaProps, Settings,
    TextFormat,
};

use crate::bytes::{i16_at, part, u8_at, u16_at, u32_at, utf16_at};
use crate::lists::Lists;
use crate::sprm::{Chp, Pap, Sep, each};
use crate::styles::Style;
use crate::{ImportError, Kind, Opened};

/// No stream is read past this size.
const MAX_STREAM: u64 = 512 * 1024 * 1024;

/// A stretch of the file and the changes that hold for the characters stored in it.
struct Run<'a> {
    from: u32,
    to: u32,
    style: usize,
    list: &'a [u8],
}

/// The file taken apart.
struct Source<'a> {
    data: &'a [u8],
    /// Every character: the text, then the footnotes, headers and the rest; and where each is
    /// stored.
    chars: Vec<u16>,
    places: Vec<u32>,
    paps: Vec<Run<'a>>,
    chps: Vec<Run<'a>>,
    styles: Vec<Style>,
    fonts: Vec<String>,
    lists: Lists,
}

/// Lengths, in characters, of the parts of the text, in the order they are stored.
struct Lengths {
    text: usize,
    notes: usize,
    headers: usize,
    comments: usize,
    end_notes: usize,
    boxes: usize,
}

/// A paragraph taken out of the file.
#[derive(Default)]
struct Para {
    runs: Vec<(String, TextFormat)>,
    style: Option<String>,
    props: ParaProps,
    pictures: Vec<Image>,
    /// Footnote marks: after how many bytes of text, and which note.
    notes: Vec<(usize, usize)>,
    /// The format of the paragraph mark.
    mark: TextFormat,
    page_number: bool,
}

impl Para {
    fn len(&self) -> usize {
        self.runs.iter().map(|(t, _)| t.len()).sum()
    }

    fn is_empty(&self) -> bool {
        self.runs.is_empty() && self.pictures.is_empty() && self.notes.is_empty()
    }

    fn push(&mut self, c: char, f: &TextFormat) {
        match self.runs.last_mut() {
            Some((t, last)) if last == f => t.push(c),
            _ => self.runs.push((c.into(), f.clone())),
        }
    }

    fn text(&self) -> String {
        self.runs.iter().map(|(t, _)| t.as_str()).collect()
    }
}

/// A table row: the paragraphs of its cells, where the cells stand, and which carry on the
/// cell above.
#[derive(Default)]
struct Row {
    cells: Vec<Vec<Para>>,
    edges: Vec<i16>,
    merged_down: Vec<bool>,
}

enum Piece {
    Para(Box<Para>),
    Table(Vec<Row>),
}

/// What did not come along, counted.
#[derive(Default)]
struct Lost {
    drawings: usize,
    pictures: usize,
}

pub fn read(bytes: &[u8]) -> Result<Opened, ImportError> {
    let mut file = cfb::CompoundFile::open(Cursor::new(bytes)).map_err(|_| ImportError::Broken)?;
    if file.exists("EncryptedPackage") {
        return Err(ImportError::Password);
    }
    let mut stream = |name: &str| -> Option<Vec<u8>> {
        let mut out = Vec::new();
        let s = file.open_stream(name).ok()?;
        s.take(MAX_STREAM).read_to_end(&mut out).ok()?;
        Some(out)
    };
    let main = stream("WordDocument").ok_or(ImportError::Unknown)?;
    match u16_at(&main, 0) {
        Some(0xA5EC) => {}
        Some(_) => return Err(ImportError::TooOld),
        None => return Err(ImportError::Broken),
    }
    if u16_at(&main, 2).is_none_or(|version| version < 0x00C1) {
        return Err(ImportError::TooOld);
    }
    let flags = u16_at(&main, 0x0A).ok_or(ImportError::Broken)?;
    if flags & 0x0100 != 0 {
        return Err(ImportError::Password);
    }
    let table = if flags & 0x0200 == 0 {
        "0Table"
    } else {
        "1Table"
    };
    let table = stream(table).ok_or(ImportError::Broken)?;
    let data = stream("Data").unwrap_or_default();
    open(&main, &table, &data).ok_or(ImportError::Broken)
}

/// A place and a length that the header keeps at `at`.
fn span(main: &[u8], at: usize) -> (usize, usize) {
    let n = |at| u32_at(main, at).unwrap_or(0) as usize;
    (n(at), n(at + 4))
}

/// The part of the table stream the header points at.
fn piece<'a>(main: &[u8], table: &'a [u8], at: usize) -> Option<&'a [u8]> {
    let (from, len) = span(main, at);
    part(table, from, len).filter(|p| !p.is_empty())
}

fn open(main: &[u8], table: &[u8], data: &[u8]) -> Option<Opened> {
    let count = |at| u32_at(main, at).map(|n| n as usize);
    let lengths = Lengths {
        text: count(0x4C)?,
        notes: count(0x50)?,
        headers: count(0x54)?,
        comments: count(0x5C)?,
        end_notes: count(0x60)?,
        boxes: count(0x64)?,
    };
    let (chars, places) = text(main, piece(main, table, 0x1A2)?)?;
    let styles = piece(main, table, 0xA2).and_then(crate::styles::read);
    let mut source = Source {
        data,
        chars,
        places,
        paps: runs(main, piece(main, table, 0x102)?, true),
        chps: runs(main, piece(main, table, 0xFA)?, false),
        styles: styles.unwrap_or_default(),
        fonts: piece(main, table, 0x112).map(fonts).unwrap_or_default(),
        lists: crate::lists::read(table, span(main, 0x2E2), span(main, 0x2EA)).unwrap_or_default(),
    };
    if source.styles.is_empty() {
        source.styles.push(Style {
            chp: Chp {
                size_pt: 10.0,
                ..Chp::default()
            },
            ..Style::default()
        });
    }
    let end = lengths.text.min(source.chars.len());
    let sections = sections(main, piece(main, table, 0xCA));
    let mut lost = Lost::default();
    let mut body = source.pieces(0, end, &sections, &mut lost);
    // The text ends with a paragraph mark of its own, which the file cannot do without.
    if body.len() > 1 && matches!(body.last(), Some(Piece::Para(p)) if p.is_empty()) {
        body.pop();
    }
    let mut doc = Document::with_seed(seed(&source.chars));
    doc.set_settings(source.settings(&lengths, &sections, piece(main, table, 0xF2)));
    let mut marks = Vec::new();
    for p in body {
        match p {
            Piece::Para(p) => {
                let id = doc.push_paragraph("", p.style.as_deref());
                fill(&mut doc, id, *p, &mut marks);
            }
            Piece::Table(rows) => push_table(&mut doc, rows, &mut marks),
        }
    }
    if doc.blocks().is_empty() {
        doc.push_paragraph("", None);
    }
    if let Some(ends) = piece(main, table, 0xB2) {
        for (id, at, note) in marks {
            let start = |n: usize| u32_at(ends, 4 * n).map(|c| c as usize + lengths.text);
            if let (Some(a), Some(b)) = (start(note), start(note + 1))
                && b <= lengths.text + lengths.notes
            {
                let text = source.plain(a, b).0.join("\n");
                let _ = doc.add_note(id, at, text.trim());
            }
        }
    }
    link_contents(&mut doc);
    let mut notes = Vec::new();
    let mut tell = |there: bool, what: &str| {
        if there {
            notes.push(what.to_owned());
        }
    };
    tell(lost.drawings > 0, "hình vẽ và ảnh đặt tự do trên trang");
    tell(lost.pictures > 0, "ảnh kiểu WMF, EMF");
    tell(lengths.boxes > 1, "chữ trong hộp văn bản");
    tell(lengths.comments > 1, "bình luận");
    tell(lengths.end_notes > 1, "chú thích cuối tài liệu");
    Some(Opened {
        doc,
        kind: Kind::Doc,
        notes,
    })
}

/// Ids of a file opened again are the same, so an agent finds what it saw.
fn seed(chars: &[u16]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for c in chars {
        h = (h ^ u64::from(*c)).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The characters, put together from the pieces they are stored in.
fn text(main: &[u8], clx: &[u8]) -> Option<(Vec<u16>, Vec<u32>)> {
    // Changes from fast saves come first; the pieces after them.
    let mut at = 0;
    while u8_at(clx, at)? == 1 {
        at += 3 + usize::from(u16_at(clx, at + 1)?);
    }
    if u8_at(clx, at)? != 2 {
        return None;
    }
    let plc = part(clx, at + 5, u32_at(clx, at + 1)? as usize)?;
    let n = plc.len().checked_sub(4)? / 12;
    let (mut chars, mut places) = (Vec::new(), Vec::new());
    for k in 0..n {
        let (from, to) = (u32_at(plc, 4 * k)?, u32_at(plc, 4 * k + 4)?);
        let len = to.checked_sub(from)?;
        let at = u32_at(plc, 4 * (n + 1) + 8 * k + 2)?;
        // Either one byte a character, or two.
        let (single, at) = (at & 0x4000_0000 != 0, at & 0x3FFF_FFFF);
        let (at, step) = if single { (at / 2, 1) } else { (at, 2) };
        let bytes = part(main, at as usize, (len * step) as usize)?;
        // Pieces may share bytes; a file that uses that to grow without end is refused.
        if chars.len() + len as usize > main.len() {
            return None;
        }
        if single {
            chars.extend(bytes.iter().map(|b| western(*b)));
        } else {
            let pairs = bytes.as_chunks().0.iter();
            chars.extend(pairs.map(|c| u16::from_le_bytes(*c)));
        }
        places.extend((0..len).map(|i| at + i * step));
    }
    Some((chars, places))
}

/// A byte of the Western code page 1252.
fn western(b: u8) -> u16 {
    const HIGH: [u16; 32] = [
        0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160,
        0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013,
        0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
    ];
    match b {
        0x80..=0x9F => HIGH[usize::from(b - 0x80)],
        _ => u16::from(b),
    }
}

/// The changes to paragraphs, or to characters, from the pages of 512 bytes they are kept in.
fn runs<'a>(main: &'a [u8], plc: &[u8], paragraphs: bool) -> Vec<Run<'a>> {
    let n = plc.len().saturating_sub(4) / 8;
    let mut out = Vec::new();
    for k in 0..n {
        let Some(number) = u32_at(plc, 4 * (n + 1) + 4 * k) else {
            break;
        };
        let Some(page) = part(main, (number & 0x3F_FFFF) as usize * 512, 512) else {
            continue;
        };
        let count = usize::from(page[511]);
        for r in 0..count {
            let (Some(from), Some(to)) = (u32_at(page, 4 * r), u32_at(page, 4 * r + 4)) else {
                break;
            };
            let entry = 4 * (count + 1) + r * if paragraphs { 13 } else { 1 };
            let at = 2 * usize::from(u8_at(page, entry).unwrap_or(0));
            let list = match (at, paragraphs) {
                (0, _) => None,
                (_, false) => {
                    let len = usize::from(page[at]);
                    part(page, at + 1, len)
                }
                (_, true) => match usize::from(page[at]) {
                    0 => {
                        let len = 2 * usize::from(u8_at(page, at + 1).unwrap_or(0));
                        part(page, at + 2, len)
                    }
                    words => part(page, at + 1, 2 * words - 1),
                },
            };
            let list = list.unwrap_or_default();
            let (style, list) = if paragraphs {
                let style = usize::from(u16_at(list, 0).unwrap_or(0));
                (style, list.get(2..).unwrap_or_default())
            } else {
                (0, list)
            };
            out.push(Run {
                from,
                to,
                style,
                list,
            });
        }
    }
    out.sort_by_key(|r| r.from);
    out
}

fn run_at<'r, 'a>(runs: &'r [Run<'a>], place: u32) -> Option<&'r Run<'a>> {
    let i = runs.partition_point(|r| r.from <= place);
    runs.get(i.checked_sub(1)?).filter(|r| place < r.to)
}

/// The font names, by number.
fn fonts(table: &[u8]) -> Vec<String> {
    let count = usize::from(u16_at(table, 0).unwrap_or(0));
    let mut at = 4;
    let mut out = Vec::new();
    for _ in 0..count {
        let Some(len) = u8_at(table, at).map(usize::from) else {
            break;
        };
        let name = part(table, at + 1, len).and_then(|f| {
            let units = f.len().checked_sub(39)? / 2;
            utf16_at(f, 39, units)
        });
        // The name ends at a zero; another name for the same font may follow.
        let name = name.unwrap_or_default();
        out.push(name.split('\0').next().unwrap_or_default().to_owned());
        at += 1 + len;
    }
    out
}

/// The sections: the character each ends before, and its page.
fn sections(main: &[u8], plc: Option<&[u8]>) -> Vec<(usize, Sep)> {
    let plc = plc.unwrap_or_default();
    let n = plc.len().saturating_sub(4) / 16;
    (0..n)
        .map_while(|k| {
            let end = u32_at(plc, 4 * k + 4)? as usize;
            let mut sep = Sep::default();
            let at = u32_at(plc, 4 * (n + 1) + 12 * k + 2)?;
            if at != u32::MAX
                && let Some(len) = u16_at(main, at as usize)
                && let Some(list) = part(main, at as usize + 2, usize::from(len))
            {
                sep.apply(list);
            }
            Some((end, sep))
        })
        .collect()
}

/// An open field: its code, and whether its result has begun.
struct Field {
    code: String,
    result: bool,
}

impl Field {
    fn is(&self, name: &str) -> bool {
        let first = self.code.split_whitespace().next().unwrap_or_default();
        first.eq_ignore_ascii_case(name)
    }

    /// The address of a `HYPERLINK` field.
    fn link(&self) -> Option<String> {
        if !self.is("HYPERLINK") {
            return None;
        }
        let rest = self
            .code
            .trim_start()
            .get("HYPERLINK".len()..)?
            .trim_start();
        // Without an address it points inside the document (`\l`).
        let address = rest.strip_prefix('"')?.split('"').next()?;
        (!address.is_empty()).then(|| address.to_owned())
    }
}

/// A sign of a symbol font, as the character it looks like.
fn symbol(code: u16) -> char {
    match code & 0xFF {
        0xB7 | 0x9F | 0x6C => '•',
        0xA7 | 0x6E => '▪',
        0xFC => '✓',
        0xFB => '✗',
        0xFE => '☑',
        0xA8 | 0x6F | 0x71 => '□',
        0xE0 | 0xAE | 0xF0 => '→',
        0xD8 => '➢',
        0xB3 => '≥',
        0xA3 => '≤',
        0xB1 => '±',
        0xB4 => '×',
        0xB9 => '≠',
        0x2D => '-',
        _ => '□',
    }
}

impl<'a> Source<'a> {
    fn style(&self, n: usize) -> &Style {
        self.styles.get(n).unwrap_or(&self.styles[0])
    }

    fn pap(&self, cp: usize) -> (Pap, &Style) {
        let run = self.places.get(cp).and_then(|p| run_at(&self.paps, *p));
        let style = self.style(run.map_or(0, |r| r.style));
        let mut pap = style.pap.clone();
        if let Some(r) = run {
            pap.apply(r.list);
            // A long list of changes, as of a wide table, is kept in the data stream.
            for (code, v) in each(r.list) {
                if matches!(code, 0x6645 | 0x6646)
                    && let Some(at) = u32_at(v, 0).map(|n| n as usize)
                    && let Some(len) = u16_at(self.data, at)
                    && let Some(list) = part(self.data, at + 2, usize::from(len))
                {
                    pap.apply(list);
                }
            }
        }
        (pap, style)
    }

    fn chp(&self, cp: usize, style: &Style) -> (Chp, Option<char>) {
        let mut chp = style.chp.clone();
        let mut sign = None;
        if let Some(r) = self.places.get(cp).and_then(|p| run_at(&self.chps, *p)) {
            // A character style first, then the changes made by hand.
            for (code, v) in each(r.list) {
                if code == 0x4A30 {
                    let named = self.style(usize::from(u16_at(v, 0).unwrap_or(0)));
                    let plain = self.style(0);
                    let c = &named.chp;
                    chp.bold |= c.bold;
                    chp.italic |= c.italic;
                    chp.underline |= c.underline;
                    chp.color = c.color.or(chp.color);
                    if c.vert != plain.chp.vert {
                        chp.vert = c.vert;
                    }
                }
                if code == 0x6A09 {
                    sign = u16_at(v, 2).map(symbol);
                }
            }
            let of_style = style.chp.clone();
            chp.apply(r.list, &of_style);
        }
        (chp, sign)
    }

    /// The font and size of body text.
    fn base(&self) -> (Option<String>, f32) {
        let normal = &self.style(0).chp;
        let name = self.fonts.get(usize::from(normal.font));
        (name.filter(|n| !n.is_empty()).cloned(), normal.size_pt)
    }

    /// The paragraphs and tables of characters `from..to` of the text.
    fn pieces(
        &self,
        from: usize,
        to: usize,
        sections: &[(usize, Sep)],
        lost: &mut Lost,
    ) -> Vec<Piece> {
        let mut out = Vec::new();
        let mut rows: Vec<Row> = Vec::new();
        let mut row = Row::default();
        let mut cell: Vec<Para> = Vec::new();
        let mut fields: Vec<Field> = Vec::new();
        let mut new_page = false;
        let mut note = 0;
        let mut at = from;
        while at < to {
            // The paragraph runs to its mark; its look is kept with the mark.
            let end = (at..to)
                .find(|c| matches!(self.chars[*c], 0x0D | 0x07))
                .unwrap_or(to - 1);
            // A section ends a paragraph too.
            let end = sections
                .iter()
                .map(|(e, _)| e.saturating_sub(1))
                .find(|e| (at..end).contains(e) && self.chars[*e] == 0x0C)
                .unwrap_or(end);
            let (pap, style) = self.pap(end);
            let mut paras = self.para(at..end + 1, &pap, style, &mut fields, &mut note, lost);
            let ended = self.chars[end];
            at = end + 1;
            if pap.in_table {
                if ended == 0x07 && pap.row_end {
                    if !cell.is_empty() {
                        row.cells.push(std::mem::take(&mut cell));
                    }
                    row.edges = pap.cells;
                    row.merged_down = pap.merged_down;
                    rows.push(std::mem::take(&mut row));
                    continue;
                }
                cell.append(&mut paras);
                if ended == 0x07 {
                    row.cells.push(std::mem::take(&mut cell));
                }
                continue;
            }
            if !rows.is_empty() {
                out.push(Piece::Table(std::mem::take(&mut rows)));
            }
            let several = paras.len() > 1;
            for (n, mut p) in paras.into_iter().enumerate() {
                // What is left around a page break when nothing else is in the paragraph.
                new_page |= n > 0;
                if several && p.is_empty() {
                    continue;
                }
                p.props.page_break_before |= std::mem::take(&mut new_page);
                out.push(Piece::Para(Box::new(p)));
            }
            // The next section starts on a new page, unless it says otherwise.
            if let Some(k) = sections.iter().position(|(e, _)| *e == at)
                && sections.get(k + 1).is_some_and(|(_, s)| !s.continuous)
            {
                new_page = true;
            }
        }
        if !cell.is_empty() {
            row.cells.push(cell);
        }
        if !row.cells.is_empty() {
            rows.push(row);
        }
        if !rows.is_empty() {
            out.push(Piece::Table(rows));
        }
        out
    }

    /// One paragraph; more where page breaks stand in it, one after each.
    fn para(
        &self,
        range: std::ops::Range<usize>,
        pap: &Pap,
        style: &Style,
        fields: &mut Vec<Field>,
        note: &mut usize,
        lost: &mut Lost,
    ) -> Vec<Para> {
        let (font, size) = self.base();
        let name = style_name(style.built_in);
        let styled = name.as_deref().is_some_and(|n| !n.starts_with("TOC"));
        let new = || Para {
            style: name.clone(),
            props: self.props(pap),
            ..Para::default()
        };
        let mut out = vec![new()];
        let mark = range.end - 1;
        let mut high: Option<u16> = None;
        let mut last: Option<(u32, Chp, Option<char>, TextFormat)> = None;
        for cp in range {
            let c = self.chars[cp];
            // Look the format up once for each run of characters.
            let place = self.places[cp];
            let run = run_at(&self.chps, place).map_or(u32::MAX, |r| r.from);
            if last
                .as_ref()
                .is_none_or(|(r, ..)| *r != run || run == u32::MAX)
            {
                let (chp, sign) = self.chp(cp, style);
                let mut f = chp.format(&self.fonts, font.as_deref(), size);
                if styled {
                    // The built-in styles have a size and weight of their own.
                    f.size_pt = Some(chp.size_pt);
                    f.bold = Some(chp.bold);
                    f.italic = Some(chp.italic);
                }
                last = Some((run, chp, sign, f));
            }
            let Some((_, chp, sign, format)) = &last else {
                continue;
            };
            let Some(p) = out.last_mut() else { continue };
            if cp == mark && matches!(c, 0x0D | 0x07) {
                p.mark = format.clone();
                break;
            }
            match c {
                0x13 => {
                    fields.push(Field {
                        code: String::new(),
                        result: false,
                    });
                    continue;
                }
                0x14 => {
                    if let Some(f) = fields.last_mut() {
                        f.result = true;
                    }
                    continue;
                }
                0x15 => {
                    p.page_number |= fields.pop().is_some_and(|f| f.is("PAGE"));
                    continue;
                }
                _ => {}
            }
            if let Some(f) = fields.iter_mut().find(|f| !f.result) {
                f.code.extend(char::from_u32(u32::from(c)));
                continue;
            }
            // The number itself is drawn by VietWord.
            if chp.deleted || fields.iter().any(|f| f.is("PAGE")) {
                continue;
            }
            let c = match c {
                0x01 => {
                    match chp.picture.and_then(|at| self.picture(at as usize)) {
                        Some(img) => p.pictures.push(img),
                        None => lost.pictures += 1,
                    }
                    continue;
                }
                0x02 => {
                    p.notes.push((p.len(), *note));
                    *note += 1;
                    continue;
                }
                0x08 => {
                    lost.drawings += 1;
                    continue;
                }
                0x0C => {
                    // A page break; the section's own mark is the end of the paragraph.
                    if cp != mark {
                        out.push(new());
                    }
                    continue;
                }
                0x0B => '\n',
                0x1E => '\u{2011}',
                0x1F => '\u{AD}',
                0x28 if sign.is_some() => sign.unwrap_or('□'),
                0x09 => '\t',
                0..0x20 => continue,
                0xD800..=0xDBFF => {
                    high = Some(c);
                    continue;
                }
                0xDC00..=0xDFFF => {
                    let pair = [high.take().unwrap_or(0), c];
                    match char::decode_utf16(pair).next() {
                        Some(Ok(c)) if c != '\0' => c,
                        _ => continue,
                    }
                }
                0xF020..=0xF0FF => symbol(c),
                _ => match char::from_u32(u32::from(c)) {
                    Some(c) => c,
                    None => continue,
                },
            };
            let link = fields.iter().rev().find_map(Field::link);
            if link.is_some() {
                let mut f = format.clone();
                f.link = link;
                // Links have a look of their own.
                f.color = None;
                f.underline = None;
                p.push(c, &f);
            } else {
                p.push(c, format);
            }
        }
        out
    }

    fn props(&self, pap: &Pap) -> ParaProps {
        let list = self.lists.kind(pap.list, pap.level);
        ParaProps {
            align: pap.align,
            list,
            indent: match list {
                Some(_) => pap.level,
                None => (pap.left_pt / 36.0).round().clamp(0.0, 8.0) as u8,
            },
            line_spacing: Some(pap.line.unwrap_or(1.0).clamp(0.5, 10.0)),
            page_break_before: pap.page_break_before,
            space_before: Some(pap.before_pt),
            space_after: Some(pap.after_pt),
            first_line_pt: (list.is_none() && pap.first_line_pt > 0.0).then_some(pap.first_line_pt),
            ..ParaProps::default()
        }
    }

    /// The lines of a story as plain text, whether it shows the page number, and where.
    fn plain(&self, from: usize, to: usize) -> (Vec<String>, Option<Align>) {
        let to = to.min(self.chars.len());
        if from >= to {
            return Default::default();
        }
        let mut number = None;
        let mut lines = Vec::new();
        let mut at = from;
        let mut fields = Vec::new();
        while at < to {
            let end = (at..to).find(|c| self.chars[*c] == 0x0D).unwrap_or(to - 1);
            let (pap, style) = self.pap(end);
            let paras = self.para(
                at..end + 1,
                &pap,
                style,
                &mut fields,
                &mut 0,
                &mut Lost::default(),
            );
            for p in paras {
                let align = match pap.frame_x {
                    Some(-4) => Align::Center,
                    Some(-8) => Align::Right,
                    _ => pap.align,
                };
                if p.page_number {
                    number = Some(align);
                }
                lines.push(p.text());
            }
            at = end + 1;
        }
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        (lines, number)
    }

    fn settings(
        &self,
        lengths: &Lengths,
        sections: &[(usize, Sep)],
        stories: Option<&[u8]>,
    ) -> Settings {
        let sep = sections.first().map(|(_, s)| s.clone()).unwrap_or_default();
        let mm = |pt: f32, least: f32, most: f32| (pt * 25.4 / 72.0).clamp(least, most);
        let (font, size) = self.base();
        let mut st = Settings {
            base: Base {
                font,
                size_pt: Some(size),
                ..Base::default()
            },
            page: PageSetup {
                width_mm: mm(sep.width_pt, 50.0, 1000.0),
                height_mm: mm(sep.height_pt, 50.0, 1000.0),
                top_mm: mm(sep.top_pt, 0.0, 100.0),
                bottom_mm: mm(sep.bottom_pt, 0.0, 100.0),
                left_mm: mm(sep.left_pt, 0.0, 100.0),
                right_mm: mm(sep.right_pt, 0.0, 100.0),
            },
            number_first_page: !sep.title_page,
            ..Settings::default()
        };
        // Six stories about footnotes, then for each section the header and footer of even
        // pages, of odd pages (all pages, as a rule) and of the first page.
        let first = lengths.text + lengths.notes;
        let story = |n: usize| {
            let place = |n: usize| u32_at(stories?, 4 * n).map(|c| c as usize);
            let (a, b) = (place(n)?, place(n + 1)?);
            (a < b && b <= lengths.headers).then(|| self.plain(first + a, first + b))
        };
        if let Some((lines, number)) = story(6 + 1) {
            st.header = lines.join("\n").trim().to_owned();
            if let Some(align) = number {
                (st.numbers, st.number_align) = (NumberPlace::Header, align);
            }
        }
        if let Some((lines, number)) = story(6 + 3) {
            st.footer = lines.join("\n").trim().to_owned();
            if let Some(align) = number {
                (st.numbers, st.number_align) = (NumberPlace::Footer, align);
            }
        }
        st
    }

    /// The picture kept at `at` in the data stream, if it is one VietWord shows.
    fn picture(&self, at: usize) -> Option<Image> {
        let len = u32_at(self.data, at)? as usize;
        let all = part(self.data, at, len)?;
        let head = usize::from(u16_at(all, 4)?);
        let size = |goal: usize, scale: usize| {
            let goal = f32::from(i16_at(all, goal)?) / 20.0;
            Some(goal * f32::from(u16_at(all, scale)?) / 1000.0)
        };
        let (w, h) = (size(28, 32)?, size(30, 34)?);
        // A linked picture has its name first.
        let named = i16_at(all, 6)? == 0x66;
        let skip = if named {
            1 + usize::from(u8_at(all, head)?)
        } else {
            0
        };
        let mut found = Art::default();
        art(all.get(head + skip..)?, 0, &mut found);
        let (kind, bytes) = found.picture?;
        vw_doc::sniff_image(bytes)?;
        let [l, t, r, b] = found.crop;
        let (w, h) = (w * (1.0 - l - r), h * (1.0 - t - b));
        if !(w > 0.5 && h > 0.5) {
            return None;
        }
        let mut img = Image::new(bytes.into(), kind, w, h);
        img.crop = found.crop;
        Some(img)
    }
}

/// What the drawing records of a picture say.
#[derive(Default)]
struct Art<'a> {
    picture: Option<(ImageKind, &'a [u8])>,
    crop: [f32; 4],
}

/// Goes through drawing records (MS-ODRAW): eight bytes on each, then its content.
fn art<'a>(bytes: &'a [u8], depth: usize, out: &mut Art<'a>) {
    let mut at = 0;
    while let (Some(kind), Some(what), Some(len)) = (
        u16_at(bytes, at),
        u16_at(bytes, at + 2),
        u32_at(bytes, at + 4),
    ) {
        let left = bytes.len() - at - 8;
        let inside = &bytes[at + 8..at + 8 + (len as usize).min(left)];
        let instance = kind >> 4;
        match what {
            _ if kind & 0xF == 0xF && depth < 6 => art(inside, depth + 1, out),
            // A stored picture: 36 bytes about it, a name, then the picture's own record.
            0xF007 if depth < 6 => {
                let name = usize::from(u8_at(inside, 33).unwrap_or(0));
                art(inside.get(36 + name..).unwrap_or_default(), depth + 1, out);
            }
            0xF00B => {
                for n in 0..usize::from(instance) {
                    let (Some(id), Some(v)) = (u16_at(inside, 6 * n), u32_at(inside, 6 * n + 2))
                    else {
                        break;
                    };
                    let part = v.cast_signed() as f32 / 65536.0;
                    let side = match id & 0x3FFF {
                        0x100 => 1,
                        0x101 => 3,
                        0x102 => 0,
                        0x103 => 2,
                        _ => continue,
                    };
                    out.crop[side] = part.clamp(0.0, 0.45);
                }
            }
            0xF01D | 0xF01E | 0xF02A if out.picture.is_none() => {
                // One or two checksums, then a byte.
                let skip = if instance & 1 == 1 { 33 } else { 17 };
                let kind = if what == 0xF01E {
                    ImageKind::Png
                } else {
                    ImageKind::Jpeg
                };
                out.picture = inside.get(skip..).map(|b| (kind, b));
            }
            _ => {}
        }
        at += 8 + inside.len();
    }
}

fn style_name(built_in: u16) -> Option<String> {
    Some(match built_in {
        n @ 1..=6 => format!("Heading{n}"),
        n @ 19..=21 => format!("TOC{}", n - 18),
        34 => "Caption".into(),
        62 => "Title".into(),
        _ => return None,
    })
}

/// Puts a paragraph's content into the empty paragraph `id`. The document takes one picture a
/// paragraph, so further ones get paragraphs of their own where that can be: in the body.
fn fill(doc: &mut Document, id: BlockId, p: Para, marks: &mut Vec<(BlockId, usize, usize)>) {
    // None of these can fail: the paragraph is there and places are ends of its own runs.
    let _ = doc.set_style(id, p.style.as_deref());
    let _ = doc.set_format(id, p.mark);
    let mut at = 0;
    for (text, format) in p.runs {
        if doc.insert_text_with(id, at, &text, format).is_ok() {
            at += text.len();
        }
    }
    marks.extend(p.notes.into_iter().map(|(at, n)| (id, at, n)));
    let mut pictures = p.pictures.into_iter();
    let _ = doc.set_image(id, pictures.next());
    let more = ParaProps {
        page_break_before: false,
        ..p.props.clone()
    };
    let _ = doc.set_props(id, p.props);
    if doc.cell_of(id).is_none() {
        for img in pictures {
            let id = doc.push_paragraph("", None);
            let _ = doc.set_image(id, Some(img));
            let _ = doc.set_props(id, more.clone());
        }
    }
}

/// Cells closer than this are at the same place, in twips.
const NEAR: i32 = 60;

fn push_table(doc: &mut Document, rows: Vec<Row>, marks: &mut Vec<(BlockId, usize, usize)>) {
    // The grid: every place a cell of some row starts or ends.
    let mut grid: Vec<i32> = rows
        .iter()
        .flat_map(|r| r.edges.iter().map(|e| i32::from(*e)))
        .collect();
    grid.sort_unstable();
    grid.dedup_by(|b, a| *b - *a < NEAR);
    let column = |edge: i16| {
        grid.iter()
            .rposition(|g| *g <= i32::from(edge))
            .unwrap_or(0)
    };
    // For each row, its cells with the columns each covers.
    let mut merges = Vec::new();
    let mut shape: Vec<Vec<Vec<Option<u32>>>> = Vec::new();
    let mut content = Vec::new();
    for (n, row) in rows.into_iter().enumerate() {
        let mut out: Vec<Vec<Option<u32>>> = Vec::new();
        for (k, cell) in row.cells.into_iter().enumerate() {
            let span = match (row.edges.get(k), row.edges.get(k + 1)) {
                (Some(a), Some(b)) => column(*b).saturating_sub(column(*a)).max(1),
                _ => 1,
            };
            let down = row.merged_down.get(k).copied().unwrap_or(false);
            if span > 1 || down {
                merges.push((n, out.len(), span, down));
            }
            out.push(vec![None; cell.len()]);
            content.extend(cell);
            out.extend((1..span).map(|_| Vec::new()));
        }
        shape.push(out);
    }
    let (table, placed) = doc.push_table_with_ids(&shape);
    for (p, at) in content.into_iter().zip(placed) {
        fill(doc, at.id, p, marks);
    }
    for (row, col, span, down) in merges {
        if span > 1 {
            let _ = doc.merge_cells(table, row, col, span as u16);
        }
        if down {
            let _ = doc.set_merged_down(table, row, col, true);
        }
    }
}

/// Points the lines of a table of contents at their headings, by their words; the page numbers
/// typed after them go, since VietWord counts its own.
fn link_contents(doc: &mut Document) {
    let words = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let headings: Vec<(String, BlockId)> = doc
        .paragraphs()
        .filter(|p| p.heading_level().is_some())
        .map(|p| (words(p.text()), p.id()))
        .collect();
    let entries: Vec<(BlockId, usize, BlockId)> = doc
        .paragraphs()
        .filter(|p| p.style().is_some_and(|s| s.starts_with("TOC")))
        .filter_map(|p| {
            let (title, page) = p.text().rsplit_once('\t')?;
            page.trim().parse::<u32>().ok()?;
            let (_, to) = headings.iter().find(|(h, _)| *h == words(title))?;
            Some((p.id(), title.len(), *to))
        })
        .collect();
    for (id, from, heading) in entries {
        let Ok(p) = doc.paragraph(id) else { continue };
        let (end, mut props) = (p.text().len(), p.props().clone());
        props.toc = Some(heading);
        let _ = doc.delete_text(id, from, end);
        let _ = doc.set_props(id, props);
    }
}
