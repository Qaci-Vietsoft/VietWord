//! Document checks (stub).
use serde::Serialize;
use std::collections::HashMap;
use vw_doc::{BlockId, Document};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckKind {
    PageCount,
    Overflow,
    HeadingSkip,
    MissingCaption,
    TocStale,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageFacts {
    pub pages: usize,
    pub page_of: HashMap<BlockId, usize>,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Issue {
    pub kind: &'static str,
    pub id: String,
    pub page: Option<usize>,
    pub message: String,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CheckResult {
    pub page_count: Option<usize>,
    pub issues: Vec<Issue>,
    pub not_checked: Vec<&'static str>,
}
pub fn check(_: &Document, _: &[CheckKind], _: Option<&PageFacts>) -> CheckResult {
    CheckResult::default()
}
