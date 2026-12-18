//! The gate between agents and the open document. It decides what an agent may do, asks the
//! person when it is a sensitive matter, counts batches, and runs the tools.
//!
//! What is sensitive is fixed here, where no agent can change it: reading or changing a
//! document outside the chosen folders, opening a file over unsaved work, writing outside the
//! folders or over another file. Only the person answers, in VietWord's own window.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use vw_agent::{AgentError, CheckKind, PageFacts, ReadRequest, SearchRequest, TRUST};
use vw_engine::{Call, LoggedCall, Origin, ParamKind, Positions, Session};

use crate::folders;
use crate::tools::{self, ToolCall};

/// The most commands in one batch (AIP-T7).
pub const MAX_COMMANDS: usize = 100;
/// The most batches in a minute, from all agents together (AIP-T7).
pub const MAX_BATCHES: usize = 30;
const MINUTE: Duration = Duration::from_secs(60);
/// The most agents listed at once.
const MAX_AGENTS: usize = 50;

/// What the gate needs from the program that has the document open.
pub trait Host {
    fn session(&mut self) -> &mut Session;
    /// The open document's file, if it has one.
    fn file(&self) -> Option<PathBuf>;
    /// A number that changes when another document is opened.
    fn document(&self) -> u64;
    /// Page numbers, when the pages are laid out.
    fn pages(&mut self) -> Option<PageFacts>;
    /// Opens a file in place of the open document. The error is a message in Vietnamese.
    fn open(&mut self, path: &Path) -> Result<(), String>;
    /// Saves the open document to a file, which becomes its file.
    fn save(&mut self, path: &Path) -> Result<(), String>;
}

/// Why a tool call failed.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolError {
    /// A stable code, listed in the agent guide.
    pub code: String,
    /// In Vietnamese.
    pub message: String,
    /// The failing command of a batch, from 0.
    pub index: Option<usize>,
}

impl ToolError {
    pub fn new(code: &str, message: impl Into<String>) -> ToolError {
        ToolError {
            code: code.to_owned(),
            message: message.into(),
            index: None,
        }
    }

    pub fn to_json(&self) -> Value {
        let mut e = json!({"code": self.code, "message": self.message});
        if let Some(i) = self.index {
            e["index"] = i.into();
        }
        json!({"error": e})
    }

    /// Waiting for the person to answer.
    pub fn is_question(&self) -> bool {
        self.code == ASKING
    }
}

const ASKING: &str = "needs_user_confirmation";

/// Something only the person can allow.
#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    /// Read and change the open document, which is not in a chosen folder.
    UseOpen {
        document: u64,
        file: Option<PathBuf>,
    },
    /// Open a file outside the folders, or while the open document has unsaved changes.
    Open {
        path: PathBuf,
        outside: bool,
        unsaved: bool,
    },
    /// Write a file outside the folders, or over another file.
    Save {
        path: PathBuf,
        outside: bool,
        replaces: bool,
    },
}

/// A question for the person.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub id: u64,
    pub agent: String,
    pub ask: Ask,
}

impl Question {
    /// What the agent wants, in Vietnamese, with the full path.
    pub fn text_vi(&self) -> String {
        let agent = &self.agent;
        match &self.ask {
            Ask::UseOpen { file: Some(f), .. } => format!(
                "{agent} muốn đọc và sửa tài liệu đang mở, nằm ngoài thư mục bạn đã cho phép:\n{}",
                folders::shown(f)
            ),
            Ask::UseOpen { file: None, .. } => {
                format!("{agent} muốn đọc và sửa tài liệu đang mở (chưa lưu thành tệp).")
            }
            Ask::Open {
                path,
                outside,
                unsaved,
            } => {
                let mut s = format!("{agent} muốn mở tệp:\n{}", folders::shown(path));
                if *outside {
                    s.push_str("\nTệp này nằm ngoài thư mục bạn đã cho phép.");
                }
                if *unsaved {
                    s.push_str("\nTài liệu đang mở có thay đổi chưa lưu và sẽ bị đóng.");
                }
                s
            }
            Ask::Save {
                path,
                outside,
                replaces,
            } => {
                let mut s = format!("{agent} muốn lưu tài liệu vào:\n{}", folders::shown(path));
                if *outside {
                    s.push_str("\nNơi này nằm ngoài thư mục bạn đã cho phép.");
                }
                if *replaces {
                    s.push_str("\nĐã có tệp ở đó; nội dung cũ của tệp sẽ bị thay.");
                }
                s
            }
        }
    }
}

