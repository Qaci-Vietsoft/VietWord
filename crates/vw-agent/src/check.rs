//! Document checks as data (WRD-F14.5): what an agent would otherwise look for in pictures of
//! the pages.

use std::collections::HashMap;

use serde::Serialize;
use vw_doc::{Block, BlockId, Document, Paragraph};

use crate::reference;

/// A kind of problem to look for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckKind {
    PageCount,
    Overflow,
    HeadingSkip,
    MissingCaption,
    TocStale,
}

impl CheckKind {
    pub const ALL: [CheckKind; 5] = [
        CheckKind::PageCount,
        CheckKind::Overflow,
        CheckKind::HeadingSkip,
        CheckKind::MissingCaption,
        CheckKind::TocStale,
    ];

    /// The name agents use.
    pub fn id(self) -> &'static str {
        match self {
            CheckKind::PageCount => "page_count",
            CheckKind::Overflow => "overflow",
            CheckKind::HeadingSkip => "heading_skip",
            CheckKind::MissingCaption => "missing_caption",
            CheckKind::TocStale => "toc_stale",
        }
    }

    pub fn parse(id: &str) -> Option<CheckKind> {
        CheckKind::ALL.into_iter().find(|k| k.id() == id)
    }
}

/// Kinds in the specification that VietWord has nothing to check with yet.
const NOT_YET: [&str; 2] = ["spelling", "template_mismatch"];

/// What only the laid-out pages tell; without them, page numbers are left out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageFacts {
    pub pages: usize,
    /// The page each paragraph starts on, from 1.
    pub page_of: HashMap<BlockId, usize>,
}

/// One problem.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Issue {
    pub kind: &'static str,
    /// `error` or `warning`.
    pub severity: &'static str,
    /// The block it is about.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<usize>,
    /// What is wrong, in Vietnamese.
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CheckResult {
    pub page_count: Option<usize>,
    pub issues: Vec<Issue>,
    /// Kinds that were asked for, or belong to a full check, and could not be checked.
    pub not_checked: Vec<&'static str>,
}

/// Checks the document for `kinds`, or for every kind when empty.
pub fn check(doc: &Document, kinds: &[CheckKind], facts: Option<&PageFacts>) -> CheckResult {
    let wants = |k: CheckKind| kinds.is_empty() || kinds.contains(&k);
    let mut out = CheckResult::default();
    let mut issues: Vec<(BlockId, CheckKind, String, String)> = Vec::new();
    let mut found = |block: BlockId, kind: CheckKind, id: String, message: String| {
        issues.push((block, kind, id, message));
    };
    if wants(CheckKind::Overflow) {
        overflow(doc, &mut found);
    }
    if wants(CheckKind::HeadingSkip) {
        heading_skip(doc, &mut found);
    }
    if wants(CheckKind::MissingCaption) {
        missing_caption(doc, &mut found);
    }
    if wants(CheckKind::TocStale) {
        toc_stale(doc, &mut found);
    }
    if wants(CheckKind::PageCount) {
        out.page_count = facts.map(|f| f.pages);
        if facts.is_none() {
            out.not_checked.push(CheckKind::PageCount.id());
        }
    }
    if kinds.is_empty() {
        out.not_checked.extend(NOT_YET);
    }
    out.issues = issues
        .into_iter()
        .map(|(block, kind, id, message)| Issue {
            kind: kind.id(),
            severity: match kind {
                CheckKind::Overflow => "error",
                _ => "warning",
            },
            id,
            page: facts.and_then(|f| f.page_of.get(&block).copied()),
            message,
        })
        .collect();
    out
}

type Found<'a> = &'a mut dyn FnMut(BlockId, CheckKind, String, String);

/// Pictures wider than the text area. Tables are laid out to the text width.
fn overflow(doc: &Document, found: Found<'_>) {
    let page = &doc.settings().page;
    let text_mm = page.width_mm - page.left_mm - page.right_mm;
    for p in doc.paragraphs() {
        let Some(image) = p.image() else { continue };
        let over_cm = (image.width_pt * 25.4 / 72.0 - text_mm) / 10.0;
        if over_cm >= 0.05 {
            let by = format!("{over_cm:.1}").replace('.', ",");
            found(
                p.id(),
                CheckKind::Overflow,
                reference(p.id()),
                format!("Hình tràn lề phải {by} cm"),
            );
        }
    }
}

fn heading_skip(doc: &Document, found: Found<'_>) {
    let mut above = 0;
    for p in doc.paragraphs() {
        let Some(level) = p.heading_level() else {
            continue;
        };
        if level > above + 1 {
            let message = if above == 0 {
                format!("Tài liệu bắt đầu bằng Tiêu đề {level}, không có Tiêu đề 1 phía trên")
            } else {
                format!(
                    "Tiêu đề {level} nằm ngay dưới Tiêu đề {above}, thiếu Tiêu đề {}",
                    above + 1
                )
            };
            found(p.id(), CheckKind::HeadingSkip, reference(p.id()), message);
        }
        above = level;
    }
}

/// Pictures and tables with no caption right above or below.
fn missing_caption(doc: &Document, found: Found<'_>) {
    let caption = |b: Option<&Block>| matches!(b, Some(Block::Para(p)) if p.props().caption.is_some() || p.style() == Some("Caption"));
    let blocks = doc.blocks();
    for (k, b) in blocks.iter().enumerate() {
        let above = k.checked_sub(1).and_then(|k| blocks.get(k));
        if caption(above) || caption(blocks.get(k + 1)) {
            continue;
        }
        match b {
            Block::Para(p) if p.image().is_some() => {
                let message = "Hình không có chú thích liền kề".to_owned();
                found(
                    p.id(),
                    CheckKind::MissingCaption,
                    reference(p.id()),
                    message,
                );
            }
            Block::Table(t) => {
                let message = "Bảng không có chú thích liền kề".to_owned();
                let id = format!("t:{}", t.id());
                let first = t.rows().first().and_then(|r| r.first());
                let block = first
                    .and_then(|c| c.paragraphs().first())
                    .map_or(t.id(), Paragraph::id);
                found(block, CheckKind::MissingCaption, id, message);
            }
            Block::Para(_) => {}
        }
    }
}

/// The table of contents lists other headings, or other texts, than the document has.
fn toc_stale(doc: &Document, found: Found<'_>) {
    let Some(title) = doc
        .paragraphs()
        .find(|p| p.style() == Some(vw_engine::TOC_TITLE_STYLE))
        .or_else(|| doc.paragraphs().find(|p| p.props().toc.is_some()))
    else {
        return;
    };
    let listed: Vec<(BlockId, &str)> = doc
        .paragraphs()
        .filter_map(|p| Some((p.props().toc?, p.text().trim())))
        .collect();
    let there: Vec<(BlockId, &str)> = doc
        .paragraphs()
        .filter(|p| p.heading_level().is_some_and(|l| l <= 3))
        .map(|p| (p.id(), p.text().trim()))
        .filter(|(_, t)| !t.is_empty())
        .collect();
    if listed != there {
        found(
            title.id(),
            CheckKind::TocStale,
            reference(title.id()),
            "Mục lục chưa cập nhật theo các đề mục hiện có".to_owned(),
        );
    }
}
