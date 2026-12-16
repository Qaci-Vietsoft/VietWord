//! API keys live in the operating system's key store and nowhere else (AI-F02).

use std::collections::HashMap;
use std::fmt;
use std::sync::{Mutex, PoisonError};

/// A key or token. Printing it shows the last four characters only.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(s: &str) -> Secret {
        Secret(s.trim().to_owned())
    }

    /// The value itself, for the request that needs it.
    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `••••abcd`; only dots for a short one.
    pub fn hint(&self) -> String {
        let n = self.0.chars().count();
        let shown = if n >= 12 { n - 4 } else { n };
        let last: String = self.0.chars().skip(shown).collect();
        format!("••••{last}")
    }

    /// `text` with the secret covered, for messages a server sends back.
    pub(crate) fn scrub(&self, text: &str) -> String {
        if self.0.is_empty() {
            return text.to_owned();
        }
        text.replace(&self.0, &self.hint())
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hint())
    }
}

/// Somewhere to keep secrets, by account name. The error is a message in Vietnamese.
pub trait KeyStore: Send + Sync {
    fn get(&self, account: &str) -> Result<Option<Secret>, String>;
    fn set(&self, account: &str, secret: &Secret) -> Result<(), String>;
    fn remove(&self, account: &str) -> Result<(), String>;
}

/// Windows Credential Manager, the macOS Keychain, or the Secret Service on Linux.
pub struct OsKeys {
    service: String,
}

impl OsKeys {
    pub fn new(service: &str) -> OsKeys {
        OsKeys {
            service: service.to_owned(),
        }
    }

    fn entry(&self, account: &str) -> Result<keyring::v1::Entry, String> {
        keyring::v1::Entry::new(&self.service, account).map_err(|e| failed(&e))
    }
}

fn failed(e: &keyring::v1::Error) -> String {
    format!("Không dùng được kho khóa của hệ điều hành ({e}).")
}

impl KeyStore for OsKeys {
    fn get(&self, account: &str) -> Result<Option<Secret>, String> {
        match self.entry(account)?.get_password() {
            Ok(s) => Ok(Some(Secret::new(&s))),
            Err(keyring::v1::Error::NoEntry) => Ok(None),
            Err(e) => Err(failed(&e)),
        }
    }

    fn set(&self, account: &str, secret: &Secret) -> Result<(), String> {
        self.entry(account)?
            .set_password(secret.expose())
            .map_err(|e| failed(&e))
    }

    fn remove(&self, account: &str) -> Result<(), String> {
        match self.entry(account)?.delete_credential() {
            Ok(()) | Err(keyring::v1::Error::NoEntry) => Ok(()),
            Err(e) => Err(failed(&e)),
        }
    }
}

/// Keeps secrets until the program ends: for tests.
#[derive(Default)]
pub struct MemoryKeys(Mutex<HashMap<String, Secret>>);

impl KeyStore for MemoryKeys {
    fn get(&self, account: &str) -> Result<Option<Secret>, String> {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(all.get(account).cloned())
    }

    fn set(&self, account: &str, secret: &Secret) -> Result<(), String> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert(account.to_owned(), secret.clone());
        Ok(())
    }

    fn remove(&self, account: &str) -> Result<(), String> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.remove(account);
        Ok(())
    }
}
