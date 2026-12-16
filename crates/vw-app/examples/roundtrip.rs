//! Opens a .docx, edits it the way a person would (through engine commands), and saves it, for
//! the check in Microsoft Word (tools/interop/check-in-word.ps1):
//!
//! ```text
//! cargo run -p vw-app --example roundtrip -- in.docx out.docx [--design]
//! ```
//!
//! The edits: a word typed into the first body paragraph, that word made bold, and a paragraph
//! added at the end with the marker the Word check looks for. With `--design`, also the Design
//! tab's watermark, page colour and page border, and the first picture cropped and set beside
//! the text (WRD-F4.4, WRD-F3.2).

use std::error::Error;
use std::path::PathBuf;

use serde_json::json;
use vw_engine::{Origin, Session};

/// The text the Word check expects to find in the saved file.
const MARKER: &str = "Đoạn này do VietWord thêm khi kiểm tra.";
const TYPED: &str = "(đã sửa) ";

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(input), Some(output)) = (args.next(), args.next()) else {
        return Err("cần hai tham số: tệp vào và tệp ra".into());
    };
    let design = args.next().is_some_and(|a| a.as_os_str() == "--design");
    let loaded = vw_docx::read(&std::fs::read(&input)?).map_err(|e| e.message_vi())?;
    let mut s = Session::new(loaded.doc);
    let doc = s.doc();
    // The first paragraph with text in the body, not a heading or a table of contents entry.
    let body = doc
        .paragraphs()
        .find(|p| {
            !p.text().trim().is_empty()
                && p.style().is_none()
                && p.props().toc.is_none()
                && doc.cell_of(p.id()).is_none()
        })
        .map(|p| p.id());
    let last = doc
        .blocks()
        .iter()
        .rev()
        .find_map(|b| match b {
            vw_doc::Block::Para(p) => Some(p.id()),
            vw_doc::Block::Table(_) => None,
        })
        .ok_or("tài liệu không có đoạn nào ngoài bảng")?;
    let user = Origin::User;
    if let Some(id) = body {
        let target = s.doc().reference(id)?;
        s.run(
            "text.insert",
            &json!({"target": target, "text": TYPED, "at": 0}),
            &user,
        )
        .map_err(|e| e.message_vi())?;
        let end = "(đã sửa)".len();
        s.run(
            "text.format",
            &json!({"target": target, "start": 0, "end": end, "format": {"bold": true}}),
            &user,
        )
        .map_err(|e| e.message_vi())?;
    }
    let target = s.doc().reference(last)?;
    s.run(
        "para.insert",
        &json!({"target": target, "text": MARKER}),
        &user,
    )
    .map_err(|e| e.message_vi())?;
    if design {
        s.run(
            "design.set",
            &json!({
                "watermark": "BẢN NHÁP",
                "watermark_layout": "diagonal",
                "page_color": "#FFF2CC",
                "border": "double",
                "border_color": "#1F3864",
                "border_width": 0.75,
            }),
            &user,
        )
        .map_err(|e| e.message_vi())?;
        let picture = s
            .doc()
            .paragraphs()
            .find(|p| p.image().is_some() && s.doc().cell_of(p.id()).is_none())
            .map(|p| p.id());
        if let Some(id) = picture {
            let target = s.doc().reference(id)?;
            s.run(
                "image.crop",
                &json!({"target": target, "left": 0.1}),
                &user,
            )
            .map_err(|e| e.message_vi())?;
            s.run(
                "image.set",
                &json!({"target": target, "wrap": "square", "x": 150, "y": 0}),
                &user,
            )
            .map_err(|e| e.message_vi())?;
        }
    }
    let bytes = vw_docx::write(s.doc()).map_err(|e| e.message_vi())?;
    std::fs::write(&output, bytes)?;
    println!("{} -> {}", input.display(), output.display());
    Ok(())
}
