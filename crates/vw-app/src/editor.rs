//! Caret, selection, and the engine commands each key or button sends. No UI here: the page
//! view turns keys and clicks into these calls, and these turn them into engine commands, so
//! every edit goes through [`Session`] like an agent's would.

use std::ops::Range;

use serde_json::{Map, Value, json};
use vs_text_vi::Marks;
use vw_doc::Base;
use vw_doc::{Align, BlockId, Document, ListKind, Paragraph, RevisionKind, TextFormat, VertAlign};
use vw_docx::{BUILTIN_STYLES, BuiltinStyle, DEFAULT_FONT, DEFAULT_SIZE_PT};
use vw_engine::{Call, CmdError, FormatPatch, Origin, Session, TOC_TITLE_STYLE, encode_base64};

/// Sizes the size box offers and the grow and shrink buttons step through, in points.
pub const FONT_SIZES: [f32; 17] = [
    8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 28.0, 32.0, 36.0, 48.0,
    72.0,
];

const USER: Origin = Origin::User;

/// A caret position: a paragraph and a byte offset in its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pos {
    pub para: BlockId,
    pub offset: usize,
}

/// A selection: where it started and where the caret is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub anchor: Pos,
    pub head: Pos,
}

impl Selection {
    pub fn caret(p: Pos) -> Self {
        Selection { anchor: p, head: p }
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    /// Start and end in reading order.
    pub fn ordered(&self, doc: &Document) -> (Pos, Pos) {
        let key = |p: Pos| (doc.index_of(p.para).unwrap_or(usize::MAX), p.offset);
        if key(self.anchor) <= key(self.head) {
            (self.anchor, self.head)
        } else {
            (self.head, self.anchor)
        }
    }
}

/// A caret move that needs no layout. Line moves (up, down, row start and end) belong to the
/// page view, which knows where lines wrap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Left,
    Right,
    WordLeft,
    WordRight,
    ParaStart,
    ParaEnd,
    DocStart,
    DocEnd,
}

/// Character format with the paragraph style filled in: what the toolbar shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Effective {
    pub font: String,
    pub size_pt: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub vert: VertAlign,
    pub color: Option<[u8; 3]>,
    pub highlight: Option<[u8; 3]>,
}

/// The built-in style a paragraph style id names; `None` is the body style.
pub fn style_of(id: Option<&str>) -> Option<&'static BuiltinStyle> {
    let id = id.unwrap_or("Normal");
    BUILTIN_STYLES.iter().find(|s| s.id == id)
}

/// Size, bold and italic of the styles the app adds for references: the table of contents,
/// captions and footnotes, as the file writer defines them.
pub fn reference_style(id: Option<&str>) -> Option<(f32, bool, bool)> {
    match id? {
        "TOCHeading" => Some((14.0, true, false)),
        "TOC1" | "TOC2" | "TOC3" => Some((DEFAULT_SIZE_PT, false, false)),
        "Caption" => Some((12.0, false, true)),
        "FootnoteText" => Some((10.0, false, false)),
        _ => None,
    }
}

/// A run's format with what the paragraph style gives for anything it leaves unset.
pub fn effective_format(style: Option<&str>, f: &TextFormat) -> Effective {
    effective_format_in(&Base::default(), style, f)
}

/// [`effective_format`] in a document whose body text has the font and size of `base`.
pub fn effective_format_in(base: &Base, style: Option<&str>, f: &TextFormat) -> Effective {
    let st = style_of(style);
    let reference = reference_style(style);
    let body = base.size_pt.unwrap_or(DEFAULT_SIZE_PT);
    Effective {
        font: f
            .font
            .clone()
            .or_else(|| base.font.clone())
            .unwrap_or_else(|| DEFAULT_FONT.to_owned()),
        size_pt: f.size_pt.unwrap_or(match (st, reference) {
            (Some(s), _) if s.id == "Normal" => body,
            (Some(s), _) => s.size_pt,
            (None, Some((size, _, _))) => size,
            (None, None) => body,
        }),
        bold: f
            .bold
            .unwrap_or_else(|| st.map_or(reference.is_some_and(|r| r.1), |s| s.bold)),
        italic: f
            .italic
            .unwrap_or_else(|| st.map_or(reference.is_some_and(|r| r.2), |s| s.italic)),
        underline: f.underline.unwrap_or(false),
        strike: f.strike.unwrap_or(false),
        vert: f.vert.unwrap_or_default(),
        // The title and headings take the colour of the document's colour set.
        color: f
            .color
            .or_else(|| st.filter(|s| s.id != "Normal").and(base.heading_color)),
        highlight: f.highlight,
    }
}

/// Every key of a format as an engine format patch, unset keys as `null`.
pub fn format_patch(f: &TextFormat) -> Map<String, Value> {
    let vert = f.vert.map(|v| match v {
        VertAlign::Baseline => "baseline",
        VertAlign::Super => "super",
        VertAlign::Sub => "sub",
    });
    let mut m = Map::new();
    m.insert("bold".into(), json!(f.bold));
    m.insert("italic".into(), json!(f.italic));
    m.insert("underline".into(), json!(f.underline));
    m.insert("strike".into(), json!(f.strike));
    m.insert("size".into(), json!(f.size_pt));
    m.insert("font".into(), json!(f.font));
    m.insert("color".into(), json!(f.color.map(hex)));
    m.insert("highlight".into(), json!(f.highlight.map(hex)));
    m.insert("vert".into(), json!(vert));
    m
}

/// `#RRGGBB` for a colour.
pub fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// How a stretch of text shows because of a tracked change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Added,
    Removed,
    /// Only its format changed: the text itself is nobody's addition.
    Restyled,
}

/// The tracked change to show on bytes `range` of a paragraph, and who made it.
pub fn mark_at<'a>(p: &'a Paragraph, range: &Range<usize>) -> Option<(Mark, &'a str)> {
    let on = p.revisions().iter().filter_map(|r| {
        let covered = r.kind.range()?;
        let mark = match r.kind {
            RevisionKind::Delete { .. } => Mark::Removed,
            RevisionKind::Insert { .. } => Mark::Added,
            _ => Mark::Restyled,
        };
        (covered.start <= range.start && range.end <= covered.end)
            .then_some((mark, r.author.as_str()))
    });
    // What was added and then deleted is on its way out; a format matters least.
    on.min_by_key(|(mark, _)| match mark {
        Mark::Removed => 0,
        Mark::Added => 1,
        Mark::Restyled => 2,
    })
}

