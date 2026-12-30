//! Which lists of a .doc have bullets and which have numbers (MS-DOC 2.9.131, 2.9.147).

use vw_doc::ListKind;

use crate::bytes::{part, u8_at, u16_at, u32_at};

/// The kind of each level of each list, in the order paragraphs count lists (from 1).
#[derive(Debug, Default)]
pub struct Lists(Vec<Vec<ListKind>>);

impl Lists {
    pub fn kind(&self, list: u16, level: u8) -> Option<ListKind> {
        let levels = self.0.get(usize::from(list).checked_sub(1)?)?;
        let level = levels.get(usize::from(level)).or(levels.first());
        Some(level.copied().unwrap_or(ListKind::Number))
    }
}

/// `table`: the table stream; the list definitions are at `lists`, the numbers paragraphs use
/// for them at `uses` (place and length).
pub fn read(table: &[u8], lists: (usize, usize), uses: (usize, usize)) -> Option<Lists> {
    let count = usize::from(u16_at(part(table, lists.0, lists.1)?, 0)?);
    // The levels come after all the definitions.
    let mut at = lists.0 + lists.1;
    let mut known: Vec<(u32, Vec<ListKind>)> = Vec::new();
    for n in 0..count {
        let def = part(table, lists.0 + 2 + 28 * n, 28)?;
        let one_level = u8_at(def, 26)? & 1 != 0;
        let mut levels = Vec::new();
        for _ in 0..if one_level { 1 } else { 9 } {
            let Some(head) = part(table, at, 28) else {
                break;
            };
            levels.push(match head[4] {
                23 => ListKind::Bullet,
                _ => ListKind::Number,
            });
            at += 28 + usize::from(head[24]) + usize::from(head[25]);
            at += 2 + 2 * usize::from(u16_at(table, at)?);
        }
        known.push((u32_at(def, 0)?, levels));
    }
    let uses = part(table, uses.0, uses.1)?;
    let count = u32_at(uses, 0)? as usize;
    let of = (0..count.min(uses.len() / 16)).map_while(|n| {
        let id = u32_at(uses, 4 + 16 * n)?;
        let found = known.iter().find(|(k, _)| *k == id);
        Some(found.map(|(_, l)| l.clone()).unwrap_or_default())
    });
    Some(Lists(of.collect()))
}
