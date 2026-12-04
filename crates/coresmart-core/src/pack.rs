//! Method-pack manifest (`pack.toml`) parsing and validation.
//!
//! A pack is a versioned, declarative folder: entity types, templates, views
//! and quality gates, with no executable code (ADR-0007). Built-in packs use
//! the same format as user packs. Validation only reads files: nothing is
//! written into the pack folder (ADR-0006).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::{Error, Result};
use crate::manifest::{is_valid_id, KNOWN_KINDS};

/// Pack manifest file name (English: part of the contract).
pub const PACK_FILE: &str = "pack.toml";

/// Schema identifier of the pack format this build understands.
pub const SUPPORTED_SCHEMA: &str = "coresmart/pack@1";

/// A parsed method-pack manifest.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Pack {
    pub schema: String,
    pub pack: PackMeta,
    #[serde(default)]
    pub entities: Vec<Entity>,
    #[serde(default)]
    pub templates: Vec<Template>,
    #[serde(default)]
    pub views: Vec<View>,
    #[serde(default)]
    pub gates: Vec<Gate>,
    /// Unknown root keys; reported, never silently ignored.
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

/// Identity and user-facing text keys of a pack.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct PackMeta {
    pub id: String,
    /// Exact version; ranges and wildcards are not supported (ADR-0015).
    pub version: String,
    /// Fluent id for the display name; no literal translated text in the pack.
    #[serde(default)]
    pub name_key: Option<String>,
    #[serde(default)]
    pub description_key: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

/// A stable entity type the pack declares; bound by the workspace manifest.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Entity {
    pub id: String,
    /// One of `KNOWN_KINDS`.
    pub kind: String,
    #[serde(default = "default_required")]
    pub required: bool,
    /// `table` entities: entity field to header text (WORKSPACE-SPEC).
    #[serde(default)]
    pub columns: Option<BTreeMap<String, String>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

fn default_required() -> bool {
    true
}

/// A template file inside the pack folder.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Template {
    pub id: String,
    pub path: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

/// One ordered board column declared by a pack view.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct ViewColumn {
    pub id: String,
    #[serde(default)]
    pub folder: String,
    pub name_key: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

/// A declared view definition.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct View {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub columns: Vec<ViewColumn>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

/// A quality gate attached to a declared entity.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Gate {
    pub id: String,
    pub entity: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

/// A valid pack plus the warnings collected while validating it.
#[derive(Debug, Clone, PartialEq)]
pub struct PackReport {
    pub pack: Pack,
    pub warnings: Vec<String>,
}

/// Parse and validate the text of a `pack.toml`.
pub fn parse(text: &str) -> Result<PackReport> {
    let pack: Pack = toml::from_str(text)
        .map_err(|source| Error::PackParse(PACK_FILE.into(), Box::new(source)))?;
    validate(&pack)?;

    let mut warnings = Vec::new();
    collect_warnings("unchecked root key(s)", &pack.extra, &mut warnings);
    collect_warnings(
        "unchecked key(s) in [pack]",
        &pack.pack.extra,
        &mut warnings,
    );
    for entity in &pack.entities {
        collect_warnings(
            &format!("unchecked key(s) in entity `{}`", entity.id),
            &entity.extra,
            &mut warnings,
        );
    }
    for template in &pack.templates {
        collect_warnings(
            &format!("unchecked key(s) in template `{}`", template.id),
            &template.extra,
            &mut warnings,
        );
    }
    for view in &pack.views {
        collect_warnings(
            &format!("unchecked key(s) in view `{}`", view.id),
            &view.extra,
            &mut warnings,
        );
        for column in &view.columns {
            collect_warnings(
                &format!("unchecked key(s) in view column `{}`", column.id),
                &column.extra,
                &mut warnings,
            );
        }
    }
    for gate in &pack.gates {
        collect_warnings(
            &format!("unchecked key(s) in gate `{}`", gate.id),
            &gate.extra,
            &mut warnings,
        );
    }
    Ok(PackReport { pack, warnings })
}