/// The stretches of a paragraph written by AI, each with the name of the model or agent
/// (WRD-F12.1, AI-F08).
pub fn ai_spans(p: &Paragraph) -> Vec<(Range<usize>, String)> {
    let mut out: Vec<(Range<usize>, String)> = Vec::new();
    for (range, format) in p.spans() {
        let Some(name) = &format.ai else {
            continue;
        };
        match out.last_mut() {
            Some((last, by)) if last.end == range.start && by == name => last.end = range.end,
            _ => out.push((range, name.clone())),
        }
    }
    out
}

/// Words in the document: runs of characters between spaces.
pub fn word_count(doc: &Document) -> usize {
    doc.paragraphs()
        .map(|p| p.text().split_whitespace().count())
        .sum()
}

/// A new document with one empty paragraph and ids seeded from the clock.
pub fn blank_document() -> Document {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    let mut doc = Document::with_seed(seed);
    doc.push_paragraph("", None);
    doc
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || ('\u{0300}'..='\u{036F}').contains(&c)
}

fn prev_boundary(text: &str, off: usize) -> usize {
    text.get(..off)
        .and_then(|t| t.char_indices().next_back())
        .map_or(0, |(i, _)| i)
}

fn next_boundary(text: &str, off: usize) -> usize {
    text.get(off..)
        .and_then(|t| t.chars().next())
        .map_or(off, |c| off + c.len_utf8())
}

fn word_left(text: &str, mut off: usize) -> usize {
    let before = |o: usize| text.get(..o).and_then(|t| t.chars().next_back());
    while before(off).is_some_and(|c| !is_word(c)) {
        off = prev_boundary(text, off);
    }
    while before(off).is_some_and(is_word) {
        off = prev_boundary(text, off);
    }
    off
}

fn word_right(text: &str, mut off: usize) -> usize {
    let after = |o: usize| text.get(o..).and_then(|t| t.chars().next());
    while after(off).is_some_and(is_word) {
        off = next_boundary(text, off);
    }
    while after(off).is_some_and(|c| !is_word(c)) {
        off = next_boundary(text, off);
    }
    off
}

fn floor_boundary(text: &str, off: usize) -> usize {
    let mut off = off.min(text.len());
    while !text.is_char_boundary(off) {
        off -= 1;
    }
    off
}

fn reference(doc: &Document, id: BlockId) -> Result<String, CmdError> {
    Ok(doc.reference(id)?)
}

fn para(doc: &Document, id: BlockId) -> Result<&Paragraph, CmdError> {
    Ok(doc.paragraph(id)?)
}

/// The id of the paragraph a `para.split` created, from its result.
fn created(result: &Value) -> Result<BlockId, CmdError> {
    let r = result["changes"][0]["target"].as_str().unwrap_or_default();
    Ok(BlockId::parse_reference(r)?)
}

fn batch(s: &mut Session, calls: Vec<Call>) -> Result<(), CmdError> {
    if calls.is_empty() {
        return Ok(());
    }
    s.run_batch(&calls, &USER, false)
        .map(|_| ())
        .map_err(|e| e.error)
}

fn call(command: &str, params: Value) -> Call {
    Call {
        command: command.to_owned(),
        params,
    }
}

/// An id that exists nowhere, for an editor over an empty document: every edit then fails
/// cleanly with a stale-id error instead of panicking.
fn placeholder_id() -> BlockId {
    Document::with_seed(1).push_paragraph("", None)
}

/// The caret and selection over one document, and what edits do to them.
#[derive(Debug, Clone)]
pub struct Editor {
    pub sel: Selection,
    /// Format for the next typed text, set by a format button with nothing selected.
    pending: Map<String, Value>,
    /// The kind of the last edit burst (typing, erasing) and where it left the caret, so the
    /// next key joins the same undo step only when it continues it.
    burst: Option<(&'static str, Pos)>,
    seq: u64,
}

impl Editor {
    pub fn new(doc: &Document) -> Self {
        let para = doc.block_ids().next().unwrap_or_else(placeholder_id);
        Editor {
            sel: Selection::caret(Pos { para, offset: 0 }),
            pending: Map::new(),
            burst: None,
            seq: 0,
        }
    }

    /// Where a move takes the caret from `pos`.
    pub fn step(doc: &Document, pos: Pos, m: Move) -> Pos {
        let Ok(p) = doc.paragraph(pos.para) else {
            return pos;
        };
        let text = p.text();
        let index = doc.index_of(pos.para).unwrap_or(0);
        let neighbour = |i: Option<usize>| i.and_then(|i| doc.paragraphs().nth(i));
        match m {
            Move::Left | Move::WordLeft if pos.offset == 0 => neighbour(index.checked_sub(1))
                .map_or(pos, |q| Pos {
                    para: q.id(),
                    offset: q.text().len(),
                }),
            Move::Right | Move::WordRight if pos.offset >= text.len() => {
                neighbour(index.checked_add(1)).map_or(pos, |q| Pos {
                    para: q.id(),
                    offset: 0,
                })
            }
            Move::Left => Pos {
                offset: prev_boundary(text, pos.offset),
                ..pos
            },
            Move::Right => Pos {
                offset: next_boundary(text, pos.offset),
                ..pos
            },
            Move::WordLeft => Pos {
                offset: word_left(text, pos.offset),
                ..pos
            },
            Move::WordRight => Pos {
                offset: word_right(text, pos.offset),
                ..pos
            },
            Move::ParaStart => Pos { offset: 0, ..pos },
            Move::ParaEnd => Pos {
                offset: text.len(),
                ..pos
            },
            Move::DocStart => doc.paragraphs().next().map_or(pos, |q| Pos {
                para: q.id(),
                offset: 0,
            }),
            Move::DocEnd => doc.paragraphs().last().map_or(pos, |q| Pos {
                para: q.id(),
                offset: q.text().len(),
            }),
        }
    }

    fn clamp(doc: &Document, pos: Pos) -> Pos {
        match doc.paragraph(pos.para) {
            Ok(p) => Pos {
                offset: floor_boundary(p.text(), pos.offset),
                ..pos
            },
            Err(_) => doc.paragraphs().next().map_or(pos, |q| Pos {
                para: q.id(),
                offset: 0,
            }),
        }
    }

    /// Pulls the selection back inside the document after it changed under it (undo, open).
    pub fn fix(&mut self, doc: &Document) {
        self.sel.anchor = Self::clamp(doc, self.sel.anchor);
        self.sel.head = Self::clamp(doc, self.sel.head);
    }

