//! VietWord document model (L1).
//!
//! Every block has a stable [`BlockId`] given when the block is made, so agents and the UI can
//! name "paragraph p:3F2A10B7" instead of "the third line on screen" (WRD-F14.1, AR-02).
//!
//! A document is a list of blocks: paragraphs and tables. A table's cells hold paragraphs, which
//! have ids like any other, so editing text in a cell is editing a paragraph. Reading order
//! ([`Document::paragraphs`]) walks body paragraphs and, inside a table, the cells row by row.
//! Comments and footnotes are anchored to a paragraph and a byte offset and follow the text
//! through edits, splits and merges.

use std::collections::HashSet;
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

/// Ids stay below this bound: the range Word accepts for paragraph ids (`w14:paraId`).
const ID_LIMIT: u32 = 0x8000_0000;
/// Tables have at most this many columns and rows (Word's limit for columns is 63).
const MAX_COLS: usize = 63;
const MAX_ROWS: usize = 4_000;

/// A block's stable id: a number in `1..0x8000_0000`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(u32);

impl BlockId {
    /// The number behind the id.
    pub fn raw(self) -> u32 {
        self.0
    }

    /// Parses a reference such as `p:3F2A10B7` (paragraph) or `t:0000A010` (table).
    pub fn parse_reference(s: &str) -> Result<BlockId, DocError> {
        let hex = s
            .strip_prefix("p:")
            .or_else(|| s.strip_prefix("t:"))
            .ok_or(DocError::BadReference)?;
        if hex.len() != 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(DocError::BadReference);
        }
        match u32::from_str_radix(hex, 16) {
            Ok(n) if n != 0 && n < ID_LIMIT => Ok(BlockId(n)),
            _ => Err(DocError::BadReference),
        }
    }
}

impl fmt::Display for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08X}", self.0)
    }
}

/// Why a document operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocError {
    /// The id names no block in the document (any more).
    StaleId(BlockId),
    /// The block exists but is not a paragraph.
    NotAParagraph(BlockId),
    /// A position falls inside a character's UTF-8 bytes or past the end of the text.
    NotACharBoundary,
    /// A reference string is not `p:`/`t:` followed by 8 hex digits.
    BadReference,
    /// The paragraph has no next paragraph in the same place (body or cell) to merge with.
    NothingToMerge,
    /// A cell must keep at least one paragraph.
    LastInCell,
    /// The id names no table.
    NotATable(BlockId),
    /// A row or column number outside the table, or a size of 0 or too many.
    BadTableShape,
    /// Merging would drop the image the next paragraph holds.
    ImageInTheWay,
    NoSuchComment(u32),
    NoSuchNote(u32),
}

impl DocError {
    /// Stable error code for agents and logs.
    pub fn code(&self) -> &'static str {
        match self {
            DocError::StaleId(_) => "stale_id",
            DocError::NotAParagraph(_) => "not_a_paragraph",
            DocError::NotACharBoundary => "not_a_char_boundary",
            DocError::BadReference => "bad_reference",
            DocError::NothingToMerge => "nothing_to_merge",
            DocError::LastInCell => "last_in_cell",
            DocError::NotATable(_) => "not_a_table",
            DocError::BadTableShape => "bad_table_shape",
            DocError::ImageInTheWay => "image_in_the_way",
            DocError::NoSuchComment(_) => "no_such_comment",
            DocError::NoSuchNote(_) => "no_such_note",
        }
    }

    /// Message for the user, in Vietnamese.
    pub fn message_vi(&self) -> &'static str {
        match self {
            DocError::StaleId(_) => "Đoạn không còn trong tài liệu",
            DocError::NotAParagraph(_) => "Đối tượng này không phải là đoạn văn",
            DocError::NotACharBoundary => "Vị trí nằm giữa một ký tự",
            DocError::BadReference => "Mã đối tượng không hợp lệ",
            DocError::NothingToMerge => "Không có đoạn phía sau để gộp",
            DocError::LastInCell => "Ô bảng phải còn ít nhất một đoạn",
            DocError::NotATable(_) => "Đối tượng này không phải là bảng",
            DocError::BadTableShape => "Số hàng hoặc số cột không hợp lệ",
            DocError::ImageInTheWay => "Đoạn phía sau là ảnh; xóa ảnh trước nếu muốn gộp",
            DocError::NoSuchComment(_) => "Bình luận không còn trong tài liệu",
            DocError::NoSuchNote(_) => "Chú thích không còn trong tài liệu",
        }
    }
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for DocError {}

/// A tracked change on a paragraph, shown for review and accepted or rejected later.
#[derive(Debug, Clone, PartialEq)]
pub struct Revision {
    pub kind: RevisionKind,
    /// Who made it: the person's name, or "AI (<agent>)" for an agent.
    pub author: String,
    /// The agent session that made it, so a whole session can be undone (WRD-F14.8).
    pub agent_session: Option<u64>,
}

/// What a tracked change did.
#[derive(Debug, Clone, PartialEq)]
pub enum RevisionKind {
    /// The paragraph style changed from `old` (None: the default style).
    Style { old: Option<String> },
    /// Text was inserted at this byte range.
    Insert { start: usize, end: usize },
    /// Text at this byte range is marked for deletion: it stays until the change is accepted.
    Delete { start: usize, end: usize },
    /// The character format of this byte range changed; `old` covers the range.
    Format {
        start: usize,
        end: usize,
        old: Vec<Run>,
    },
    /// The paragraph properties (alignment, list, spacing…) changed from `old`.
    Props { old: ParaProps },
    /// The whole paragraph is new.
    Created,
}

impl RevisionKind {
    fn range_mut(&mut self) -> Option<(&mut usize, &mut usize)> {
        match self {
            RevisionKind::Insert { start, end }
            | RevisionKind::Delete { start, end }
            | RevisionKind::Format { start, end, .. } => Some((start, end)),
            _ => None,
        }
    }

    /// The byte range of an insert, a deletion or a format change.
    pub fn range(&self) -> Option<Range<usize>> {
        match self {
            RevisionKind::Insert { start, end }
            | RevisionKind::Delete { start, end }
            | RevisionKind::Format { start, end, .. } => Some(*start..*end),
            _ => None,
        }
    }
}

/// Raised or lowered text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VertAlign {
    #[default]
    Baseline,
    Super,
    Sub,
}

/// Character formatting. `None` means "as the paragraph style says".
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextFormat {
    /// Hidden text (Word's "vanish").
    pub hidden: bool,
    /// Font size in points; None for the style's size.
    pub size_pt: Option<f32>,
    /// Text colour, RGB; None for automatic.
    pub color: Option<[u8; 3]>,
    /// Background shading, RGB; None for none (the page, white).
    pub shading: Option<[u8; 3]>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strike: Option<bool>,
    pub vert: Option<VertAlign>,
    /// Font family name; None for the style's font.
    pub font: Option<String>,
    /// Highlight colour behind the text, RGB.
    pub highlight: Option<[u8; 3]>,
    /// The address this text links to (a web address or `mailto:`).
    pub link: Option<String>,
    /// The AI model or agent that wrote this text, for the "do AI tạo" label (PLT-LEG-20).
    /// Not a format a command can set: the engine puts it on text an AI wrote.
    pub ai: Option<String>,
    /// The column of a mail merge list this text stands for (Word's `MERGEFIELD`); the text is
    /// what shows until the merge, such as «HoTen» (WRD-F8.1).
    pub merge: Option<String>,
}

/// A stretch of a paragraph's text with one format; `len` is in bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub len: usize,
    pub format: TextFormat,
}

/// Horizontal alignment of a paragraph.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
    Justify,
}

/// A paragraph in a bulleted or numbered list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Bullet,
    Number,
}

