//! "In": the settings on one side, the sheets as the printer will get them on the other
//! (WRD-F10.7). Listing printers and printing run on threads of their own, so a sleeping
//! printer never holds the window.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Color32, Id, Key, Margin, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui,
    vec2,
};
use vw_pdf::PerSheet;

use super::{PAPERS, VietWordApp};
use crate::printing::{Job, Printer, Printing, Sides};
use crate::theme;

const PREVIEW: egui::Vec2 = vec2(400.0, 480.0);
/// The size of each of [`PAPERS`], in millimetres.
const PAPERS_MM: [(f32, f32); PAPERS.len()] = [
    (210.0, 297.0),
    (297.0, 420.0),
    (148.0, 210.0),
    (215.9, 279.4),
    (215.9, 355.6),
];

const SIDES: [(Sides, &str); 3] = [
    (Sides::One, "In một mặt"),
    (Sides::LongEdge, "In hai mặt, lật theo cạnh dài"),
    (Sides::ShortEdge, "In hai mặt, lật theo cạnh ngắn"),
];

/// What the pages to print are made from; made again when any of it changes.
#[derive(Clone, PartialEq)]
struct Wanted {
    range: String,
    per_sheet: PerSheet,
    /// One of [`PAPERS`]; None for the document's own.
    paper: Option<usize>,
    comments: bool,
}

/// The PDF for the printer, and the sheet of it on show.
struct Made {
    pdf: Vec<u8>,
    sheets: usize,
    paper_mm: (f32, f32),
    shown: Option<(usize, TextureHandle)>,
}

struct Dialog {
    /// None while they are looked for.
    printers: Option<Result<Vec<Printer>, String>>,
    found: Receiver<Result<Vec<Printer>, String>>,
    printer: usize,
    copies: u16,
    sides: Sides,
    wanted: Wanted,
    made: Option<(Wanted, Result<Made, String>)>,
    sheet: usize,
}

/// A job on its way to a printer.
struct Sending {
    answer: Receiver<Result<(), String>>,
    thread: JoinHandle<()>,
    said: String,
}

/// Printing in this window: the dialog while it is open, and the jobs on their way.
pub(super) struct Print {
    system: Arc<dyn Printing>,
    dialog: Option<Box<Dialog>>,
    sending: Vec<Sending>,
}

impl Print {
    pub fn new(system: Arc<dyn Printing>) -> Print {
        Print {
            system,
            dialog: None,
            sending: Vec::new(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.dialog.is_some()
    }

    /// Lets jobs on their way reach the printer before the program ends, but not for ever.
    pub fn finish(&mut self) {
        let until = Instant::now() + Duration::from_secs(120);
        for job in self.sending.drain(..) {
            while !job.thread.is_finished() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

impl Dialog {
    fn printer(&self) -> Option<&Printer> {
        self.printers.as_ref()?.as_ref().ok()?.get(self.printer)
    }

    /// Whether the pages made are those now asked for, and there is a printer for them.
    fn is_ready(&self) -> bool {
        let made = |(w, made): &(Wanted, Result<Made, String>)| *w == self.wanted && made.is_ok();
        self.printer().is_some() && self.made.as_ref().is_some_and(made)
    }
}

impl VietWordApp {
    pub(super) fn open_print(&mut self, ctx: &egui::Context) {
        let (tell, found) = channel();
        let (system, repaint) = (Arc::clone(&self.print.system), ctx.clone());
        std::thread::spawn(move || {
            let _ = tell.send(system.printers());
            repaint.request_repaint();
        });
        self.print.dialog = Some(Box::new(Dialog {
            printers: None,
            found,
            printer: 0,
            copies: 1,
            sides: Sides::One,
            wanted: Wanted {
                range: String::new(),
                per_sheet: PerSheet::One,
                paper: None,
                comments: false,
            },
            made: None,
            sheet: 0,
        }));
    }

    pub(super) fn print_modal(&mut self, ctx: &egui::Context) {
        self.hear_from_printers(ctx);
        let Some(mut d) = self.print.dialog.take() else {
            return;
        };
        if d.printers.is_none()
            && let Ok(found) = d.found.try_recv()
        {
            let all = found.as_deref().unwrap_or_default();
            d.printer = all.iter().position(|p| p.default).unwrap_or(0);
            d.printers = Some(found);
        }
        if d.made.as_ref().is_none_or(|(w, _)| *w != d.wanted) {
            let made = self.pages_to_print(ctx, &d.wanted);
            d.made = Some((d.wanted.clone(), made));
            d.sheet = 0;
        }
        let (mut send, mut cancel) = (false, false);
        // Esc closes an open list first.
        let in_list = egui::Popup::is_any_open(ctx);
        let pages = self.pages;
        let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(Margin::same(20));
        egui::Modal::new(Id::unique("print"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                ui.heading("In");
                ui.add_space(4.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(PREVIEW.x);
                        preview(ui, &mut d);
                    });
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.set_width(350.0);
                        settings(ui, &mut d, pages);
                        ui.add_space(12.0);
                        let ready = d.is_ready();
                        ui.horizontal(|ui| {
                            let ink = if ready {
                                Color32::WHITE
                            } else {
                                theme::MUTED_FG
                            };
                            let button =
                                egui::Button::new(RichText::new("Gửi tới máy in").color(ink))
                                    .min_size(vec2(120.0, 30.0));
                            let button = if ready {
                                button.fill(theme::PRIMARY)
                            } else {
                                button
                            };
                            send = ui.add_enabled(ready, button).clicked();
                            cancel = ui.button("Hủy").clicked();
                        });
                    });
                });
                cancel |= !in_list && ui.input(|i| i.key_pressed(Key::Escape));
            });
        if send {
            self.send_job(ctx, *d);
        } else if !cancel {
            self.print.dialog = Some(d);
        }
        self.focus_page = !self.print.is_open();
    }

