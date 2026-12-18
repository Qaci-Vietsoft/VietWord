//! Where a model runs: a provider the person has a key for, or a program on this computer.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::AiError;

/// A kind of provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Anthropic,
    OpenAi,
    Gemini,
    OpenRouter,
    /// Any address that speaks the OpenAI-compatible protocol.
    Custom,
    /// The organization's own AI gateway, set in its policy (ADR-0005).
    Gateway,
    Ollama,
    LmStudio,
    /// Claude Code installed on this computer and signed in by the person with their own Claude
    /// plan; run as a program for each request (ADR-0012, decision 9).
    ClaudeCode,
    /// The person's ChatGPT plan, through OpenAI's "ChatGPT plan usage" sign-in (ADR-0012,
    /// decision 10).
    ChatGpt,
}

/// How to talk to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Protocol {
    /// Anthropic Messages API.
    Messages,
    /// OpenAI-compatible Chat Completions.
    Chat,
    /// Ollama's own chat, the one that takes the context length with the request. Its
    /// OpenAI-compatible address cuts long text without saying so.
    Ollama,
}

impl Kind {
    pub const ALL: [Kind; 10] = [
        Kind::Anthropic,
        Kind::OpenAi,
        Kind::Gemini,
        Kind::OpenRouter,
        Kind::Custom,
        Kind::Gateway,
        Kind::Ollama,
        Kind::LmStudio,
        Kind::ClaudeCode,
        Kind::ChatGpt,
    ];