/// Paragraph properties.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParaProps {
    pub align: Align,
    pub list: Option<ListKind>,
    /// Indent level, 0 for none; each level is 1.27 cm.
    pub indent: u8,
    /// Line spacing as a multiple of single; None for the style's.
    pub line_spacing: Option<f32>,
    /// The paragraph starts a new page.
    pub page_break_before: bool,
    /// Space before and after, in points; None for the style's.
    pub space_before: Option<f32>,
    pub space_after: Option<f32>,
    /// An entry of a table of contents, pointing at its heading.
    pub toc: Option<BlockId>,
    /// A numbered caption with this label ("Hình", "Bảng"); the number is counted, not stored.
    pub caption: Option<String>,
    /// How far the first line starts right of the others, in points; negative for a hanging
    /// first line. None for none.
    pub first_line_pt: Option<f32>,
}

/// The kind of an image's bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageKind {
    #[default]
    Png,
    Jpeg,
}

/// How text goes around a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Wrap {
    /// In line with the text: the picture takes its own line in its paragraph.
    #[default]
    Inline,
    /// Text runs beside the picture, on the side with more room.
    Square,
    /// Text stops above the picture and goes on below it.
    TopBottom,
    /// The picture is behind the text, which runs over it.
    Behind,
    /// The picture is in front of the text and covers it.
    Front,
}

impl Wrap {
    pub const ALL: [Wrap; 5] = [
        Wrap::Inline,
        Wrap::Square,
        Wrap::TopBottom,
        Wrap::Behind,
        Wrap::Front,
    ];

    /// The name used by commands.
    pub fn code(self) -> &'static str {
        match self {
            Wrap::Inline => "inline",
            Wrap::Square => "square",
            Wrap::TopBottom => "top_bottom",
            Wrap::Behind => "behind",
            Wrap::Front => "front",
        }
    }

    pub fn from_code(code: &str) -> Option<Wrap> {
        Wrap::ALL.into_iter().find(|w| w.code() == code)
    }

    /// Whether the picture keeps a line of its own in the flow of text.
    pub fn is_inline(self) -> bool {
        self == Wrap::Inline
    }
}

/// Where a picture that is not in line is measured from, top to bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FromTop {
    /// The top of the paragraph it is anchored to.
    #[default]
    Paragraph,
    /// The top edge of the page.
    Page,
}

impl ImageKind {
    /// File extension, without the dot.
    pub fn extension(self) -> &'static str {
        match self {
            ImageKind::Png => "png",
            ImageKind::Jpeg => "jpeg",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            ImageKind::Png => "image/png",
            ImageKind::Jpeg => "image/jpeg",
        }
    }
}

/// A picture anchored to a paragraph, at a size in points. In line, it is shown above the
/// paragraph's text; otherwise it sits at `offset` and text goes around it as `wrap` says.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Image {
    pub data: Arc<[u8]>,
    pub kind: ImageKind,
    /// The size shown, before turning: what is left after cropping, scaled.
    pub width_pt: f32,
    pub height_pt: f32,
    /// The parts cut away, as fractions of the whole picture: left, top, right, bottom.
    pub crop: [f32; 4],
    /// A clockwise turn in degrees: 0, 90, 180 or 270.
    pub rotation: u16,
    pub flip_h: bool,
    pub flip_v: bool,
    /// Words read out in place of the picture.
    pub alt: String,
    pub wrap: Wrap,
    /// For a picture not in line: from the left edge of the text, and from the top (`from_top`),
    /// in points.
    pub offset: [f32; 2],
    pub from_top: FromTop,
}

impl Image {
    /// A picture in line, uncropped, unturned.
    pub fn new(data: Arc<[u8]>, kind: ImageKind, width_pt: f32, height_pt: f32) -> Image {
        Image {
            data,
            kind,
            width_pt,
            height_pt,
            ..Image::default()
        }
    }

    /// The width and height it takes on the page, after turning.
    pub fn box_size(&self) -> (f32, f32) {
        if self.rotation % 180 == 90 {
            (self.height_pt, self.width_pt)
        } else {
            (self.width_pt, self.height_pt)
        }
    }
}

/// The kind and pixel size (width, height) of PNG or JPEG bytes, from their header.
pub fn sniff_image(data: &[u8]) -> Option<(ImageKind, u32, u32)> {
    let be32 = |b: &[u8]| -> Option<u32> { Some(u32::from_be_bytes(b.get(..4)?.try_into().ok()?)) };
    let be16 = |b: &[u8]| -> Option<u32> {
        Some(u32::from(u16::from_be_bytes(b.get(..2)?.try_into().ok()?)))
    };
    if data.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        if data.get(12..16)? != b"IHDR" {
            return None;
        }
        return Some((
            ImageKind::Png,
            be32(data.get(16..)?)?,
            be32(data.get(20..)?)?,
        ));
    }
    if !data.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    while i + 4 <= data.len() {
        if data[i] != 0xFF {
            i += 1;
            continue;
        }
        let marker = data[i + 1];
        if marker == 0xFF || marker == 0x01 || (0xD0..=0xD9).contains(&marker) {
            i += 2;
            continue;
        }
        let len = be16(data.get(i + 2..)?)? as usize;
        let start_of_frame = matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC);
        if start_of_frame {
            let h = be16(data.get(i + 5..)?)?;
            let w = be16(data.get(i + 7..)?)?;
            return Some((ImageKind::Jpeg, w, h));
        }
        i += 2 + len;
    }
    None
}

/// A paragraph: its text, paragraph style, formatting and tracked changes.
#[derive(Debug, Clone, PartialEq)]
pub struct Paragraph {
    id: BlockId,
    text: String,
    style: Option<String>,
    format: TextFormat,
    revisions: Vec<Revision>,
    /// Cover `text` exactly, in order; empty when the text is.
    runs: Vec<Run>,
    props: ParaProps,
    image: Option<Image>,
}