/// An agent that came to the gate. The name is what the agent says of itself.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentInfo {
    pub name: String,
    /// Marks its tracked changes and log entries.
    pub session: u64,
    pub first_seen: Instant,
    pub last_seen: Instant,
    /// The person cut it off.
    pub blocked: bool,
}

/// The state of the gate, kept by the program that has the document open.
#[derive(Debug)]
pub struct Gate {
    folders: Vec<PathBuf>,
    /// There is a person to ask.
    attended: bool,
    agents: Vec<AgentInfo>,
    questions: Vec<Question>,
    /// Answers of the person: the agent, what it asked, and whether it may.
    answers: Vec<(String, Ask, bool)>,
    batches: VecDeque<Instant>,
    next: u64,
}

type Result<T, E = ToolError> = std::result::Result<T, E>;

impl Gate {
    /// A gate that asks the person, who sees [`Gate::question`].
    pub fn new(folders: Vec<PathBuf>) -> Gate {
        Gate {
            folders,
            attended: true,
            agents: Vec::new(),
            questions: Vec::new(),
            answers: Vec::new(),
            batches: VecDeque::new(),
            next: 1,
        }
    }

    /// A gate with nobody to ask: what would need an answer is refused.
    pub fn unattended(folders: Vec<PathBuf>) -> Gate {
        Gate {
            attended: false,
            ..Gate::new(folders)
        }
    }

    pub fn set_folders(&mut self, folders: Vec<PathBuf>) {
        self.folders = folders;
        // The questions may be moot now, and old refusals no longer what the person thinks.
        self.questions.clear();
        self.answers.retain(|(_, _, yes)| *yes);
    }

    pub fn agents(&self) -> &[AgentInfo] {
        &self.agents
    }

    /// Cuts an agent off, or lets it back in. What it asked or was allowed is forgotten.
    pub fn block(&mut self, agent: &str, blocked: bool) {
        if let Some(a) = self.agents.iter_mut().find(|a| a.name == agent) {
            a.blocked = blocked;
        }
        self.questions.retain(|q| q.agent != agent);
        self.answers.retain(|(a, _, _)| a != agent);
    }

    /// The question to show the person now.
    pub fn question(&self) -> Option<&Question> {
        self.questions.first()
    }

    /// The person's answer. A "no" holds until the agent is let in again or the folders change,
    /// so an agent cannot wear the person down by asking over and over.
    pub fn answer(&mut self, id: u64, allow: bool) {
        if let Some(i) = self.questions.iter().position(|q| q.id == id) {
            let q = self.questions.remove(i);
            self.answers.push((q.agent, q.ask, allow));
        }
    }

    /// An agent came by: lists it, and gives its number.
    pub fn greet(&mut self, agent: &str, now: Instant) -> Result<u64> {
        if let Some(a) = self.agents.iter_mut().find(|a| a.name == agent) {
            a.last_seen = now;
            if a.blocked {
                return Err(ToolError::new(
                    "disconnected",
                    "Người dùng đã ngắt kết nối agent này.",
                ));
            }
            return Ok(a.session);
        }
        if self.agents.len() >= MAX_AGENTS {
            return Err(ToolError::new(
                "rate_limited",
                "Có quá nhiều agent đã kết nối. Hãy tắt rồi bật lại cổng trong VietWord.",
            ));
        }
        let session = self.agents.len() as u64 + 1;
        self.agents.push(AgentInfo {
            name: agent.to_owned(),
            session,
            first_seen: now,
            last_seen: now,
            blocked: false,
        });
        Ok(session)
    }

    /// Runs a tool for an agent.
    pub fn run(&mut self, call: &ToolCall, host: &mut dyn Host, now: Instant) -> Result<Value> {
        let session = self.greet(&call.agent, now)?;
        let origin = Origin::Agent {
            name: call.agent.clone(),
            session,
        };
        let args = Args::check(&call.tool, &call.args)?;
        let agent = call.agent.as_str();
        let result = match call.tool.as_str() {
            tools::COMMANDS => return Ok(commands()),
            tools::OPEN => return self.open(agent, &args, host),
            tools::SAVE => {
                self.may_use_open(agent, host)?;
                return self.save(agent, &args, host);
            }
            tools::BATCH | tools::RUN => {
                self.may_use_open(agent, host)?;
                self.count_batch(now)?;
                // The engine writes this one into the document's log itself.
                return apply(&args, call.tool == tools::RUN, host.session(), &origin);
            }
            tools::OUTLINE => {
                self.may_use_open(agent, host)?;
                Ok(outline(host))
            }
            tools::READ => {
                self.may_use_open(agent, host)?;
                read(&args, host.session())
            }
            tools::SEARCH => {
                self.may_use_open(agent, host)?;
                search(&args, host.session())
            }
            tools::CHECK => {
                self.may_use_open(agent, host)?;
                check(&args, host)
            }
            tools::LOG => {
                self.may_use_open(agent, host)?;
                return Ok(json!({"entries": host.session().agent_log_json()}));
            }
            other => Err(ToolError::new(
                "unknown_tool",
                format!("Không có công cụ '{other}'."),
            )),
        };
        // Reads are in the log too, with the ids of hidden blocks that were read.
        let hidden = args.bool("include_hidden");
        let seen = match &result {
            Ok(v) if hidden => strings(&v["hidden_blocks"]),
            _ => Vec::new(),
        };
        host.session().log_agent_call(
            &origin,
            LoggedCall {
                tool: &call.tool,
                commands: if hidden { &["include_hidden"] } else { &[] },
                targets: &seen,
                dry_run: false,
                outcome: result.as_ref().map_or_else(|e| e.code.as_str(), |_| "ok"),
            },
        );
        result
    }