    /// The name in settings, policies and the key store.
    pub fn id(self) -> &'static str {
        match self {
            Kind::Anthropic => "anthropic",
            Kind::OpenAi => "open_ai",
            Kind::Gemini => "gemini",
            Kind::OpenRouter => "open_router",
            Kind::Custom => "custom",
            Kind::Gateway => "gateway",
            Kind::Ollama => "ollama",
            Kind::LmStudio => "lm_studio",
            Kind::ClaudeCode => "claude_code",
            Kind::ChatGpt => "chatgpt_plan",
        }
    }

    pub fn parse(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Anthropic => "Anthropic (Claude)",
            Kind::OpenAi => "OpenAI",
            Kind::Gemini => "Google Gemini",
            Kind::OpenRouter => "OpenRouter",
            Kind::Custom => "Địa chỉ tự nhập (tương thích OpenAI)",
            Kind::Gateway => "Cổng AI của tổ chức",
            Kind::Ollama => "Ollama (trên máy)",
            Kind::LmStudio => "LM Studio (trên máy)",
            Kind::ClaudeCode => "Claude Code trên máy (gói Claude của bạn)",
            Kind::ChatGpt => "Gói ChatGPT của bạn",
        }
    }

    pub fn default_url(self) -> &'static str {
        match self {
            Kind::Anthropic => "https://api.anthropic.com",
            Kind::OpenAi => "https://api.openai.com/v1",
            Kind::Gemini => "https://generativelanguage.googleapis.com/v1beta/openai",
            Kind::OpenRouter => "https://openrouter.ai/api/v1",
            Kind::Custom | Kind::Gateway => "",
            Kind::Ollama => "http://localhost:11434",
            Kind::LmStudio => "http://127.0.0.1:1234/v1",
            Kind::ClaudeCode => "program://claude",
            Kind::ChatGpt => "https://api.openai.com/v1",
        }
    }

    pub(crate) fn protocol(self) -> Protocol {
        match self {
            Kind::Anthropic => Protocol::Messages,
            Kind::Ollama => Protocol::Ollama,
            _ => Protocol::Chat,
        }
    }

    /// Programs meant to run on the person's own computer.
    pub fn is_program(self) -> bool {
        matches!(self, Kind::Ollama | Kind::LmStudio)
    }

    /// The country data is processed in, for the consent dialog.
    pub fn country(self) -> &'static str {
        match self {
            Kind::Anthropic | Kind::OpenAi | Kind::Gemini | Kind::ClaudeCode | Kind::ChatGpt => {
                "Hoa Kỳ (và nước khác theo điều khoản của nhà cung cấp)"
            }
            Kind::OpenRouter => "Hoa Kỳ, rồi chuyển tiếp tới nơi chạy mô hình bạn chọn",
            Kind::Gateway => {
                "Qua cổng của tổ chức, rồi tới nhà cung cấp mô hình theo hợp đồng của tổ chức"
            }
            Kind::Custom | Kind::Ollama | Kind::LmStudio => {
                "Không rõ: tùy nơi đặt máy chủ bạn đã nhập"
            }
        }
    }

    /// Whether the provider may train on what is sent, for the consent dialog. A summary of
    /// published terms, which change: the dialog links to them.
    pub fn training(self) -> &'static str {
        match self {
            Kind::Anthropic | Kind::OpenAi => {
                "Theo điều khoản API, mặc định không dùng dữ liệu của bạn để huấn luyện, trừ khi tài khoản của bạn cho phép."
            }
            Kind::Gemini => {
                "Gói miễn phí: Google có thể dùng dữ liệu để cải thiện sản phẩm. Gói trả phí: không dùng."
            }
            Kind::OpenRouter => {
                "Tùy nơi chạy mô hình bạn chọn; một số nơi có thể dùng dữ liệu để huấn luyện."
            }
            Kind::Gateway => {
                "Theo hợp đồng của tổ chức với nhà cung cấp; hỏi người quản lý của bạn."
            }
            Kind::Custom | Kind::Ollama | Kind::LmStudio => {
                "Không rõ: hãy hỏi người quản lý máy chủ này."
            }
            Kind::ChatGpt => {
                "Theo điều khoản gói ChatGPT của bạn: OpenAI có thể dùng dữ liệu để cải thiện mô hình trừ khi bạn tắt tùy chọn đó trong phần kiểm soát dữ liệu của ChatGPT."
            }
            Kind::ClaudeCode => {
                "Theo điều khoản gói Claude của bạn: với gói cá nhân, Anthropic chỉ dùng dữ liệu để huấn luyện khi bạn bật tùy chọn đó trong phần quyền riêng tư của tài khoản Claude."
            }
        }
    }

    /// The provider's terms, when there is one to link to.
    pub fn terms_url(self) -> Option<&'static str> {
        match self {
            Kind::Anthropic => Some("https://www.anthropic.com/legal/commercial-terms"),
            Kind::OpenAi => Some("https://openai.com/policies/"),
            Kind::Gemini => Some("https://ai.google.dev/gemini-api/terms"),
            Kind::OpenRouter => Some("https://openrouter.ai/privacy"),
            Kind::ClaudeCode => Some("https://www.anthropic.com/legal/consumer-terms"),
            Kind::ChatGpt => Some("https://openai.com/policies/row-terms-of-use/"),
            _ => None,
        }
    }
}

/// A provider at an address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    pub kind: Kind,
    /// Without a slash at the end.
    url: String,
}

impl Provider {
    /// The provider at its usual address.
    pub fn new(kind: Kind) -> Provider {
        Provider {
            kind,
            url: kind.default_url().to_owned(),
        }
    }