impl Paragraph {
    fn new(id: BlockId, text: &str, style: Option<&str>) -> Self {
        Paragraph {
            id,
            text: text.to_owned(),
            style: style.map(str::to_owned),
            format: TextFormat::default(),
            revisions: Vec::new(),
            runs: initial_runs(text),
            props: ParaProps::default(),
            image: None,
        }
    }
    pub fn runs(&self) -> &[Run] {
        &self.runs
    }
    pub fn props(&self) -> &ParaProps {
        &self.props
    }
    /// Byte ranges of the text with their formats.
    pub fn spans(&self) -> Vec<(Range<usize>, &TextFormat)> {
        let mut at = 0;
        self.runs
            .iter()
            .map(|r| {
                let start = at;
                at += r.len;
                (start..at, &r.format)
            })
            .collect()
    }
    /// The runs of bytes `range` (on character boundaries), cut at its ends.
    pub fn runs_in(&self, range: Range<usize>) -> Vec<Run> {
        let mut runs = self.runs.clone();
        let a = split_runs(&mut runs, range.start);
        let b = split_runs(&mut runs, range.end);
        runs.get(a..b).map(<[Run]>::to_vec).unwrap_or_default()
    }
    /// The format text typed at byte `at` gets: the character before's, else the first
    /// character's, else the paragraph's. Never the AI label, which is for what an AI wrote,
    /// and never a merge field, which is not typed into.
    pub fn format_at(&self, at: usize) -> TextFormat {
        let probe = at.saturating_sub(1);
        let spans = self.spans();
        let format = spans
            .iter()
            .find(|(r, _)| r.contains(&probe))
            .or_else(|| spans.first())
            .map_or_else(|| self.format.clone(), |(_, f)| (*f).clone());
        TextFormat {
            ai: None,
            merge: None,
            ..format
        }
    }
    pub fn id(&self) -> BlockId {
        self.id
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn style(&self) -> Option<&str> {
        self.style.as_deref()
    }
    pub fn revisions(&self) -> &[Revision] {
        &self.revisions
    }
    pub fn format(&self) -> &TextFormat {
        &self.format
    }
    /// The image this paragraph shows, above its text.
    pub fn image(&self) -> Option<&Image> {
        self.image.as_ref()
    }
    /// The heading level (1–9) the style gives, from the built-in style ids `Heading1`…`Heading9`.
    pub fn heading_level(&self) -> Option<u8> {
        let n: u8 = self
            .style
            .as_deref()?
            .strip_prefix("Heading")?
            .parse()
            .ok()?;
        (1..=9).contains(&n).then_some(n)
    }

    fn shift_revisions_for_insert(&mut self, at: usize, len: usize) {
        let revisions = std::mem::take(&mut self.revisions);
        self.revisions = revisions
            .into_iter()
            .flat_map(|r| shift_for_insert(r, at, len))
            .collect();
    }

    fn shift_revisions_for_remove(&mut self, start: usize, end: usize) {
        for r in &mut self.revisions {
            if let RevisionKind::Format {
                start: s,
                end: e,
                old,
            } = &mut r.kind
            {
                let (a, b) = (start.max(*s), end.min(*e));
                if a < b {
                    let a = split_runs(old, a - *s);
                    let b = split_runs(old, b - *s);
                    old.drain(a..b);
                }
            }
            if let Some((s, e)) = r.kind.range_mut() {
                *s = shift_for_remove(*s, start, end);
                *e = shift_for_remove(*e, start, end);
            }
        }
        self.revisions
            .retain(|r| r.kind.range().is_none_or(|x| !x.is_empty()));
    }

    /// Puts back the formats `old` had on bytes `start..`; the AI label stays as it is now.
    fn restore_formats(&mut self, start: usize, old: Vec<Run>) {
        let len: usize = old.iter().map(|r| r.len).sum();
        let now = self.runs_in(start..start + len);
        if now.iter().map(|r| r.len).sum::<usize>() != len {
            return;
        }
        let a = split_runs(&mut self.runs, start);
        let b = split_runs(&mut self.runs, start + len);
        self.runs.splice(a..b, old);
        let mut at = start;
        for label in now {
            let a = split_runs(&mut self.runs, at);
            let b = split_runs(&mut self.runs, at + label.len);
            for r in &mut self.runs[a..b] {
                r.format.ai = label.format.ai.clone();
            }
            at += label.len;
        }
        normalize(&mut self.runs);
    }

    /// Removes bytes `start..end` from text and runs (no checks: the range is on boundaries).
    fn cut(&mut self, start: usize, end: usize) {
        self.text.replace_range(start..end, "");
        let a = split_runs(&mut self.runs, start);
        let b = split_runs(&mut self.runs, end);
        self.runs.drain(a..b);
        normalize(&mut self.runs);
    }
}

/// One cell of a table: one or more paragraphs.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    paras: Vec<Paragraph>,
    /// Grid columns covered: 1 for a plain cell, 0 for one covered by a merged cell on its left.
    span: u16,
    /// The cell carries on the merged cell above it (Word's `w:vMerge` without "restart").
    merged_down: bool,
}

impl Cell {
    fn of(paras: Vec<Paragraph>) -> Cell {
        Cell {
            paras,
            span: 1,
            merged_down: false,
        }
    }
    pub fn paragraphs(&self) -> &[Paragraph] {
        &self.paras
    }
    /// How many grid columns the cell covers: 1 for a plain cell, 0 for a cell covered by a
    /// merged cell on its left.
    pub fn span(&self) -> u16 {
        self.span
    }
    /// Whether the cell carries on the merged cell above it.
    pub fn merged_down(&self) -> bool {
        self.merged_down
    }
}

/// A table: rows of cells, every row as long as the others.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    id: BlockId,
    rows: Vec<Vec<Cell>>,
}

impl Table {
    pub fn id(&self) -> BlockId {
        self.id
    }
    pub fn rows(&self) -> &[Vec<Cell>] {
        &self.rows
    }
    pub fn cols(&self) -> usize {
        self.rows.first().map_or(0, Vec::len)
    }
    fn paragraphs(&self) -> impl Iterator<Item = &Paragraph> + '_ {
        self.rows.iter().flatten().flat_map(|c| c.paras.iter())
    }
}

/// A block of the body: a paragraph or a table.
// Paragraphs are the common case; boxing them would cost an allocation each.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Para(Paragraph),
    Table(Table),
}

/// A comment on a range of a paragraph's text.
#[derive(Debug, Clone, PartialEq)]
pub struct Comment {
    pub id: u32,
    pub para: BlockId,
    pub start: usize,
    pub end: usize,
    pub author: String,
    pub text: String,
}

/// A footnote: its mark sits after byte `at` of a paragraph (before what follows it).
#[derive(Debug, Clone, PartialEq)]
pub struct Footnote {
    pub id: u32,
    pub para: BlockId,
    pub at: usize,
    pub text: String,
}

/// Paper size and margins, in millimetres.
#[derive(Debug, Clone, PartialEq)]
pub struct PageSetup {
    pub width_mm: f32,
    pub height_mm: f32,
    pub top_mm: f32,
    pub bottom_mm: f32,
    pub left_mm: f32,
    pub right_mm: f32,
}

impl PageSetup {
    pub fn landscape(&self) -> bool {
        self.width_mm > self.height_mm
    }
}

impl Default for PageSetup {
    /// A4 portrait with the margins of Decree 30/2020: 2 cm top, bottom and right, 3 cm left.
    fn default() -> Self {
        PageSetup {
            width_mm: 210.0,
            height_mm: 297.0,
            top_mm: 20.0,
            bottom_mm: 20.0,
            left_mm: 30.0,
            right_mm: 20.0,
        }
    }
}

/// Where page numbers are shown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NumberPlace {
    #[default]
    None,
    Header,
    Footer,
}

/// The font and size of body text, where a paragraph's style and runs do not say otherwise.
/// None for VietWord's own (Times New Roman 13).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Base {
    pub font: Option<String>,
    pub size_pt: Option<f32>,
    /// The colour of the title and headings, from the document's colour set; None for black.
    pub heading_color: Option<[u8; 3]>,
    /// The font of the title and headings, from the document's font set; None for the body
    /// font.
    pub heading_font: Option<String>,
}

/// Text set behind the content of every page, such as "BẢN NHÁP" (WRD-F4.4).
#[derive(Debug, Clone, PartialEq)]
pub struct Watermark {
    pub text: String,
    /// Across the page from bottom left to top right; otherwise level.
    pub diagonal: bool,
    pub color: [u8; 3],
}

/// The line drawn by a page border.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BorderLine {
    #[default]
    Single,
    Dotted,
    Dashed,
    Double,
    Triple,
    /// A thick line outside a thin one.
    ThickThin,
    /// A thin line outside a thick one.
    ThinThick,
    Wave,
}

impl BorderLine {
    pub const ALL: [BorderLine; 8] = [
        BorderLine::Single,
        BorderLine::Dotted,
        BorderLine::Dashed,
        BorderLine::Double,
        BorderLine::Triple,
        BorderLine::ThickThin,
        BorderLine::ThinThick,
        BorderLine::Wave,
    ];
}

/// Which pages a page border is on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BorderPages {
    #[default]
    All,
    FirstOnly,
    AllButFirst,
}

/// A line around each page, a little inside its edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageBorder {
    pub line: BorderLine,
    pub color: [u8; 3],
    pub width_pt: f32,
    /// A shadow below and to the right.
    pub shadow: bool,
    pub pages: BorderPages,
    /// How far in from the edge of the paper, in points.
    pub space_pt: f32,
}

impl Default for PageBorder {
    fn default() -> PageBorder {
        PageBorder {
            line: BorderLine::Single,
            color: [0, 0, 0],
            width_pt: 0.5,
            shadow: false,
            pages: BorderPages::All,
            space_pt: 24.0,
        }
    }
}

impl PageBorder {
    /// Whether the page at `index` (the first is 0) has the border.
    pub fn on_page(&self, index: usize) -> bool {
        match self.pages {
            BorderPages::All => true,
            BorderPages::FirstOnly => index == 0,
            BorderPages::AllButFirst => index > 0,
        }
    }
}