    /// Moves the caret; with `extend`, the selection grows from its anchor.
    pub fn move_to(&mut self, doc: &Document, pos: Pos, extend: bool) {
        let pos = Self::clamp(doc, pos);
        self.sel.head = pos;
        if !extend {
            self.sel.anchor = pos;
        }
        self.pending.clear();
    }

    pub fn select_all(&mut self, doc: &Document) {
        let first = Self::step(doc, self.sel.head, Move::DocStart);
        let last = Self::step(doc, self.sel.head, Move::DocEnd);
        self.sel = Selection {
            anchor: first,
            head: last,
        };
        self.pending.clear();
    }

    /// Selects the word around the caret (double-click).
    pub fn select_word(&mut self, doc: &Document) {
        let head = Self::clamp(doc, self.sel.head);
        let Ok(p) = doc.paragraph(head.para) else {
            return;
        };
        let text = p.text();
        let mut a = head.offset;
        while text
            .get(..a)
            .and_then(|t| t.chars().next_back())
            .is_some_and(is_word)
        {
            a = prev_boundary(text, a);
        }
        let mut b = head.offset;
        while text
            .get(b..)
            .and_then(|t| t.chars().next())
            .is_some_and(is_word)
        {
            b = next_boundary(text, b);
        }
        self.sel = Selection {
            anchor: Pos { offset: a, ..head },
            head: Pos { offset: b, ..head },
        };
        self.pending.clear();
    }

    /// Selects the paragraph the caret is in (triple-click).
    pub fn select_paragraph(&mut self, doc: &Document) {
        let head = Self::clamp(doc, self.sel.head);
        self.sel = Selection {
            anchor: Self::step(doc, head, Move::ParaStart),
            head: Self::step(doc, head, Move::ParaEnd),
        };
        self.pending.clear();
    }

    /// Paragraphs the selection touches, in order, each with the byte range selected in it.
    pub fn spans(&self, doc: &Document) -> Vec<(BlockId, Range<usize>)> {
        let (start, end) = self.sel.ordered(doc);
        let (Ok(i0), Ok(i1)) = (doc.index_of(start.para), doc.index_of(end.para)) else {
            return Vec::new();
        };
        doc.paragraphs()
            .enumerate()
            .skip(i0)
            .take(i1.saturating_sub(i0) + 1)
            .map(|(i, p)| {
                let a = if i == i0 { start.offset } else { 0 };
                let b = if i == i1 { end.offset } else { p.text().len() };
                (p.id(), a..b.max(a))
            })
            .collect()
    }

