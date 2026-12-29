//! The "Gửi thư" tab, in the order of the work (WRD-F8.1, WRD-F8.2):
//!
//! 1. Người nhận: a list chosen from a file or typed in, and who on it gets a copy, sorted.
//! 2. Soạn thư: a greeting line and merge fields at the caret; how amounts in words are read,
//!    once the template has one.
//! 3. Xem trước: each copy in place of the template, stepped through or found; a check of what
//!    would go wrong.
//! 4. Hoàn tất: one new document, a copy a page, or one file for each person.
//!
//! Reading lists and merging are in `vw-mailmerge`; fields and text go in through the engine's
//! `merge.insert_field` and `text.insert`. A list named inside a document is not read until the
//! person says so (WRD-SEC-08).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use eframe::egui::{self, Id, Margin, RichText, Stroke, Ui};
use vs_text_vi::Region;
use vw_engine::Session;
use vw_mailmerge::{Encoding, List, Options};

use super::{Action, VietWordApp, big, group, push, theme};
use crate::editor::{Editor, Piece};
use crate::icons::Icon;

/// File kinds read as a list.
const LIST_EXTENSIONS: [&str; 5] = ["xlsx", "xlsm", "csv", "txt", "tsv"];

/// Whether a file is a list by its extension.
pub(super) fn is_list(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| LIST_EXTENSIONS.contains(&e.to_lowercase().as_str()))
}

/// Something done in the tab.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum MailAct {
    /// Asks for a list file.
    Choose,
    /// Opens a list to type in.
    TypeNew,
    /// Opens the list to choose who gets a copy.
    EditList,
    /// Opens the greeting line dialog.
    Greeting,
    /// Says what would go wrong merging.
    Check,
    /// Opens the dialog to save one file for each person.
    SaveEach,
    /// Shows the first or last chosen copy.
    Ends(bool),
    /// Shows the next copy with this text, from the start or after the one shown.
    Find(String, bool),
    /// Reads the text list again in this encoding.
    Encoding(Encoding),
    Field(String),
    Region(Region),
    Preview,
    Step(isize),
    /// Merges, first asking for the fields with no column.
    Merge,
    /// Merges with the fields mapped as chosen.
    MergeMapped,
    CancelMap,
    Back,
    /// The list named inside the document: read it, or not.
    Connect(bool),
}

/// The template while its merge result is open.
pub(super) struct Template {
    pub session: Session,
    pub path: Option<PathBuf>,
    source: Option<PathBuf>,
    name: String,
}

/// One copy shown in place of the template.
pub(super) struct Preview {
    /// The template version, row, region and list version it was made for.
    key: (u64, u64, usize, Region, u64),
    pub session: Session,
    pub editor: Editor,
}

#[derive(Default)]
pub(super) struct Mail {
    pub list: Option<(PathBuf, List)>,
    /// The encoding the list was read in when it was not chosen.
    guessed: Option<Encoding>,
    pub options: Options,
    /// The row shown in place of the template, when previewing.
    pub row: Option<usize>,
    pub preview: Option<Preview>,
    /// Fields with no column, while the person maps them.
    pub mapping: Option<Vec<String>>,
    pub template: Option<Template>,
    /// What the last merge made, to say.
    pub done: Option<String>,
    /// A list named inside the opened document, not read yet (WRD-SEC-08).
    pub named: Option<String>,
    /// The list was typed in here, not read from a file.
    typed: bool,
    /// Counts changes to the list, so a preview is made again.
    version: u64,
    /// What is typed in "Tìm người nhận".
    find: String,
    editing: Option<Editing>,
    greeting: Option<Greeting>,
    each: Option<SaveEach>,
}

impl Mail {
    /// Whether one of the tab's dialogs is open.
    pub(super) fn is_asking(&self) -> bool {
        self.mapping.is_some()
            || self.editing.is_some()
            || self.greeting.is_some()
            || self.each.is_some()
    }

    /// Closes the tab's dialogs, for another document.
    pub(super) fn close_dialogs(&mut self) {
        self.mapping = None;
        self.editing = None;
        self.greeting = None;
        self.each = None;
    }

    /// The rows merged, in order.
    fn chosen(&self) -> Vec<usize> {
        self.list
            .as_ref()
            .map_or_else(Vec::new, |(_, l)| vw_mailmerge::chosen(l, &self.options))
    }
}

/// The name shown for a list typed in here.
const TYPED: &str = "Danh sách tự nhập";

/// The columns a new list starts with.
const NEW_COLUMNS: [&str; 3] = ["HoTen", "ChucVu", "DonVi"];

/// The list being edited in its dialog, kept apart until "Xong".
struct Editing {
    /// Typed in here: names and values can be changed.
    typed: bool,
    /// A new list, not yet used.
    fresh: bool,
    list: List,
    skip: BTreeSet<usize>,
    /// Only rows with this text are shown.
    filter: String,
    /// The column sorted by, and whether up.
    sorted: Option<(usize, bool)>,
}

/// Openings of a greeting line.
const OPENINGS: [&str; 4] = ["Kính gửi", "Kính mời", "Thân gửi", "Gửi"];

/// Titles written before the name.
const TITLES: [&str; 3] = ["Ông/Bà", "Anh/Chị", "Thầy/Cô"];

/// Where a greeting line's title comes from.
#[derive(Clone, PartialEq)]
enum Title {
    None,
    Fixed(&'static str),
    Column(String),
}

/// Punctuation of a greeting line.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    /// "Kính gửi Ông/Bà «HoTen»,"
    Comma,
    /// "Kính gửi: Ông/Bà «HoTen»"
    Colon,
    None,
}

struct Greeting {
    opening: &'static str,
    title: Title,
    name: Option<String>,
    mark: Mark,
}

