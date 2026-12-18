//! VietWord mail merge (WRD-F8.1, WRD-F8.2), layer L2.
//!
//! - A recipient list comes from a CSV file in UTF-8, UTF-16 or Windows-1258, or from the first
//!   sheet of an .xlsx workbook: [`read_list`], [`read_csv`], [`read_xlsx`]. Its first row names
//!   the columns.
//! - A template marks merge fields as text with [`vw_doc::TextFormat::merge`]. [`fields`] lists
//!   them and [`unmatched`] names those the list has no column for, so they can be mapped to
//!   another column or left blank ([`Options::map`]).
//! - A field named `<column>_BangChu` reads the amount in `<column>` in words, with "đồng"
//!   ([`WORDS_SUFFIX`]); Word, which knows no such column, leaves it blank.
//! - [`Options::skip`] leaves rows out; [`chosen`] names the rest, [`sort`] orders the list by a
//!   column and [`find`] looks for a recipient.
//! - [`merge`] makes one new document with a copy of the template per chosen row, each on a new
//!   page, and a report of the rows whose amount was blank. [`merge_each`] makes a document per
//!   row instead, and [`file_names`] names their files. [`check`] says what would go wrong
//!   without merging; [`preview`] shows one row.
//! - [`write_csv`] saves a list typed in.
//!
//! Nothing here opens a data source named inside a document: the app asks first (WRD-SEC-08).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use unicode_normalization::UnicodeNormalization as _;
use vs_text_vi::Region;
use vw_doc::Document;

mod text;
mod xlsx;

/// The end of a field name that reads the amount of the column before it in words.
pub const WORDS_SUFFIX: &str = "_BangChu";

/// The encoding a text list was read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf16Le,
    Utf16Be,
    /// The Vietnamese Windows code page, which old Excel versions save CSV in.
    Windows1258,
}

impl Encoding {
    /// The name shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf16Le | Encoding::Utf16Be => "UTF-16",
            Encoding::Windows1258 => "Windows-1258",
        }
    }
}

/// A recipient list: column names and rows of text, one value per column.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct List {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// The encoding a text file was read in; None for a workbook.
    pub encoding: Option<Encoding>,
}

/// Why a list could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListError {
    /// No column names.
    Empty,
    /// The file is damaged or not what its name says.
    Unreadable(String),
    /// A kind of file not read as a list.
    Unsupported(String),
}

impl ListError {
    /// Message for the user, in Vietnamese.
    pub fn message_vi(&self) -> String {
        match self {
            ListError::Empty => "Danh sách trống: dòng đầu phải là tên các cột.".into(),
            ListError::Unreadable(d) => format!("Không đọc được danh sách ({d})."),
            ListError::Unsupported(ext) => format!(
                "Chưa đọc được tệp .{ext}. Hãy lưu danh sách thành .xlsx hoặc .csv rồi chọn lại."
            ),
        }
    }
}

/// Reads a list from a file by its extension: .csv, .txt or .tsv as text, .xlsx or .xlsm as
/// a workbook.
pub fn read_list(path: &Path) -> Result<List, ListError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_lowercase();
    if !matches!(ext.as_str(), "csv" | "txt" | "tsv" | "xlsx" | "xlsm") {
        return Err(ListError::Unsupported(ext));
    }
    let bytes = std::fs::read(path).map_err(|e| ListError::Unreadable(e.to_string()))?;
    match ext.as_str() {
        "xlsx" | "xlsm" => read_xlsx(&bytes),
        _ => read_csv(&bytes, None),
    }
}

/// Reads a text list. With no `encoding`, a byte order mark decides; else valid UTF-8 is
/// UTF-8, and anything else is taken as Windows-1258, which [`List::encoding`] reports so the
/// user can check it. Commas, semicolons or tabs separate the values, whichever the first line
/// uses most.
pub fn read_csv(bytes: &[u8], encoding: Option<Encoding>) -> Result<List, ListError> {
    text::read_csv(bytes, encoding)
}

/// Reads the first sheet of an .xlsx workbook.
pub fn read_xlsx(bytes: &[u8]) -> Result<List, ListError> {
    xlsx::read_xlsx(bytes)
}

/// The merge fields of a document, each once, in the order they first appear.
pub fn fields(doc: &Document) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in doc.paragraphs() {
        for r in p.runs() {
            if let Some(f) = &r.format.merge
                && !out.contains(f)
            {
                out.push(f.clone());
            }
        }
    }
    out
}

/// A name as compared: precomposed and lower case.
fn key(name: &str) -> String {
    name.trim().nfc().collect::<String>().to_lowercase()
}

/// Where a field's text comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Column(usize),
    /// The amount in a column, in words.
    Words(usize),
    Blank,
    Missing,
}

fn column_of(list: &List, name: &str) -> Option<usize> {
    let k = key(name);
    list.columns.iter().position(|c| key(c) == k)
}