/// How the pages look as a whole: watermark, page colour and page border (WRD-F4.4).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Design {
    pub watermark: Option<Watermark>,
    pub page_color: Option<[u8; 3]>,
    pub border: Option<PageBorder>,
}

/// Document-wide settings: the page, header and footer, page numbers, the page design.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    /// Body text font and size.
    pub base: Base,
    pub page: PageSetup,
    pub header: String,
    pub footer: String,
    pub numbers: NumberPlace,
    pub number_align: Align,
    /// Show the page number on the first page too (Decree 30 leaves it off).
    pub number_first_page: bool,
    pub design: Design,
}

/// Where a paragraph read from a file was placed, and whether its id had to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub id: BlockId,
    /// The id from the file was taken or out of range, so the paragraph got a new one.
    pub remapped: bool,
}

/// Where a paragraph is: in the body, or in a cell (block, row, column, index in the cell).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Loc {
    Body(usize),
    Cell(usize, usize, usize, usize),
}

/// A document: blocks in reading order, settings, comments and footnotes.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    blocks: Vec<Block>,
    used: HashSet<u32>,
    rng: u64,
    settings: Settings,
    comments: Vec<Comment>,
    notes: Vec<Footnote>,
    next_anchor: u32,
}

impl Document {
    /// An empty document whose new ids come from `seed` (tests use fixed seeds).
    pub fn with_seed(seed: u64) -> Self {
        Document {
            blocks: Vec::new(),
            used: HashSet::new(),
            // xorshift must not start at 0
            rng: seed | 1,
            settings: Settings::default(),
            comments: Vec::new(),
            notes: Vec::new(),
            next_anchor: 1,
        }
    }

    pub fn push_paragraph(&mut self, text: &str, style: Option<&str>) -> BlockId {
        let at = self.blocks.len();
        self.insert_paragraph(at, text, style)
    }

    /// An id for a block read from a file: its own when free and in range, else a new one.
    fn place_id(&mut self, id: u32) -> Placed {
        let usable = id != 0 && id < ID_LIMIT && !self.used.contains(&id);
        if usable {
            self.used.insert(id);
            Placed {
                id: BlockId(id),
                remapped: false,
            }
        } else {
            Placed {
                id: self.new_id(),
                remapped: true,
            }
        }
    }

    /// Appends a paragraph that brings an id from a file. A taken or out-of-range id is
    /// replaced by a new one, and [`Placed::remapped`] says so.
    pub fn push_paragraph_with_id(&mut self, text: &str, style: Option<&str>, id: u32) -> Placed {
        let placed = self.place_id(id);
        self.blocks
            .push(Block::Para(Paragraph::new(placed.id, text, style)));
        placed
    }

    /// Inserts a paragraph before block `index` (or at the end when `index` is past it).
    pub fn insert_paragraph(&mut self, index: usize, text: &str, style: Option<&str>) -> BlockId {
        let id = self.new_id();
        let index = index.min(self.blocks.len());
        self.blocks
            .insert(index, Block::Para(Paragraph::new(id, text, style)));
        id
    }

    /// Inserts a paragraph right after another, in the same place (body or cell).
    pub fn insert_paragraph_after(
        &mut self,
        after: BlockId,
        text: &str,
        style: Option<&str>,
    ) -> Result<BlockId, DocError> {
        let loc = self.locate(after)?;
        let id = self.new_id();
        self.insert_at(after_of(loc), Paragraph::new(id, text, style));
        Ok(id)
    }

    /// Moves a paragraph, with its id, comments and notes, to right after another one.
    pub fn move_paragraph_after(&mut self, id: BlockId, after: BlockId) -> Result<(), DocError> {
        if id == after {
            return Ok(());
        }
        self.locate(after)?;
        let para = match self.locate(id)? {
            Loc::Body(i) => match self.blocks.remove(i) {
                Block::Para(p) => p,
                b @ Block::Table(_) => {
                    self.blocks.insert(i, b);
                    return Err(DocError::NotAParagraph(id));
                }
            },
            Loc::Cell(i, r, c, k) => {
                let cell = self.cell_mut(i, r, c).ok_or(DocError::StaleId(id))?;
                if cell.paras.len() <= 1 {
                    return Err(DocError::LastInCell);
                }
                cell.paras.remove(k)
            }
        };
        let loc = self.locate(after)?;
        self.insert_at(after_of(loc), para);
        Ok(())
    }

    /// The body `copies` times over, each copy from a new page, with the text of each merge
    /// field replaced by `value(copy, field)` (WRD-F8.1). The page, header and footer stay;
    /// tracked changes count as accepted, and comments and footnotes are left out.
    pub fn merged(&self, copies: usize, mut value: impl FnMut(usize, &str) -> String) -> Document {
        let mut source = self.clone();
        source.accept_revisions(|_| true);
        let mut out = Document::with_seed(self.rng);
        out.settings = self.settings.clone();
        for copy in 0..copies {
            let start = out.blocks.len();
            for block in &source.blocks {
                let block = match block {
                    Block::Para(p) => Block::Para(out.filled(p, &mut |f| value(copy, f))),
                    Block::Table(t) => {
                        let rows = t
                            .rows
                            .iter()
                            .map(|row| {
                                row.iter()
                                    .map(|cell| Cell {
                                        paras: cell
                                            .paras
                                            .iter()
                                            .map(|p| out.filled(p, &mut |f| value(copy, f)))
                                            .collect(),
                                        ..cell.clone()
                                    })
                                    .collect()
                            })
                            .collect();
                        Block::Table(Table {
                            id: out.new_id(),
                            rows,
                        })
                    }
                };
                out.blocks.push(block);
            }
            if copy > 0 {
                match out.blocks.get_mut(start) {
                    Some(Block::Para(p)) => p.props.page_break_before = true,
                    Some(Block::Table(_)) => {
                        let id = out.new_id();
                        let mut p = Paragraph::new(id, "", None);
                        p.props.page_break_before = true;
                        out.blocks.insert(start, Block::Para(p));
                    }
                    None => {}
                }
            }
        }
        out
    }

    /// A copy of `p` with an id of its own and each merge field's text replaced by `value`.
    fn filled(&mut self, p: &Paragraph, value: &mut dyn FnMut(&str) -> String) -> Paragraph {
        let mut text = String::new();
        let mut runs = Vec::new();
        for (range, format) in p.spans() {
            let piece = match &format.merge {
                Some(field) => value(field),
                None => p.text[range].to_owned(),
            };
            text.push_str(&piece);
            runs.push(Run {
                len: piece.len(),
                format: TextFormat {
                    merge: None,
                    ..format.clone()
                },
            });
        }
        normalize(&mut runs);
        let mut props = p.props.clone();
        // An entry of a table of contents points at a heading of the template.
        props.toc = None;
        Paragraph {
            id: self.new_id(),
            text,
            runs,
            props,
            revisions: Vec::new(),
            ..p.clone()
        }
    }

    /// The blocks of the body, in order.
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    fn locate(&self, id: BlockId) -> Result<Loc, DocError> {
        for (i, b) in self.blocks.iter().enumerate() {
            match b {
                Block::Para(p) if p.id == id => return Ok(Loc::Body(i)),
                Block::Para(_) => {}
                Block::Table(t) => {
                    if t.id == id {
                        return Err(DocError::NotAParagraph(id));
                    }
                    for (r, row) in t.rows.iter().enumerate() {
                        for (c, cell) in row.iter().enumerate() {
                            if let Some(k) = cell.paras.iter().position(|p| p.id == id) {
                                return Ok(Loc::Cell(i, r, c, k));
                            }
                        }
                    }
                }
            }
        }
        Err(DocError::StaleId(id))
    }

    fn cell_mut(&mut self, i: usize, r: usize, c: usize) -> Option<&mut Cell> {
        match self.blocks.get_mut(i)? {
            Block::Table(t) => t.rows.get_mut(r)?.get_mut(c),
            Block::Para(_) => None,
        }
    }