    pub fn selected_text(&self, doc: &Document) -> String {
        self.spans(doc)
            .iter()
            .filter_map(|(id, r)| doc.paragraph(*id).ok()?.text().get(r.clone()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn new_group(&mut self) -> String {
        self.seq += 1;
        self.burst = None;
        format!("act-{}", self.seq)
    }

    /// The undo group for one more key of a burst: the same as the last key's when the caret is
    /// where that key left it.
    fn burst_group(&mut self, kind: &'static str) -> String {
        if self.burst != Some((kind, self.sel.head)) {
            self.seq += 1;
        }
        format!("{kind}-{}", self.seq)
    }

    fn run(s: &mut Session, command: &str, params: Value, group: &str) -> Result<Value, CmdError> {
        s.run_grouped(command, &params, &USER, group)
    }

    /// Deletes the selection as part of `group`; the caret ends where it started.
    fn delete_selection_in(&mut self, s: &mut Session, group: &str) -> Result<(), CmdError> {
        if self.sel.is_empty() {
            return Ok(());
        }
        let (start, end) = self.sel.ordered(s.doc());
        let spans = self.spans(s.doc());
        let first = start.para;
        let one_place = spans.iter().all(|(id, _)| s.doc().same_place(*id, first));
        if s.tracking() || !one_place {
            // Tracked deletions keep paragraphs; table cells keep their place.
            for (id, r) in spans.iter().rev().filter(|(_, r)| !r.is_empty()) {
                let target = reference(s.doc(), *id)?;
                Self::run(
                    s,
                    "text.delete",
                    json!({"target": target, "start": r.start, "end": r.end}),
                    group,
                )?;
            }
            self.sel = Selection::caret(start);
            return Ok(());
        }
        for (id, r) in [spans.first(), spans.last().filter(|_| spans.len() > 1)]
            .into_iter()
            .flatten()
        {
            if !r.is_empty() {
                let target = reference(s.doc(), *id)?;
                Self::run(
                    s,
                    "text.delete",
                    json!({"target": target, "start": r.start, "end": r.end}),
                    group,
                )?;
            }
        }
        if start.para != end.para {
            for (id, _) in spans.iter().skip(1).take(spans.len().saturating_sub(2)) {
                let target = reference(s.doc(), *id)?;
                Self::run(s, "para.delete", json!({"target": target}), group)?;
            }
            let target = reference(s.doc(), first)?;
            Self::run(s, "para.merge_next", json!({"target": target}), group)?;
        }
        self.sel = Selection::caret(start);
        Ok(())
    }

    fn insert_in(&mut self, s: &mut Session, text: &str, group: &str) -> Result<(), CmdError> {
        if text.is_empty() {
            return Ok(());
        }
        let head = self.sel.head;
        let mut params = json!({
            "target": reference(s.doc(), head.para)?,
            "at": head.offset,
            "text": text,
        });
        if !self.pending.is_empty() {
            params["format"] = Value::Object(std::mem::take(&mut self.pending));
        }
        Self::run(s, "text.insert", params, group)?;
        self.sel = Selection::caret(Pos {
            offset: head.offset + text.len(),
            ..head
        });
        Ok(())
    }

    fn split_in(&mut self, s: &mut Session, group: &str) -> Result<(), CmdError> {
        let head = self.sel.head;
        let target = reference(s.doc(), head.para)?;
        let done = Self::run(
            s,
            "para.split",
            json!({"target": target, "at": head.offset}),
            group,
        )?;
        self.sel = Selection::caret(Pos {
            para: created(&done)?,
            offset: 0,
        });
        Ok(())
    }

    /// Types or pastes text at the caret, replacing the selection. Line breaks start new
    /// paragraphs. Letters typed one after another make one undo step; anything else is one
    /// step of its own.
    pub fn type_text(&mut self, s: &mut Session, text: &str) -> Result<(), CmdError> {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        if text.is_empty() {
            return Ok(());
        }
        self.fix(s.doc());
        let simple = self.sel.is_empty() && !text.contains('\n');
        let group = if simple {
            self.burst_group("typing")
        } else {
            self.new_group()
        };
        self.delete_selection_in(s, &group)?;
        let mut lines = text.split('\n');
        self.insert_in(s, lines.next().unwrap_or_default(), &group)?;
        for line in lines {
            self.split_in(s, &group)?;
            self.insert_in(s, line, &group)?;
        }
        self.burst = simple.then_some(("typing", self.sel.head));
        Ok(())
    }

    /// Deletes the selection (Cut, or Delete with a selection). One undo step.
    pub fn delete_selection(&mut self, s: &mut Session) -> Result<(), CmdError> {
        self.fix(s.doc());
        let group = self.new_group();
        self.delete_selection_in(s, &group)
    }

    /// Backspace: the selection, else the character (or word) before the caret, else joins
    /// this paragraph to the one before. At the start of a list item it ends the list first.
    pub fn backspace(&mut self, s: &mut Session, word: bool) -> Result<(), CmdError> {
        self.fix(s.doc());
        if !self.sel.is_empty() {
            return self.delete_selection(s);
        }
        let head = self.sel.head;
        let p = para(s.doc(), head.para)?;
        if head.offset > 0 {
            let start = if word {
                word_left(p.text(), head.offset)
            } else {
                prev_boundary(p.text(), head.offset)
            };
            let group = self.burst_group("erase");
            let target = reference(s.doc(), head.para)?;
            Self::run(
                s,
                "text.delete",
                json!({"target": target, "start": start, "end": head.offset}),
                &group,
            )?;
            self.sel = Selection::caret(Pos {
                offset: start,
                ..head
            });
            self.burst = Some(("erase", self.sel.head));
            return Ok(());
        }
        if p.props().list.is_some() {
            let target = reference(s.doc(), head.para)?;
            s.run(
                "para.set_props",
                &json!({"target": target, "list": null}),
                &USER,
            )?;
            self.burst = None;
            return Ok(());
        }
        let prev = Self::step(s.doc(), head, Move::Left);
        if prev == head {
            return Ok(());
        }
        if is_bare_image(s.doc(), head.para) {
            self.remove_paragraph(s, head.para)?;
            self.sel = Selection::caret(prev);
            return Ok(());
        }
        if is_bare_image(s.doc(), prev.para) {
            return self.remove_paragraph(s, prev.para);
        }
        if !s.doc().same_place(prev.para, head.para) {
            self.sel = Selection::caret(prev);
            return Ok(());
        }
        let group = self.new_group();
        let target = reference(s.doc(), prev.para)?;
        Self::run(s, "para.merge_next", json!({"target": target}), &group)?;
        self.sel = Selection::caret(prev);
        Ok(())
    }

    /// Delete: the selection, else the character (or word) after the caret, else pulls the next
    /// paragraph up.
    pub fn delete(&mut self, s: &mut Session, word: bool) -> Result<(), CmdError> {
        self.fix(s.doc());
        if !self.sel.is_empty() {
            return self.delete_selection(s);
        }
        let head = self.sel.head;
        let p = para(s.doc(), head.para)?;
        let target = reference(s.doc(), head.para)?;
        if head.offset < p.text().len() {
            let end = if word {
                word_right(p.text(), head.offset)
            } else {
                next_boundary(p.text(), head.offset)
            };
            let group = self.burst_group("erase");
            let before = p.text().len();
            Self::run(
                s,
                "text.delete",
                json!({"target": target, "start": head.offset, "end": end}),
                &group,
            )?;
            if para(s.doc(), head.para)?.text().len() == before {
                // Tracked: the text stays, marked; the caret moves past it.
                self.sel = Selection::caret(Pos {
                    offset: end,
                    ..head
                });
            }
            self.burst = Some(("erase", self.sel.head));
            return Ok(());
        }
        let next = Self::step(s.doc(), head, Move::Right);
        if next == head {
            return Ok(());
        }
        if is_bare_image(s.doc(), head.para) {
            self.remove_paragraph(s, head.para)?;
            self.sel = Selection::caret(next);
            return Ok(());
        }
        if is_bare_image(s.doc(), next.para) {
            return self.remove_paragraph(s, next.para);
        }
        if !s.doc().same_place(next.para, head.para) {
            return Ok(());
        }
        let group = self.new_group();
        Self::run(s, "para.merge_next", json!({"target": target}), &group)?;
        Ok(())
    }

    /// Enter: splits the paragraph at the caret. On an empty list item it ends the list; at
    /// the end of a heading the new paragraph is body text.
    pub fn enter(&mut self, s: &mut Session) -> Result<(), CmdError> {
        self.fix(s.doc());
        let group = self.new_group();
        self.delete_selection_in(s, &group)?;
        let head = self.sel.head;
        let p = para(s.doc(), head.para)?;
        if p.text().is_empty() && p.props().list.is_some() {
            let target = reference(s.doc(), head.para)?;
            Self::run(
                s,
                "para.set_props",
                json!({"target": target, "list": null}),
                &group,
            )?;
            return Ok(());
        }
        let heading_end =
            head.offset == p.text().len() && p.style().is_some_and(|st| st != "Normal");
        let pending = std::mem::take(&mut self.pending);
        self.split_in(s, &group)?;
        self.pending = pending;
        if heading_end {
            let target = reference(s.doc(), self.sel.head.para)?;
            Self::run(
                s,
                "para.set_style",
                json!({"target": target, "style": null}),
                &group,
            )?;
        }
        Ok(())
    }

    /// The format of the first selected character, or of text typed at the caret.
    pub fn current_format(&self, doc: &Document) -> TextFormat {
        let (start, _) = self.sel.ordered(doc);
        let Ok(p) = doc.paragraph(start.para) else {
            return TextFormat::default();
        };
        let mut f = if self.sel.is_empty() {
            p.format_at(start.offset)
        } else {
            p.format_at(next_boundary(p.text(), start.offset))
        };
        if !self.pending.is_empty()
            && let Ok(patch) = FormatPatch::parse(&Value::Object(self.pending.clone()))
        {
            patch.apply(&mut f);
        }
        f
    }

    /// [`Editor::current_format`] with the paragraph style filled in.
    pub fn effective(&self, doc: &Document) -> Effective {
        let (start, _) = self.sel.ordered(doc);
        let style = doc
            .paragraph(start.para)
            .ok()
            .and_then(|p| p.style().map(str::to_owned));
        effective_format_in(
            &doc.settings().base,
            style.as_deref(),
            &self.current_format(doc),
        )
    }

    /// Applies a format patch to the selection as one undo step; with nothing selected, keeps
    /// it for the next typed text.
    pub fn format(&mut self, s: &mut Session, patch: Map<String, Value>) -> Result<(), CmdError> {
        self.format_with(s, patch, false)
    }

    fn format_with(
        &mut self,
        s: &mut Session,
        patch: Map<String, Value>,
        clear: bool,
    ) -> Result<(), CmdError> {
        self.fix(s.doc());
        self.burst = None;
        if self.sel.is_empty() {
            if clear {
                self.pending = format_patch(&TextFormat::default());
            }
            self.pending.extend(patch);
            return Ok(());
        }
        let mut calls = Vec::new();
        for (id, r) in self.spans(s.doc()) {
            let empty_para = para(s.doc(), id)?.text().is_empty();
            if r.is_empty() && !empty_para {
                continue;
            }
            calls.push(call(
                "text.format",
                json!({
                    "target": reference(s.doc(), id)?,
                    "start": r.start,
                    "end": r.end,
                    "format": Value::Object(patch.clone()),
                    "clear": clear,
                }),
            ));
        }
        batch(s, calls)
    }

    /// Turns bold, italic, underline or strike on or off, by what the selection shows now.
    pub fn toggle(&mut self, s: &mut Session, key: &str) -> Result<(), CmdError> {
        let e = self.effective(s.doc());
        let on = match key {
            "bold" => e.bold,
            "italic" => e.italic,
            "underline" => e.underline,
            "strike" => e.strike,
            other => {
                return Err(CmdError::InvalidParams(format!(
                    "Không có kiểu chữ '{other}'."
                )));
            }
        };
        let mut patch = Map::new();
        patch.insert(key.to_owned(), json!(!on));
        self.format(s, patch)
    }

    /// Superscript or subscript, or back to the baseline when it is on already.
    pub fn toggle_vert(&mut self, s: &mut Session, v: VertAlign) -> Result<(), CmdError> {
        let now = self.effective(s.doc()).vert;
        let name = match (now == v, v) {
            (true, _) | (false, VertAlign::Baseline) => "baseline",
            (false, VertAlign::Super) => "super",
            (false, VertAlign::Sub) => "sub",
        };
        self.format(s, one("vert", json!(name)))
    }

    pub fn set_font(&mut self, s: &mut Session, font: &str) -> Result<(), CmdError> {
        self.format(s, one("font", json!(font)))
    }

    pub fn set_size(&mut self, s: &mut Session, size: f32) -> Result<(), CmdError> {
        self.format(s, one("size", json!(size.clamp(1.0, 1638.0))))
    }

    /// Text colour; `None` is automatic.
    pub fn set_color(&mut self, s: &mut Session, c: Option<[u8; 3]>) -> Result<(), CmdError> {
        self.format(s, one("color", json!(c.map(hex))))
    }

    pub fn set_highlight(&mut self, s: &mut Session, c: Option<[u8; 3]>) -> Result<(), CmdError> {
        self.format(s, one("highlight", json!(c.map(hex))))
    }

    /// Grow or shrink the font to the next size in [`FONT_SIZES`].
    pub fn grow_font(&mut self, s: &mut Session, up: bool) -> Result<(), CmdError> {
        let now = self.effective(s.doc()).size_pt;
        let next = if up {
            FONT_SIZES
                .iter()
                .copied()
                .find(|&z| z > now)
                .unwrap_or(now + 10.0)
        } else {
            FONT_SIZES
                .iter()
                .rev()
                .copied()
                .find(|&z| z < now)
                .unwrap_or((now - 1.0).max(1.0))
        };
        self.set_size(s, next)
    }

    /// Removes character formatting, back to what the paragraph style says.
    pub fn clear_format(&mut self, s: &mut Session) -> Result<(), CmdError> {
        self.format_with(s, Map::new(), true)
    }

    /// Format painter: the selection takes exactly the copied format.
    pub fn paint_format(&mut self, s: &mut Session, f: &TextFormat) -> Result<(), CmdError> {
        self.format_with(s, format_patch(f), true)
    }

    fn selected_paragraphs(&self, doc: &Document) -> Vec<BlockId> {
        self.spans(doc).into_iter().map(|(id, _)| id).collect()
    }

    /// Paragraph properties of the paragraph the caret is in.
    pub fn current_props(&self, doc: &Document) -> vw_doc::ParaProps {
        doc.paragraph(self.sel.head.para)
            .map(|p| p.props().clone())
            .unwrap_or_default()
    }

    /// Style id of the paragraph the caret is in; `None` is the body style.
    pub fn current_style(&self, doc: &Document) -> Option<String> {
        doc.paragraph(self.sel.head.para)
            .ok()
            .and_then(|p| p.style().map(str::to_owned))
    }

    /// Runs one paragraph command, with params from `params(paragraph)`, on every selected
    /// paragraph, as one undo step.
    fn each_paragraph(
        &mut self,
        s: &mut Session,
        command: &str,
        params: impl Fn(&Paragraph) -> Value,
    ) -> Result<(), CmdError> {
        self.fix(s.doc());
        self.burst = None;
        let mut calls = Vec::new();
        for id in self.selected_paragraphs(s.doc()) {
            let p = para(s.doc(), id)?;
            let mut v = params(p);
            v["target"] = json!(reference(s.doc(), id)?);
            calls.push(call(command, v));
        }
        batch(s, calls)
    }

    pub fn set_align(&mut self, s: &mut Session, align: Align) -> Result<(), CmdError> {
        let name = match align {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
            Align::Justify => "justify",
        };
        self.each_paragraph(s, "para.set_props", |_| json!({"align": name}))
    }

    pub fn set_line_spacing(&mut self, s: &mut Session, spacing: f32) -> Result<(), CmdError> {
        self.each_paragraph(
            s,
            "para.set_props",
            |_| json!({"line_spacing": spacing.clamp(0.5, 5.0)}),
        )
    }

    /// Bullets or numbering on every selected paragraph, or off when all have it already.
    pub fn toggle_list(&mut self, s: &mut Session, kind: ListKind) -> Result<(), CmdError> {
        let doc = s.doc();
        let all_on = self.selected_paragraphs(doc).iter().all(|id| {
            doc.paragraph(*id)
                .is_ok_and(|p| p.props().list == Some(kind))
        });
        let value = match (all_on, kind) {
            (true, _) => Value::Null,
            (false, ListKind::Bullet) => json!("bullet"),
            (false, ListKind::Number) => json!("number"),
        };
        self.each_paragraph(s, "para.set_props", |_| json!({"list": value.clone()}))
    }

    /// Indents every selected paragraph one step in (`delta` > 0) or out.
    pub fn change_indent(&mut self, s: &mut Session, delta: i8) -> Result<(), CmdError> {
        self.each_paragraph(s, "para.set_props", |p| {
            let indent = (i16::from(p.props().indent) + i16::from(delta)).clamp(0, 8);
            json!({"indent": indent})
        })
    }

    /// Paragraph style for every selected paragraph; `None` is the body style.
    pub fn set_style(&mut self, s: &mut Session, style: Option<&str>) -> Result<(), CmdError> {
        let style = style.filter(|st| *st != "Normal");
        self.each_paragraph(s, "para.set_style", |_| json!({"style": style}))
    }

    /// Selects the next match after the selection, wrapping round the document. Diacritics
    /// count only with [`Marks::Keep`].
    pub fn find_next(&mut self, doc: &Document, needle: &str, marks: Marks) -> bool {
        if needle.is_empty() {
            return false;
        }
        let (_, from) = self.sel.ordered(doc);
        let paras: Vec<&Paragraph> = doc.paragraphs().collect();
        let n = paras.len();
        let i0 = doc.index_of(from.para).unwrap_or(0);
        for k in 0..=n {
            let i = (i0 + k) % n.max(1);
            let Some(p) = paras.get(i) else { break };
            let hit = vs_text_vi::find(p.text(), needle, marks)
                .into_iter()
                .find(|r| match k {
                    0 => r.start >= from.offset,
                    _ if k == n => r.start < from.offset,
                    _ => true,
                });
            if let Some(r) = hit {
                self.sel = Selection {
                    anchor: Pos {
                        para: p.id(),
                        offset: r.start,
                    },
                    head: Pos {
                        para: p.id(),
                        offset: r.end,
                    },
                };
                self.pending.clear();
                return true;
            }
        }
        false
    }

    /// Replaces the selection when it is a match, then finds the next one. Returns whether a
    /// match was replaced or found.
    pub fn replace(
        &mut self,
        s: &mut Session,
        needle: &str,
        with: &str,
        marks: Marks,
    ) -> Result<bool, CmdError> {
        let selected = self.selected_text(s.doc());
        let is_match = !self.sel.is_empty()
            && vs_text_vi::find(&selected, needle, marks)
                .first()
                .is_some_and(|r| r.start == 0 && r.end == selected.len());
        if is_match {
            let group = self.new_group();
            self.delete_selection_in(s, &group)?;
            self.insert_in(s, with, &group)?;
            s.break_group();
        }
        Ok(self.find_next(s.doc(), needle, marks) || is_match)
    }

    /// Replaces every match, as one undo step. Returns how many.
    pub fn replace_all(
        &mut self,
        s: &mut Session,
        needle: &str,
        with: &str,
        marks: Marks,
    ) -> Result<usize, CmdError> {
        if needle.is_empty() {
            return Ok(0);
        }
        let mut calls = Vec::new();
        let mut count = 0;
        for p in s.doc().paragraphs() {
            let target = reference(s.doc(), p.id())?;
            for r in vs_text_vi::find(p.text(), needle, marks).into_iter().rev() {
                count += 1;
                calls.push(call(
                    "text.delete",
                    json!({"target": target, "start": r.start, "end": r.end}),
                ));
                if !with.is_empty() {
                    calls.push(call(
                        "text.insert",
                        json!({"target": target, "at": r.start, "text": with}),
                    ));
                }
            }
        }
        batch(s, calls)?;
        self.burst = None;
        self.fix(s.doc());
        Ok(count)
    }
}

fn one(key: &str, value: Value) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert(key.to_owned(), value);
    m
}

/// Whether a paragraph holds an image and no text: Backspace or Delete next to it removes it.
fn is_bare_image(doc: &Document, id: BlockId) -> bool {
    doc.paragraph(id)
        .is_ok_and(|p| p.image().is_some() && p.text().is_empty())
}

/// Counts for the word count dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WordStats {
    pub words: usize,
    pub chars: usize,
    pub chars_no_spaces: usize,
    /// Paragraphs with text; empty ones are not counted.
    pub paragraphs: usize,
}

pub fn word_stats(doc: &Document) -> WordStats {
    let mut st = WordStats::default();
    for p in doc.paragraphs() {
        let t = p.text();
        if t.trim().is_empty() {
            continue;
        }
        st.paragraphs += 1;
        st.words += t.split_whitespace().count();
        st.chars += t.chars().count();
        st.chars_no_spaces += t.chars().filter(|c| !c.is_whitespace()).count();
    }
    st
}

/// A heading for the navigation pane: its level, text and paragraph.
pub fn headings(doc: &Document) -> Vec<(u8, String, BlockId)> {
    doc.paragraphs()
        .filter_map(|p| {
            let level = p.heading_level()?;
            let text = p.text().trim();
            (!text.is_empty()).then(|| (level, text.to_owned(), p.id()))
        })
        .collect()
}

/// The target of a command's first change, such as a new paragraph or table.
fn created_target(result: &Value) -> Result<BlockId, CmdError> {
    created(result)
}

impl Editor {
    fn remove_paragraph(&mut self, s: &mut Session, id: BlockId) -> Result<(), CmdError> {
        if s.tracking() {
            return Err(CmdError::Unsupported(
                "Chưa xóa ảnh được khi đang theo dõi thay đổi.".into(),
            ));
        }
        let group = self.new_group();
        let target = reference(s.doc(), id)?;
        Self::run(s, "para.delete", json!({"target": target}), &group)?;
        self.fix(s.doc());
        Ok(())
    }

