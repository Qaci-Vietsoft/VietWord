//! `vietword-cli`: VietWord with no window (L5). It runs the same engine commands as the window
//! and the MCP gate (AR-01), reads with the same views as an agent, and counts pages with the
//! same layout as the window. It never writes over the file it read (WRD-F14.9).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value, json};
use vw_agent::CheckKind;
use vw_doc::{BlockId, Document};
use vw_engine::{Call, Origin, Positions, Session};
use vw_layout::{Pages, Paginator};

const HELP: &str = "Cách dùng:
  vietword-cli commands
      Liệt kê các lệnh của VietWord, kèm tham số.
  vietword-cli outline <tệp.docx>
      Dàn ý: mỗi tiêu đề với ID, cấp, chữ và trang bắt đầu.
  vietword-cli check <tệp.docx> [loại kiểm tra…]
      Kiểm tra tài liệu, kèm tổng số trang.
  vietword-cli apply <tệp.docx> <lô.json> --out <tệp ra.docx>
  vietword-cli apply <tệp.docx> <lô.json> --dry-run
      Chạy một lô lệnh, đúng hết hoặc không gì cả. Lô là một mảng JSON các
      {\"command\": …, \"params\": {…}}; vị trí trong đoạn tính bằng ký tự.
      Kết quả ghi ra tệp --out, không bao giờ ghi đè tệp gốc.
  vietword-cli pdf <tệp.docx> <tệp ra.pdf> [--trang 1-3,10]
      Xuất PDF: chữ tìm và chép được, có dấu trang theo tiêu đề và liên kết.
  vietword-cli merge <mẫu.docx> <danh sách.xlsx|.csv> <tệp ra.docx | thư mục> [--mien-nam] [--map Trường=Cột]… [--bo-dong 2,5] [--tung-nguoi Cột]
      Trộn thư: mỗi dòng của danh sách thành một bản, mỗi bản một trang.
      Trường <cột>_BangChu đọc số tiền thành chữ (--mien-nam: lẻ, ngàn).
      --map Trường=Cột lấy trường từ cột khác; --map Trường= để trống trường đó.
      --bo-dong 2,5 bỏ dòng 2 và 5 (dòng 1 là dòng đầu dưới tên cột).
      --tung-nguoi Cột lưu mỗi người một tệp vào thư mục ra, tên tệp lấy từ cột đó.
Tệp vào có thể là .docx, .doc (đời 1997 đến 2003) hoặc .pdf có chữ; tệp ra là tệp mới.";

/// Why the program stops: the person asked for something it does not take, or the work failed.
enum Failure {
    Usage(String),
    Failed(String),
}

type Result<T> = std::result::Result<T, Failure>;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match run(&args) {
        Ok(v) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string())
            );
            ExitCode::SUCCESS
        }
        Err(Failure::Usage(why)) => {
            eprintln!("{why}\n\n{HELP}");
            ExitCode::from(2)
        }
        Err(Failure::Failed(why)) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[OsString]) -> Result<Value> {
    let word = args.first().and_then(|a| a.to_str()).unwrap_or_default();
    let rest = args.get(1..).unwrap_or_default();
    match word {
        "commands" => Ok(commands()),
        "outline" => outline(&file_arg(rest)?),
        "check" => check(&file_arg(rest)?, rest.get(1..).unwrap_or_default()),
        "apply" => apply(rest),
        "pdf" => pdf(rest),
        "merge" => merge(rest),
        "" | "help" | "--help" | "-h" => Err(Failure::Usage("VietWord không cửa sổ.".into())),
        other => Err(Failure::Usage(format!("Không có việc '{other}'."))),
    }
}

fn file_arg(rest: &[OsString]) -> Result<PathBuf> {
    rest.first()
        .map(PathBuf::from)
        .ok_or_else(|| Failure::Usage("Thiếu tệp .docx.".into()))
}

fn open(path: &Path) -> Result<Session> {
    let bytes = std::fs::read(path)
        .map_err(|e| Failure::Failed(format!("Không đọc được {}: {e}", path.display())))?;
    let mut doc = if vw_import::kind(&bytes).is_some() {
        vw_import::read(&bytes)
            .map_err(|e| Failure::Failed(e.message_vi().into()))?
            .doc
    } else {
        vw_docx::read(&bytes)
            .map_err(|e| Failure::Failed(e.message_vi()))?
            .doc
    };
    if doc.paragraphs().next().is_none() {
        doc.push_paragraph("", None);
    }
    Ok(Session::new(doc))
}