    fn may_use_open(&mut self, agent: &str, host: &mut dyn Host) -> Result<()> {
        let file = host.file();
        let document = host.document();
        // Leave is for one document: it ends when another is opened.
        self.answers.retain(
            |(_, ask, _)| !matches!(ask, Ask::UseOpen { document: d, .. } if *d != document),
        );
        self.questions
            .retain(|q| !matches!(q.ask, Ask::UseOpen { document: d, .. } if d != document));
        let chosen = match &file {
            Some(f) => folders::inside(f, &self.folders),
            // With nobody else here, a new document is the agent's own.
            None => !self.attended,
        };
        if chosen {
            return Ok(());
        }
        self.ask(agent, Ask::UseOpen { document, file })
    }

    fn ask(&mut self, agent: &str, ask: Ask) -> Result<()> {
        let answered = self
            .answers
            .iter()
            .position(|(a, what, _)| a == agent && *what == ask);
        if let Some(i) = answered {
            let yes = self.answers[i].2;
            // Leave to open or save is for once; to use a document, for as long as it is open.
            if yes && !matches!(ask, Ask::UseOpen { .. }) {
                self.answers.remove(i);
            }
            return if yes { Ok(()) } else { Err(refused()) };
        }
        if !self.attended {
            return Err(refused());
        }
        let waiting = self.questions.iter().any(|q| q.agent == agent);
        if !waiting {
            self.questions.push(Question {
                id: self.next,
                agent: agent.to_owned(),
                ask,
            });
            self.next += 1;
        }
        Err(ToolError::new(
            ASKING,
            "VietWord đang hỏi người dùng. Hãy báo họ trả lời trong cửa sổ VietWord, rồi gọi lại.",
        ))
    }

    fn count_batch(&mut self, now: Instant) -> Result<()> {
        while let Some(t) = self.batches.front()
            && now.saturating_duration_since(*t) >= MINUTE
        {
            self.batches.pop_front();
        }
        if self.batches.len() >= MAX_BATCHES {
            return Err(ToolError::new(
                "rate_limited",
                format!(
                    "Quá {MAX_BATCHES} lô lệnh trong một phút. Hãy đợi và gom lệnh vào ít lô hơn."
                ),
            ));
        }
        self.batches.push_back(now);
        Ok(())
    }

    fn open(&mut self, agent: &str, args: &Args<'_>, host: &mut dyn Host) -> Result<Value> {
        let path = args.path()?;
        let path = path.ok_or_else(|| invalid("Thiếu tham số 'path'."))?;
        let outside = !folders::inside(&path, &self.folders);
        let unsaved = host.session().is_dirty();
        if outside || unsaved {
            self.ask(
                agent,
                Ask::Open {
                    path: path.clone(),
                    outside,
                    unsaved,
                },
            )?;
        }
        host.open(&path)
            .map_err(|m| ToolError::new("cannot_open", m))?;
        if outside {
            // The person allowed this file, so it may be read without a second question.
            let use_open = Ask::UseOpen {
                document: host.document(),
                file: host.file(),
            };
            self.answers.push((agent.to_owned(), use_open, true));
        }
        Ok(json!({"opened": name(&path)}))
    }