    /// The provider at another address. Away from this computer it must be `https`, or the key
    /// and the text would travel in the open.
    pub fn at(kind: Kind, url: &str) -> Result<Provider, AiError> {
        let url = url.trim().trim_end_matches('/');
        let provider = Provider {
            kind,
            url: url.to_owned(),
        };
        let plain = !url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "@?#\\".contains(c));
        let secure = url.starts_with("https://");
        let open = url.starts_with("http://") && provider.on_this_computer();
        if plain && !provider.host().is_empty() && (secure || open) {
            Ok(provider)
        } else {
            Err(AiError::BadUrl)
        }
    }

    /// A program at a known place on this computer, instead of looking for it by name.
    pub fn program(kind: Kind, path: &std::path::Path) -> Provider {
        Provider {
            kind,
            url: format!("program://{}", path.display()),
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// Host and port, as written in the address.
    pub fn host(&self) -> &str {
        let rest = self.url.split_once("://").map_or("", |(_, r)| r);
        if self.kind.runs_program() {
            // The program's name, not the folder it is in.
            return rest.rsplit(['/', '\\']).next().unwrap_or_default();
        }
        rest.split('/').next().unwrap_or_default()
    }

    fn on_this_computer(&self) -> bool {
        let host = self.host();
        let name = match host.strip_prefix('[') {
            Some(v6) => v6.split(']').next().unwrap_or_default(),
            None => host.split(':').next().unwrap_or_default(),
        };
        name.eq_ignore_ascii_case("localhost")
            || name.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
    }

    /// Whether the text stays on this computer. A named provider never counts as local, even
    /// behind a local address, since it passes the text on.
    pub fn is_local(&self) -> bool {
        (self.kind.is_program() || self.kind == Kind::Custom) && self.on_this_computer()
    }

    /// Own servers and programs may not ask for a key; the named providers do.
    pub(crate) fn works_without_key(&self) -> bool {
        self.kind.is_program() || matches!(self.kind, Kind::Custom | Kind::ClaudeCode)
    }

    /// Whether requests are paid by the token. A model on this computer costs nothing more, and
    /// a plan run through a program is paid by the month.
    pub(crate) fn is_metered(&self) -> bool {
        !self.is_local() && !self.kind.runs_program() && self.kind != Kind::ChatGpt
    }

    /// The name of its key in the key store. With the host in it, so a key is never sent to
    /// another address than the one it was given for.
    pub(crate) fn account(&self) -> String {
        format!("{}@{}", self.kind.id(), self.host())
    }
}

/// A model a provider offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    /// How many tokens fit in, as the provider says or a cautious guess.
    pub context: u32,
    /// The most it writes in one answer, when the provider says.
    #[serde(default)]
    pub max_output: Option<u32>,
}

impl Kind {
    /// The context length to assume when the provider does not say.
    pub(crate) fn usual_context(self) -> u32 {
        match self {
            Kind::Anthropic | Kind::ClaudeCode => 200_000,
            Kind::OpenAi | Kind::ChatGpt => 128_000,
            Kind::Gemini => 1_000_000,
            Kind::OpenRouter | Kind::Custom | Kind::Gateway => 32_000,
            Kind::Ollama | Kind::LmStudio => 4_096,
        }
    }
}

impl Kind {
    /// The page where the person signs in to their own account at the provider and makes a
    /// key, or downloads the program.
    /// Never the chat product's sign-in, which other apps may not use (ADR-0012).
    pub fn sign_in_url(self) -> Option<&'static str> {
        match self {
            Kind::Anthropic => Some("https://platform.claude.com/settings/keys"),
            Kind::OpenAi => Some("https://platform.openai.com/api-keys"),
            Kind::Gemini => Some("https://aistudio.google.com/apikey"),
            Kind::OpenRouter => Some("https://openrouter.ai/settings/keys"),
            Kind::Ollama => Some("https://ollama.com/download"),
            Kind::LmStudio => Some("https://lmstudio.ai"),
            // How to install Claude Code; signing in happens in Claude Code itself.
            Kind::ClaudeCode => Some("https://code.claude.com/docs/en/setup"),
            // Signing in happens on OpenAI's own page, opened from the card.
            Kind::Custom | Kind::Gateway | Kind::ChatGpt => None,
        }
    }

    /// The page where the person allows this app on their account and the key comes back by
    /// itself (OAuth PKCE): only the gateway that offers it to other apps.
    pub fn sign_in_page(self) -> Option<&'static str> {
        match self {
            Kind::OpenRouter => Some("https://openrouter.ai/auth"),
            _ => None,
        }
    }

    /// The provider a pasted key comes from, by how its keys begin.
    pub fn from_key(key: &str) -> Option<Kind> {
        let key = key.trim();
        // The longer beginnings first: every one of these also starts with `sk-`.
        [
            ("sk-ant-", Kind::Anthropic),
            ("sk-or-", Kind::OpenRouter),
            ("AIza", Kind::Gemini),
            ("sk-", Kind::OpenAi),
        ]
        .into_iter()
        .find(|(start, _)| key.starts_with(start))
        .map(|(_, kind)| kind)
    }
}
