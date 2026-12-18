//! The "Gửi thư" tab: a recipient list, merge fields at the caret, each copy previewed in
//! place, and the merge into a new document one copy a page (WRD-F8.1, WRD-F8.2). Reading lists
//! and merging are in `vw-mailmerge`; fields go in through the engine's `merge.insert_field`.
//!
//! A list named inside a document is not read until the person says so (WRD-SEC-08).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Id, Margin, RichText, Stroke, Ui};
use vs_text_vi::Region;
use vw_engine::Session;
use vw_mailmerge::{Encoding, List, Options};

use super::{Action, VietWordApp, big, big_on, group, push, theme};
use crate::editor::Editor;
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
    name: String,
}

/// One copy shown in place of the template.
pub(super) struct Preview {
    /// The template version, row and region it was made for.
    key: (u64, u64, usize, Region),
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
                    None => Some(0),
                };
            }
            MailAct::Step(by) => {
                let rows = self.mail.list.as_ref().map_or(0, |(_, l)| l.rows.len());
                if let Some(r) = self.mail.row.as_mut() {
                    *r = r.saturating_add_signed(by).min(rows.saturating_sub(1));
                }
            }
            MailAct::Merge => {
                let Some((_, list)) = &self.mail.list else {
                    return;
                };
                let by_name = Options {
                    map: BTreeMap::new(),
                    region: self.mail.options.region,
                    skip: self.mail.options.skip.clone(),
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
        let path = self.path.take();
        self.set_document(merged.doc, None);
        self.mail.template = Some(Template {
            session,
            path,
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
        let key = (opened, template.version(), row, mail.options.region);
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
        ui.horizontal(|ui| {
            group(ui, "Danh sách người nhận", |ui| {
                ui.horizontal(|ui| {
                    push(
                        acts,
                        big(ui, Icon::Table, "Chọn danh sách", true)
                            .on_hover_text(
                                "Chọn tệp .xlsx hoặc .csv; dòng đầu là tên cột. Có thể kéo tệp thả vào cửa sổ.",
                            )
                            .clicked(),
                        m(MailAct::Choose),
                    );
                    ui.vertical(|ui| {
                        ui.set_max_width(300.0);
                        match &list {
                            None => {
                                ui.label(RichText::new("Chưa chọn danh sách").color(theme::MUTED_FG));
                            }
                            Some((path, l)) => {
                                let name = path
                                    .file_name()
                                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                                ui.add(
                                    egui::Label::new(format!("{name}: {} người nhận", l.rows.len()))
                                        .truncate(),
                                );
                                if let Some(first) = l.rows.first() {
                                    let shown: Vec<&str> =
                                        first.iter().map(String::as_str).take(4).collect();
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!("Dòng đầu: {}", shown.join(" · ")))
                                                .size(11.5)
                                                .color(theme::MUTED_FG),
                                        )
                                        .truncate(),
                                    );
                                }
                                if let Some(e) = l.encoding {
                                    self.encoding_menu(ui, e, acts);
                                }
                            }
                        }
                    });
                });
            });
            group(ui, "Trường trộn", |ui| {
                let r = big(ui, Icon::Label, "Chèn trường", has_list)
                    .on_hover_text("Chèn một cột của danh sách tại con trỏ")
                    .on_disabled_hover_text("Chọn danh sách trước");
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
            });
            group(ui, "Đọc số tiền", |ui| {
                let now = self.mail.options.region;
                for (r, label) in [(Region::North, "Miền Bắc"), (Region::South, "Miền Nam")] {
                    let tip = match r {
                        Region::North => "linh, nghìn: một trăm linh năm nghìn",
                        Region::South => "lẻ, ngàn: một trăm lẻ năm ngàn",
                    };
                    if ui.selectable_label(now == r, label).on_hover_text(tip).clicked() {
                        acts.push(m(MailAct::Region(r)));
                    }
                }
            });
            group(ui, "Xem trước", |ui| {
                ui.horizontal(|ui| {
                    let on = self.mail.row.is_some();
                    let r = big_on(ui, Icon::OnePage, "Xem kết quả", on)
                        .on_hover_text("Xem từng bản với dữ liệu của danh sách; mẫu không đổi");
                    push(acts, has_list && r.clicked(), m(MailAct::Preview));
                    if let (Some(row), Some((_, l))) = (self.mail.row, &list) {
                        ui.vertical(|ui| {
                            ui.label(format!("Bản {}/{}", row + 1, l.rows.len()));
                            ui.horizontal(|ui| {
                                push(
                                    acts,
                                    ui.add_enabled(row > 0, egui::Button::new("Bản trước"))
                                        .clicked(),
                                    m(MailAct::Step(-1)),
                                );
                                push(
                                    acts,
                                    ui.add_enabled(row + 1 < l.rows.len(), egui::Button::new("Bản sau"))
                                        .clicked(),
                                    m(MailAct::Step(1)),
                                );
                            });
                        });
                    }
                });
            });
            group(ui, "Hoàn tất", |ui| {
                push(
                    acts,
                    big(ui, Icon::New, "Trộn ra tài liệu mới", has_list)
                        .on_hover_text("Mỗi người nhận một bản, mỗi bản một trang; mẫu giữ nguyên")
                        .on_disabled_hover_text("Chọn danh sách trước")
                        .clicked(),
                    m(MailAct::Merge),
                );
            });
        });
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
    pub(super) fn mapping_modal(&mut self, ctx: &egui::Context) {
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