    fn head_ref(&self, s: &Session) -> Result<String, CmdError> {
        reference(s.doc(), self.sel.head.para)
    }

    /// Runs one command as its own undo step and keeps the caret valid.
    fn one(&mut self, s: &mut Session, command: &str, params: Value) -> Result<Value, CmdError> {
        self.fix(s.doc());
        self.burst = None;
        s.break_group();
        let out = s.run(command, &params, &USER)?;
        self.fix(s.doc());
        Ok(out)
    }

    /// Ctrl+Enter: what follows the caret starts on a new page. One undo step.
    pub fn page_break(&mut self, s: &mut Session) -> Result<(), CmdError> {
        self.fix(s.doc());
        let group = self.new_group();
        self.delete_selection_in(s, &group)?;
        self.split_in(s, &group)?;
        let target = self.head_ref(s)?;
        Self::run(
            s,
            "para.set_props",
            json!({"target": target, "page_break_before": true}),
            &group,
        )?;
        Ok(())
    }

    /// A `rows` × `cols` table after the caret's paragraph; the caret goes to its first cell.
    pub fn insert_table(
        &mut self,
        s: &mut Session,
        rows: usize,
        cols: usize,
    ) -> Result<(), CmdError> {
        let target = self.head_ref(s)?;
        let out = self.one(
            s,
            "table.insert",
            json!({"target": target, "rows": rows, "cols": cols}),
        )?;
        let t = created_target(&out)?;
        let first = s
            .doc()
            .table(t)?
            .rows()
            .first()
            .and_then(|r| r.first())
            .and_then(|c| c.paragraphs().first())
            .map(Paragraph::id);
        if let Some(first) = first {
            self.sel = Selection::caret(Pos {
                para: first,
                offset: 0,
            });
        }
        Ok(())
    }