fn pages(session: &Session) -> Pages {
    Paginator::new().paginate(session.doc())
}

fn commands() -> Value {
    let list: Vec<Value> = vw_engine::command_list()
        .into_iter()
        .map(|c| {
            let params: Vec<Value> = c
                .params
                .iter()
                .map(|p| json!({"name": p.name, "required": p.required}))
                .collect();
            json!({
                "command": c.id,
                "vi": c.description_vi,
                "en": c.description_en,
                "params": params,
                "batchable": c.batchable,
            })
        })
        .collect();
    json!({"commands": list})
}

fn outline(path: &Path) -> Result<Value> {
    let session = open(path)?;
    let pages = pages(&session);
    let headings: Vec<Value> = vw_agent::outline(session.doc())
        .headings
        .into_iter()
        .map(|h| {
            let page = BlockId::parse_reference(&h.id)
                .ok()
                .and_then(|id| pages.page_of.get(&id).copied());
            json!({"id": h.id, "level": h.level, "text": h.text, "page": page})
        })
        .collect();
    Ok(json!({
        "document": {
            "name": path.file_name().map(|n| n.to_string_lossy()),
            "pages": pages.count,
            "paragraphs": session.doc().paragraphs().count(),
        },
        "headings": headings,
    }))
}

fn check(path: &Path, kinds: &[OsString]) -> Result<Value> {
    let kinds = kinds
        .iter()
        .map(|k| {
            let k = k.to_string_lossy();
            CheckKind::parse(&k).ok_or_else(|| {
                let known: Vec<&str> = CheckKind::ALL.iter().map(|k| k.id()).collect();
                Failure::Usage(format!(
                    "Không có loại kiểm tra '{k}'. Các loại: {}.",
                    known.join(", ")
                ))
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let session = open(path)?;
    let pages = pages(&session);
    let facts = vw_agent::PageFacts {
        pages: pages.count,
        page_of: pages.page_of,
    };
    Ok(json!(vw_agent::check(session.doc(), &kinds, Some(&facts))))
}

/// The commands of a batch file: an array of calls, or an object with `commands`.
fn calls(path: &Path) -> Result<Vec<Call>> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Failure::Failed(format!("Không đọc được {}: {e}", path.display())))?;
    let v: Value = serde_json::from_str(&text)
        .map_err(|e| Failure::Failed(format!("Tệp lô không phải JSON hợp lệ: {e}")))?;
    let list = match &v {
        Value::Array(list) => list,
        Value::Object(o) => match o.get("commands") {
            Some(Value::Array(list)) => list,
            _ => return Err(Failure::Failed("Tệp lô cần có mảng 'commands'.".into())),
        },
        _ => return Err(Failure::Failed("Tệp lô cần là một mảng lệnh.".into())),
    };
    if list.is_empty() {
        return Err(Failure::Failed("Lô không có lệnh nào.".into()));
    }
    list.iter()
        .enumerate()
        .map(|(i, c)| {
            let command = c.get("command").and_then(Value::as_str).ok_or_else(|| {
                Failure::Failed(format!(
                    "Lệnh thứ {} cần có 'command' là chuỗi và 'params' là đối tượng.",
                    i + 1
                ))
            })?;
            Ok(Call {
                command: command.to_owned(),
                params: c.get("params").cloned().unwrap_or_else(|| json!({})),
            })
        })
        .collect()
}

fn apply(rest: &[OsString]) -> Result<Value> {
    let mut files = Vec::new();
    let mut out: Option<PathBuf> = None;
    let mut dry_run = false;
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.to_str() {
            Some("--dry-run") => dry_run = true,
            Some("--out") => {
                let path = it
                    .next()
                    .ok_or_else(|| Failure::Usage("Sau --out cần tên tệp kết quả.".into()))?;
                out = Some(PathBuf::from(path));
            }
            _ => files.push(PathBuf::from(a)),
        }
    }
    let [input, batch] = files.as_slice() else {
        return Err(Failure::Usage(
            "apply cần một tệp .docx và một tệp lô.".into(),
        ));
    };
    let out = match (out, dry_run) {
        (None, false) => {
            return Err(Failure::Usage(
                "Cần --out <tệp ra.docx> để ghi kết quả, hoặc --dry-run để chỉ xem trước. Tệp gốc không bị ghi đè.".into(),
            ));
        }
        (Some(o), _) if same_file(&o, input) => {
            return Err(Failure::Usage(
                "Tệp ra trùng tệp gốc. Hãy chọn tên khác; tệp gốc không bị ghi đè.".into(),
            ));
        }
        (out, _) => out,
    };
    let calls = calls(batch)?;
    let mut session = open(input)?;
    let outcome = session
        .run_batch_at(&calls, &Origin::User, dry_run, Positions::Chars)
        .map_err(|e| {
            Failure::Failed(format!(
                "Lệnh thứ {} trong lô bị lỗi: {} Không lệnh nào được áp dụng, không tệp nào được ghi.",
                e.index + 1,
                e.error.message_vi()
            ))
        })?;
    let changes: Vec<Value> = outcome
        .changes
        .iter()
        .map(|c| json!({"target": c.target, "property": c.property, "old": c.old, "new": c.new}))
        .collect();
    let mut written = None;
    if let (false, Some(out)) = (dry_run, &out) {
        let bytes = vw_docx::write(session.doc()).map_err(|e| Failure::Failed(e.message_vi()))?;
        std::fs::write(out, bytes)
            .map_err(|e| Failure::Failed(format!("Không ghi được {}: {e}", out.display())))?;
        written = Some(out.display().to_string());
    }
    Ok(json!({
        "dry_run": dry_run,
        "applied": !dry_run,
        "changes": changes,
        "out": written,
    }))
}

fn pdf(rest: &[OsString]) -> Result<Value> {
    let mut files = Vec::new();
    let mut range = String::new();
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        if a.to_str() == Some("--trang") {
            let text = it.next().and_then(|t| t.to_str());
            range = text
                .ok_or_else(|| {
                    Failure::Usage("Sau --trang cần khoảng trang, ví dụ 1-3,10.".into())
                })?
                .to_owned();
        } else {
            files.push(PathBuf::from(a));
        }
    }
    let [input, out] = files.as_slice() else {
        return Err(Failure::Usage("pdf cần tệp vào và tệp ra .pdf.".into()));
    };
    if same_file(out, input) {
        return Err(Failure::Usage(
            "Tệp ra trùng tệp vào. Hãy chọn tên khác; tệp gốc không bị ghi đè.".into(),
        ));
    }
    let session = open(input)?;
    let mut paginator = Paginator::new();
    let layout = paginator.layout(session.doc());
    let pages = vw_pdf::page_range(&range, layout.pages).map_err(Failure::Failed)?;
    let count = pages.len();
    let options = vw_pdf::Options {
        pages: Some(pages),
        title: input
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        ..Default::default()
    };
    let bytes = vw_pdf::write(&mut paginator, session.doc(), &layout, &options)
        .map_err(|e| Failure::Failed(e.message_vi()))?;
    std::fs::write(out, bytes)
        .map_err(|e| Failure::Failed(format!("Không ghi được {}: {e}", out.display())))?;
    Ok(json!({"pages": count, "out": out.display().to_string()}))
}

