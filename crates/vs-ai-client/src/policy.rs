//! What the organization allows (AI-F12). Set by an administrator where an ordinary user
//! cannot write; it wins over the person's settings.
//!
//! Windows: `HKLM\SOFTWARE\Policies\VietSoft\AI`, values `Mode` (`any`, `off`, `local`, `only`),
//! `Providers` (names separated by commas, for `only`), `ForceMask` and `AllowAgents` (0 or 1).
//! Elsewhere a JSON file with the same names in lower case.

use crate::provider::{Kind, Provider};

/// Which models may be used.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Allowed {
    #[default]
    Any,
    Nothing,
    /// Only models on this computer.
    LocalOnly,
    Only(Vec<Kind>),
}

/// The organization's own AI gateway (ADR-0005): people sign in with their account at the
/// organization, and the gateway holds the keys for the models.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgGateway {
    /// The organization's name, as people know it.
    pub name: String,
    /// The gateway's OpenAI-compatible address.
    pub url: String,
    /// The page where people sign in and allow VietSoft.
    pub login_page: String,
    /// The model to use unless the person picks another.
    pub model: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    pub allowed: Allowed,
    /// Personal data is masked for providers elsewhere, whatever the person chose.
    pub force_mask: bool,
    /// Outside agents may connect through the MCP gate, if the person turns it on.
    pub allow_agents: bool,
    /// The organization's AI gateway, when it has one.
    pub gateway: Option<OrgGateway>,
}

impl Default for Policy {
    fn default() -> Self {
        Policy {
            allowed: Allowed::Any,
            force_mask: false,
            allow_agents: true,
            gateway: None,
        }
    }
}

impl Policy {
    /// AI off altogether: an exam, or a policy that cannot be read.
    pub fn off() -> Policy {
        Policy {
            allowed: Allowed::Nothing,
            force_mask: true,
            allow_agents: false,
            gateway: None,
        }
    }

    pub fn allows(&self, provider: &Provider) -> bool {
        match &self.allowed {
            Allowed::Any => true,
            Allowed::Nothing => false,
            Allowed::LocalOnly => provider.is_local(),
            Allowed::Only(kinds) => kinds.contains(&provider.kind),
        }
    }

    /// The organization's gateway as a provider, with its sign-in page.
    pub fn gateway_provider(&self) -> Option<(Provider, String)> {
        None
    }

    /// The policy on this computer; the default one when the administrator set none.
    pub fn load() -> Policy {
        from_registry().or_else(from_file).unwrap_or_default()
    }

    /// Builds a policy from its values. A mode nobody knows turns AI off: an administrator
    /// wanted a limit, so a typo must not lift it.
    pub fn from_values(
        mode: &str,
        providers: &str,
        force_mask: bool,
        allow_agents: bool,
    ) -> Policy {
        let allowed = match mode.trim().to_ascii_lowercase().as_str() {
            "" | "any" => Allowed::Any,
            "local" => Allowed::LocalOnly,
            "only" => Allowed::Only(
                providers
                    .split(',')
                    .filter_map(|p| Kind::parse(p.trim()))
                    .collect(),
            ),
            _ => return Policy::off(),
        };
        Policy {
            allowed,
            force_mask,
            allow_agents,
            gateway: None,
        }
    }

    /// Reads the policy file. One that cannot be read turns AI off.
    pub fn from_json(text: &str) -> Policy {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
            return Policy::off();
        };
        let s = |name: &str| v.get(name).and_then(|v| v.as_str()).unwrap_or_default();
        let b = |name: &str, default| v.get(name).and_then(|v| v.as_bool()).unwrap_or(default);
        if !v.is_object() {
            return Policy::off();
        }
        Policy::from_values(
            s("mode"),
            s("providers"),
            b("force_mask", false),
            b("allow_agents", true),
        )
    }
}

#[cfg(windows)]
fn from_registry() -> Option<Policy> {
    let key = windows_registry::LOCAL_MACHINE
        .open(r"SOFTWARE\Policies\VietSoft\AI")
        .ok()?;
    let s = |name: &str| key.get_string(name).unwrap_or_default();
    let b = |name: &str, default: bool| key.get_u32(name).map_or(default, |n| n != 0);
    Some(Policy::from_values(
        &s("Mode"),
        &s("Providers"),
        b("ForceMask", false),
        b("AllowAgents", true),
    ))
}

#[cfg(not(windows))]
fn from_registry() -> Option<Policy> {
    None
}

#[cfg(windows)]
fn from_file() -> Option<Policy> {
    None
}

#[cfg(not(windows))]
fn from_file() -> Option<Policy> {
    let path = if cfg!(target_os = "macos") {
        "/Library/Application Support/VietSoft/ai-policy.json"
    } else {
        "/etc/vietsoft/ai-policy.json"
    };
    match std::fs::read_to_string(path) {
        Ok(text) => Some(Policy::from_json(&text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => Some(Policy::off()),
    }
}