impl Greeting {
    /// What goes in: text and fields.
    fn pieces(&self) -> Vec<Piece<'_>> {
        let mut out = vec![Piece::Text(self.opening)];
        out.push(Piece::Text(if self.mark == Mark::Colon {
            ": "
        } else {
            " "
        }));
        match &self.title {
            Title::None => {}
            Title::Fixed(t) => {
                out.push(Piece::Text(t));
                out.push(Piece::Text(" "));
            }
            Title::Column(c) => {
                out.push(Piece::Field(c));
                out.push(Piece::Text(" "));
            }
        }
        if let Some(n) = &self.name {
            out.push(Piece::Field(n));
        }
        if self.mark == Mark::Comma {
            out.push(Piece::Text(","));
        }
        out
    }

    /// The line for one row, or with field names for none.
    fn line(&self, list: &List, row: Option<usize>) -> String {
        self.pieces()
            .iter()
            .map(|p| match p {
                Piece::Text(t) => (*t).to_owned(),
                Piece::Field(f) => {
                    let column = list.columns.iter().position(|c| c == f);
                    match (row, column) {
                        (Some(r), Some(c)) => list
                            .rows
                            .get(r)
                            .and_then(|v| v.get(c))
                            .cloned()
                            .unwrap_or_default(),
                        _ => format!("«{f}»"),
                    }
                }
            })
            .collect::<String>()
            .trim_end()
            .to_owned()
    }
}

/// The dialog to save one file for each person.
struct SaveEach {
    folder: String,
    /// The column file names come from.
    column: usize,
}

impl VietWordApp {
    pub(super) fn mail_act(&mut self, ctx: &egui::Context, act: MailAct) {
        match act {
            MailAct::Choose => {
                let picked = rfd::FileDialog::new()
                    .set_title("Chọn danh sách người nhận")
                    .add_filter("Danh sách (*.xlsx, *.csv)", &LIST_EXTENSIONS)
                    .pick_file();
                if let Some(p) = picked {
                    self.load_list(ctx, &p, None);
                }
            }
            MailAct::TypeNew => {
                let columns: Vec<String> = NEW_COLUMNS.iter().map(|c| (*c).to_owned()).collect();
                let blank = vec![String::new(); columns.len()];
                self.mail.editing = Some(Editing {
                    typed: true,
                    fresh: true,
                    list: List {
                        columns,
                        rows: vec![blank],
                        encoding: None,
                    },
                    skip: BTreeSet::new(),
                    filter: String::new(),
                    sorted: None,
                });
            }
            MailAct::EditList => {
                if let Some((_, l)) = &self.mail.list {
                    self.mail.editing = Some(Editing {
                        typed: self.mail.typed,
                        fresh: false,
                        list: l.clone(),
                        skip: self.mail.options.skip.clone(),
                        filter: String::new(),
                        sorted: None,
                    });
                }
            }
            MailAct::Greeting => {
                if let Some((_, l)) = &self.mail.list {
                    let name = l
                        .columns
                        .iter()
                        .find(|c| c.to_lowercase().contains("ten"))
                        .or_else(|| l.columns.iter().find(|c| !c.is_empty()))
                        .cloned();
                    self.mail.greeting = Some(Greeting {
                        opening: OPENINGS[0],
                        title: Title::Fixed(TITLES[0]),
                        name,
                        mark: Mark::Comma,
                    });
                }
            }
            MailAct::Check => self.check_merge(ctx),
            MailAct::SaveEach => {
                if let Some((_, l)) = &self.mail.list {
                    let folder = self.path.as_ref().and_then(|p| {
                        let stem = p.file_stem()?.to_string_lossy().into_owned();
                        Some(p.parent()?.join(format!("{stem} - từng người")))
                    });
                    let column = l
                        .columns
                        .iter()
                        .position(|c| c.to_lowercase().contains("ten"))
                        .unwrap_or(0);
                    self.mail.each = Some(SaveEach {
                        folder: folder.map_or_else(String::new, |f| f.display().to_string()),
                        column,
                    });
                }
            }
            MailAct::Ends(last) => {
                let rows = self.mail.chosen();
                let end = if last { rows.last() } else { rows.first() };
                if let Some(r) = end {
                    self.mail.row = Some(*r);
                }
            }
            MailAct::Find(text, next) => {
                self.mail.find = text;
                if let Some((_, l)) = &self.mail.list {
                    let after = if next { self.mail.row } else { None };
                    if let Some(r) =
                        vw_mailmerge::find(l, &self.mail.options, &self.mail.find, after)
                    {
                        self.mail.row = Some(r);
                    }
                }
            }
            MailAct::Encoding(e) => {
                if let Some((p, _)) = self.mail.list.clone() {
                    self.load_list(ctx, &p, Some(e));
                }
            }
            MailAct::Field(name) => {
                let done = self.editor.insert_merge_field(&mut self.session, &name);
                if let Err(e) = done {
                    self.say(ctx, e.message_vi(), true);
                }
                self.focus_page = true;
            }
            MailAct::Region(r) => self.mail.options.region = r,
            MailAct::Preview => {
                self.mail.row = match self.mail.row {
                    Some(_) => None,
                    None => self.mail.chosen().first().copied(),
                };
            }
            MailAct::Step(by) => {
                let rows = self.mail.chosen();
                if let Some(r) = self.mail.row {
                    let at = rows.partition_point(|&x| x < r);
                    let to = if by < 0 {
                        at.checked_sub(1)
                    } else if rows.get(at) == Some(&r) {
                        Some(at + 1)
                    } else {
                        Some(at)
                    };
                    if let Some(next) = to.and_then(|i| rows.get(i)) {
                        self.mail.row = Some(*next);
                    }
                }
            }
            MailAct::Merge => {
                let Some((_, list)) = &self.mail.list else {
                    return;
                };
                let by_name = Options {
                    map: BTreeMap::new(),
                    ..self.mail.options.clone()
                };
                let missing = vw_mailmerge::unmatched(self.session.doc(), list, &by_name);
                if missing.is_empty() {
                    self.merge_now(ctx);
                } else {
                    for f in &missing {
                        self.mail.options.map.entry(f.clone()).or_insert(None);
                    }
                    self.mail.mapping = Some(missing);
                }
            }
            MailAct::MergeMapped => {
                self.mail.mapping = None;
                self.merge_now(ctx);
            }
            MailAct::CancelMap => self.mail.mapping = None,
            MailAct::Back => {
                if self.session.is_dirty() {
                    self.confirm = Some(super::Then::Template);
                } else {
                    self.back_to_template();
                }
            }
            MailAct::Connect(yes) => {
                let named = self.mail.named.take();
                if let (true, Some(path)) = (yes, named) {
                    self.load_list(ctx, Path::new(&path), None);
                }
            }
        }
    }

