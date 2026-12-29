//! The styles of a .doc (MS-DOC 2.9.260 and on): what each one gives its paragraphs, with the
//! style it is based on filled in.

use vw_doc::VertAlign;

use crate::bytes::{part, u16_at};
use crate::sprm::{Chp, Pap};

#[derive(Debug, Clone, Default)]
pub struct Style {
    /// Which built-in style it is; 0xFFF for one of the user's.
    pub built_in: u16,
    pub pap: Pap,
    pub chp: Chp,
}

/// One style as stored: which one it is based on, and its changes.
struct Raw<'a> {
    built_in: u16,
    base: usize,
    pap: &'a [u8],
    chp: &'a [u8],
}

/// "Based on nothing".
const NONE: usize = 0xFFF;

fn raw(d: &[u8], fixed: usize) -> Option<Raw<'_>> {
    let built_in = u16_at(d, 0)? & 0xFFF;
    let kind_base = u16_at(d, 2)?;
    let sets = u16_at(d, 4)? & 0xF;
    let name = usize::from(u16_at(d, fixed)?);
    let mut at = fixed + 2 + 2 * name + 2;
    let mut lists = Vec::new();
    for _ in 0..sets {
        let len = usize::from(u16_at(d, at)?);
        lists.push(part(d, at + 2, len)?);
        at += 2 + len + len % 2;
    }
    let of = |n: usize| lists.get(n).copied().unwrap_or_default();
    let (pap, chp) = match kind_base & 0xF {
        // The changes of a paragraph style start with the style's own number.
        1 => (of(0).get(2..).unwrap_or_default(), of(1)),
        2 => (Default::default(), of(0)),
        _ => Default::default(),
    };
    Some(Raw {
        built_in,
        base: usize::from(kind_base >> 4),
        pap,
        chp,
    })
}

/// Every style, by number.
pub fn read(sheet: &[u8]) -> Option<Vec<Style>> {
    let about = usize::from(u16_at(sheet, 0)?);
    let info = part(sheet, 2, about)?;
    let count = usize::from(u16_at(info, 0)?);
    let fixed = usize::from(u16_at(info, 2)?);
    let font = u16_at(info, 12).unwrap_or(0);
    let mut stored = Vec::new();
    let mut at = 2 + about;
    for _ in 0..count.min(NONE) {
        let Some(len) = u16_at(sheet, at).map(usize::from) else {
            break;
        };
        stored.push(part(sheet, at + 2, len).and_then(|d| raw(d, fixed)));
        at += 2 + len + len % 2;
    }
    let plain = Style {
        built_in: NONE as u16,
        chp: Chp {
            font,
            size_pt: 10.0,
            vert: VertAlign::Baseline,
            ..Chp::default()
        },
        ..Style::default()
    };
    let out = (0..stored.len()).map(|n| {
        // From the style everything is based on down to this one; a circle ends it.
        let mut chain = Vec::new();
        let mut next = n;
        while let Some(Some(s)) = stored.get(next) {
            if chain.len() > 11 {
                break;
            }
            chain.push(s);
            next = s.base;
        }
        let mut style = plain.clone();
        for s in chain.iter().rev() {
            style.pap.apply(s.pap);
            let of_base = style.chp.clone();
            style.chp.apply(s.chp, &of_base);
            style.built_in = s.built_in;
        }
        style
    });
    Some(out.collect())
}