    /// The pages asked for, as the printer gets them.
    fn pages_to_print(&mut self, ctx: &egui::Context, w: &Wanted) -> Result<Made, String> {
        let options = vw_pdf::Options {
            pages: Some(vw_pdf::page_range(&w.range, self.pages)?),
            per_sheet: w.per_sheet,
            paper_mm: w.paper.and_then(|p| PAPERS_MM.get(p)).copied(),
            comments: w.comments,
            title: self.doc_name(),
        };
        let pdf = self.pdf(ctx, &options)?;
        let mm = 25.4 / 72.0;
        let (sheets, paper) = vw_pdf::page_count(&pdf)
            .zip(vw_pdf::page_size(&pdf))
            .ok_or("Không tạo được trang để in.")?;
        Ok(Made {
            pdf,
            sheets,
            paper_mm: (paper.0 * mm, paper.1 * mm),
            shown: None,
        })
    }

    fn send_job(&mut self, ctx: &egui::Context, d: Dialog) {
        let printer = d.printer().map(|p| p.name.clone());
        let (Some(printer), Some((_, Ok(made)))) = (printer, d.made) else {
            return;
        };
        let said = format!("Đã gửi {} tờ tới máy in {printer}.", made.sheets);
        self.say(ctx, format!("Đang gửi tới máy in {printer}…"), false);
        let job = Job {
            printer,
            title: self.doc_name(),
            pdf: made.pdf,
            copies: d.copies,
            sides: d.sides,
            paper_mm: made.paper_mm,
        };
        let (tell, answer) = channel();
        let (system, repaint) = (Arc::clone(&self.print.system), ctx.clone());
        let thread = std::thread::spawn(move || {
            let _ = tell.send(system.print(&job));
            repaint.request_repaint();
        });
        self.print.sending.push(Sending {
            answer,
            thread,
            said,
        });
    }

    /// Says how the jobs on their way ended.
    fn hear_from_printers(&mut self, ctx: &egui::Context) {
        let mut heard = Vec::new();
        self.print.sending.retain(|job| {
            let end = match job.answer.try_recv() {
                Err(TryRecvError::Empty) => return true,
                Ok(end) => end,
                Err(TryRecvError::Disconnected) => Err("Không in được: lỗi hệ thống in.".into()),
            };
            heard.push(end.map(|()| job.said.clone()));
            false
        });
        for end in heard {
            match end {
                Ok(said) => self.say(ctx, said, false),
                Err(why) => self.say(ctx, why, true),
            }
        }
    }
}