    fn load_list(&mut self, ctx: &egui::Context, path: &Path, encoding: Option<Encoding>) {
        let read = match (encoding, path.extension().and_then(|e| e.to_str())) {
            (Some(e), _) => std::fs::read(path)
                .map_err(|e| vw_mailmerge::ListError::Unreadable(e.to_string()))
                .and_then(|b| vw_mailmerge::read_csv(&b, Some(e))),
            _ => vw_mailmerge::read_list(path),
        };
        match read {
            Ok(list) => {
                if encoding.is_none() {
                    self.mail.guessed = list.encoding;
                }
                let n = list.rows.len();
                self.mail.list = Some((path.to_owned(), list));
                self.mail.typed = false;
                self.mail.options.skip.clear();
                self.mail.version += 1;
                self.mail.row = self.mail.row.map(|r| r.min(n.saturating_sub(1)));
                self.mail.preview = None;
                self.mail.named = None;
                self.tab = super::Tab::Mailings;
                self.say(ctx, format!("Đã chọn danh sách {n} người nhận."), false);
            }
            Err(e) => self.say(ctx, e.message_vi(), true),
        }
    }

    fn merge_now(&mut self, ctx: &egui::Context) {
        let Some((_, list)) = &self.mail.list else {
            return;
        };
        let merged = vw_mailmerge::merge(self.session.doc(), list, &self.mail.options);
        let mut said = format!("Đã trộn {} bản, mỗi bản một trang.", merged.records);
        if !merged.blanks.is_empty() {
            let rows: Vec<String> = merged.blanks.iter().map(|b| b.row.to_string()).collect();
            said.push_str(&format!(
                " Số tiền trống hoặc không phải số ở dòng {}: phần bằng chữ để trống.",
                rows.join(", ")
            ));
        }
        let name = self.doc_name();
        let session = std::mem::replace(
            &mut self.session,
            Session::new(vw_doc::Document::with_seed(1)),
        );
        let (path, source) = (self.path.take(), self.source.take());
        self.set_document(merged.doc, None);
        self.mail.template = Some(Template {
            session,
            path,
            source,
            name,
        });
        self.mail.row = None;
        self.mail.preview = None;
        let error = !merged.blanks.is_empty();
        self.mail.done = Some(said.clone());
        self.say(ctx, said, error);
    }

    /// Puts the template back in place of the merge result, which is dropped.
    pub(super) fn back_to_template(&mut self) {
        if let Some(t) = self.mail.template.take() {
            self.session = t.session;
            self.editor = Editor::new(self.session.doc());
            self.path = t.path;
            self.source = t.source;
            self.opened += 1;
            self.assistant.discard();
            self.page.reveal_caret();
            self.mail.done = None;
        }
    }

