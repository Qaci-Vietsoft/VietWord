//! Opens files that are not .docx (WRD-F10.5): old .doc files (Word 97 to 2003) with their
//! text, formats, tables, pictures and notes, and PDF files as text one can edit. A file is
//! known by its content, never by its name, and is only read: saving makes a new .docx.
//!
//! A file from outside is not trusted (WRD-SEC-04): every length and place in it is checked,
//! and a broken one gives an [`ImportError`].

mod bytes;
mod doc;
mod flow;
mod lists;
mod pdf;
mod sprm;
mod styles;

use vw_doc::Document;

pub use pdf::{Line, PdfPage, pdf_lines};

/// The kinds of file this crate opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Doc,
    Pdf,
}

/// A file as a document.
#[derive(Debug)]
pub struct Opened {
    pub doc: Document,
    pub kind: Kind,
    /// What the file has that the document does not, in Vietnamese, to show the user.
    pub notes: Vec<String>,
}

/// Why a file could not be opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportError {
    /// Not a file this crate knows.
    Unknown,
    /// It needs a password.
    Password,
    /// A .doc from before 1997, stored another way.
    TooOld,
    /// A PDF of pictures of pages, with no text in it.
    NoText,
    Broken,
}

impl ImportError {
    /// What to tell the user.
    pub fn message_vi(self) -> &'static str {
        match self {
            ImportError::Unknown => "VietWord không đọc được kiểu tệp này.",
            ImportError::Password => {
                "Tệp có mật khẩu. Hãy bỏ mật khẩu bằng ứng dụng đã tạo tệp rồi mở lại."
            }
            ImportError::TooOld => {
                "Tệp .doc này theo định dạng trước năm 1997, VietWord chưa đọc được."
            }
            ImportError::NoText => {
                "PDF này là ảnh quét, không có chữ để sửa. Hãy dùng một công cụ nhận dạng chữ (OCR) trước."
            }
            ImportError::Broken => "Tệp bị hỏng hoặc không đầy đủ, không đọc được.",
        }
    }
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message_vi())
    }
}

impl std::error::Error for ImportError {}

/// The first bytes of a compound file, which a .doc is.
const COMPOUND: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// What a file is, by its first bytes; None for a .docx and anything else.
pub fn kind(bytes: &[u8]) -> Option<Kind> {
    if bytes.starts_with(COMPOUND) {
        return Some(Kind::Doc);
    }
    // A PDF may have a little of something else before its header.
    let head = &bytes[..bytes.len().min(1024)];
    let pdf = head.windows(5).any(|w| w == b"%PDF-");
    pdf.then_some(Kind::Pdf)
}

/// Reads a file into a document.
pub fn read(bytes: &[u8]) -> Result<Opened, ImportError> {
    let read = || match kind(bytes) {
        Some(Kind::Doc) => doc::read(bytes),
        Some(Kind::Pdf) => flow::read(bytes),
        None => Err(ImportError::Unknown),
    };
    // The PDF code of others is made not to panic; should it on some broken file, the window
    // and the unsaved document in it must live on.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(read)).unwrap_or(Err(ImportError::Broken))
}