    /// The table cell the caret is in: table, row, column.
    pub fn cell(&self, doc: &Document) -> Option<(BlockId, usize, usize)> {
        doc.cell_of(self.sel.head.para)
    }

    /// Tab in a table: the next cell's text is selected (the previous with `back`); past the
    /// last cell a row is added.
    pub fn next_cell(&mut self, s: &mut Session, back: bool) -> Result<(), CmdError> {
        self.fix(s.doc());
        let Some((t, r, c)) = self.cell(s.doc()) else {
            return Ok(());
        };
        let cols = s.doc().table(t)?.cols().max(1);
        let rows = s.doc().table(t)?.rows().len();
        let here = r * cols + c;
        let next = if back {
            match here.checked_sub(1) {
                Some(n) => n,
                None => return Ok(()),
            }
        } else {
            here + 1
        };
        if next >= rows * cols {
            let target = self.head_ref(s)?;
            self.one(
                s,
                "table.insert_row",
                json!({"target": target, "below": true}),
            )?;
        }
        let cell = s
            .doc()
            .table(t)?
            .rows()
            .get(next / cols)
            .and_then(|row| row.get(next % cols))
            .and_then(|cell| cell.paragraphs().first())
            .map(|p| (p.id(), p.text().len()));
        if let Some((para, len)) = cell {
            self.sel = Selection {
                anchor: Pos { para, offset: 0 },
                head: Pos { para, offset: len },
            };
        }
        self.burst = None;
        Ok(())
    }

