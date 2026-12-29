//! Opening, saving and exporting the document, and the files opened lately.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::epaint::text::{FontDefinitions, LayoutJob};
use eframe::egui::{self, Galley, RichText, Ui, ViewportCommand};
use vw_engine::Session;
use vw_layout::Typeset;
use vw_layout::page::Layout;

use super::{Action, Note, Then, VietWordApp, big, group, push, word_count};
use crate::editor::{Editor, blank_document};
use crate::files::{ends_in, with_ending};
use crate::icons::Icon;
use crate::theme::{self, Fonts};

/// The window's own fonts, so a page on paper has the lines of the page on screen.
struct Screen<'a> {
    ctx: &'a egui::Context,
    fonts: &'a Fonts,
    files: FontDefinitions,
}

impl Typeset for Screen<'_> {
    fn shape(&mut self, job: LayoutJob) -> Arc<Galley> {
        self.ctx.fonts_mut(|f| f.layout_job(job))
    }

    fn fonts(&self) -> &Fonts {
        self.fonts
    }

    fn definitions(&self) -> &FontDefinitions {
        &self.files
    }
}

impl VietWordApp {
    pub(super) fn doc_name(&self) -> String {
        let file = self.path.as_deref().or(self.source.as_deref());
        file.and_then(Path::file_stem).map_or_else(
            || "Tài liệu mới".to_owned(),
            |s| s.to_string_lossy().into_owned(),
        )
    }

    /// The folder the document came from, to propose for a new file.
    fn folder(&self) -> Option<&Path> {
        let file = self.path.as_deref().or(self.source.as_deref())?;
        file.parent().filter(|p| p.is_dir())
    }

    pub(super) fn new_document(&mut self) {
        self.set_document(blank_document(), None);
    }

    pub(super) fn set_document(&mut self, doc: vw_doc::Document, path: Option<PathBuf>) {
        self.session = Session::new(doc);
        self.editor = Editor::new(self.session.doc());
        self.path = path;
        self.source = None;
        self.opened += 1;
        // A proposal for the old document has no place in this one.
        self.assistant.discard();
        self.page.reveal_caret();
        // Nor a merge result's template, a preview or a list named in the old one.
        self.mail.template = None;
        self.mail.row = None;
        self.mail.preview = None;
        self.mail.close_dialogs();
        self.mail.named = None;
    }

    fn open_dialog(&mut self, ctx: &egui::Context) {
        if let Some(p) = self.choose.open() {
            self.open_path(&p, ctx.input(|i| i.time));
        }
    }

    pub(super) fn open_path(&mut self, p: &Path, now: f64) {
        let (text, error) = match self.load(p) {
            Ok(lost) => (opened(p, lost.as_deref()), false),
            Err(e) => (e, true),
        };
        self.note = Some(Note {
            text,
            error,
            at: now,
        });
    }

    /// Opens a file in place of the document, whoever asked. For one that is not a .docx, gives
    /// what of it did not come along. The error is in Vietnamese, and then nothing changed.
    pub(super) fn load(&mut self, p: &Path) -> Result<Option<Vec<String>>, String> {
        let bytes = std::fs::read(p).map_err(|e| format!("Không đọc được tệp: {e}"))?;
        let (mut doc, merge_source, lost) = if vw_import::kind(&bytes).is_some() {
            let read = vw_import::read(&bytes).map_err(|e| e.message_vi().to_owned())?;
            (read.doc, None, Some(read.notes))
        } else {
            let read = vw_docx::read(&bytes).map_err(|e| e.message_vi())?;
            (read.doc, read.merge_source, None)
        };
        if doc.paragraphs().next().is_none() {
            doc.push_paragraph("", None);
        }
        if lost.is_some() {
            // Only read: saving makes a .docx, and the file stays as it is (WRD-F10.5).
            self.set_document(doc, None);
            self.source = Some(p.to_owned());
        } else {
            self.set_document(doc, Some(p.to_owned()));
        }
        // Asked about, never read here (WRD-SEC-08).
        self.mail.named = merge_source;
        self.recent.add(p);
        Ok(lost)
    }

    /// Writes the document to a file, whoever asked.
    pub(super) fn store(&mut self, p: &Path) -> Result<(), String> {
        let options = vw_docx::WriteOptions {
            heading_pages: self.page.heading_pages.clone(),
        };
        let bytes =
            vw_docx::write_with(self.session.doc(), &options).map_err(|e| e.message_vi())?;
        std::fs::write(p, bytes).map_err(|e| not_written(&e))?;
        self.session.mark_saved();
        self.path = Some(p.to_owned());
        self.source = None;
        self.recent.add(p);
        Ok(())
    }

