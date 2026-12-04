//! Native manifest wizard (M4).
//!
//! Packs come from the embedded built-in directory and the user directory
//! under `CORE-SMART Data`. Generated manifests stay in the data directory;
//! exporting one into the project is an explicit opt-in (ADR-0016).

use std::fs;
use std::path::{Path, PathBuf};

use include_dir::{include_dir, Dir};
use serde::{Deserialize, Serialize};
use toml::Value;
use ts_rs::TS;

use coresmart_core::pack::{self, PACK_FILE};
use coresmart_core::MANIFEST_FILE;
use coresmart_core::{Error, Manifest, Result, SUPPORTED_SCHEMA as WORKSPACE_SCHEMA};

use crate::workspace;

static BUILTIN_PACKS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../../../packs");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct EntityChoice {
    pub id: String,
    pub kind: String,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct PackChoice {
    pub id: String,
    pub version: String,
    pub name_key: String,
    pub source: String,
    pub entities: Vec<EntityChoice>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct BindingInput {
    pub id: String,
    pub kind: String,
    pub path: String,
    pub label: String,
    pub glob: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ManifestDraft {
    pub text: String,
    pub diagnostics: Vec<String>,
}

fn choice(report: pack::PackReport, source: &str) -> PackChoice {
    PackChoice {
        id: report.pack.pack.id.clone(),
        version: report.pack.pack.version.clone(),
        name_key: report.pack.pack.name_key.clone().unwrap_or_default(),
        source: source.to_string(),
        entities: report
            .pack
            .entities
            .iter()
            .map(|entity| EntityChoice {
                id: entity.id.clone(),
                kind: entity.kind.clone(),
                required: entity.required,
            })
            .collect(),
        warnings: report.warnings,
    }
}

fn builtin_choices() -> Vec<PackChoice> {
    let mut out = Vec::new();
    for dir in BUILTIN_PACKS.dirs() {
        for file in dir.files() {
            if file.path().ends_with(PACK_FILE) {
                let text = String::from_utf8_lossy(file.contents());
                if let Ok(report) = pack::parse(&text) {
                    out.push(choice(report, "builtin"));
                }
            }
        }
    }
    out.sort_by(|left, right| left.id.cmp(&right.id));
    out
}

fn user_choices(data_dir: &Path) -> Vec<PackChoice> {
    let mut out = Vec::new();
    let root = data_dir.join("packs");
    let Ok(entries) = fs::read_dir(&root) else {
        return out;
    };
    for entry in entries.flatten() {
        if entry.path().is_dir() {
            if let Ok(report) = pack::load(&entry.path()) {
                out.push(choice(report, "user"));
            }
        }
    }
    out.sort_by(|left, right| left.id.cmp(&right.id));
    out
}

pub fn list(data_dir: &Path) -> Vec<PackChoice> {
    let mut packs = builtin_choices();
    packs.extend(user_choices(data_dir));
    packs
}

/// Parsed built-in and user packs, used to resolve pack-declared board views.
pub fn full_packs(data_dir: &Path) -> Vec<pack::Pack> {
    let mut out = Vec::new();
    for file in BUILTIN_PACKS.files() {
        if file.path().ends_with(PACK_FILE) {
            let text = String::from_utf8_lossy(file.contents());
            if let Ok(report) = pack::parse(&text) {
                out.push(report.pack);
            }
        }
    }
    let root = data_dir.join("packs");
    if let Ok(entries) = fs::read_dir(&root) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                if let Ok(report) = pack::load(&entry.path()) {
                    out.push(report.pack);
                }
            }
        }
    }
    out.sort_by(|left, right| left.pack.id.cmp(&right.pack.id));
    out
}

fn validated(text: &str) -> Result<Manifest> {
    let manifest: Manifest = toml::from_str(text)
        .map_err(|source| Error::ManifestParse("generated manifest".into(), Box::new(source)))?;
    manifest.validate()?;
    Ok(manifest)
}

fn binding_value(binding: &BindingInput) -> Value {
    let mut table = toml::value::Table::new();
    table.insert("kind".into(), Value::String(binding.kind.clone()));
    match binding.kind.as_str() {
        "folder" => {
            table.insert("path".into(), Value::String(binding.path.clone()));
            if !binding.glob.is_empty() {
                table.insert("glob".into(), Value::String(binding.glob.clone()));
            }
        }
        "field" => {
            table.insert("file".into(), Value::String(binding.path.clone()));
            if !binding.label.is_empty() {
                table.insert("label".into(), Value::String(binding.label.clone()));
                table.insert("match".into(), Value::String("prefix".into()));
            }
        }
        _ => {
            table.insert("file".into(), Value::String(binding.path.clone()));
        }
    }
    Value::Table(table)
}

