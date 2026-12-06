//! The workspace manifest (`coresmart.toml`).
//!
//! A manifest is the application's contract with a project: it maps stable,
//! English binding ids onto files that already exist in the project, in
//! whatever language or naming scheme the project uses. The manifest belongs
//! to CORE-SMART, not to any project: by default it lives in the app's data
//! directory (ADR-0006) and is written into a project only by explicit opt-in.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::paths;

/// Schema identifier of the manifest format this build understands.
pub const SUPPORTED_SCHEMA: &str = "coresmart/workspace@1";

/// The manifest file name (English on purpose: it is part of the contract).
pub const MANIFEST_FILE: &str = "coresmart.toml";

/// Longest allowed binding id.
const MAX_ID_LEN: usize = 64;

/// Binding kinds the kernel knows about in v0.1. `file` and `folder` are
/// resolved and listed by `inspect`; the rest are validated now and parsed
/// from M2 on.
pub const KNOWN_KINDS: [&str; 7] = [
    "file",
    "folder",
    "field",
    "section",
    "table",
    "frontmatter",
    "canvas",
];

/// Identity and content language of the project.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Project {
    /// Stable identifier; optional in the file.
    #[serde(default)]
    pub id: Option<String>,
    /// Display name; required and non-empty.
    pub name: String,
    /// Content language (BCP-47); drives text direction in the UI.
    #[serde(default = "default_lang")]
    pub lang: String,
    /// Root of the project relative to the opened folder. Only `.` is
    /// supported in v0.1.
    #[serde(default = "default_root")]
    pub root: String,
}

fn default_lang() -> String {
    "en".to_string()
}

fn default_root() -> String {
    ".".to_string()
}

/// A declared method pack. Recorded in v0.1; validated against real packs
/// from M3 on.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Pack {
    pub id: String,
    #[serde(default)]
    pub version: String,
}

/// One binding: a stable English id plus where the entity lives.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Binding {
    /// One of [`KNOWN_KINDS`]; defaults to `file`.
    #[serde(default = "default_kind")]
    pub kind: String,
    /// Relative file path (mutually exclusive with `path`).
    pub file: Option<String>,
    /// Relative folder path (folder bindings; used together with `glob`).
    pub path: Option<String>,
    /// Glob for folder bindings.
    pub glob: Option<String>,
    /// `field` bindings: the label to match at a line start.
    pub label: Option<String>,
    /// `field` bindings: `exact` or `prefix`.
    #[serde(rename = "match")]
    pub match_: Option<String>,
    /// `section` bindings: heading to bind.
    pub heading: Option<String>,
    /// `section` bindings: heading level.
    pub level: Option<u8>,
    /// `table` bindings: entity field → header text.
    pub columns: Option<BTreeMap<String, String>>,
    /// `table` bindings: rows may be appended through a proposal.
    pub append: Option<bool>,
    /// `table`/`section` bindings: which table/section to use.
    pub index: Option<usize>,
    /// folder bindings: a pack board view reference (pack-id/view-id).
    #[serde(default)]
    pub view: Option<String>,
    /// `frontmatter` bindings: keys to expose.
    pub keys: Option<Vec<String>>,
    /// Anything else the manifest declares; reported, never silently ignored.
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

fn default_kind() -> String {
    "file".to_string()
}

/// The parsed and validated workspace manifest.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Manifest {
    /// Must equal [`SUPPORTED_SCHEMA`].
    pub schema: String,
    pub project: Project,
    #[serde(default)]
    pub packs: Vec<Pack>,
    #[serde(default)]
    pub bindings: BTreeMap<String, Binding>,
    /// Unknown top-level keys; reported, never silently ignored.
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

impl Manifest {
    /// Load the manifest from `root` if it exists; `Ok(None)` if absent.
    pub fn try_load(root: &Path) -> Result<Option<Self>> {
        let file = root.join(MANIFEST_FILE);
        if !file.is_file() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&file)
            .map_err(|e| Error::ManifestRead(file.display().to_string(), e))?;
        let manifest: Manifest = toml::from_str(&raw)
            .map_err(|e| Error::ManifestParse(file.display().to_string(), Box::new(e)))?;
        manifest.validate()?;
        Ok(Some(manifest))
    }

    /// Like [`Manifest::try_load`] but errors when the manifest is absent.
    pub fn load(root: &Path) -> Result<Self> {
        match Self::try_load(root)? {
            Some(manifest) => Ok(manifest),
            None => Err(Error::ManifestNotFound(
                root.join(MANIFEST_FILE).display().to_string(),
            )),
        }
    }

    /// Structural validation, independent of the file system.
    pub fn validate(&self) -> Result<()> {
        if self.schema != SUPPORTED_SCHEMA {
            return Err(Error::UnsupportedSchema {
                found: self.schema.clone(),
                supported: SUPPORTED_SCHEMA.to_string(),
            });
        }
        if self.project.name.trim().is_empty() {
            return Err(Error::EmptyProjectName);
        }
        if self.project.root != "." {
            return Err(Error::UnsupportedRoot(self.project.root.clone()));
        }
        for id in self.bindings.keys() {
            if !is_valid_id(id) {
                return Err(Error::BadBindingId(id.clone()));
            }
        }
        for (id, binding) in &self.bindings {
            if !KNOWN_KINDS.contains(&binding.kind.as_str()) {
                return Err(Error::UnknownBindingKind {
                    id: id.clone(),
                    kind: binding.kind.clone(),
                });
            }
            match (&binding.file, &binding.path) {
                (Some(file), None) => {
                    paths::ensure_entity_path(id, file)?;
                }
                (None, Some(path)) => {
                    if binding.glob.is_none() {
                        return Err(Error::MissingGlob(id.clone()));
                    }
                    paths::ensure_entity_path(id, path)?;
                }
                (Some(_), Some(_)) => {
                    return Err(Error::AmbiguousBindingPath(id.clone()));
                }
                (None, None) => {
                    return Err(Error::MissingBindingPath(id.clone()));
                }
            }
            if let Some(view) = &binding.view {
                if binding.kind != "folder" {
                    return Err(Error::ViewOnWrongKind {
                        id: id.clone(),
                        kind: binding.kind.clone(),
                    });
                }
                let mut parts = view.split('/');
                let pack_id = parts.next().unwrap_or("");
                let view_id = parts.next().unwrap_or("");
                if parts.next().is_some() || !is_valid_id(pack_id) || !is_valid_id(view_id) {
                    return Err(Error::BadViewReference(view.clone()));
                }
            }
        }
        Ok(())
    }

    /// Unknown top-level keys, for diagnostics.
    pub fn unknown_keys(&self) -> Vec<String> {
        self.extra.keys().cloned().collect()
    }
}

/// Binding ids are lowercase kebab-case: `a-z`, `0-9`, single hyphens between
/// non-empty segments.
pub fn is_valid_id(id: &str) -> bool {
    if id.is_empty() || id.len() > MAX_ID_LEN {
        return false;
    }
    id.split('-').all(|segment| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}