    fn save(&mut self, agent: &str, args: &Args<'_>, host: &mut dyn Host) -> Result<Value> {
        let current = host.file();
        let path = match (args.path()?, &current) {
            (Some(p), _) => p,
            (None, Some(p)) => p.clone(),
            (None, None) => {
                return Err(invalid(
                    "Tài liệu chưa lưu thành tệp: cần 'path' là đường dẫn đầy đủ của tệp .docx.",
                ));
            }
        };
        let place = folders::real(&path);
        let same = current.is_some_and(|c| folders::real(&c) == place);
        let outside = !folders::inside(&path, &self.folders);
        let replaces = !same && place.exists();
        if outside || replaces {
            self.ask(
                agent,
                Ask::Save {
                    path: path.clone(),
                    outside,
                    replaces,
                },
            )?;
        }
        host.save(&path)
            .map_err(|m| ToolError::new("cannot_save", m))?;
        Ok(json!({"saved": name(&path)}))
    }
}

fn name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn refused() -> ToolError {
    ToolError::new(
        "outside_agent_folder",
        "Người dùng không cho phép, hoặc tệp nằm ngoài thư mục đã chọn. Không thử lại; hãy nói với người dùng.",
    )
}

fn invalid(message: impl Into<String>) -> ToolError {
    ToolError::new("invalid_params", message)
}

fn strings(v: &Value) -> Vec<String> {
    let list = v.as_array().into_iter().flatten();
    list.filter_map(|s| s.as_str().map(str::to_owned)).collect()
}

/// The arguments of a tool, checked against its schema.
struct Args<'a>(&'a Map<String, Value>);