    /// The copy to show on the page instead of the template, when previewing one; made again
    /// when the template, the row or the reading of amounts changed.
    pub(super) fn preview_of<'a>(
        mail: &'a mut Mail,
        template: &Session,
        opened: u64,
    ) -> Option<&'a mut Preview> {
        let row = mail.row?;
        let (_, list) = mail.list.as_ref()?;
        let key = (
            opened,
            template.version(),
            row,
            mail.options.region,
            mail.version,
        );
        if mail.preview.as_ref().is_none_or(|p| p.key != key) {
            let doc = vw_mailmerge::preview(template.doc(), list, row, &mail.options)?;
            let session = Session::new(doc);
            let editor = Editor::new(session.doc());
            mail.preview = Some(Preview {
                key,
                session,
                editor,
            });
        }
        mail.preview.as_mut()
    }

    pub(super) fn mailings_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let m = |a| Action::Mail(a);
        let list = self.mail.list.clone();
        let has_list = list.is_some();
        let chosen = self.mail.chosen();
        let need_list = "Chọn người nhận trước";
        ui.horizontal(|ui| {
            group(ui, "1. Người nhận", |ui| {
                ui.horizontal(|ui| {
                    let r = big(ui, Icon::Table, "Chọn người nhận", true)
                        .on_hover_text("Danh sách có sẵn (.xlsx, .csv) hoặc gõ danh sách mới");
                    egui::Popup::menu(&r).id(Id::unique("recipients")).show(|ui| {
                        if ui
                            .button("Dùng danh sách có sẵn…")
                            .on_hover_text("Tệp .xlsx hoặc .csv, dòng đầu là tên cột. Cũng có thể kéo tệp thả vào cửa sổ.")
                            .clicked()
                        {
                            acts.push(m(MailAct::Choose));
                            ui.close();
                        }
                        if ui.button("Nhập danh sách mới…").clicked() {
                            acts.push(m(MailAct::TypeNew));
                            ui.close();
                        }
                    });
                    push(
                        acts,
                        named(
                            big(ui, Icon::Outline, "Sửa danh sách", has_list),
                            "Sửa danh sách người nhận",
                            has_list,
                        )
                        .on_hover_text("Chọn ai nhận thư, xếp theo cột, tìm trong danh sách")
                            .on_disabled_hover_text(need_list)
                            .clicked(),
                        m(MailAct::EditList),
                    );
                    ui.vertical(|ui| {
                        ui.set_max_width(190.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        match &list {
                            None => {
                                ui.label(RichText::new("Chưa chọn danh sách").color(theme::MUTED_FG));
                            }
                            Some((path, l)) => {
                                let count = if chosen.len() == l.rows.len() {
                                    format!("{} người nhận", l.rows.len())
                                } else {
                                    format!("{}/{} người nhận được chọn", chosen.len(), l.rows.len())
                                };
                                ui.add(egui::Label::new(count).truncate())
                                    .on_hover_text(path.display().to_string());
                                let name = path
                                    .file_name()
                                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                                let first: Vec<&str> = l
                                    .rows
                                    .first()
                                    .map(|r| r.iter().map(String::as_str).take(3).collect())
                                    .unwrap_or_default();
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!("{name}: {}", first.join(" · ")))
                                            .size(11.5)
                                            .color(theme::MUTED_FG),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text("Tên tệp và người đầu danh sách");
                                if let Some(e) = l.encoding {
                                    self.encoding_menu(ui, e, acts);
                                }
                            }
                        }
                    });
                });
            });
            group(ui, "2. Soạn thư", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::Comment, "Dòng chào", has_list)
                            .on_hover_text("Chèn dòng như “Kính gửi Ông/Bà «HoTen»,”")
                            .on_disabled_hover_text(need_list)
                            .clicked(),
                        m(MailAct::Greeting),
                    );
                    let r = big(ui, Icon::Label, "Chèn trường", has_list)
                        .on_hover_text("Chèn một cột của danh sách tại con trỏ")
                        .on_disabled_hover_text(need_list);
                    if let Some((_, l)) = &list {
                        egui::Popup::menu(&r).id(Id::unique("merge-fields")).show(|ui| {
                            for (i, c) in l.columns.iter().enumerate() {
                                if c.is_empty() {
                                    continue;
                                }
                                if ui.button(c).clicked() {
                                    acts.push(m(MailAct::Field(c.clone())));
                                    ui.close();
                                }
                                let amount = l
                                    .rows
                                    .iter()
                                    .filter_map(|r| r.get(i))
                                    .find(|v| !v.trim().is_empty())
                                    .is_some_and(|v| vs_text_vi::parse_amount(v).is_some());
                                if amount
                                    && ui
                                        .button(format!("{c} bằng chữ"))
                                        .on_hover_text("Số tiền đọc thành chữ, kèm “đồng”")
                                        .clicked()
                                {
                                    acts.push(m(MailAct::Field(format!(
                                        "{c}{}",
                                        vw_mailmerge::WORDS_SUFFIX
                                    ))));
                                    ui.close();
                                }
                            }
                        });
                    }
                    if self.has_words_field() {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Đọc số bằng chữ")
                                    .size(11.5)
                                    .color(theme::MUTED_FG),
                            );
                            let now = self.mail.options.region;
                            ui.horizontal(|ui| {
                                for (r, shown, name, tip) in [
                                    (
                                        Region::North,
                                        "nghìn, linh",
                                        "Miền Bắc",
                                        "Miền Bắc: một trăm linh năm nghìn đồng",
                                    ),
                                    (
                                        Region::South,
                                        "ngàn, lẻ",
                                        "Miền Nam",
                                        "Miền Nam: một trăm lẻ năm ngàn đồng",
                                    ),
                                ] {
                                    let on = now == r;
                                    let chip = ui.selectable_label(on, shown).on_hover_text(tip);
                                    chip.widget_info(|| {
                                        egui::WidgetInfo::selected(egui::Role::Button, true, on, name)
                                    });
                                    if chip.clicked() {
                                        acts.push(m(MailAct::Region(r)));
                                    }
                                }
                            });
                        });
                    }
                });
            });
            group(ui, "3. Xem trước", |ui| {
                ui.horizontal(|ui| {
                    let on = self.mail.row.is_some();
                    let r = super::tall(ui, Icon::OnePage, "Xem kết quả", has_list, Some(on))
                        .on_hover_text("Xem từng bản với dữ liệu của danh sách; mẫu không đổi")
                        .on_disabled_hover_text(need_list);
                    push(acts, has_list && r.clicked(), m(MailAct::Preview));
                    ui.vertical(|ui| {
                        let at = self
                            .mail
                            .row
                            .and_then(|r| chosen.iter().position(|&x| x == r));
                        ui.horizontal(|ui| {
                            let first = at.is_some_and(|i| i > 0);
                            let last = at.is_some_and(|i| i + 1 < chosen.len());
                            push(acts, nav(ui, "«", "Bản đầu", first), m(MailAct::Ends(false)));
                            push(acts, nav(ui, "‹", "Bản trước", first), m(MailAct::Step(-1)));
                            let shown = match at {
                                Some(i) => format!("Bản {}/{}", i + 1, chosen.len()),
                                None => "Bản –".to_owned(),
                            };
                            // A fixed width, so the buttons after it stay put from copy to copy.
                            ui.add_sized(egui::vec2(64.0, 20.0), egui::Label::new(shown));
                            push(acts, nav(ui, "›", "Bản sau", last), m(MailAct::Step(1)));
                            push(acts, nav(ui, "»", "Bản cuối", last), m(MailAct::Ends(true)));
                        });
                        ui.horizontal(|ui| {
                            let mut text = self.mail.find.clone();
                            let field = ui
                                .add_enabled(
                                    has_list,
                                    egui::TextEdit::singleline(&mut text)
                                        .hint_text("Tìm tên…")
                                        .desired_width(100.0),
                                )
                                .accessible_name("Tìm người nhận")
                                .on_hover_text("Gõ tên hay chữ bất kỳ trong danh sách; Enter tìm tiếp");
                            if field.changed() {
                                acts.push(m(MailAct::Find(text, false)));
                            } else if field.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            {
                                acts.push(m(MailAct::Find(text, true)));
                                field.request_focus();
                            }
                            push(
                                acts,
                                ui.add_enabled(has_list, egui::Button::new("Kiểm tra lỗi"))
                                    .on_hover_text("Tìm trường không có cột và số tiền trống, chưa trộn gì")
                                    .on_disabled_hover_text(need_list)
                                    .clicked(),
                                m(MailAct::Check),
                            );
                        });
                    });
                });
            });
            group(ui, "4. Hoàn tất", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::New, "Trộn ra tài liệu mới", has_list)
                            .on_hover_text("Mỗi người nhận một bản, mỗi bản một trang; mẫu giữ nguyên")
                            .on_disabled_hover_text(need_list)
                            .clicked(),
                        m(MailAct::Merge),
                    );
                    push(
                        acts,
                        named(
                            big(ui, Icon::Save, "Mỗi người một tệp", has_list),
                            "Lưu mỗi người một tệp",
                            has_list,
                        )
                        .on_hover_text("Lưu mỗi người nhận một tệp .docx riêng, đặt tên theo một cột")
                            .on_disabled_hover_text(need_list)
                            .clicked(),
                        m(MailAct::SaveEach),
                    );
                });
            });
        });
    }

    /// Whether the template has an amount in words.
    fn has_words_field(&self) -> bool {
        let suffix = vw_mailmerge::WORDS_SUFFIX.to_lowercase();
        vw_mailmerge::fields(self.session.doc())
            .iter()
            .any(|f| f.to_lowercase().ends_with(&suffix))
    }

    /// Says what would go wrong merging, merging nothing.
    fn check_merge(&mut self, ctx: &egui::Context) {
        let Some((_, list)) = &self.mail.list else {
            return;
        };
        let found = vw_mailmerge::check(self.session.doc(), list, &self.mail.options);
        if found.is_clean() {
            let n = vw_mailmerge::chosen(list, &self.mail.options).len();
            self.say(
                ctx,
                format!("Không thấy lỗi: {n} bản sẵn sàng trộn."),
                false,
            );
            return;
        }
        let mut said = Vec::new();
        if !found.unmatched.is_empty() {
            said.push(format!(
                "Trường chưa có cột trong danh sách: {}.",
                found.unmatched.join(", ")
            ));
        }
        if !found.blanks.is_empty() {
            let rows: Vec<String> = found.blanks.iter().map(|b| b.row.to_string()).collect();
            said.push(format!(
                "Số tiền trống hoặc không phải số ở dòng {}: phần bằng chữ sẽ để trống.",
                rows.join(", ")
            ));
        }
        self.say(ctx, said.join(" "), true);
    }

    /// Writes one .docx for each chosen person into the folder, never over a file there.
    fn save_each_now(&mut self, ctx: &egui::Context, folder: &Path, column: usize) {
        let Some((_, list)) = &self.mail.list else {
            return;
        };
        let each = vw_mailmerge::merge_each(self.session.doc(), list, &self.mail.options);
        let rows: Vec<usize> = each.copies.iter().map(|c| c.row).collect();
        let names = vw_mailmerge::file_names(list, &rows, column);
        let written = (|| -> Result<usize, String> {
            std::fs::create_dir_all(folder).map_err(|e| format!("Không tạo được thư mục: {e}"))?;
            for (copy, name) in each.copies.iter().zip(&names) {
                let mut path = folder.join(format!("{name}.docx"));
                let mut n = 2;
                while path.exists() {
                    path = folder.join(format!("{name} ({n}).docx"));
                    n += 1;
                }
                let bytes = vw_docx::write(&copy.doc).map_err(|e| e.message_vi())?;
                std::fs::write(&path, bytes).map_err(|e| format!("Không ghi được tệp: {e}"))?;
            }
            Ok(each.copies.len())
        })();
        match written {
            Ok(n) => {
                let mut said = format!("Đã lưu {n} tệp vào {}.", folder.display());
                if !each.blanks.is_empty() {
                    let rows: Vec<String> = each.blanks.iter().map(|b| b.row.to_string()).collect();
                    said.push_str(&format!(
                        " Số tiền trống hoặc không phải số ở dòng {}: phần bằng chữ để trống.",
                        rows.join(", ")
                    ));
                }
                self.say(ctx, said, !each.blanks.is_empty());
            }
            Err(e) => self.say(ctx, e, true),
        }
    }

    fn encoding_menu(&self, ui: &mut Ui, now: Encoding, acts: &mut Vec<Action>) {
        let label = |e: Encoding| {
            if Some(e) == self.mail.guessed {
                format!("{} (đề xuất)", e.label())
            } else {
                e.label().to_owned()
            }
        };
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Bảng mã: {}", label(now)))
                    .size(11.5)
                    .color(theme::MUTED_FG),
            );
            let r = ui
                .small_button("Đổi")
                .on_hover_text("Chữ có dấu hiện sai thì đổi bảng mã");
            egui::Popup::menu(&r)
                .id(Id::unique("list-encoding"))
                .show(|ui| {
                    for e in [Encoding::Utf8, Encoding::Windows1258, Encoding::Utf16Le] {
                        if ui.selectable_label(now == e, label(e)).clicked() {
                            acts.push(Action::Mail(MailAct::Encoding(e)));
                            ui.close();
                        }
                    }
                });
        });
    }

    /// The bar under the ribbon: the list named in the document, or the merge result.
    pub(super) fn mail_bar(&mut self, ui: &mut Ui) {
        let show = self.mail.named.is_some() || self.mail.template.is_some();
        if !show {
            return;
        }
        let mut acts = Vec::new();
        egui::Panel::top("mail-bar")
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::PRIMARY_SOFT)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .inner_margin(Margin::symmetric(14, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if let Some(path) = &self.mail.named {
                        ui.label(format!(
                            "Tài liệu này lấy danh sách trộn thư từ {path}. Kết nối nguồn dữ liệu này?"
                        ));
                        if ui.button("Kết nối").clicked() {
                            acts.push(MailAct::Connect(true));
                        }
                        if ui.button("Không").clicked() {
                            acts.push(MailAct::Connect(false));
                        }
                    } else if let Some(t) = &self.mail.template {
                        ui.label(format!("Kết quả trộn thư từ mẫu “{}”.", t.name));
                        if let Some(done) = &self.mail.done {
                            ui.label(RichText::new(done).color(theme::MUTED_FG));
                        }
                        if ui
                            .button("Quay lại mẫu")
                            .on_hover_text("Đóng kết quả, mở lại mẫu với lịch sử hoàn tác của nó")
                            .clicked()
                        {
                            acts.push(MailAct::Back);
                        }
                    }
                });
            });
        let ctx = ui.ctx().clone();
        for a in acts {
            self.mail_act(&ctx, a);
        }
    }

    /// The fields with no column: each mapped to a column or left blank.
    fn mapping_modal(&mut self, ctx: &egui::Context) {
        let (Some(fields), Some((_, list))) = (self.mail.mapping.clone(), self.mail.list.clone())
        else {
            return;
        };
        let mut act = None;
        egui::Modal::new(Id::unique("merge-mapping")).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.heading("Trường chưa có cột");
            ui.add_space(4.0);
            ui.label("Danh sách không có cột trùng tên với các trường dưới đây. Chọn cột thay thế, hoặc để trống.");
            ui.add_space(8.0);
            for f in &fields {
                ui.label(RichText::new(f).strong());
                ui.horizontal_wrapped(|ui| {
                    let now = self.mail.options.map.get(f).cloned().flatten();
                    for c in list.columns.iter().filter(|c| !c.is_empty()) {
                        if ui.selectable_label(now.as_ref() == Some(c), c).clicked() {
                            self.mail.options.map.insert(f.clone(), Some(c.clone()));
                        }
                    }
                    if ui.selectable_label(now.is_none(), "Để trống").clicked() {
                        self.mail.options.map.insert(f.clone(), None);
                    }
                });
                ui.add_space(6.0);
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if super::ai::primary(ui, "Trộn") {
                    act = Some(MailAct::MergeMapped);
                }
                if ui.button("Hủy").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    act = Some(MailAct::CancelMap);
                }
            });
        });
        if let Some(a) = act {
            self.mail_act(ctx, a);
        }
    }

    /// The tab's dialogs: fields with no column, the list, the greeting line, one file each.
    pub(super) fn mail_modals(&mut self, ctx: &egui::Context) {
        self.mapping_modal(ctx);
        self.list_modal(ctx);
        self.greeting_modal(ctx);
        self.each_modal(ctx);
    }

    /// The list: who gets a copy, in what order; a list typed in here is written in it.
    fn list_modal(&mut self, ctx: &egui::Context) {
        let Some(mut e) = self.mail.editing.take() else {
            return;
        };
        let mut done = None;
        let mut save = false;
        egui::Modal::new(Id::unique("merge-list")).show(ctx, |ui| {
            ui.set_width(if e.typed { 640.0 } else { 600.0 });
            ui.heading(if e.fresh {
                "Nhập danh sách mới"
            } else {
                "Danh sách người nhận"
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut e.filter)
                        .hint_text("Tìm trong danh sách")
                        .desired_width(220.0),
                )
                .accessible_name("Tìm trong danh sách");
                let shown = shown_rows(&e);
                if !e.fresh && ui.button("Chọn tất cả").clicked() {
                    for r in &shown {
                        e.skip.remove(r);
                    }
                }
                if !e.fresh
                    && ui
                        .button("Bỏ chọn tất cả")
                        .on_hover_text("Bỏ những người đang hiện; tìm trước để chỉ bỏ một nhóm")
                        .clicked()
                {
                    e.skip.extend(shown);
                }
            });
            ui.add_space(6.0);
            egui::ScrollArea::both()
                .max_height(360.0)
                .auto_shrink([false, true])
                .show(ui, |ui| list_grid(ui, &mut e));
            if e.typed {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Thêm người").clicked() {
                        let width = e.list.columns.len();
                        e.list.rows.push(vec![String::new(); width]);
                    }
                    if ui.button("Thêm cột").clicked() {
                        let n = e.list.columns.len() + 1;
                        e.list.columns.push(format!("Cot{n}"));
                        for r in &mut e.list.rows {
                            r.push(String::new());
                        }
                    }
                    if ui
                        .button("Lưu thành tệp .csv…")
                        .on_hover_text("Để lần sau chọn lại được, hoặc mở bằng Excel")
                        .clicked()
                    {
                        save = true;
                    }
                });
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let all = e.list.rows.len();
                let on = all - e.skip.iter().filter(|r| **r < all).count();
                if super::ai::primary(ui, "Xong") {
                    done = Some(true);
                }
                if ui.button("Hủy").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    done = Some(false);
                }
                ui.label(
                    RichText::new(format!("{on}/{all} người nhận được chọn"))
                        .color(theme::MUTED_FG),
                );
            });
        });
        if save {
            let picked = rfd::FileDialog::new()
                .set_title("Lưu danh sách")
                .add_filter("CSV (*.csv)", &["csv"])
                .set_file_name("danh sách.csv")
                .save_file();
            if let Some(p) = picked {
                let (list, _) = typed_list(&e.list, &e.skip);
                match std::fs::write(&p, vw_mailmerge::write_csv(&list)) {
                    Ok(()) => {
                        self.say(ctx, format!("Đã lưu danh sách vào {}.", p.display()), false)
                    }
                    Err(err) => self.say(ctx, format!("Không ghi được tệp: {err}"), true),
                }
            }
        }
        match done {
            None => self.mail.editing = Some(e),
            Some(false) => {}
            Some(true) => {
                let (list, skip) = if e.typed {
                    typed_list(&e.list, &e.skip)
                } else {
                    (e.list, e.skip)
                };
                let path = match (&self.mail.list, e.typed) {
                    (Some((p, _)), false) => p.clone(),
                    _ => PathBuf::from(TYPED),
                };
                if e.typed {
                    self.mail.typed = true;
                    self.tab = super::Tab::Mailings;
                }
                self.mail.list = Some((path, list));
                self.mail.options.skip = skip;
                self.mail.version += 1;
                self.mail.preview = None;
                let rows = self.mail.chosen();
                self.mail.row = self
                    .mail
                    .row
                    .and_then(|r| rows.iter().find(|x| **x >= r).or(rows.last()).copied());
            }
        }
    }

    fn greeting_modal(&mut self, ctx: &egui::Context) {
        let (Some(mut g), Some((_, list))) = (self.mail.greeting.take(), self.mail.list.clone())
        else {
            self.mail.greeting = None;
            return;
        };
        let mut done = None;
        egui::Modal::new(Id::unique("merge-greeting")).show(ctx, |ui| {
            ui.set_width(480.0);
            ui.heading("Dòng chào");
            ui.add_space(8.0);
            let columns: Vec<&String> = list.columns.iter().filter(|c| !c.is_empty()).collect();
            ui.label(RichText::new("Lời chào").strong());
            ui.horizontal_wrapped(|ui| {
                for o in OPENINGS {
                    if ui.selectable_label(g.opening == o, o).clicked() {
                        g.opening = o;
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Danh xưng").strong());
            ui.horizontal_wrapped(|ui| {
                for t in TITLES {
                    if ui.selectable_label(g.title == Title::Fixed(t), t).clicked() {
                        g.title = Title::Fixed(t);
                    }
                }
                for c in &columns {
                    let on = g.title == Title::Column((*c).clone());
                    if ui
                        .selectable_label(on, format!("«{c}»"))
                        .on_hover_text("Lấy danh xưng từ cột này")
                        .clicked()
                    {
                        g.title = Title::Column((*c).clone());
                    }
                }
                if ui
                    .selectable_label(g.title == Title::None, "Không có")
                    .clicked()
                {
                    g.title = Title::None;
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Tên lấy từ cột").strong());
            ui.horizontal_wrapped(|ui| {
                for c in &columns {
                    let on = g.name.as_ref() == Some(*c);
                    if ui.selectable_label(on, c.as_str()).clicked() {
                        g.name = Some((*c).clone());
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Dấu câu").strong());
            ui.horizontal_wrapped(|ui| {
                for (k, label, tip) in [
                    (Mark::Comma, "Dấu phẩy", "Kính gửi Ông/Bà …,"),
                    (Mark::Colon, "Dấu hai chấm", "Kính gửi: Ông/Bà …"),
                    (Mark::None, "Không dấu", "Kính gửi Ông/Bà …"),
                ] {
                    if ui
                        .selectable_label(g.mark == k, label)
                        .on_hover_text(tip)
                        .clicked()
                    {
                        g.mark = k;
                    }
                }
            });
            ui.add_space(10.0);
            let first = vw_mailmerge::chosen(&list, &self.mail.options)
                .first()
                .copied();
            egui::Frame::new()
                .fill(theme::MUTED)
                .corner_radius(4)
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Xem trước").size(11.5).color(theme::MUTED_FG));
                    ui.label(g.line(&list, first));
                });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if super::ai::primary_if(ui, "Chèn", g.name.is_some()) {
                    done = Some(true);
                }
                if ui.button("Hủy").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    done = Some(false);
                }
            });
        });
        match done {
            None => self.mail.greeting = Some(g),
            Some(false) => {}
            Some(true) => {
                let put = self.editor.insert_pieces(&mut self.session, &g.pieces());
                if let Err(e) = put {
                    self.say(ctx, e.message_vi(), true);
                }
                self.focus_page = true;
            }
        }
    }

    fn each_modal(&mut self, ctx: &egui::Context) {
        let (Some(mut each), Some((_, list))) = (self.mail.each.take(), self.mail.list.clone())
        else {
            self.mail.each = None;
            return;
        };
        let mut done = None;
        egui::Modal::new(Id::unique("merge-each")).show(ctx, |ui| {
            ui.set_width(500.0);
            ui.heading("Lưu mỗi người một tệp");
            ui.add_space(8.0);
            ui.label(RichText::new("Thư mục").strong());
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut each.folder).desired_width(380.0))
                    .accessible_name("Thư mục lưu");
                if ui.button("Đổi…").clicked() {
                    let picked = rfd::FileDialog::new()
                        .set_title("Chọn thư mục lưu")
                        .pick_folder();
                    if let Some(p) = picked {
                        each.folder = p.display().to_string();
                    }
                }
            });
            ui.add_space(6.0);
            ui.label(RichText::new("Đặt tên tệp theo cột").strong());
            ui.horizontal_wrapped(|ui| {
                for (i, c) in list.columns.iter().enumerate() {
                    if !c.is_empty() && ui.selectable_label(each.column == i, c).clicked() {
                        each.column = i;
                    }
                }
            });
            let rows = vw_mailmerge::chosen(&list, &self.mail.options);
            if let Some(first) = vw_mailmerge::file_names(&list, &rows, each.column).first() {
                ui.label(
                    RichText::new(format!("{} tệp, ví dụ “{first}.docx”", rows.len()))
                        .size(11.5)
                        .color(theme::MUTED_FG),
                );
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let ready = !each.folder.trim().is_empty() && !rows.is_empty();
                if super::ai::primary_if(ui, "Lưu", ready) {
                    done = Some(true);
                }
                if ui.button("Hủy").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    done = Some(false);
                }
            });
        });
        match done {
            None => self.mail.each = Some(each),
            Some(false) => {}
            Some(true) => {
                let folder = PathBuf::from(each.folder.trim());
                self.save_each_now(ctx, &folder, each.column);
            }
        }
    }

    /// Lists dropped on the window are chosen as the mail merge list.
    pub(super) fn take_dropped_lists(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_owned())
                .filter(|p| is_list(p))
                .collect()
        });
        if let Some(p) = dropped.last() {
            self.load_list(ctx, p, None);
        }
    }
}