    fn at(&self, loc: Loc) -> Option<&Paragraph> {
        match loc {
            Loc::Body(i) => match self.blocks.get(i)? {
                Block::Para(p) => Some(p),
                Block::Table(_) => None,
            },
            Loc::Cell(i, r, c, k) => match self.blocks.get(i)? {
                Block::Table(t) => t.rows.get(r)?.get(c)?.paras.get(k),
                Block::Para(_) => None,
            },
        }
    }

    fn at_mut(&mut self, loc: Loc) -> Option<&mut Paragraph> {
        match loc {
            Loc::Body(i) => match self.blocks.get_mut(i)? {
                Block::Para(p) => Some(p),
                Block::Table(_) => None,
            },
            Loc::Cell(i, r, c, k) => self.cell_mut(i, r, c)?.paras.get_mut(k),
        }
    }

    fn para_mut(&mut self, id: BlockId) -> Result<&mut Paragraph, DocError> {
        let loc = self.locate(id)?;
        self.at_mut(loc).ok_or(DocError::StaleId(id))
    }

    fn insert_at(&mut self, loc: Loc, p: Paragraph) {
        match loc {
            Loc::Body(i) => {
                let i = i.min(self.blocks.len());
                self.blocks.insert(i, Block::Para(p));
            }
            Loc::Cell(i, r, c, k) => {
                if let Some(cell) = self.cell_mut(i, r, c) {
                    let k = k.min(cell.paras.len());
                    cell.paras.insert(k, p);
                }
            }
        }
    }

    /// The paragraph after `loc` in the same place, if there is one.
    fn next_of(&self, loc: Loc) -> Option<Loc> {
        let next = after_of(loc);
        self.at(next).map(|_| next)
    }

    /// Position of a paragraph in reading order.
    pub fn index_of(&self, id: BlockId) -> Result<usize, DocError> {
        self.paragraphs()
            .position(|p| p.id == id)
            .ok_or(DocError::StaleId(id))
    }

    pub fn paragraph(&self, id: BlockId) -> Result<&Paragraph, DocError> {
        let loc = self.locate(id)?;
        self.at(loc).ok_or(DocError::StaleId(id))
    }

    /// The table, row and column of a paragraph in a cell; None in the body.
    pub fn cell_of(&self, id: BlockId) -> Option<(BlockId, usize, usize)> {
        match self.locate(id).ok()? {
            Loc::Cell(i, r, c, _) => match self.blocks.get(i)? {
                Block::Table(t) => Some((t.id, r, c)),
                Block::Para(_) => None,
            },
            Loc::Body(_) => None,
        }
    }

    /// Whether two paragraphs sit in the same place: both in the body, or in the same cell.
    pub fn same_place(&self, a: BlockId, b: BlockId) -> bool {
        match (self.locate(a), self.locate(b)) {
            (Ok(Loc::Body(_)), Ok(Loc::Body(_))) => true,
            (Ok(Loc::Cell(i, r, c, _)), Ok(Loc::Cell(j, s, d, _))) => (i, r, c) == (j, s, d),
            _ => false,
        }
    }

    pub fn remove(&mut self, id: BlockId) -> Result<(), DocError> {
        match self.locate(id)? {
            Loc::Body(i) => {
                self.blocks.remove(i);
            }
            Loc::Cell(i, r, c, k) => {
                let cell = self.cell_mut(i, r, c).ok_or(DocError::StaleId(id))?;
                if cell.paras.len() <= 1 {
                    return Err(DocError::LastInCell);
                }
                cell.paras.remove(k);
            }
        }
        self.forget(id);
        Ok(())
    }

    /// Drops an id and what was anchored to it.
    fn forget(&mut self, id: BlockId) {
        self.used.remove(&id.0);
        self.comments.retain(|c| c.para != id);
        self.notes.retain(|n| n.para != id);
    }

    /// Splits a paragraph at byte `at`: the first half keeps the id, the second half is a new
    /// paragraph with a new id and the same style. Returns the new id.
    pub fn split_paragraph(&mut self, id: BlockId, at: usize) -> Result<BlockId, DocError> {
        let loc = self.locate(id)?;
        let new = self.new_id();
        let first = self.at_mut(loc).ok_or(DocError::StaleId(id))?;
        if !first.text.is_char_boundary(at) {
            self.used.remove(&new.0);
            return Err(DocError::NotACharBoundary);
        }
        let format = first.format_at(at);
        let k = split_runs(&mut first.runs, at);
        let tail_runs = first.runs.split_off(k);
        let tail = first.text.split_off(at);
        let mut moved = Vec::new();
        for r in std::mem::take(&mut first.revisions) {
            match r.kind.range() {
                Some(x) if x.start >= at => moved.push(part(&r, x.clone(), x.start - at)),
                Some(x) if x.end > at => {
                    first.revisions.push(part(&r, x.start..at, x.start));
                    moved.push(part(&r, at..x.end, 0));
                }
                _ => first.revisions.push(r),
            }
        }
        let mut second = Paragraph::new(new, "", first.style.as_deref());
        second.text = tail;
        second.runs = tail_runs;
        second.format = format;
        second.props = first.props.clone();
        second.revisions = moved;
        self.insert_at(after_of(loc), second);
        for c in self.comments.iter_mut().filter(|c| c.para == id) {
            if c.start >= at {
                c.para = new;
                c.start -= at;
                c.end -= at;
            } else {
                c.end = c.end.min(at);
            }
        }
        for n in self.notes.iter_mut().filter(|n| n.para == id && n.at > at) {
            n.para = new;
            n.at -= at;
        }
        Ok(new)
    }

    /// Appends the next paragraph's text to this one; the next paragraph and its id go. Only
    /// within the body or within one cell.
    pub fn merge_with_next(&mut self, id: BlockId) -> Result<(), DocError> {
        let loc = self.locate(id)?;
        let next_loc = self.next_of(loc).ok_or(DocError::NothingToMerge)?;
        if self.at(next_loc).is_some_and(|n| n.image.is_some()) {
            return Err(DocError::ImageInTheWay);
        }
        let next = match next_loc {
            Loc::Body(i) => match self.blocks.remove(i) {
                Block::Para(p) => p,
                Block::Table(_) => return Err(DocError::NothingToMerge),
            },
            Loc::Cell(i, r, c, k) => {
                let cell = self.cell_mut(i, r, c).ok_or(DocError::NothingToMerge)?;
                cell.paras.remove(k)
            }
        };
        self.used.remove(&next.id.0);
        let p = self.at_mut(loc).ok_or(DocError::StaleId(id))?;
        let len = p.text.len();
        p.text.push_str(&next.text);
        p.runs.extend(next.runs);
        normalize(&mut p.runs);
        p.revisions.extend(
            next.revisions
                .into_iter()
                .filter_map(|r| r.kind.range().map(|x| part(&r, x.clone(), x.start + len))),
        );
        for c in self.comments.iter_mut().filter(|c| c.para == next.id) {
            c.para = id;
            c.start += len;
            c.end += len;
        }
        for n in self.notes.iter_mut().filter(|n| n.para == next.id) {
            n.para = id;
            n.at += len;
        }
        Ok(())
    }

    /// The reference agents use for a paragraph, such as `p:3F2A10B7`.
    pub fn reference(&self, id: BlockId) -> Result<String, DocError> {
        self.locate(id)?;
        Ok(format!("p:{id}"))
    }

    /// The reference of a table, such as `t:0000A010`.
    pub fn table_reference(&self, id: BlockId) -> Result<String, DocError> {
        self.table(id)?;
        Ok(format!("t:{id}"))
    }

    /// Sets a paragraph's style (None: the default style); returns the previous one.
    pub fn set_style(
        &mut self,
        id: BlockId,
        style: Option<&str>,
    ) -> Result<Option<String>, DocError> {
        let p = self.para_mut(id)?;
        Ok(std::mem::replace(&mut p.style, style.map(str::to_owned)))
    }

