//! Printers of this computer (WRD-F10.7): which there are, and sending them a PDF made for the
//! job, the very one the preview shows. Windows prints through its print system, macOS and
//! Linux through `lp` of CUPS, which they come with.

/// A printer, by the name the system knows it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Printer {
    pub name: String,
    /// The one the person prints with unless they pick another.
    pub default: bool,
}

/// The sides of the paper to print on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sides {
    #[default]
    One,
    /// Both, turned over as the pages of a book.
    LongEdge,
    /// Both, turned over as a calendar on the wall.
    ShortEdge,
}

/// What to print and how.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub printer: String,
    /// What the job is called in the printer's queue.
    pub title: String,
    pub pdf: Vec<u8>,
    pub copies: u16,
    pub sides: Sides,
    /// Width and height of the sheets of the PDF.
    pub paper_mm: (f32, f32),
}

/// Sends jobs to printers. The errors are in Vietnamese, for the person. Both calls may take
/// seconds, so the window makes them on another thread.
pub trait Printing: Send + Sync {
    fn printers(&self) -> Result<Vec<Printer>, String>;
    fn print(&self, job: &Job) -> Result<(), String>;
}

/// The printers set up on this computer.
pub struct SystemPrinters;

impl Printing for SystemPrinters {
    fn printers(&self) -> Result<Vec<Printer>, String> {
        system::printers()
    }

    fn print(&self, job: &Job) -> Result<(), String> {
        let spool = Spool::new(job).map_err(|e| format!("Không tạo được tệp để in: {e}"))?;
        system::print(job, &spool.file)
    }
}

/// The PDF on disk while it is printed, in a folder of its own that goes with it.
struct Spool {
    dir: std::path::PathBuf,
    file: std::path::PathBuf,
}

impl Spool {
    fn new(job: &Job) -> std::io::Result<Spool> {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("vietword-in-{}-{n}", std::process::id()));
        // Never into a folder somebody else put there.
        std::fs::create_dir(&dir)?;
        // Windows shows the file's name in the queue.
        let name: String = job
            .title
            .chars()
            .map(|c| match c {
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '.' => ' ',
                c if c.is_control() => ' ',
                c => c,
            })
            .take(80)
            .collect();
        let name = name.trim();
        let name = if name.is_empty() { "VietWord" } else { name };
        let spool = Spool {
            file: dir.join(format!("{name}.pdf")),
            dir,
        };
        std::fs::write(&spool.file, &job.pdf)?;
        Ok(spool)
    }
}

impl Drop for Spool {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
        let _ = std::fs::remove_dir(&self.dir);
    }
}

#[cfg(windows)]
mod system {
    use std::path::Path;

    use winprint::printer::{FilePrinter, PrintOutcome, PrinterDevice, WinPdfPrinter};
    use winprint::ticket::{
        Copies, FeatureOptionPackWithPredefined, PredefinedCollation, PredefinedDuplexType,
        PredefinedPageOrientation, PrintCapabilities, PrintTicket, PrintTicketBuilder,
    };

    use super::{Job, Printer, Sides};

    pub(super) fn printers() -> Result<Vec<Printer>, String> {
        let all = PrinterDevice::all().map_err(|e| said("Không xem được danh sách máy in", &e))?;
        let default = PrinterDevice::user_default().ok().flatten();
        Ok(all
            .iter()
            .map(|d| Printer {
                name: d.name().to_owned(),
                default: default.as_ref().is_some_and(|x| x.os_name() == d.os_name()),
            })
            .collect())
    }

    pub(super) fn print(job: &Job, file: &Path) -> Result<(), String> {
        let device = PrinterDevice::all()
            .map_err(|e| said("Không xem được danh sách máy in", &e))?
            .into_iter()
            .find(|d| d.name() == job.printer)
            .ok_or_else(|| format!("Không còn thấy máy in “{}”.", job.printer))?;
        let can = PrintCapabilities::fetch(&device)
            .map_err(|e| said("Không hỏi được máy in in được những gì", &e))?;
        // A printer that does not count copies itself is sent the job as many times.
        let counts = can.max_copies().is_some_and(|m| m.0 >= job.copies);
        let ticket = ticket(job, &device, &can, counts)?;
        let printer = WinPdfPrinter::new(device);
        let times = if counts { 1 } else { job.copies };
        for _ in 0..times {
            match printer.print(file, ticket.clone()) {
                Ok(PrintOutcome::Completed) => {}
                Ok(PrintOutcome::Canceled) => return Err("Lệnh in đã bị hủy.".into()),
                Err(e) => return Err(said("Không in được", &e)),
            }
        }
        Ok(())
    }