/// The sheet on show and the way to the others.
fn preview(ui: &mut Ui, d: &mut Dialog) {
    let (area, _) = ui.allocate_exact_size(PREVIEW, Sense::hover());
    ui.painter().rect_filled(area, 6, theme::CANVAS);
    let made = match &mut d.made {
        Some((_, Ok(made))) => made,
        _ => return,
    };
    d.sheet = d.sheet.min(made.sheets.saturating_sub(1));
    let (w, h) = made.paper_mm;
    let room = area.shrink(14.0).size();
    let fit = (room.x / w).min(room.y / h);
    let paper = Rect::from_center_size(area.center(), vec2(w * fit, h * fit));
    if made.shown.as_ref().is_none_or(|(k, _)| *k != d.sheet) {
        let dots = paper.width() * ui.ctx().pixels_per_point();
        // Twice as fine, so small text can still be told apart.
        let seen = vw_pdf::render(&made.pdf, d.sheet, (dots * 2.0) as usize);
        made.shown = seen.map(|p| {
            let image = egui::ColorImage::from_rgba_premultiplied([p.width, p.height], &p.rgba);
            let texture =
                ui.ctx()
                    .load_texture("print-preview", image, egui::TextureOptions::LINEAR);
            (d.sheet, texture)
        });
    }
    if let Some((_, texture)) = &made.shown {
        let name = format!("Xem trước tờ {}", d.sheet + 1);
        egui::Image::new((texture.id(), paper.size()))
            .alt_text(&name)
            .paint_at(ui, paper);
        ui.interact(paper, Id::unique("print-sheet"), Sense::hover())
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &name));
    }
    ui.painter().rect_stroke(
        paper,
        0,
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Outside,
    );
    ui.horizontal(|ui| {
        let step = |ui: &mut Ui, label: &str, on: bool| {
            ui.add_enabled(on, egui::Button::new(label).min_size(vec2(84.0, 28.0)))
                .clicked()
        };
        if step(ui, "Tờ trước", d.sheet > 0) {
            d.sheet -= 1;
        }
        ui.label(format!("Tờ {} / {}", d.sheet + 1, made.sheets));
        if step(ui, "Tờ sau", d.sheet + 1 < made.sheets) {
            d.sheet += 1;
        }
    });
}

fn settings(ui: &mut Ui, d: &mut Dialog, pages: usize) {
    let muted = |t: &str| RichText::new(t).size(12.5).color(theme::MUTED_FG);
    let danger = |t: &str| RichText::new(t).size(12.5).color(theme::DANGER_FG);
    let name = ui.label("Máy in").id;
    match &d.printers {
        None => {
            ui.label(muted("Đang tìm máy in…"));
        }
        Some(Err(why)) => {
            ui.label(danger(why));
        }
        Some(Ok(all)) if all.is_empty() => {
            ui.label(danger(
                "Máy này chưa có máy in nào. Hãy thêm máy in trong cài đặt của hệ điều hành, \
                 hoặc dùng Xuất PDF rồi in ở máy khác.",
            ));
        }
        Some(Ok(all)) => {
            let now = all.get(d.printer).map_or("", |p| p.name.as_str());
            egui::ComboBox::from_id_salt("print-printer")
                .width(340.0)
                .selected_text(now)
                .show_ui(ui, |ui| {
                    for (i, p) in all.iter().enumerate() {
                        ui.selectable_value(&mut d.printer, i, &p.name);
                    }
                })
                .response
                .labelled_by(name);
        }
    }

    let name = ui.label("Khoảng trang").id;
    ui.add(
        egui::TextEdit::singleline(&mut d.wanted.range)
            .desired_width(340.0)
            .hint_text(format!("Để trống: cả {pages} trang. Ví dụ: 1-5, 8, 11-13")),
    )
    .labelled_by(name);
    if let Some((_, Err(why))) = &d.made {
        ui.label(danger(why));
    }

    egui::Grid::new("print-settings")
        .num_columns(2)
        .spacing(vec2(12.0, 10.0))
        .show(ui, |ui| {
            let name = ui.label("Số bản").id;
            ui.add(egui::DragValue::new(&mut d.copies).range(1..=99))
                .labelled_by(name);
            ui.end_row();

            let name = ui.label("Khổ giấy in").id;
            let own = "Như tài liệu";
            let now = (d.wanted.paper.and_then(|p| PAPERS.get(p))).map_or(own, |p| p.1);
            egui::ComboBox::from_id_salt("print-paper")
                .width(200.0)
                .selected_text(now)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut d.wanted.paper, None, own);
                    for (i, (_, label)) in PAPERS.iter().enumerate() {
                        ui.selectable_value(&mut d.wanted.paper, Some(i), *label);
                    }
                })
                .response
                .labelled_by(name);
            ui.end_row();

            let name = ui.label("Số trang trên một tờ").id;
            let label = |p: PerSheet| format!("{} trang", p.count());
            egui::ComboBox::from_id_salt("print-per-sheet")
                .width(200.0)
                .selected_text(label(d.wanted.per_sheet))
                .show_ui(ui, |ui| {
                    for p in PerSheet::ALL {
                        ui.selectable_value(&mut d.wanted.per_sheet, p, label(p));
                    }
                })
                .response
                .labelled_by(name);
            ui.end_row();
        });

    egui::Frame::new()
        .inner_margin(Margin::symmetric(0, 4))
        .show(ui, |ui| {
            for (sides, label) in SIDES {
                ui.radio_value(&mut d.sides, sides, label);
            }
        });
    ui.checkbox(&mut d.wanted.comments, "In kèm bình luận");
}
