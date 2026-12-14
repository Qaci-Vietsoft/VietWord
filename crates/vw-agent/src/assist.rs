//! The assistant's tasks (stub).
use vw_doc::{BlockId, Document};
use vw_engine::Call;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Academic,
    Administrative,
    Concise,
    Friendly,
}
impl Tone {
    pub const ALL: [Tone; 4] = [
        Tone::Academic,
        Tone::Administrative,
        Tone::Concise,
        Tone::Friendly,
    ];
    pub fn label(self) -> &'static str {
        ""
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Task {
    Rewrite(Tone),
    Summarize,
    Outline,
    Ask,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Selection {
    pub first: BlockId,
    pub start: usize,
    pub last: BlockId,
    pub end: usize,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Scope {
    None,
    Selection(Selection),
    Chapter(BlockId),
    Document,
}
#[derive(Debug, Clone, PartialEq)]
pub struct HiddenNote {
    pub block: BlockId,
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Prompt {
    pub name: String,
    pub system: String,
    pub user: String,
    pub hidden: Vec<HiddenNote>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct OutlineItem {
    pub level: u8,
    pub text: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssistError {
    NothingToSend,
    EmptyAnswer,
    NoOutline,
}
pub fn prompt(_: &Document, _: &Task, _: &Scope, _: &str) -> Result<Prompt, AssistError> {
    Ok(Prompt::default())
}
pub fn chapters(_: &Document) -> Vec<(BlockId, String)> {
    Vec::new()
}
pub fn clean(s: &str) -> String {
    s.to_owned()
}
pub fn parse_outline(_: &str) -> Result<Vec<OutlineItem>, AssistError> {
    Ok(Vec::new())
}
pub fn replace_calls(_: &Document, _: &Selection, _: &str) -> Result<Vec<Call>, AssistError> {
    Ok(Vec::new())
}
pub fn insert_calls(_: &Document, _: BlockId, _: &str) -> Result<Vec<Call>, AssistError> {
    Ok(Vec::new())
}
pub fn outline_calls(
    _: &Document,
    _: BlockId,
    _: &[OutlineItem],
) -> Result<Vec<Call>, AssistError> {
    Ok(Vec::new())
}
