//! Connecting in one step through a gateway that lets other apps ask for a key (OAuth PKCE).

use std::time::Duration;

use crate::{AiError, Cancel, Model, Provider, Secret};

/// A family of models with a one-click button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Claude,
    ChatGpt,
    Gemini,
}

/// One chat model of each family, for the one-click buttons.
pub fn featured(models: &[Model]) -> Vec<(Family, &Model)> {
    let _ = models;
    Vec::new()
}

/// A sign-in under way: the page to open, and the port the key comes back to.
pub struct SignIn {
    url: String,
}

impl SignIn {
    pub fn start(provider: Provider, page: &str) -> Result<SignIn, AiError> {
        let _ = (provider, page);
        Ok(SignIn { url: String::new() })
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn finish(self, cancel: &Cancel, wait: Duration) -> Result<Secret, AiError> {
        let _ = (cancel, wait);
        Err(AiError::SignIn("Chưa làm.".into()))
    }
}