    /// Inserts `text` at byte `at` of a paragraph.
    pub fn insert_text(&mut self, id: BlockId, at: usize, text: &str) -> Result<(), DocError> {
        let format = self.paragraph(id)?.format_at(at);
        self.insert_text_with(id, at, text, format)
    }

    /// Inserts `text` at byte `at` with its own format.
    pub fn insert_text_with(
        &mut self,
        id: BlockId,
        at: usize,
        text: &str,
        format: TextFormat,
    ) -> Result<(), DocError> {
        let p = self.para_mut(id)?;
        if !p.text.is_char_boundary(at) {
            return Err(DocError::NotACharBoundary);
        }
        if text.is_empty() {
            return Ok(());
        }
        p.text.insert_str(at, text);
        let k = split_runs(&mut p.runs, at);
        p.runs.insert(
            k,
            Run {
                len: text.len(),
                format,
            },
        );
        normalize(&mut p.runs);
        let len = text.len();
        p.shift_revisions_for_insert(at, len);
        for c in self.comments.iter_mut().filter(|c| c.para == id) {
            if at < c.start {
                c.start += len;
                c.end += len;
            } else if at < c.end {
                c.end += len;
            }
        }
        for n in self.notes.iter_mut().filter(|n| n.para == id && at < n.at) {
            n.at += len;
        }
        Ok(())
    }

    /// Deletes bytes `start..end` of a paragraph. Tracked changes and comments after it move
    /// back; a footnote whose mark lies inside goes with the text.
    pub fn delete_text(&mut self, id: BlockId, start: usize, end: usize) -> Result<(), DocError> {
        let p = self.para_mut(id)?;
        check_range(&p.text, start, end)?;
        if start == end {
            return Ok(());
        }
        if start == 0 && end == p.text.len() {
            // What the person types next keeps the format of what was there.
            p.format = p.format_at(end);
        }
        p.cut(start, end);
        p.shift_revisions_for_remove(start, end);
        self.after_removed(id, start, end);
        Ok(())
    }

    /// Moves comments and footnotes of `id` after bytes `start..end` were removed.
    fn after_removed(&mut self, id: BlockId, start: usize, end: usize) {
        for c in self.comments.iter_mut().filter(|c| c.para == id) {
            c.start = shift_for_remove(c.start, start, end);
            c.end = shift_for_remove(c.end, start, end);
        }
        self.notes
            .retain(|n| n.para != id || !(start < n.at && n.at < end));
        for n in self.notes.iter_mut().filter(|n| n.para == id) {
            n.at = shift_for_remove(n.at, start, end);
        }
    }

    /// Changes the format of bytes `start..end`; on an empty range of an empty paragraph,
    /// the format text typed there will get.
    pub fn format_text(
        &mut self,
        id: BlockId,
        start: usize,
        end: usize,
        change: impl Fn(&mut TextFormat),
    ) -> Result<(), DocError> {
        let p = self.para_mut(id)?;
        check_range(&p.text, start, end)?;
        if start == end {
            if p.text.is_empty() {
                change(&mut p.format);
            }
            return Ok(());
        }
        let a = split_runs(&mut p.runs, start);
        let b = split_runs(&mut p.runs, end);
        for r in &mut p.runs[a..b] {
            change(&mut r.format);
        }
        normalize(&mut p.runs);
        Ok(())
    }

    /// Sets paragraph properties; returns the previous ones.
    pub fn set_props(&mut self, id: BlockId, props: ParaProps) -> Result<ParaProps, DocError> {
        let p = self.para_mut(id)?;
        Ok(std::mem::replace(&mut p.props, props))
    }

    /// Sets or removes a paragraph's image; returns the previous one.
    pub fn set_image(
        &mut self,
        id: BlockId,
        image: Option<Image>,
    ) -> Result<Option<Image>, DocError> {
        let p = self.para_mut(id)?;
        Ok(std::mem::replace(&mut p.image, image))
    }

    /// Appends text with a format at the end of a paragraph (building one from a file).
    pub fn append_run(
        &mut self,
        id: BlockId,
        text: &str,
        format: TextFormat,
    ) -> Result<(), DocError> {
        let p = self.para_mut(id)?;
        if text.is_empty() {
            if p.text.is_empty() {
                p.format = format;
            }
            return Ok(());
        }
        p.text.push_str(text);
        p.runs.push(Run {
            len: text.len(),
            format,
        });
        normalize(&mut p.runs);
        Ok(())
    }

    /// Records a tracked change on a paragraph.
    /// An insert that touches an insert by the same author and session grows it instead, so
    /// letters typed one by one make one change. In the same way a second change to the
    /// properties, or to the format of the same text, joins the first: rejecting it brings back
    /// what was there before both.
    pub fn add_revision(&mut self, id: BlockId, revision: Revision) -> Result<(), DocError> {
        let p = self.para_mut(id)?;
        if let RevisionKind::Insert { start, end } = revision.kind {
            let joined = p.revisions.iter_mut().find(|r| {
                r.author == revision.author
                    && r.agent_session == revision.agent_session
                    && matches!(r.kind, RevisionKind::Insert { start: s, end: e } if e == start || s == end)
            });
            if let Some(RevisionKind::Insert { start: s, end: e }) = joined.map(|r| &mut r.kind) {
                *s = (*s).min(start);
                *e = (*e).max(end);
                return Ok(());
            }
        }
        let joined = p.revisions.iter().any(|r| {
            r.author == revision.author
                && r.agent_session == revision.agent_session
                && match (&r.kind, &revision.kind) {
                    (RevisionKind::Props { .. }, RevisionKind::Props { .. }) => true,
                    (a @ RevisionKind::Format { .. }, b @ RevisionKind::Format { .. }) => {
                        a.range() == b.range()
                    }
                    _ => false,
                }
        });
        if !joined {
            p.revisions.push(revision);
        }
        Ok(())
    }

    /// Ids of every paragraph, in reading order.
    fn all_ids(&self) -> Vec<BlockId> {
        self.paragraphs().map(|p| p.id).collect()
    }

    /// Undoes the tracked changes `pick` selects (latest first) and drops their marks. Text
    /// others typed, even inside an inserted range, stays. Returns how many were undone.
    pub fn reject_revisions(&mut self, pick: impl Fn(&Revision) -> bool) -> usize {
        let ids = self.all_ids();
        self.reject_revisions_in(&ids, pick)
    }

    /// [`Document::reject_revisions`] for some paragraphs only.
    pub fn reject_revisions_in(
        &mut self,
        ids: &[BlockId],
        pick: impl Fn(&Revision) -> bool,
    ) -> usize {
        let mut n = 0;
        for &id in ids {
            while let Ok(p) = self.para_mut(id) {
                let Some(k) = p.revisions.iter().rposition(&pick) else {
                    break;
                };
                let r = p.revisions.remove(k);
                n += 1;
                match r.kind {
                    RevisionKind::Style { old } => p.style = old,
                    RevisionKind::Props { old } => p.props = old,
                    RevisionKind::Format { start, old, .. } => p.restore_formats(start, old),
                    RevisionKind::Delete { .. } => {}
                    RevisionKind::Created => {
                        // Someone else's text in it keeps the paragraph, as does being the
                        // only block there is.
                        let empty = p.text.is_empty() && p.image.is_none();
                        if empty && self.blocks.len() > 1 {
                            let _ = self.remove(id);
                        }
                    }
                    RevisionKind::Insert { start, end } => {
                        let whole = start <= end
                            && p.text.is_char_boundary(start)
                            && p.text.is_char_boundary(end);
                        if whole && start < end {
                            p.cut(start, end);
                            p.shift_revisions_for_remove(start, end);
                            self.after_removed(id, start, end);
                        }
                    }
                }
            }
        }
        n
    }

    /// Keeps the tracked changes `pick` selects and drops their marks; an accepted deletion
    /// removes its text. Returns how many.
    pub fn accept_revisions(&mut self, pick: impl Fn(&Revision) -> bool) -> usize {
        let ids = self.all_ids();
        self.accept_revisions_in(&ids, pick)
    }