/// A small arrow button to step through the copies, named for the people who cannot see it.
fn nav(ui: &mut Ui, arrow: &str, name: &str, enabled: bool) -> bool {
    let r = ui
        .add_enabled(
            enabled,
            egui::Button::new(arrow).min_size(egui::vec2(20.0, 20.0)),
        )
        .on_hover_text(name);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    r.clicked()
}

/// The rows a list dialog shows: those with the text looked for.
fn shown_rows(e: &Editing) -> Vec<usize> {
    let wanted = e.filter.trim();
    (0..e.list.rows.len())
        .filter(|&r| {
            wanted.is_empty()
                || e.list.rows[r]
                    .iter()
                    .any(|v| !vs_text_vi::find(v, wanted, vs_text_vi::Marks::Drop).is_empty())
        })
        .collect()
}

/// A list typed in, without the rows left all blank and with its column names trimmed, and
/// the rows left out where they went.
fn typed_list(list: &List, skip: &BTreeSet<usize>) -> (List, BTreeSet<usize>) {
    let kept: Vec<usize> = (0..list.rows.len())
        .filter(|&r| list.rows[r].iter().any(|v| !v.trim().is_empty()))
        .collect();
    let typed = List {
        columns: list.columns.iter().map(|c| c.trim().to_owned()).collect(),
        rows: kept.iter().map(|&r| list.rows[r].clone()).collect(),
        encoding: None,
    };
    let skip = kept
        .iter()
        .enumerate()
        .filter(|(_, r)| skip.contains(r))
        .map(|(new, _)| new)
        .collect();
    (typed, skip)
}