fn merge(rest: &[OsString]) -> Result<Value> {
    let mut files = Vec::new();
    let mut options = vw_mailmerge::Options::default();
    let mut each_by: Option<String> = None;
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.to_str() {
            Some("--mien-nam") => options.region = vs_text_vi::Region::South,
            Some("--map") => {
                let pair = it.next().and_then(|m| m.to_str()).unwrap_or_default();
                let (field, column) = pair.split_once('=').ok_or_else(|| {
                    Failure::Usage("Sau --map cần Trường=Cột, hoặc Trường= để để trống.".into())
                })?;
                let column = column.trim();
                options.map.insert(
                    field.trim().to_owned(),
                    (!column.is_empty()).then(|| column.to_owned()),
                );
            }
            Some("--bo-dong") => {
                let rows = it.next().and_then(|m| m.to_str()).unwrap_or_default();
                for part in rows.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                    match part.parse::<usize>() {
                        Ok(n) if n >= 1 => {
                            options.skip.insert(n - 1);
                        }
                        _ => {
                            return Err(Failure::Usage(format!(
                                "Sau --bo-dong cần số dòng, ví dụ 2,5; \"{part}\" không phải số dòng."
                            )));
                        }
                    }
                }
            }
            Some("--tung-nguoi") => {
                let column = it.next().and_then(|m| m.to_str()).unwrap_or_default();
                if column.trim().is_empty() {
                    return Err(Failure::Usage(
                        "Sau --tung-nguoi cần tên cột đặt tên tệp, ví dụ HoTen.".into(),
                    ));
                }
                each_by = Some(column.trim().to_owned());
            }
            _ => files.push(PathBuf::from(a)),
        }
    }
    let [template, list, out] = files.as_slice() else {
        return Err(Failure::Usage(
            "merge cần tệp mẫu .docx, tệp danh sách và tệp ra .docx.".into(),
        ));
    };
    if same_file(out, template) {
        return Err(Failure::Usage(
            "Tệp ra trùng tệp mẫu. Hãy chọn tên khác; tệp mẫu không bị ghi đè.".into(),
        ));
    }
    let doc = open(template)?.doc().clone();
    let list = vw_mailmerge::read_list(list).map_err(|e| Failure::Failed(e.message_vi()))?;
    let missing = vw_mailmerge::unmatched(&doc, &list, &options);
    if !missing.is_empty() {
        return Err(Failure::Failed(format!(
            "Danh sách không có cột cho trường: {}. Các cột có: {}. Dùng --map Trường=Cột, hoặc --map Trường= để để trống. Chưa ghi tệp nào.",
            missing.join(", "),
            list.columns.join(", ")
        )));
    }
    if let Some(column) = each_by {
        return merge_each(&doc, &list, &options, &column, out);
    }
    let merged = vw_mailmerge::merge(&doc, &list, &options);
    let bytes = vw_docx::write(&merged.doc).map_err(|e| Failure::Failed(e.message_vi()))?;
    std::fs::write(out, bytes)
        .map_err(|e| Failure::Failed(format!("Không ghi được {}: {e}", out.display())))?;
    let blanks: Vec<Value> = merged
        .blanks
        .iter()
        .map(|b| json!({"row": b.row, "field": b.field}))
        .collect();
    Ok(json!({
        "records": merged.records,
        "blanks": blanks,
        "encoding": list.encoding.map(vw_mailmerge::Encoding::label),
        "out": out.display().to_string(),
    }))
}