    /// Whether the document is in a file now.
    pub(super) fn save(&mut self, ctx: &egui::Context) -> bool {
        match self.path.clone() {
            Some(p) => self.write_to(ctx, &p),
            None => self.save_as(ctx),
        }
    }

    /// Whether the document is in a file now; a PDF is a copy to hand out, not the document.
    pub(super) fn save_as(&mut self, ctx: &egui::Context) -> bool {
        let name = format!("{}.docx", self.doc_name());
        let Some(picked) = self.choose.save(self.folder(), &name) else {
            return false;
        };
        if ends_in(&picked, "pdf") {
            self.export_to(ctx, &picked);
            return false;
        }
        // An old .doc is not written over: what is saved is a .docx.
        let p = if ends_in(&picked, "doc") {
            picked.with_extension("docx")
        } else {
            with_ending(&picked, "docx")
        };
        if self.taken(ctx, &picked, &p) {
            return false;
        }
        self.write_to(ctx, &p)
    }

    /// Says so when the name completed here is of a file the dialog did not ask about.
    fn taken(&mut self, ctx: &egui::Context, picked: &Path, p: &Path) -> bool {
        let taken = picked != p && p.exists() && self.path.as_deref() != Some(p);
        if taken {
            let text = format!("{} đã có. Hãy chọn tên khác.", p.display());
            self.say(ctx, text, true);
        }
        taken
    }

    fn write_to(&mut self, ctx: &egui::Context, p: &Path) -> bool {
        match self.store(p) {
            Ok(()) => {
                self.say(ctx, format!("Đã lưu {}", p.display()), false);
                true
            }
            Err(e) => {
                self.say(ctx, e, true);
                false
            }
        }
    }

    // ---- PDF

    /// "Xuất PDF": asks where, then writes every page.
    pub(super) fn export(&mut self, ctx: &egui::Context) {
        let from_pdf = self.source.as_deref().is_some_and(|s| ends_in(s, "pdf"));
        let name = if from_pdf {
            // Next to the PDF the text came from, not over it.
            format!("{} - đã sửa.pdf", self.doc_name())
        } else {
            format!("{}.pdf", self.doc_name())
        };
        let Some(picked) = self.choose.export(self.folder(), &name) else {
            return;
        };
        let p = with_ending(&picked, "pdf");
        if !self.taken(ctx, &picked, &p) {
            self.export_to(ctx, &p);
        }
    }

    fn export_to(&mut self, ctx: &egui::Context, p: &Path) {
        let options = vw_pdf::Options {
            title: self.doc_name(),
            ..Default::default()
        };
        let done = self
            .pdf(ctx, &options)
            .and_then(|bytes| std::fs::write(p, bytes).map_err(|e| not_written(&e)));
        match done {
            Ok(()) => self.say(ctx, format!("Đã xuất PDF {}", p.display()), false),
            Err(e) => self.say(ctx, e, true),
        }
    }

    /// The pages on screen, or some of them, as a PDF.
    pub(super) fn pdf(
        &mut self,
        ctx: &egui::Context,
        options: &vw_pdf::Options,
    ) -> Result<Vec<u8>, String> {
        let mut screen = Screen {
            ctx,
            fonts: &self.fonts,
            files: ctx.fonts(|f| f.definitions().clone()),
        };
        let shown = Self::preview_of(&mut self.mail, &self.session, self.opened);
        let doc = shown.map_or(self.session.doc(), |p| p.session.doc());
        let layout = Layout::build(&mut |job| screen.shape(job), doc, &self.fonts, self.zoom);
        vw_pdf::write(&mut screen, doc, &layout, options).map_err(|e| e.message_vi())
    }

    // ---- what waits for the save prompt

    /// Goes on, once unsaved changes are saved or given up.
    pub(super) fn unless_unsaved(&mut self, ctx: &egui::Context, then: Then) {
        if self.session.is_dirty() {
            self.confirm = Some(then);
        } else {
            self.proceed(ctx, then);
        }
    }