/// Build a valid workspace manifest from the chosen packs and bindings.
pub fn build(
    project_name: &str,
    lang: &str,
    pack_ids: &[String],
    bindings: &[BindingInput],
) -> Result<ManifestDraft> {
    let mut table = toml::value::Table::new();
    table.insert("schema".into(), Value::String(WORKSPACE_SCHEMA.into()));

    let mut project = toml::value::Table::new();
    project.insert("name".into(), Value::String(project_name.to_string()));
    project.insert("lang".into(), Value::String(lang.to_string()));
    project.insert("root".into(), Value::String(".".into()));
    table.insert("project".into(), Value::Table(project));

    let packs: Vec<Value> = pack_ids
        .iter()
        .map(|id| {
            let mut pack = toml::value::Table::new();
            pack.insert("id".into(), Value::String(id.clone()));
            pack.insert("version".into(), Value::String("0.1.0".into()));
            Value::Table(pack)
        })
        .collect();
    table.insert("packs".into(), Value::Array(packs));

    let mut declared = toml::value::Table::new();
    for binding in bindings {
        declared.insert(binding.id.clone(), binding_value(binding));
    }
    table.insert("bindings".into(), Value::Table(declared));

    let text = toml::to_string_pretty(&Value::Table(table)).expect("serialise generated manifest");
    validated(&text)?;
    Ok(ManifestDraft {
        text,
        diagnostics: Vec::new(),
    })
}

fn saved_path(root: &Path, data_dir: &Path) -> Result<PathBuf> {
    Ok(data_dir
        .join("manifests")
        .join(format!("{}.toml", workspace::path_hash(root)?)))
}

/// Read a saved draft for this workspace, if any.
pub fn load_saved(root: &Path, data_dir: &Path) -> Option<Manifest> {
    let path = saved_path(root, data_dir).ok()?;
    let text = fs::read_to_string(path).ok()?;
    validated(&text).ok()
}

/// Save a generated manifest into the application data directory only.
pub fn save(root: &Path, data_dir: &Path, text: &str) -> Result<()> {
    validated(text)?;
    let path = saved_path(root, data_dir)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|source| Error::WriteIo(parent.display().to_string(), source))?;
    }
    fs::write(&path, text).map_err(|source| Error::WriteIo(path.display().to_string(), source))
}

/// Export into the project only on an explicit user action.
pub fn export(root: &Path, text: &str) -> Result<()> {
    validated(text)?;
    let path = root.join(MANIFEST_FILE);
    if path.exists() {
        return Err(Error::WriteIo(
            MANIFEST_FILE.into(),
            std::io::Error::new(std::io::ErrorKind::AlreadyExists, "manifest already exists"),
        ));
    }
    fs::write(&path, text).map_err(|source| Error::WriteIo(path.display().to_string(), source))
}

#[cfg(test)]
mod tests {

    use super::{build, export, list, load_saved, save, BindingInput};
    use crate::workspace;

    fn binding(id: &str, kind: &str, path: &str) -> BindingInput {
        BindingInput {
            id: id.into(),
            kind: kind.into(),
            path: path.into(),
            label: String::new(),
            glob: if kind == "folder" {
                "*.md".into()
            } else {
                String::new()
            },
        }
    }

    #[test]
    fn builtin_packs_are_embedded_with_exact_versions() {
        let data = tempfile::tempdir().expect("temp dir").keep();
        let packs = list(&data);
        let smart = packs
            .iter()
            .find(|pack| pack.id == "smart-control")
            .expect("smart-control");
        assert_eq!(smart.version, "0.1.0");
        assert_eq!(smart.source, "builtin");
        assert!(smart.entities.iter().any(|entity| entity.id == "decision"));
    }

    #[test]
    fn generated_manifest_matches_the_onboarding_shape() {
        let draft = build(
            "Atlas",
            "fa",
            &["smart-control".into(), "decision-records".into()],
            &[
                binding("decisions", "table", "control/decisions.md"),
                binding("reports", "folder", "control/reports"),
            ],
        )
        .expect("draft");
        assert!(draft.text.contains("schema = \"coresmart/workspace@1\""));
        assert!(draft.text.contains("[[packs]]"));
        assert!(draft.text.contains("name = \"Atlas\""));
        assert!(draft.text.contains("lang = \"fa\""));
        assert!(draft.text.contains("[bindings.decisions]"));
        assert!(draft.text.contains("[bindings.reports]"));
        assert!(draft.diagnostics.is_empty());
    }

    #[test]
    fn save_stays_in_the_data_dir_and_export_is_opt_in() {
        let root = tempfile::tempdir().expect("temp dir").keep();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let draft =
            build("Atlas", "fa", &[], &[binding("note", "file", "note.md")]).expect("draft");

        save(&root, &data, &draft.text).expect("save");
        assert!(load_saved(&root, &data).is_some());
        assert!(!root.join("coresmart.toml").exists());
        let saved = workspace::recent_path(&data)
            .parent()
            .expect("data dir")
            .join("manifests");
        assert!(saved.exists());

        export(&root, &draft.text).expect("export");
        assert!(root.join("coresmart.toml").exists());
        assert!(export(&root, &draft.text).is_err());
    }
}