/// One file a person in the folder `out`, named after `column`; a file already there is kept.
fn merge_each(
    doc: &Document,
    list: &vw_mailmerge::List,
    options: &vw_mailmerge::Options,
    column: &str,
    out: &Path,
) -> Result<Value> {
    let wanted: String = column.to_lowercase();
    let Some(at) = list
        .columns
        .iter()
        .position(|c| c.trim().to_lowercase() == wanted)
    else {
        return Err(Failure::Failed(format!(
            "Danh sách không có cột {column} để đặt tên tệp. Các cột có: {}. Chưa ghi tệp nào.",
            list.columns.join(", ")
        )));
    };
    let each = vw_mailmerge::merge_each(doc, list, options);
    let rows: Vec<usize> = each.copies.iter().map(|c| c.row).collect();
    let names = vw_mailmerge::file_names(list, &rows, at);
    std::fs::create_dir_all(out)
        .map_err(|e| Failure::Failed(format!("Không tạo được {}: {e}", out.display())))?;
    let mut files = Vec::new();
    for (copy, name) in each.copies.iter().zip(&names) {
        let mut path = out.join(format!("{name}.docx"));
        let mut n = 2;
        while path.exists() {
            path = out.join(format!("{name} ({n}).docx"));
            n += 1;
        }
        let bytes = vw_docx::write(&copy.doc).map_err(|e| Failure::Failed(e.message_vi()))?;
        std::fs::write(&path, bytes)
            .map_err(|e| Failure::Failed(format!("Không ghi được {}: {e}", path.display())))?;
        files.push(path.display().to_string());
    }
    let blanks: Vec<Value> = each
        .blanks
        .iter()
        .map(|b| json!({"row": b.row, "field": b.field}))
        .collect();
    Ok(json!({
        "records": each.copies.len(),
        "blanks": blanks,
        "encoding": list.encoding.map(vw_mailmerge::Encoding::label),
        "out": out.display().to_string(),
        "files": files,
    }))
}

/// Whether two paths name one file, also when one of them does not exist yet.
fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}