    /// A table command on the caret's cell: `table.insert_row`, `table.delete_col`, ….
    pub fn table_command(
        &mut self,
        s: &mut Session,
        command: &str,
        extra: Value,
    ) -> Result<(), CmdError> {
        if self.cell(s.doc()).is_none() {
            return Err(CmdError::InvalidParams(
                "Đặt con trỏ vào một ô của bảng trước.".into(),
            ));
        }
        let mut params = extra;
        if !params.is_object() {
            params = json!({});
        }
        params["target"] = json!(self.head_ref(s)?);
        let before = self.sel.head;
        self.one(s, command, params)?;
        if s.doc().paragraph(before.para).is_err() {
            // The row or column went with the caret: go to the nearest paragraph.
            self.sel = Selection::caret(Self::clamp(s.doc(), before));
        }
        Ok(())
    }

    /// Accepts or rejects the tracked changes in the caret's paragraph, or everywhere.
    pub fn review(&mut self, s: &mut Session, accept: bool, all: bool) -> Result<(), CmdError> {
        let command = if accept {
            "review.accept"
        } else {
            "review.reject"
        };
        let params = if all {
            json!({})
        } else {
            json!({"target": self.head_ref(s)?})
        };
        self.one(s, command, params)?;
        Ok(())
    }

    pub fn accept_all(&mut self, s: &mut Session) -> Result<(), CmdError> {
        self.review(s, true, true)
    }

    /// A PNG or JPEG picture in a paragraph of its own after the caret's; the caret goes to it.
    pub fn insert_image(&mut self, s: &mut Session, bytes: &[u8]) -> Result<(), CmdError> {
        let target = self.head_ref(s)?;
        let out = self.one(
            s,
            "image.insert",
            json!({"target": target, "data": encode_base64(bytes)}),
        )?;
        self.sel = Selection::caret(Pos {
            para: created_target(&out)?,
            offset: 0,
        });
        Ok(())
    }

    /// Runs a picture command (`image.*`) on the picture of paragraph `id`, as one undo step.
    pub fn picture(
        &mut self,
        s: &mut Session,
        id: BlockId,
        command: &str,
        mut params: Value,
    ) -> Result<Value, CmdError> {
        let target = reference(s.doc(), id)?;
        if let Some(p) = params.as_object_mut() {
            p.insert("target".into(), json!(target));
        }
        self.one(s, command, params)
    }

    /// Takes a picture away, with its paragraph when that holds nothing else.
    pub fn delete_picture(&mut self, s: &mut Session, id: BlockId) -> Result<(), CmdError> {
        let alone = s.doc().paragraph(id)?.text().is_empty() && s.doc().paragraphs().count() > 1;
        let target = reference(s.doc(), id)?;
        if alone {
            let here = Pos {
                para: id,
                offset: 0,
            };
            let mut next = Self::step(s.doc(), here, Move::Right);
            if next.para == id {
                next = Self::step(s.doc(), here, Move::Left);
            }
            self.one(s, "para.delete", json!({"target": target}))?;
            self.sel = Selection::caret(Self::clamp(s.doc(), next));
        } else {
            self.one(s, "image.delete", json!({"target": target}))?;
        }
        self.fix(s.doc());
        Ok(())
    }

    /// Resizes the caret paragraph's image to `width` points.
    pub fn resize_image(&mut self, s: &mut Session, width: f32) -> Result<(), CmdError> {
        let target = self.head_ref(s)?;
        self.one(s, "image.resize", json!({"target": target, "width": width}))?;
        Ok(())
    }

    /// A link on the selection; with nothing selected, `text` (or the address) is typed as a
    /// link at the caret.
    pub fn set_link(&mut self, s: &mut Session, url: &str, text: &str) -> Result<(), CmdError> {
        let url = url.trim();
        if !self.sel.is_empty() {
            return self.format(s, one("link", json!(url)));
        }
        let shown = if text.trim().is_empty() { url } else { text };
        let group = self.new_group();
        self.pending.insert("link".into(), json!(url));
        let done = self.insert_in(s, shown, &group);
        self.pending.remove("link");
        done
    }

    /// The link of the selection's first character, or of the character before the caret.
    pub fn link_at(&self, doc: &Document) -> Option<String> {
        self.current_format(doc).link
    }

