//! Settings for the AI hub (ADR-0017).
//!
//! The file lives in CORE-SMART's data directory, never in the opened
//! workspace (ADR-0006). Reading settings never creates a file. Credentials
//! are not part of this model; they live in the OS keychain.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Settings file name inside the application data directory.
pub const SETTINGS_FILE: &str = "settings.toml";

pub fn settings_path(data_dir: &Path) -> PathBuf {
    data_dir.join(SETTINGS_FILE)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    OpenAiCompatible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderSettings {
    pub kind: ProviderKind,
    pub base_url: String,
    pub model: String,
    /// Keychain account label; the credential itself is never stored here.
    pub secret_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub provider: ProviderSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            provider: ProviderSettings {
                kind: ProviderKind::OpenAiCompatible,
                base_url: "https://api.openai.com/v1".to_string(),
                model: "gpt-4o-mini".to_string(),
                secret_label: "coresmart-openai".to_string(),
            },
        }
    }
}

impl Settings {
    fn validate(&self) -> Result<()> {
        if self.provider.base_url.trim().is_empty() {
            return Err(Error::InvalidSettings(
                "base_url must not be empty".to_string(),
            ));
        }
        if self.provider.model.trim().is_empty() {
            return Err(Error::InvalidSettings(
                "model must not be empty".to_string(),
            ));
        }
        if self.provider.secret_label.trim().is_empty() {
            return Err(Error::InvalidSettings(
                "secret_label must not be empty".to_string(),
            ));
        }
        Ok(())
    }
}

pub fn load(data_dir: &Path) -> Result<Option<Settings>> {
    let path = settings_path(data_dir);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(Error::SettingsRead(path.display().to_string(), source)),
    };
    let settings: Settings = toml::from_str(&text)
        .map_err(|source| Error::SettingsParse(path.display().to_string(), Box::new(source)))?;
    settings.validate()?;
    Ok(Some(settings))
}

pub fn save(data_dir: &Path, settings: &Settings) -> Result<()> {
    settings.validate()?;
    fs::create_dir_all(data_dir)
        .map_err(|source| Error::SettingsWrite(data_dir.display().to_string(), source))?;
    let text = toml::to_string_pretty(settings)
        .map_err(|source| Error::SettingsEncode(source.to_string()))?;
    let path = settings_path(data_dir);
    fs::write(&path, text)
        .map_err(|source| Error::SettingsWrite(path.display().to_string(), source))
}