fn source(field: &str, list: &List, options: &Options) -> Source {
    if let Some(mapped) = options.map.get(field) {
        return match mapped {
            Some(c) => column_of(list, c).map_or(Source::Missing, Source::Column),
            None => Source::Blank,
        };
    }
    if let Some(c) = column_of(list, field) {
        return Source::Column(c);
    }
    let k = key(field);
    let suffix = WORDS_SUFFIX.to_lowercase();
    if let Some(base) = k.strip_suffix(&suffix)
        && let Some(c) = list.columns.iter().position(|c| key(c) == base)
    {
        return Source::Words(c);
    }
    Source::Missing
}

/// The fields of `doc` the list has no column for (by name, ignoring case), and that
/// `options` does not map.
pub fn unmatched(doc: &Document, list: &List, options: &Options) -> Vec<String> {
    fields(doc)
        .into_iter()
        .filter(|f| source(f, list, options) == Source::Missing)
        .collect()
}

/// How to merge.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    /// A field to the column that fills it, or to None to leave it blank.
    pub map: BTreeMap<String, Option<String>>,
    /// How amounts are read in words.
    pub region: Region,
    /// Rows left out of the merge, by their place in the list (0 for the first).
    pub skip: BTreeSet<usize>,
}

/// A row whose field was left blank: its number in the list (1 for the first row under the
/// column names) and the field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blank {
    pub row: usize,
    pub field: String,
}

/// What a merge made.
#[derive(Debug, Clone, PartialEq)]
pub struct Merged {
    pub doc: Document,
    pub records: usize,
    /// Amounts in words left blank because the amount was blank or not a number.
    pub blanks: Vec<Blank>,
}

/// One copy of `doc` per chosen row of `list` ([`chosen`]), each from a new page.
pub fn merge(doc: &Document, list: &List, options: &Options) -> Merged {
    let mut blanks = Vec::new();
    let rows = chosen(list, options);
    let merged = fill(doc, list, options, &rows, &mut blanks);
    Merged {
        doc: merged,
        records: rows.len(),
        blanks,
    }
}

/// `doc` once per row of the list named in `rows`, by its place in the list.
fn fill(
    doc: &Document,
    list: &List,
    options: &Options,
    rows: &[usize],
    blanks: &mut Vec<Blank>,
) -> Document {
    let sources: BTreeMap<String, Source> = fields(doc)
        .into_iter()
        .map(|f| {
            let s = source(&f, list, options);
            (f, s)
        })
        .collect();
    doc.merged(rows.len(), |copy, field| {
        let at = rows.get(copy).copied().unwrap_or_default();
        let row = list.rows.get(at);
        let cell = |c: usize| row.and_then(|r| r.get(c)).cloned().unwrap_or_default();
        match sources.get(field).copied().unwrap_or(Source::Missing) {
            Source::Column(c) => cell(c),
            Source::Words(c) => match vs_text_vi::parse_amount(&cell(c)) {
                Some(n) => vs_text_vi::money_words(n, options.region),
                None => {
                    let blank = Blank {
                        row: at + 1,
                        field: field.to_owned(),
                    };
                    if !blanks.contains(&blank) {
                        blanks.push(blank);
                    }
                    String::new()
                }
            },
            Source::Blank | Source::Missing => String::new(),
        }
    })
}

/// `doc` filled from row `row` (0 for the first), or None past the end of the list.
pub fn preview(doc: &Document, list: &List, row: usize, options: &Options) -> Option<Document> {
    list.rows.get(row)?;
    Some(fill(doc, list, options, &[row], &mut Vec::new()))
}

/// The rows merged, by their place in the list and in its order: those not left out.
pub fn chosen(list: &List, options: &Options) -> Vec<usize> {
    (0..list.rows.len())
        .filter(|r| !options.skip.contains(r))
        .collect()
}

/// Sorts the rows by a column, keeping who is left out. Amounts sort by their value when every
/// value of the column is one; other text sorts in Vietnamese order. Blank values go last.
/// Rows that compare equal keep their order.
pub fn sort(list: &mut List, options: &mut Options, column: usize, ascending: bool) {
    let value = |r: &Vec<String>| r.get(column).map_or("", |v| v.trim()).to_owned();
    let values: Vec<String> = list.rows.iter().map(value).collect();
    let amounts: Option<Vec<Option<u64>>> = values
        .iter()
        .map(|v| {
            if v.is_empty() {
                Some(None)
            } else {
                vs_text_vi::parse_amount(v).map(Some)
            }
        })
        .collect();
    let keys: Vec<vs_text_vi::SortKey> = values.iter().map(|v| vs_text_vi::sort_key(v)).collect();
    let mut order: Vec<usize> = (0..list.rows.len()).collect();
    order.sort_by(|&a, &b| {
        let (blank_a, blank_b) = (values[a].is_empty(), values[b].is_empty());
        if blank_a || blank_b {
            return blank_a.cmp(&blank_b);
        }
        let by = match &amounts {
            Some(n) => n[a].cmp(&n[b]),
            None => keys[a].cmp(&keys[b]),
        };
        if ascending { by } else { by.reverse() }
    });
    let mut rows = std::mem::take(&mut list.rows);
    let mut taken: Vec<Option<Vec<String>>> = rows.drain(..).map(Some).collect();
    list.rows = order
        .iter()
        .filter_map(|&old| taken.get_mut(old).and_then(Option::take))
        .collect();
    options.skip = order
        .iter()
        .enumerate()
        .filter(|(_, old)| options.skip.contains(old))
        .map(|(new, _)| new)
        .collect();
}