    pub(super) fn proceed(&mut self, ctx: &egui::Context, then: Then) {
        match then {
            Then::New => self.new_document(),
            Then::Open => self.open_dialog(ctx),
            Then::Recent(p) => {
                if p.exists() {
                    self.open_path(&p, ctx.input(|i| i.time));
                } else {
                    self.recent.remove(&p);
                    let text = format!("{} không còn ở chỗ cũ.", p.display());
                    self.say(ctx, text, true);
                }
            }
            Then::Template => self.back_to_template(),
            Then::Exit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    // ---- the "Tệp" tab

    pub(super) fn file_ribbon(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            group(ui, "Tài liệu", |ui| {
                ui.horizontal(|ui| {
                    for (icon, label, tip, a) in [
                        (Icon::New, "Mới", "Tài liệu mới (Ctrl+N)", Action::New),
                        (
                            Icon::Open,
                            "Mở…",
                            "Mở tệp .docx, .doc hoặc .pdf (Ctrl+O)",
                            Action::Open,
                        ),
                    ] {
                        let r = big(ui, icon, label, true).on_hover_text(tip);
                        push(acts, r.clicked(), a);
                    }
                    self.recent_button(ui, acts);
                    for (icon, label, tip, a) in [
                        (Icon::Save, "Lưu", "Lưu (Ctrl+S)", Action::Save),
                        (
                            Icon::SaveAs,
                            "Lưu thành…",
                            "Lưu thành tệp .docx hoặc .pdf khác (Ctrl+Shift+S)",
                            Action::SaveAs,
                        ),
                    ] {
                        let r = big(ui, icon, label, true).on_hover_text(tip);
                        push(acts, r.clicked(), a);
                    }
                });
            });
            group(ui, "Xuất bản", |ui| {
                ui.horizontal(|ui| {
                    let r = big(ui, Icon::Pdf, "Xuất PDF", true)
                        .on_hover_text("Lưu một bản PDF giống hệt các trang trên màn hình");
                    push(acts, r.clicked(), Action::Export);
                    let r =
                        big(ui, Icon::Print, "In", true).on_hover_text("Xem trước và in (Ctrl+P)");
                    push(acts, r.clicked(), Action::Print);
                });
            });
            group(ui, "Cửa sổ", |ui| {
                let r = big(ui, Icon::Close, "Thoát", true).on_hover_text("Đóng VietWord");
                push(acts, r.clicked(), Action::Exit);
            });
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(self.doc_name())
                        .strong()
                        .color(theme::HEADING),
                );
                let where_ = match (&self.path, &self.source) {
                    (Some(p), _) => p.display().to_string(),
                    (None, Some(p)) => format!("Mở từ {}; lưu thành .docx", p.display()),
                    (None, None) => "Chưa lưu vào tệp nào".to_owned(),
                };
                ui.label(RichText::new(where_).size(12.5).color(theme::MUTED_FG));
                ui.label(
                    RichText::new(format!(
                        "{} đoạn · {} từ · định dạng .docx",
                        self.session.doc().paragraphs().count(),
                        word_count(self.session.doc())
                    ))
                    .size(12.5)
                    .color(theme::MUTED_FG),
                );
            });
        });
    }

    /// "Gần đây": the files opened lately, each by its name and then its folder.
    fn recent_button(&mut self, ui: &mut Ui, acts: &mut Vec<Action>) {
        let r = big(ui, Icon::Recent, "Gần đây", true).on_hover_text("Mở lại tệp mở gần đây");
        if r.clicked() {
            self.recent.reload();
        }
        egui::Popup::menu(&r)
            .id(egui::Id::unique("recent"))
            .show(|ui| {
                ui.set_min_width(320.0);
                let files = self.recent.files();
                if files.is_empty() {
                    ui.label(RichText::new("Chưa có tệp nào").color(theme::MUTED_FG));
                    return;
                }
                for p in files {
                    let name = p.file_name().unwrap_or(p.as_os_str()).to_string_lossy();
                    let r = ui
                        .button(name.as_ref())
                        .on_hover_text(p.display().to_string());
                    if let Some(folder) = p.parent() {
                        ui.label(
                            RichText::new(format!("   {}", folder.display()))
                                .size(11.5)
                                .color(theme::MUTED_FG),
                        );
                    }
                    if r.clicked() {
                        acts.push(Action::Recent(p.clone()));
                        ui.close();
                    }
                }
                ui.separator();
                if ui.button("Xóa danh sách này").clicked() {
                    acts.push(Action::ForgetRecent);
                    ui.close();
                }
            });
    }
}

/// What to say of a file just opened: for one that is not a .docx, how it is saved and what of
/// it stayed behind.
fn opened(p: &Path, lost: Option<&[String]>) -> String {
    let Some(lost) = lost else {
        return format!("Đã mở {}", p.display());
    };
    let name = p.file_name().unwrap_or(p.as_os_str()).to_string_lossy();
    let mut text = format!("Đã mở {name}. Khi lưu, VietWord tạo tệp .docx mới.");
    if !lost.is_empty() {
        text.push_str(&format!(" Chưa lấy được: {}.", lost.join(", ")));
    }
    text
}

fn not_written(e: &std::io::Error) -> String {
    format!("Không ghi được tệp: {e}. Nếu tệp đang mở ở ứng dụng khác, hãy đóng ở đó rồi thử lại.")
}