    /// [`Document::accept_revisions`] for some paragraphs only.
    pub fn accept_revisions_in(
        &mut self,
        ids: &[BlockId],
        pick: impl Fn(&Revision) -> bool,
    ) -> usize {
        let mut n = 0;
        for &id in ids {
            while let Ok(p) = self.para_mut(id) {
                let Some(k) = p.revisions.iter().rposition(&pick) else {
                    break;
                };
                let r = p.revisions.remove(k);
                n += 1;
                if let RevisionKind::Delete { start, end } = r.kind {
                    let whole = start < end
                        && p.text.is_char_boundary(start)
                        && p.text.is_char_boundary(end);
                    if whole {
                        p.cut(start, end);
                        p.shift_revisions_for_remove(start, end);
                        self.after_removed(id, start, end);
                    }
                }
            }
        }
        n
    }

    /// Sets a paragraph's character formatting.
    pub fn set_format(&mut self, id: BlockId, format: TextFormat) -> Result<(), DocError> {
        self.para_mut(id)?.format = format;
        Ok(())
    }

    /// The paragraphs in reading order, cells included.
    pub fn paragraphs(&self) -> impl Iterator<Item = &Paragraph> + '_ {
        self.blocks
            .iter()
            .flat_map(|b| -> Box<dyn Iterator<Item = &Paragraph> + '_> {
                match b {
                    Block::Para(p) => Box::new(std::iter::once(p)),
                    Block::Table(t) => Box::new(t.paragraphs()),
                }
            })
    }

    /// Paragraph ids in reading order.
    pub fn block_ids(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.paragraphs().map(|p| p.id)
    }

    // ---- tables

    pub fn table(&self, id: BlockId) -> Result<&Table, DocError> {
        self.blocks
            .iter()
            .find_map(|b| match b {
                Block::Table(t) if t.id == id => Some(t),
                _ => None,
            })
            .ok_or(DocError::NotATable(id))
    }

    fn table_mut(&mut self, id: BlockId) -> Result<&mut Table, DocError> {
        self.blocks
            .iter_mut()
            .find_map(|b| match b {
                Block::Table(t) if t.id == id => Some(t),
                _ => None,
            })
            .ok_or(DocError::NotATable(id))
    }

    fn new_cell(&mut self) -> Cell {
        let id = self.new_id();
        Cell {
            span: 1,
            merged_down: false,
            paras: vec![Paragraph::new(id, "", None)],
        }
    }

    /// Inserts an empty table of `rows` × `cols` after a paragraph (after the table it sits
    /// in, for a cell). A table never ends the document: an empty paragraph follows it.
    pub fn insert_table_after(
        &mut self,
        after: BlockId,
        rows: usize,
        cols: usize,
    ) -> Result<BlockId, DocError> {
        if rows == 0 || cols == 0 || rows > MAX_ROWS || cols > MAX_COLS {
            return Err(DocError::BadTableShape);
        }
        let i = match self.locate(after)? {
            Loc::Body(i) | Loc::Cell(i, ..) => i,
        };
        let id = self.new_id();
        let rows = (0..rows)
            .map(|_| (0..cols).map(|_| self.new_cell()).collect())
            .collect();
        self.blocks.insert(i + 1, Block::Table(Table { id, rows }));
        if i + 2 >= self.blocks.len() {
            let p = self.new_id();
            self.blocks.push(Block::Para(Paragraph::new(p, "", None)));
        }
        Ok(id)
    }

    /// Appends a table read from a file: for each row, each cell, the ids of its paragraphs
    /// (None: no id in the file). Short rows get empty cells; an empty cell gets one
    /// paragraph. Returns the table id and where every given paragraph was placed, in order.
    pub fn push_table_with_ids(
        &mut self,
        cells: &[Vec<Vec<Option<u32>>>],
    ) -> (BlockId, Vec<Placed>) {
        let id = self.new_id();
        let cols = cells
            .iter()
            .map(Vec::len)
            .max()
            .unwrap_or(1)
            .clamp(1, MAX_COLS);
        let mut placed = Vec::new();
        let mut rows = Vec::new();
        for row in cells.iter().take(MAX_ROWS) {
            let mut out = Vec::new();
            for cell in row.iter().take(cols) {
                let mut paras = Vec::new();
                for raw in cell {
                    let p = match raw {
                        Some(raw) => self.place_id(*raw),
                        None => Placed {
                            id: self.new_id(),
                            remapped: false,
                        },
                    };
                    placed.push(p);
                    paras.push(Paragraph::new(p.id, "", None));
                }
                if paras.is_empty() {
                    let p = self.new_id();
                    paras.push(Paragraph::new(p, "", None));
                }
                out.push(Cell::of(paras));
            }
            while out.len() < cols {
                out.push(self.new_cell());
            }
            rows.push(out);
        }
        if rows.is_empty() {
            let cell = self.new_cell();
            rows.push(vec![cell]);
        }
        self.blocks.push(Block::Table(Table { id, rows }));
        (id, placed)
    }

    /// Inserts an empty row before row `at` (at the end when `at` is the row count).
    pub fn insert_row(&mut self, table: BlockId, at: usize) -> Result<(), DocError> {
        let (n, cols) = {
            let t = self.table(table)?;
            (t.rows.len(), t.cols())
        };
        if at > n || n >= MAX_ROWS {
            return Err(DocError::BadTableShape);
        }
        let row: Vec<Cell> = (0..cols).map(|_| self.new_cell()).collect();
        self.table_mut(table)?.rows.insert(at, row);
        Ok(())
    }

    /// Merges cell (`row`, `col`) with the `span - 1` cells on its right, which must be empty:
    /// they stay in the grid, covered. A span of 1 undoes a merge.
    pub fn merge_cells(
        &mut self,
        table: BlockId,
        row: usize,
        col: usize,
        span: u16,
    ) -> Result<(), DocError> {
        let t = self.table_mut(table)?;
        let cols = t.cols();
        let span = usize::from(span.max(1));
        let r = t.rows.get_mut(row).ok_or(DocError::BadTableShape)?;
        if col + span > cols || r[col].span == 0 {
            return Err(DocError::BadTableShape);
        }
        let old = usize::from(r[col].span.max(1));
        for c in &mut r[col + 1..col + old.max(span)] {
            c.span = 1;
        }
        for c in &mut r[col + 1..col + span] {
            c.span = 0;
        }
        r[col].span = span as u16;
        Ok(())
    }

    /// Marks cell (`row`, `col`) as carrying on the merged cell above it, or not.
    pub fn set_merged_down(
        &mut self,
        table: BlockId,
        row: usize,
        col: usize,
        down: bool,
    ) -> Result<(), DocError> {
        let t = self.table_mut(table)?;
        let cell = t
            .rows
            .get_mut(row)
            .and_then(|r| r.get_mut(col))
            .ok_or(DocError::BadTableShape)?;
        cell.merged_down = down && row > 0;
        Ok(())
    }

    /// Takes every merge out of a table (before its columns change).
    fn unmerge(&mut self, table: BlockId) -> Result<(), DocError> {
        let t = self.table_mut(table)?;
        for c in t.rows.iter_mut().flatten() {
            c.span = 1;
            c.merged_down = false;
        }
        Ok(())
    }

    /// Inserts an empty column before column `at` (at the end when `at` is the column count).
    pub fn insert_col(&mut self, table: BlockId, at: usize) -> Result<(), DocError> {
        let (n, cols) = {
            let t = self.table(table)?;
            (t.rows.len(), t.cols())
        };
        if at > cols || cols >= MAX_COLS {
            return Err(DocError::BadTableShape);
        }
        self.unmerge(table)?;
        let new: Vec<Cell> = (0..n).map(|_| self.new_cell()).collect();
        let t = self.table_mut(table)?;
        for (row, cell) in t.rows.iter_mut().zip(new) {
            row.insert(at, cell);
        }
        Ok(())
    }

    /// Deletes row `at`; deleting the only row deletes the table.
    pub fn delete_row(&mut self, table: BlockId, at: usize) -> Result<(), DocError> {
        let t = self.table_mut(table)?;
        if at >= t.rows.len() {
            return Err(DocError::BadTableShape);
        }
        if t.rows.len() == 1 {
            return self.delete_table(table);
        }
        let row = t.rows.remove(at);
        for p in row.iter().flat_map(|c| c.paras.iter()) {
            let id = p.id;
            self.forget(id);
        }
        Ok(())
    }

    /// Deletes column `at`; deleting the only column deletes the table.
    pub fn delete_col(&mut self, table: BlockId, at: usize) -> Result<(), DocError> {
        let t = self.table_mut(table)?;
        if at >= t.cols() {
            return Err(DocError::BadTableShape);
        }
        if t.cols() == 1 {
            return self.delete_table(table);
        }
        self.unmerge(table)?;
        let t = self.table_mut(table)?;
        let mut gone = Vec::new();
        for row in &mut t.rows {
            let cell = row.remove(at);
            gone.extend(cell.paras.iter().map(|p| p.id));
        }
        for id in gone {
            self.forget(id);
        }
        Ok(())
    }

    /// Deletes a table and everything in it.
    pub fn delete_table(&mut self, table: BlockId) -> Result<(), DocError> {
        let i = self
            .blocks
            .iter()
            .position(|b| matches!(b, Block::Table(t) if t.id == table))
            .ok_or(DocError::NotATable(table))?;
        if let Block::Table(t) = self.blocks.remove(i) {
            for id in t.paragraphs().map(|p| p.id).collect::<Vec<_>>() {
                self.forget(id);
            }
        }
        self.used.remove(&table.0);
        if self.blocks.is_empty() {
            self.push_paragraph("", None);
        }
        Ok(())
    }

    // ---- settings

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Replaces the settings; returns the previous ones.
    pub fn set_settings(&mut self, settings: Settings) -> Settings {
        std::mem::replace(&mut self.settings, settings)
    }

    // ---- comments and footnotes

    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Comments on bytes `start..end` of a paragraph. Returns its id.
    pub fn add_comment(
        &mut self,
        para: BlockId,
        start: usize,
        end: usize,
        author: &str,
        text: &str,
    ) -> Result<u32, DocError> {
        check_range(self.paragraph(para)?.text(), start, end)?;
        let id = self.next_anchor;
        self.next_anchor += 1;
        self.comments.push(Comment {
            id,
            para,
            start,
            end,
            author: author.to_owned(),
            text: text.to_owned(),
        });
        Ok(id)
    }

    pub fn remove_comment(&mut self, id: u32) -> Result<Comment, DocError> {
        let k = self
            .comments
            .iter()
            .position(|c| c.id == id)
            .ok_or(DocError::NoSuchComment(id))?;
        Ok(self.comments.remove(k))
    }

    pub fn notes(&self) -> &[Footnote] {
        &self.notes
    }

    /// Footnotes in reading order: the first is note 1.
    pub fn notes_in_order(&self) -> Vec<&Footnote> {
        let order = self.all_ids();
        let mut v: Vec<&Footnote> = self.notes.iter().collect();
        v.sort_by_key(|n| (order.iter().position(|id| *id == n.para), n.at, n.id));
        v
    }

    /// Adds a footnote whose mark sits at byte `at` of a paragraph. Returns its id.
    pub fn add_note(&mut self, para: BlockId, at: usize, text: &str) -> Result<u32, DocError> {
        let p = self.paragraph(para)?;
        if !p.text().is_char_boundary(at) {
            return Err(DocError::NotACharBoundary);
        }
        let id = self.next_anchor;
        self.next_anchor += 1;
        self.notes.push(Footnote {
            id,
            para,
            at,
            text: text.to_owned(),
        });
        Ok(id)
    }

    pub fn remove_note(&mut self, id: u32) -> Result<Footnote, DocError> {
        let k = self
            .notes
            .iter()
            .position(|n| n.id == id)
            .ok_or(DocError::NoSuchNote(id))?;
        Ok(self.notes.remove(k))
    }

    pub fn set_note_text(&mut self, id: u32, text: &str) -> Result<String, DocError> {
        let n = self
            .notes
            .iter_mut()
            .find(|n| n.id == id)
            .ok_or(DocError::NoSuchNote(id))?;
        Ok(std::mem::replace(&mut n.text, text.to_owned()))
    }

    /// A fresh id: random (so ids from two copies of a document rarely clash when merged)
    /// and never one in use.
    fn new_id(&mut self) -> BlockId {
        loop {
            // xorshift64*
            self.rng ^= self.rng >> 12;
            self.rng ^= self.rng << 25;
            self.rng ^= self.rng >> 27;
            let n = (self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as u32;
            if n != 0 && n < ID_LIMIT && self.used.insert(n) {
                return BlockId(n);
            }
        }
    }
}