/// Read and validate `pack.toml` from a folder; never writes into it.
pub fn load(dir: &Path) -> Result<PackReport> {
    let file = dir.join(PACK_FILE);
    if !file.is_file() {
        return Err(Error::PackNotFound(file.display().to_string()));
    }
    let raw = fs::read_to_string(&file)
        .map_err(|source| Error::PackRead(file.display().to_string(), source))?;
    parse(&raw)
}

fn collect_warnings(
    label: &str,
    extra: &BTreeMap<String, toml::Value>,
    warnings: &mut Vec<String>,
) {
    if !extra.is_empty() {
        let keys: Vec<String> = extra.keys().cloned().collect();
        warnings.push(format!("{label}: {}", keys.join(", ")));
    }
}

fn validate(pack: &Pack) -> Result<()> {
    if pack.schema != SUPPORTED_SCHEMA {
        return Err(Error::UnsupportedPackSchema {
            found: pack.schema.clone(),
            supported: SUPPORTED_SCHEMA.to_string(),
        });
    }
    check_id("pack", &pack.pack.id)?;
    check_version(&pack.pack.version)?;

    let mut entity_ids = BTreeSet::new();
    for entity in &pack.entities {
        check_id("entity", &entity.id)?;
        if !KNOWN_KINDS.contains(&entity.kind.as_str()) {
            return Err(Error::UnknownEntityKind {
                id: entity.id.clone(),
                kind: entity.kind.clone(),
            });
        }
        if !entity_ids.insert(entity.id.clone()) {
            return Err(Error::DuplicatePackItem {
                section: "entity".to_string(),
                id: entity.id.clone(),
            });
        }
    }
    check_unique(
        "template",
        pack.templates.iter().map(|item| item.id.as_str()),
    )?;
    for template in &pack.templates {
        check_id("template", &template.id)?;
        check_path("template", &template.path)?;
    }
    check_unique("view", pack.views.iter().map(|item| item.id.as_str()))?;
    for view in &pack.views {
        check_id("view", &view.id)?;
        let mut folders = BTreeSet::new();
        for column in &view.columns {
            check_id("view-column", &column.id)?;
            if column.name_key.trim().is_empty() {
                return Err(Error::EmptyPackNameKey {
                    view: view.id.clone(),
                    column: column.id.clone(),
                });
            }
            if column.folder.contains('/') || column.folder.contains('\\') || column.folder == ".."
            {
                return Err(Error::BadViewColumnFolder {
                    view: view.id.clone(),
                    folder: column.folder.clone(),
                });
            }
            if !folders.insert(column.folder.clone()) {
                return Err(Error::DuplicatePackItem {
                    section: "view-column".to_string(),
                    id: column.folder.clone(),
                });
            }
        }
    }
    check_unique("gate", pack.gates.iter().map(|item| item.id.as_str()))?;
    for gate in &pack.gates {
        check_id("gate", &gate.id)?;
        if !entity_ids.contains(&gate.entity) {
            return Err(Error::UnknownPackEntity {
                gate: gate.id.clone(),
                entity: gate.entity.clone(),
            });
        }
    }
    Ok(())
}

fn check_id(section: &str, id: &str) -> Result<()> {
    if !is_valid_id(id) {
        return Err(Error::BadPackId {
            section: section.to_string(),
            id: id.to_string(),
        });
    }
    Ok(())
}

fn check_version(version: &str) -> Result<()> {
    if version.trim().is_empty() {
        return Err(Error::EmptyPackVersion);
    }
    if version
        .chars()
        .any(|ch| ch.is_whitespace() || "^*~<>=,|".contains(ch))
    {
        return Err(Error::RangePackVersion(version.to_string()));
    }
    Ok(())
}

fn check_path(section: &str, relative: &str) -> Result<()> {
    let unsafe_path = relative.is_empty()
        || relative.starts_with('/')
        || relative.contains('\\')
        || relative
            .split('/')
            .any(|part| part == ".." || part.is_empty());
    if unsafe_path {
        return Err(Error::UnsafePackPath {
            section: section.to_string(),
            path: relative.to_string(),
        });
    }
    Ok(())
}

fn check_unique<'a>(section: &str, ids: impl Iterator<Item = &'a str>) -> Result<()> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(Error::DuplicatePackItem {
                section: section.to_string(),
                id: id.to_string(),
            });
        }
    }
    Ok(())
}