impl<'a> Args<'a> {
    fn check(tool: &str, args: &'a Map<String, Value>) -> Result<Args<'a>> {
        let Some(tool) = tools::all().into_iter().find(|t| t.name == tool) else {
            return Ok(Args(args)); // an unknown tool is refused where it would run
        };
        tool.check(args).map_err(invalid)?;
        Ok(Args(args))
    }

    fn str(&self, name: &str) -> Option<String> {
        self.0.get(name).and_then(Value::as_str).map(str::to_owned)
    }

    fn bool(&self, name: &str) -> bool {
        self.0.get(name).and_then(Value::as_bool).unwrap_or(false)
    }

    fn usize(&self, name: &str) -> Option<usize> {
        let n = self.0.get(name).and_then(Value::as_u64)?;
        Some(usize::try_from(n).unwrap_or(usize::MAX))
    }

    fn strings(&self, name: &str) -> Vec<String> {
        self.0.get(name).map(strings).unwrap_or_default()
    }

    fn path(&self) -> Result<Option<PathBuf>> {
        let Some(p) = self.str("path") else {
            return Ok(None);
        };
        let p = folders::check(&p).map_err(|e| invalid(e.message_vi()))?;
        Ok(Some(p))
    }
}

// ---- the tools

fn outline(host: &mut dyn Host) -> Value {
    let pages = host.pages();
    let file = host.file();
    let session = host.session();
    let headings: Vec<Value> = vw_agent::outline(session.doc())
        .headings
        .into_iter()
        .map(|h| {
            let page = vw_doc::BlockId::parse_reference(&h.id)
                .ok()
                .and_then(|id| pages.as_ref()?.page_of.get(&id).copied());
            let mut v = json!({"id": h.id, "level": h.level, "text": h.text});
            if let Some(page) = page {
                v["page"] = page.into();
            }
            v
        })
        .collect();
    json!({
        "trust": TRUST,
        "document": {
            "name": file.as_deref().map(name),
            "unsaved_changes": session.is_dirty(),
            "pages": pages.map(|p| p.pages),
            "paragraphs": session.doc().paragraphs().count(),
        },
        "headings": headings,
    })
}

fn view_error(e: &AgentError) -> ToolError {
    let message = match e {
        AgentError::Doc(e) => e.message_vi(),
        AgentError::StaleCursor => "Đoạn mà con trỏ chỉ tới không còn. Hãy đọc lại từ đầu khoảng.",
        AgentError::BadCursor => "Con trỏ không đúng. Dùng nguyên giá trị 'next' đã nhận.",
    };
    ToolError::new(e.code(), message)
}

fn read(args: &Args<'_>, session: &mut Session) -> Result<Value> {
    let request = ReadRequest {
        from: args.str("from"),
        to: args.str("to"),
        max_chars: args.usize("max_chars"),
        cursor: args.str("cursor"),
        ids: args.strings("ids"),
        include_hidden: args.bool("include_hidden"),
    };
    let result = vw_agent::read(session.doc(), &request).map_err(|e| view_error(&e))?;
    let mut hidden = result.hidden_blocks.clone();
    if request.include_hidden {
        hidden.extend(
            result
                .blocks
                .iter()
                .filter(|b| b.hidden)
                .map(|b| b.id.clone()),
        );
    }
    let mut v = json!({
        "trust": result.trust,
        "text": result.text,
        "hidden_blocks": hidden,
        "next": result.next,
    });
    if !result.not_read.is_empty() {
        v["not_read"] = json!(result.not_read);
    }
    if !result.annotations.is_empty() {
        v["annotations"] = json!(result.annotations);
    }
    Ok(v)
}

fn search(args: &Args<'_>, session: &mut Session) -> Result<Value> {
    let request = SearchRequest {
        query: args.str("query").unwrap_or_default(),
        match_diacritics: args.bool("match_diacritics"),
        limit: args.usize("limit").map(|n| n.min(200)),
        cursor: args.str("cursor"),
    };
    if request.query.trim().is_empty() {
        return Err(invalid("Tham số 'query' đang trống."));
    }
    let result = vw_agent::search(session.doc(), &request).map_err(|e| view_error(&e))?;
    Ok(json!(result))
}

fn check(args: &Args<'_>, host: &mut dyn Host) -> Result<Value> {
    let kinds = args
        .strings("kinds")
        .iter()
        .map(|k| {
            CheckKind::parse(k).ok_or_else(|| {
                let known: Vec<&str> = CheckKind::ALL.iter().map(|k| k.id()).collect();
                invalid(format!(
                    "Không có loại kiểm tra '{k}'. Các loại: {}.",
                    known.join(", ")
                ))
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let pages = host.pages();
    let result = vw_agent::check(host.session().doc(), &kinds, pages.as_ref());
    Ok(json!(result))
}

fn apply(args: &Args<'_>, single: bool, session: &mut Session, origin: &Origin) -> Result<Value> {
    let calls: Vec<Call> = if single {
        vec![Call {
            command: args.str("command").unwrap_or_default(),
            params: args.0.get("params").cloned().unwrap_or_else(|| json!({})),
        }]
    } else {
        let list = args.0.get("commands").and_then(Value::as_array);
        let list = list.map(Vec::as_slice).unwrap_or_default();
        if list.is_empty() {
            return Err(invalid("Lô không có lệnh nào."));
        }
        if list.len() > MAX_COMMANDS {
            return Err(ToolError::new(
                "batch_too_large",
                format!(
                    "Lô có {} lệnh; nhiều nhất {MAX_COMMANDS}. Hãy chia lô.",
                    list.len()
                ),
            ));
        }
        list.iter()
            .enumerate()
            .map(|(i, c)| {
                let command = c.get("command").and_then(Value::as_str);
                let command = command.ok_or_else(|| ToolError {
                    index: Some(i),
                    ..invalid("Mỗi lệnh cần có 'command' là chuỗi và 'params' là đối tượng.")
                })?;
                Ok(Call {
                    command: command.to_owned(),
                    params: c.get("params").cloned().unwrap_or_else(|| json!({})),
                })
            })
            .collect::<Result<_>>()?
    };
    let dry_run = args.bool("dry_run");
    let alone = |c: &vw_engine::CommandInfo| !c.batchable && c.id == calls[0].command;
    if single && !dry_run && vw_engine::command_list().iter().any(alone) {
        // Not for batches, so it runs by itself, or says who may run it.
        let done = session.run(&calls[0].command, &calls[0].params, origin);
        let mut done = done.map_err(|e| ToolError::new(e.code(), e.message_vi()))?;
        done["applied"] = json!(true);
        return Ok(done);
    }
    let done = session.run_batch_at(&calls, origin, dry_run, Positions::Chars);
    let outcome = done.map_err(|e| ToolError {
        index: (!single).then_some(e.index),
        ..ToolError::new(e.error.code(), e.error.message_vi())
    })?;
    let changes: Vec<Value> = outcome
        .changes
        .iter()
        .map(|c| json!({"target": c.target, "property": c.property, "old": c.old, "new": c.new}))
        .collect();
    Ok(json!({"dry_run": dry_run, "applied": !dry_run, "tracked": !dry_run, "changes": changes}))
}

fn commands() -> Value {
    let list: Vec<Value> = vw_engine::command_list()
        .into_iter()
        .map(|c| {
            let params: Vec<Value> = c
                .params
                .iter()
                .map(|p| json!({"name": p.name, "type": kind(p.kind), "required": p.required}))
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

fn kind(k: ParamKind) -> &'static str {
    match k {
        ParamKind::Target => "block id",
        ParamKind::String => "string",
        ParamKind::OptionalString => "string or null",
        ParamKind::Integer => "integer",
        ParamKind::Bool => "boolean",
        ParamKind::Number => "number",
        ParamKind::Object => "object",
        ParamKind::Array => "array",
    }
}