/// The table of a list dialog: a box to choose each row, the columns to sort by, and for a
/// list typed in here, fields to write names and values in.
fn list_grid(ui: &mut Ui, e: &mut Editing) {
    let shown = shown_rows(e);
    egui::Grid::new("merge-list-grid")
        .striped(true)
        .spacing(egui::vec2(10.0, 4.0))
        .show(ui, |ui| {
            if !e.fresh {
                ui.label("");
            }
            let mut sort_by = None;
            for (i, c) in e.list.columns.iter_mut().enumerate() {
                if e.typed {
                    ui.add(egui::TextEdit::singleline(c).desired_width(150.0))
                        .accessible_name(format!("Tên cột {}", i + 1));
                } else {
                    ui.horizontal(|ui| {
                        let r = ui
                            .add(egui::Button::new(RichText::new(c.as_str()).strong()).frame(false))
                            .on_hover_text("Bấm để xếp theo cột này");
                        if r.clicked() {
                            sort_by = Some(i);
                        }
                        if let Some((col, up)) = e.sorted
                            && col == i
                        {
                            sort_arrow(ui, up);
                        }
                    });
                }
            }
            ui.end_row();
            if let Some(i) = sort_by {
                let up = e.sorted != Some((i, true));
                let mut options = Options {
                    skip: std::mem::take(&mut e.skip),
                    ..Options::default()
                };
                vw_mailmerge::sort(&mut e.list, &mut options, i, up);
                e.skip = options.skip;
                e.sorted = Some((i, up));
                // The rows moved: this frame's view is the old one, the next shows them.
                return;
            }
            let columns = e.list.columns.clone();
            for r in shown {
                if !e.fresh {
                    let mut on = !e.skip.contains(&r);
                    let who = e.list.rows[r]
                        .iter()
                        .find(|v| !v.trim().is_empty())
                        .cloned()
                        .unwrap_or_else(|| format!("dòng {}", r + 1));
                    let resp = ui.checkbox(&mut on, "");
                    resp.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::Role::CheckBox,
                            true,
                            on,
                            format!("Chọn {who}"),
                        )
                    });
                    if resp.changed() {
                        if on {
                            e.skip.remove(&r);
                        } else {
                            e.skip.insert(r);
                        }
                    }
                }
                for (c, name) in columns.iter().enumerate() {
                    let Some(value) = e.list.rows[r].get_mut(c) else {
                        ui.label("");
                        continue;
                    };
                    if e.typed {
                        ui.add(egui::TextEdit::singleline(value).desired_width(150.0))
                            .accessible_name(format!("{name}, dòng {}", r + 1));
                    } else {
                        ui.label(value.as_str());
                    }
                }
                ui.end_row();
            }
        });
}

/// A small triangle beside the column sorted by: up for A to Z.
fn sort_arrow(ui: &mut Ui, up: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
    let c = rect.center();
    let (tip, base) = if up { (-3.5, 3.0) } else { (3.5, -3.0) };
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            c + egui::vec2(0.0, tip),
            c + egui::vec2(4.0, base),
            c + egui::vec2(-4.0, base),
        ],
        theme::MUTED_FG,
        Stroke::NONE,
    ));
}

/// A ribbon button whose name for screen readers says more than its short label.
fn named(r: egui::Response, name: &str, enabled: bool) -> egui::Response {
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    r
}
