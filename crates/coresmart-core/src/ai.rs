//! AI provider abstraction and keychain-backed secrets (ADR-0008, ADR-0017).
//!
//! A provider returns text only. There is no write path from this module:
//! non-human changes go through the M2 proposal queue and need a human
//! approval (ADR-0008). Secrets come from a SecretStore; the default store
//! is the OS keychain and there is no file fallback.

use keyring::Entry;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::settings::ProviderSettings;

pub trait SecretStore {
    fn get(&self, label: &str) -> Result<Option<String>>;
    fn set(&self, label: &str, value: &str) -> Result<()>;
    fn delete(&self, label: &str) -> Result<()>;
}

/// Secrets in the operating system keychain. No file or environment fallback.
pub struct KeychainStore {
    service: String,
}

impl KeychainStore {
    pub const DEFAULT_SERVICE: &'static str = "CORE-SMART";

    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }

    pub fn default_store() -> Self {
        Self::new(Self::DEFAULT_SERVICE)
    }

    fn entry(&self, label: &str) -> Result<Entry> {
        Entry::new(&self.service, label).map_err(|err| Error::Keychain(err.to_string()))
    }
}

impl SecretStore for KeychainStore {
    fn get(&self, label: &str) -> Result<Option<String>> {
        match self.entry(label)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(err) => Err(Error::Keychain(err.to_string())),
        }
    }

    fn set(&self, label: &str, value: &str) -> Result<()> {
        self.entry(label)?
            .set_password(value)
            .map_err(|err| Error::Keychain(err.to_string()))
    }

    fn delete(&self, label: &str) -> Result<()> {
        match self.entry(label)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(err) => Err(Error::Keychain(err.to_string())),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

impl Message {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: Role::System,
            content: content.into(),
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionRequest {
    pub messages: Vec<Message>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub text: String,
    pub model: String,
}

pub trait Provider {
    fn complete(&self, request: &CompletionRequest) -> Result<Completion>;
}

/// Minimal HTTP seam so provider behaviour can be tested without a network.
pub trait Transport {
    fn post_json(&self, url: &str, authorization: &str, body: &[u8]) -> Result<String>;
}

pub struct UreqTransport;

impl Transport for UreqTransport {
    fn post_json(&self, url: &str, authorization: &str, body: &[u8]) -> Result<String> {
        ureq::post(url)
            .set("Authorization", authorization)
            .set("Content-Type", "application/json")
            .send_bytes(body)
            .map_err(|err| Error::ProviderRequest(err.to_string()))?
            .into_string()
            .map_err(|err| Error::ProviderRequest(err.to_string()))
    }
}

#[derive(Serialize)]
struct WireRequest<'a> {
    model: &'a str,
    messages: &'a [Message],
    stream: bool,
}

#[derive(Deserialize)]
struct WireResponse {
    model: Option<String>,
    choices: Vec<WireChoice>,
}

#[derive(Deserialize)]
struct WireChoice {
    message: WireMessage,
}

#[derive(Deserialize)]
struct WireMessage {
    content: Option<String>,
}

pub struct OpenAiCompatibleProvider {
    settings: ProviderSettings,
    secrets: Box<dyn SecretStore>,
    transport: Box<dyn Transport>,
}

impl OpenAiCompatibleProvider {
    pub fn new(
        settings: ProviderSettings,
        secrets: Box<dyn SecretStore>,
        transport: Box<dyn Transport>,
    ) -> Self {
        Self {
            settings,
            secrets,
            transport,
        }
    }

    pub fn with_default_transport(
        settings: ProviderSettings,
        secrets: Box<dyn SecretStore>,
    ) -> Self {
        Self::new(settings, secrets, Box::new(UreqTransport))
    }
}

impl Provider for OpenAiCompatibleProvider {
    fn complete(&self, request: &CompletionRequest) -> Result<Completion> {
        let secret = self
            .secrets
            .get(&self.settings.secret_label)?
            .ok_or_else(|| Error::MissingSecret(self.settings.secret_label.clone()))?;
        let wire = WireRequest {
            model: &self.settings.model,
            messages: &request.messages,
            stream: false,
        };
        let body = serde_json::to_vec(&wire).map_err(Error::ProviderEncode)?;
        let url = format!(
            "{}/chat/completions",
            self.settings.base_url.trim_end_matches('/')
        );
        let response = self
            .transport
            .post_json(&url, &format!("Bearer {secret}"), &body)?;
        let parsed: WireResponse =
            serde_json::from_str(&response).map_err(Error::ProviderDecode)?;
        let text = parsed
            .choices
            .first()
            .and_then(|choice| choice.message.content.clone())
            .ok_or(Error::EmptyProviderResponse)?;
        Ok(Completion {
            text,
            model: parsed.model.unwrap_or_else(|| self.settings.model.clone()),
        })
    }
}