/// The place right after `loc`, in the same container.
fn after_of(loc: Loc) -> Loc {
    match loc {
        Loc::Body(i) => Loc::Body(i + 1),
        Loc::Cell(i, r, c, k) => Loc::Cell(i, r, c, k + 1),
    }
}

/// The part of a tracked change that covers bytes `keep` of the text, moved to start at `at`.
fn part(r: &Revision, keep: Range<usize>, at: usize) -> Revision {
    let mut r = r.clone();
    if let RevisionKind::Format { start, old, .. } = &mut r.kind {
        let a = split_runs(old, keep.start.saturating_sub(*start));
        let b = split_runs(old, keep.end.saturating_sub(*start));
        *old = old.get(a..b).map(<[Run]>::to_vec).unwrap_or_default();
    }
    if let Some((s, e)) = r.kind.range_mut() {
        *s = at;
        *e = at + keep.len();
    }
    r
}

/// A tracked insert or deletion after `len` bytes were inserted at `at`. Text typed inside it
/// splits it, so the typed text never belongs to someone else's change.
fn shift_for_insert(r: Revision, at: usize, len: usize) -> Vec<Revision> {
    let Some(x) = r.kind.range() else {
        return vec![r];
    };
    if at <= x.start {
        vec![part(&r, x.clone(), x.start + len)]
    } else if at >= x.end {
        vec![r]
    } else {
        vec![
            part(&r, x.start..at, x.start),
            part(&r, at..x.end, at + len),
        ]
    }
}

/// A byte position after `start..end` was removed.
fn shift_for_remove(pos: usize, start: usize, end: usize) -> usize {
    if pos <= start {
        pos
    } else if pos >= end {
        pos - (end - start)
    } else {
        start
    }
}

/// One default-format run for `text`, none when it is empty.
fn initial_runs(text: &str) -> Vec<Run> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![Run {
            len: text.len(),
            format: TextFormat::default(),
        }]
    }
}

/// Makes a run boundary at byte `at` and returns the index of the run that starts there
/// (the number of runs when `at` is the end).
fn split_runs(runs: &mut Vec<Run>, at: usize) -> usize {
    let mut pos = 0;
    for k in 0..runs.len() {
        if pos == at {
            return k;
        }
        let end = pos + runs[k].len;
        if at < end {
            let mut tail = runs[k].clone();
            tail.len = end - at;
            runs[k].len = at - pos;
            runs.insert(k + 1, tail);
            return k + 1;
        }
        pos = end;
    }
    runs.len()
}

/// Drops empty runs and joins neighbours with the same format.
fn normalize(runs: &mut Vec<Run>) {
    runs.retain(|r| r.len > 0);
    let mut k = 1;
    while k < runs.len() {
        if runs[k - 1].format == runs[k].format {
            let r = runs.remove(k);
            runs[k - 1].len += r.len;
        } else {
            k += 1;
        }
    }
}

fn check_range(text: &str, start: usize, end: usize) -> Result<(), DocError> {
    if start <= end && text.is_char_boundary(start) && text.is_char_boundary(end) {
        Ok(())
    } else {
        Err(DocError::NotACharBoundary)
    }
}