    /// The linked text the caret is in or just after, as one range even when parts of it are
    /// formatted differently, and its address.
    fn link_range(doc: &Document, head: Pos) -> Option<(Range<usize>, String)> {
        let p = doc.paragraph(head.para).ok()?;
        let spans = p.spans();
        let probe = head.offset.saturating_sub(1);
        let i = spans.iter().position(|(r, f)| {
            f.link.is_some() && (r.contains(&probe) || r.contains(&head.offset))
        })?;
        let url = spans[i].1.link.clone()?;
        let same = |k: usize| spans[k].1.link.as_ref() == Some(&url);
        let (mut a, mut b) = (i, i);
        while a > 0 && same(a - 1) && spans[a - 1].0.end == spans[a].0.start {
            a -= 1;
        }
        while b + 1 < spans.len() && same(b + 1) && spans[b].0.end == spans[b + 1].0.start {
            b += 1;
        }
        Some((spans[a].0.start..spans[b].0.end, url))
    }

    /// The address of the link the caret is in, when nothing is selected.
    pub fn link_around(&self, doc: &Document) -> Option<String> {
        if !self.sel.is_empty() {
            return None;
        }
        Self::link_range(doc, Self::clamp(doc, self.sel.head)).map(|(_, url)| url)
    }

    /// Selects the whole linked text around the caret, to change its address.
    pub fn select_link(&mut self, doc: &Document) -> Option<String> {
        let head = Self::clamp(doc, self.sel.head);
        let (r, url) = Self::link_range(doc, head)?;
        self.sel = Selection {
            anchor: Pos {
                offset: r.start,
                ..head
            },
            head: Pos {
                offset: r.end,
                ..head
            },
        };
        self.pending.clear();
        Some(url)
    }

    /// Removes the link from the selection, or from the linked text around the caret.
    pub fn remove_link(&mut self, s: &mut Session) -> Result<(), CmdError> {
        if !self.sel.is_empty() {
            return self.format(s, one("link", Value::Null));
        }
        let Some((r, _)) = Self::link_range(s.doc(), self.sel.head) else {
            return Ok(());
        };
        let target = self.head_ref(s)?;
        self.one(
            s,
            "text.format",
            json!({"target": target, "start": r.start, "end": r.end, "format": {"link": null}}),
        )?;
        Ok(())
    }

    /// A footnote at the caret.
    pub fn insert_note(&mut self, s: &mut Session, text: &str) -> Result<(), CmdError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(CmdError::InvalidParams(
                "Nội dung chú thích không được để trống.".into(),
            ));
        }
        let (start, _) = self.sel.ordered(s.doc());
        self.sel = Selection::caret(start);
        let target = self.head_ref(s)?;
        self.one(
            s,
            "note.insert",
            json!({"target": target, "at": start.offset, "text": text}),
        )?;
        Ok(())
    }

    /// The footnote whose mark is right before or after the caret.
    pub fn note_at(&self, doc: &Document) -> Option<u32> {
        let head = self.sel.head;
        doc.notes()
            .iter()
            .find(|n| n.para == head.para && n.at == head.offset)
            .map(|n| n.id)
    }

    /// A comment on the selection (its first paragraph), or on the word at the caret.
    pub fn add_comment(&mut self, s: &mut Session, text: &str) -> Result<(), CmdError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(CmdError::InvalidParams(
                "Bình luận không được để trống.".into(),
            ));
        }
        self.fix(s.doc());
        if self.sel.is_empty() {
            self.select_word(s.doc());
        }
        let (id, r) = self
            .spans(s.doc())
            .into_iter()
            .find(|(_, r)| !r.is_empty())
            .unwrap_or((
                self.sel.head.para,
                self.sel.head.offset..self.sel.head.offset,
            ));
        let target = reference(s.doc(), id)?;
        self.one(
            s,
            "comment.add",
            json!({"target": target, "start": r.start, "end": r.end, "text": text}),
        )?;
        Ok(())
    }

    /// The comment the caret is in, the innermost when they nest.
    pub fn comment_at(&self, doc: &Document) -> Option<u32> {
        let head = self.sel.head;
        doc.comments()
            .iter()
            .filter(|c| c.para == head.para && c.start <= head.offset && head.offset <= c.end)
            .min_by_key(|c| c.end - c.start)
            .map(|c| c.id)
    }

    /// Deletes the comment the caret is in.
    pub fn delete_comment(&mut self, s: &mut Session) -> Result<(), CmdError> {
        let id = self.comment_at(s.doc()).ok_or_else(|| {
            CmdError::InvalidParams("Con trỏ không nằm trong bình luận nào.".into())
        })?;
        self.delete_comment_id(s, id)
    }

    pub fn delete_comment_id(&mut self, s: &mut Session, id: u32) -> Result<(), CmdError> {
        self.one(s, "comment.delete", json!({"id": id}))?;
        Ok(())
    }

    /// The table of contents after the caret's paragraph, or brought up to date when the
    /// document has one.
    pub fn insert_toc(&mut self, s: &mut Session) -> Result<(), CmdError> {
        let has = s
            .doc()
            .paragraphs()
            .any(|p| p.style() == Some(TOC_TITLE_STYLE));
        if has {
            self.one(s, "toc.update", json!({}))?;
        } else {
            let target = self.head_ref(s)?;
            self.one(s, "toc.insert", json!({"target": target}))?;
        }
        Ok(())
    }

    /// A caption such as "Hình 1. …" after the caret's paragraph; the caret goes to its end.
    pub fn insert_caption(
        &mut self,
        s: &mut Session,
        label: &str,
        text: &str,
    ) -> Result<(), CmdError> {
        let target = self.head_ref(s)?;
        let out = self.one(
            s,
            "caption.insert",
            json!({"target": target, "label": label, "text": text}),
        )?;
        let id = created_target(&out)?;
        self.sel = Selection::caret(Pos {
            para: id,
            offset: para(s.doc(), id)?.text().len(),
        });
        Ok(())
    }

    /// Spacing before and after the selected paragraphs, in points (`None` keeps it).
    pub fn set_para_spacing(
        &mut self,
        s: &mut Session,
        before: Option<f32>,
        after: Option<f32>,
    ) -> Result<(), CmdError> {
        self.each_paragraph(s, "para.set_props", |_| {
            let mut v = json!({});
            if let Some(b) = before {
                v["space_before"] = json!(b.clamp(0.0, 1584.0));
            }
            if let Some(a) = after {
                v["space_after"] = json!(a.clamp(0.0, 1584.0));
            }
            v
        })
    }
}
