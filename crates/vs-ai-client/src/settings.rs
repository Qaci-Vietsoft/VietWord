//! The person's choices. Kept in a plain file, which is why no key is ever in here.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::provider::{Kind, Model, Provider};

/// What the person pays for a model, in đồng for a million tokens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Price {
    pub input: f64,
    pub output: f64,
}

/// The person agreed to send text to this provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consent {
    pub kind: Kind,
    pub host: String,
    pub at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Off until the person turns it on (AI-F07).
    pub enabled: bool,
    pub provider: Option<Provider>,
    /// Every provider connected and not removed, to move between them (AI-F01).
    pub accounts: Vec<Provider>,
    /// The model chosen at each provider, by the provider's address.
    pub models: BTreeMap<String, Model>,
    /// A local model to use when the organization allows only those.
    pub local: Option<Provider>,
    /// Mask personal data for providers elsewhere.
    pub mask: bool,
    /// And for models on this computer.
    pub mask_local: bool,
    pub consents: Vec<Consent>,
    /// By `address#model`.
    pub prices: BTreeMap<String, Price>,
    /// The most to spend in a day, in đồng.
    pub daily_cap: Option<f64>,
    /// This computer's opaque name for OpenAI's sign-in, made once (ADR-0012, decision 10).
    pub host_id: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enabled: false,
            provider: None,
            accounts: Vec::new(),
            models: BTreeMap::new(),
            local: None,
            mask: true,
            mask_local: false,
            consents: Vec::new(),
            prices: BTreeMap::new(),
            daily_cap: None,
            host_id: None,
        }
    }
}

impl Settings {
    pub fn model(&self, provider: &Provider) -> Option<&Model> {
        self.models.get(provider.url())
    }

    pub fn price(&self, provider: &Provider, model: &str) -> Option<Price> {
        self.prices.get(&price_key(provider, model)).copied()
    }

    /// Sets or, with None, forgets a price.
    pub fn set_price(&mut self, provider: &Provider, model: &str, price: Option<Price>) {
        let key = price_key(provider, model);
        match price {
            Some(p) => self.prices.insert(key, p),
            None => self.prices.remove(&key),
        };
    }

    pub fn consented(&self, provider: &Provider) -> bool {
        self.consents
            .iter()
            .any(|c| c.kind == provider.kind && c.host == provider.host())
    }
}

fn price_key(provider: &Provider, model: &str) -> String {
    format!("{}#{model}", provider.url())
}