    fn ticket(
        job: &Job,
        device: &PrinterDevice,
        can: &PrintCapabilities,
        counts: bool,
    ) -> Result<PrintTicket, String> {
        let trouble = |e: &dyn std::error::Error| said("Máy in không nhận thiết lập in", e);
        let mut made = PrintTicketBuilder::new(device).map_err(|e| trouble(&e))?;
        let (w, h) = job.paper_mm;
        // The paper's own size, however the pages lie on it; within a printer's rounding.
        let near = |a: u32, b: f32| (a as f32 / 1000.0 - b).abs() < 3.0;
        let paper = can.page_media_sizes().find(|m| {
            let s = m.size();
            near(s.width_in_micron(), w.min(h)) && near(s.height_in_micron(), w.max(h))
        });
        if let Some(p) = paper {
            made.merge(p).map_err(|e| trouble(&e))?;
        }
        let lies = if w > h {
            PredefinedPageOrientation::Landscape
        } else {
            PredefinedPageOrientation::Portrait
        };
        if let Some(o) = can
            .page_orientations()
            .find(|o| o.as_predefined_name() == Some(lies))
        {
            made.merge(o).map_err(|e| trouble(&e))?;
        }
        let sides = match job.sides {
            Sides::One => PredefinedDuplexType::OneSided,
            Sides::LongEdge => PredefinedDuplexType::TwoSidedLongEdge,
            Sides::ShortEdge => PredefinedDuplexType::TwoSidedShortEdge,
        };
        match can
            .duplexes()
            .find(|d| d.as_predefined_name() == Some(sides))
        {
            Some(d) => made.merge(d).map_err(|e| trouble(&e))?,
            None if job.sides == Sides::One => {}
            None => {
                return Err(format!(
                    "Máy in “{}” không tự in hai mặt. Hãy chọn In một mặt.",
                    job.printer
                ));
            }
        }
        if counts && job.copies > 1 {
            made.merge(Copies(job.copies)).map_err(|e| trouble(&e))?;
            // One whole copy after another.
            if let Some(c) = can
                .collations()
                .find(|c| c.as_predefined_name() == Some(PredefinedCollation::Collated))
            {
                made.merge(c).map_err(|e| trouble(&e))?;
            }
        }
        made.build().map_err(|e| trouble(&e))
    }

    /// What went wrong, with the system's own reason.
    fn said(what: &str, e: &dyn std::error::Error) -> String {
        let mut why = e.to_string();
        let mut from = e.source();
        while let Some(e) = from {
            why = e.to_string();
            from = e.source();
        }
        format!("{what}: {why}")
    }
}

#[cfg(not(windows))]
mod system {
    use std::path::Path;
    use std::process::{Command, Output};

    use super::{Job, Printer, Sides};

    /// Runs a command of the print system, its answers in English and so readable here.
    fn run(command: &mut Command) -> Result<Output, String> {
        command.env("LC_ALL", "C").output().map_err(|_| {
            "Máy này chưa có hệ thống in CUPS. Hãy cài gói cups rồi thử lại.".to_owned()
        })
    }

    pub(super) fn printers() -> Result<Vec<Printer>, String> {
        let names = run(Command::new("lpstat").arg("-e"))?;
        let default = run(Command::new("lpstat").arg("-d"))?;
        Ok(super::listed(
            &String::from_utf8_lossy(&names.stdout),
            &String::from_utf8_lossy(&default.stdout),
        ))
    }

    pub(super) fn print(job: &Job, file: &Path) -> Result<(), String> {
        let sides = match job.sides {
            Sides::One => "one-sided",
            Sides::LongEdge => "two-sided-long-edge",
            Sides::ShortEdge => "two-sided-short-edge",
        };
        let sent = run(Command::new("lp")
            .args(["-d", &job.printer])
            .args(["-n", &job.copies.to_string()])
            .args(["-t", &job.title])
            .args(["-o", &format!("sides={sides}")])
            .args(["-o", &format!("media={}", super::media(job.paper_mm))])
            .args(["-o", "collate=true"])
            .arg(file))?;
        if sent.status.success() {
            return Ok(());
        }
        let why = String::from_utf8_lossy(&sent.stderr);
        Err(format!("Không in được: {}", why.trim()))
    }
}

/// The printers in the answers of `lpstat -e` and `lpstat -d`.
#[cfg(any(not(windows), test))]
fn listed(names: &str, default: &str) -> Vec<Printer> {
    let default = default.split_once(':').map(|(_, name)| name.trim());
    names
        .lines()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| Printer {
            name: n.to_owned(),
            default: Some(n) == default,
        })
        .collect()
}

/// CUPS's name for a paper, whichever way the pages lie on it.
#[cfg(any(not(windows), test))]
fn media((w, h): (f32, f32)) -> String {
    let (w, h) = (w.min(h), w.max(h));
    for (name, a, b) in [
        ("A4", 210.0, 297.0),
        ("A3", 297.0, 420.0),
        ("A5", 148.0, 210.0),
        ("Letter", 215.9, 279.4),
        ("Legal", 215.9, 355.6),
    ] {
        if (w - a as f32).abs() < 1.0 && (h - b as f32).abs() < 1.0 {
            return name.to_owned();
        }
    }
    format!("Custom.{w:.0}x{h:.0}mm")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printers_are_read_from_what_cups_answers() {
        let all = listed(
            "Phong_301\nHP_tang_2\n",
            "system default destination: HP_tang_2\n",
        );
        let names: Vec<_> = all.iter().map(|p| (p.name.as_str(), p.default)).collect();
        assert_eq!(names, [("Phong_301", false), ("HP_tang_2", true)]);
        assert!(listed("", "no system default destination\n").is_empty());
    }

    #[test]
    fn a_paper_is_named_the_same_lying_or_standing() {
        assert_eq!(media((210.0, 297.0)), "A4");
        assert_eq!(media((297.0, 210.0)), "A4");
        assert_eq!(media((215.9, 279.4)), "Letter");
        assert_eq!(media((130.0, 190.0)), "Custom.130x190mm");
    }

    #[test]
    fn the_file_to_print_is_named_after_the_document_and_goes_away() {
        let job = Job {
            printer: String::new(),
            title: "Báo cáo: lần 1/2".into(),
            pdf: b"%PDF-".to_vec(),
            copies: 1,
            sides: Sides::One,
            paper_mm: (210.0, 297.0),
        };
        let spool = Spool::new(&job).expect("written");
        let name = spool.file.file_name().and_then(|n| n.to_str());
        assert_eq!(name, Some("Báo cáo  lần 1 2.pdf"));
        assert_eq!(std::fs::read(&spool.file).expect("there"), b"%PDF-");
        let dir = spool.dir.clone();
        drop(spool);
        assert!(!dir.exists());
    }
}