/// The first chosen row after `after` (from the start when None, round again past the end)
/// with a value containing `text`, ignoring case and diacritics.
pub fn find(list: &List, options: &Options, text: &str, after: Option<usize>) -> Option<usize> {
    if text.trim().is_empty() {
        return None;
    }
    let rows = chosen(list, options);
    let start = after.map_or(0, |a| rows.partition_point(|&r| r <= a));
    let has = |r: usize| {
        list.rows.get(r).is_some_and(|row| {
            row.iter()
                .any(|v| !vs_text_vi::find(v, text.trim(), vs_text_vi::Marks::Drop).is_empty())
        })
    };
    rows[start..]
        .iter()
        .chain(&rows[..start])
        .copied()
        .find(|&r| has(r))
}

/// What a merge would go wrong on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Check {
    /// Fields with no column ([`unmatched`]).
    pub unmatched: Vec<String>,
    /// Chosen rows whose amount in words would be blank.
    pub blanks: Vec<Blank>,
}

impl Check {
    /// Whether nothing would go wrong.
    pub fn is_clean(&self) -> bool {
        self.unmatched.is_empty() && self.blanks.is_empty()
    }
}

/// What would go wrong merging `doc` with the chosen rows, without making anything to keep.
pub fn check(doc: &Document, list: &List, options: &Options) -> Check {
    let mut blanks = Vec::new();
    fill(doc, list, options, &chosen(list, options), &mut blanks);
    Check {
        unmatched: unmatched(doc, list, options),
        blanks,
    }
}

/// One recipient's copy.
#[derive(Debug, Clone, PartialEq)]
pub struct Copy {
    /// The row, by its place in the list.
    pub row: usize,
    pub doc: Document,
}

/// A copy per chosen row.
#[derive(Debug, Clone, PartialEq)]
pub struct Each {
    pub copies: Vec<Copy>,
    pub blanks: Vec<Blank>,
}

/// A document of its own for each chosen row, in list order.
pub fn merge_each(doc: &Document, list: &List, options: &Options) -> Each {
    let mut blanks = Vec::new();
    let copies = chosen(list, options)
        .into_iter()
        .map(|row| Copy {
            row,
            doc: fill(doc, list, options, &[row], &mut blanks),
        })
        .collect();
    Each { copies, blanks }
}

/// Names Windows keeps for devices, which no file may take.
const DEVICES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// The longest name kept, in characters, so a path in a deep folder still fits.
const NAME_CHARS: usize = 100;

/// File names, without extension, for `rows` (by their place in the list) from `column`:
/// precomposed, without characters a file name cannot hold, never a device name, never
/// blank ("Bản <row>"), and each different from the others ignoring case ("… (2)").
pub fn file_names(list: &List, rows: &[usize], column: usize) -> Vec<String> {
    let mut taken: BTreeSet<String> = BTreeSet::new();
    rows.iter()
        .map(|&r| {
            let raw = list
                .rows
                .get(r)
                .and_then(|v| v.get(column))
                .map_or("", String::as_str);
            let cleaned: String = raw
                .nfc()
                .map(|c| {
                    if c.is_control() || "<>:\"/\\|?*".contains(c) {
                        ' '
                    } else {
                        c
                    }
                })
                .collect();
            let mut name = cleaned
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(NAME_CHARS)
                .collect::<String>()
                .trim_end_matches(['.', ' '])
                .to_owned();
            if name.is_empty() {
                name = format!("Bản {}", r + 1);
            }
            if DEVICES.contains(&name.to_uppercase().as_str()) {
                name.push('_');
            }
            let mut unique = name.clone();
            let mut n = 2;
            while !taken.insert(unique.to_lowercase()) {
                unique = format!("{name} ({n})");
                n += 1;
            }
            unique
        })
        .collect()
}

/// A list as CSV in UTF-8 with a byte order mark, which spreadsheet programs open with the
/// marks right; values with a comma, a quote, a line break or spaces at the ends are quoted.
pub fn write_csv(list: &List) -> Vec<u8> {
    fn line(values: &[String]) -> String {
        values
            .iter()
            .map(|v| {
                if v.contains([',', '"', '\n', '\r']) || v.trim() != v {
                    format!("\"{}\"", v.replace('"', "\"\""))
                } else {
                    v.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(",")
    }
    let mut out = String::from("\u{feff}");
    out.push_str(&line(&list.columns));
    out.push_str("\r\n");
    for row in &list.rows {
        out.push_str(&line(row));
        out.push_str("\r\n");
    }
    out.into_bytes()
}
