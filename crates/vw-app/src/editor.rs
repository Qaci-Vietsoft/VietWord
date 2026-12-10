//! Caret, selection, and the engine commands each key or button sends.

use serde_json::Value;
use vs_text_vi::Marks;
use vw_doc::{BlockId, Document, ListKind, TextFormat};
use vw_engine::{CmdError, Session};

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
    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }
}

/// A caret move that needs no layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Left,
    Right,
    WordLeft,
    WordRight,
}

/// The format a selection shows, styles applied.
#[derive(Debug, Clone, PartialEq)]
pub struct Effective {
    pub size_pt: f32,
    pub bold: bool,
}

pub struct Editor {
    pub sel: Selection,
}

impl Editor {
    pub fn new(doc: &Document) -> Self {
        let p = Pos {
            para: doc.block_ids().next().unwrap_or(
                BlockId::parse_reference("p:00000001").unwrap_or_else(|_| unreachable!()),
            ),
            offset: 0,
        };
        Editor {
            sel: Selection { anchor: p, head: p },
        }
    }
    pub fn step(_doc: &Document, pos: Pos, _m: Move) -> Pos {
        pos
    }
    pub fn fix(&mut self, _doc: &Document) {}
    pub fn move_to(&mut self, _doc: &Document, _pos: Pos, _extend: bool) {}
    pub fn select_all(&mut self, _doc: &Document) {}
    pub fn selected_text(&self, _doc: &Document) -> String {
        String::new()
    }
    pub fn type_text(&mut self, _s: &mut Session, _t: &str) -> Result<(), CmdError> {
        Ok(())
    }
    pub fn backspace(&mut self, _s: &mut Session, _w: bool) -> Result<(), CmdError> {
        Ok(())
    }
    pub fn delete(&mut self, _s: &mut Session, _w: bool) -> Result<(), CmdError> {
        Ok(())
    }
    pub fn enter(&mut self, _s: &mut Session) -> Result<(), CmdError> {
        Ok(())
    }
    pub fn toggle(&mut self, _s: &mut Session, _k: &str) -> Result<(), CmdError> {
        Ok(())
    }
    pub fn toggle_list(&mut self, _s: &mut Session, _k: ListKind) -> Result<(), CmdError> {
        Ok(())
    }
    pub fn change_indent(&mut self, _s: &mut Session, _d: i8) -> Result<(), CmdError> {
        Ok(())
    }
    pub fn current_format(&self, _doc: &Document) -> TextFormat {
        TextFormat::default()
    }
    pub fn effective(&self, _doc: &Document) -> Effective {
        Effective {
            size_pt: 0.0,
            bold: false,
        }
    }
    pub fn find_next(&mut self, _doc: &Document, _n: &str, _m: Marks) -> bool {
        false
    }
    pub fn replace_all(
        &mut self,
        _s: &mut Session,
        _n: &str,
        _r: &str,
        _m: Marks,
    ) -> Result<usize, CmdError> {
        Ok(0)
    }
    pub fn paint_format(&mut self, _s: &mut Session, _f: &TextFormat) -> Result<(), CmdError> {
        Ok(())
    }
    pub fn grow_font(&mut self, _s: &mut Session, _up: bool) -> Result<(), CmdError> {
        Ok(())
    }
}

pub fn word_count(_doc: &Document) -> usize {
    0
}

#[allow(dead_code)]
fn unused(_: Value) {}
