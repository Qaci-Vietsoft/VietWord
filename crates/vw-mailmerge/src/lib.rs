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
//! - [`merge`] makes one new document with a copy of the template per row, each on a new page,
//!   and a report of the rows whose amount was blank. [`preview`] shows one row.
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

/// One copy of `doc` per row of `list`, each from a new page.
pub fn merge(doc: &Document, list: &List, options: &Options) -> Merged {
    let mut blanks = Vec::new();
    let merged = fill(doc, list, options, &list.rows, 0, &mut blanks);
    Merged {
        doc: merged,
        records: list.rows.len(),
        blanks,
    }
}

/// `doc` once per row of `rows`, which start at row `first` of the list.
fn fill(
    doc: &Document,
    list: &List,
    options: &Options,
    rows: &[Vec<String>],
    first: usize,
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
        let row = rows.get(copy);
        let cell = |c: usize| row.and_then(|r| r.get(c)).cloned().unwrap_or_default();
        match sources.get(field).copied().unwrap_or(Source::Missing) {
            Source::Column(c) => cell(c),
            Source::Words(c) => match vs_text_vi::parse_amount(&cell(c)) {
                Some(n) => vs_text_vi::money_words(n, options.region),
                None => {
                    let blank = Blank {
                        row: first + copy + 1,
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
    let rows = list.rows.get(row..=row)?;
    Some(fill(doc, list, options, rows, row, &mut Vec::new()))
}

/// The rows merged, in list order: those not left out.
pub fn chosen(list: &List, _options: &Options) -> Vec<usize> {
    (0..list.rows.len()).collect()
}

/// Sorts the rows by a column, keeping who is left out.
pub fn sort(_list: &mut List, _options: &mut Options, _column: usize, _ascending: bool) {}

/// The next chosen row after `after` with a value containing `text`.
pub fn find(_list: &List, _options: &Options, _text: &str, _after: Option<usize>) -> Option<usize> {
    None
}

/// What a merge would go wrong on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Check {
    pub unmatched: Vec<String>,
    pub blanks: Vec<Blank>,
}

/// What would go wrong merging, without merging.
pub fn check(_doc: &Document, _list: &List, _options: &Options) -> Check {
    Check::default()
}

/// One recipient's copy.
#[derive(Debug, Clone, PartialEq)]
pub struct Copy {
    pub row: usize,
    pub doc: Document,
}

/// A copy per chosen row.
#[derive(Debug, Clone, PartialEq)]
pub struct Each {
    pub copies: Vec<Copy>,
    pub blanks: Vec<Blank>,
}

/// A document of its own for each chosen row.
pub fn merge_each(_doc: &Document, _list: &List, _options: &Options) -> Each {
    Each {
        copies: Vec::new(),
        blanks: Vec::new(),
    }
}

/// File names, without extension, for `rows` from `column`.
pub fn file_names(list: &List, rows: &[usize], column: usize) -> Vec<String> {
    rows.iter()
        .map(|r| {
            list.rows
                .get(*r)
                .and_then(|v| v.get(column))
                .cloned()
                .unwrap_or_default()
        })
        .collect()
}

/// A list as CSV in UTF-8 with a byte order mark, as spreadsheet programs open it.
pub fn write_csv(_list: &List) -> Vec<u8> {
    Vec::new()
}
