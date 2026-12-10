//! Workspace picker and read-only hub model for the desktop shell.
//!
//! Opening a workspace never writes into it (ADR-0006). Recent workspaces keep
//! only a hash of the path plus the name from the manifest (ADR-0016).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use coresmart_core::profile::workspace_id;
use coresmart_core::{list_folders, resolve_bindings, Error, Result};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

const MAX_RECENT: usize = 32;
const RECENT_FILE: &str = "recent-workspaces.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct BindingRow {
    pub id: String,
    pub kind: String,
    pub relative: String,
    pub present: bool,
    pub entries: usize,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct HubView {
    pub name: String,
    pub lang: String,
    pub has_manifest: bool,
    pub bindings: Vec<BindingRow>,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct RecentWorkspace {
    pub hash: String,
    pub name: String,
    pub opened_at: u64,
    /// Whether the person chose to remember this project's folder (ADR-0029).
    /// Filled from the separate paths file; the list itself never holds a path.
    #[serde(default)]
    pub remembered: bool,
}

/// Application data directory, matching the CLI resolution order.
pub fn data_dir() -> PathBuf {
    if let Some(value) = std::env::var_os("CORESMART_DATA_DIR") {
        return PathBuf::from(value);
    }
    if let Some(value) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(value).join("CORE-SMART Data");
    }
    if let Some(value) = std::env::var_os("HOME") {
        return PathBuf::from(value).join(".local/share/CORE-SMART Data");
    }
    PathBuf::from("CORE-SMART Data")
}

/// SHA-256 of the canonical workspace path; the path itself is never stored.
pub fn path_hash(root: &Path) -> Result<String> {
    workspace_id(root)
}

pub fn recent_path(data_dir: &Path) -> PathBuf {
    data_dir.join(RECENT_FILE)
}

pub fn read_recent(data_dir: &Path) -> Vec<RecentWorkspace> {
    let path = recent_path(data_dir);
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn write_recent(data_dir: &Path, recent: &[RecentWorkspace]) -> Result<()> {
    fs::create_dir_all(data_dir)
        .map_err(|source| Error::WriteIo(data_dir.display().to_string(), source))?;
    let raw = serde_json::to_string_pretty(recent).expect("serialise recent workspaces");
    fs::write(recent_path(data_dir), raw)
        .map_err(|source| Error::WriteIo(recent_path(data_dir).display().to_string(), source))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or_default()
}

/// The manifest in force: an in-project `coresmart.toml`, else the saved
/// profile in application data (ADR-0026). Reads only.
pub fn manifest_in_force(root: &Path, data_dir: &Path) -> Result<Option<coresmart_core::Manifest>> {
    Ok(coresmart_core::profile::try_resolve(root, data_dir)?.map(|resolution| resolution.manifest))
}

/// Build the hub view from a workspace without touching the project.
pub fn open(root: &Path) -> Result<HubView> {
    open_in(root, &data_dir())
}

/// `open` against an explicit application data directory.
pub fn open_in(root: &Path, data_dir: &Path) -> Result<HubView> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let Some(resolution) = coresmart_core::profile::try_resolve(&root, data_dir)? else {
        return Ok(HubView {
            name: String::new(),
            lang: String::new(),
            has_manifest: false,
            bindings: Vec::new(),
            diagnostics: Vec::new(),
        });
    };
    let manifest = resolution.manifest;
    let profile_diagnostic = match resolution.state {
        coresmart_core::ProfileState::Shadowed => {
            Some("saved profile is shadowed by the in-project manifest".to_string())
        }
        coresmart_core::ProfileState::Stale => {
            Some("saved profile is stale; re-run board setup".to_string())
        }
        coresmart_core::ProfileState::Ambiguous => {
            Some("saved profile is ambiguous; re-run board setup".to_string())
        }
        _ => None,
    };

    let resolved = resolve_bindings(&root, &manifest)?;
    let folders = list_folders(&root, &manifest)?;
    let diagnostics = profile_diagnostic
        .into_iter()
        .chain(
            manifest
                .unknown_keys()
                .into_iter()
                .map(|key| format!("unchecked top-level key: {key}")),
        )
        .chain(
            resolved
                .iter()
                .flat_map(|binding| binding.warnings.iter().cloned()),
        )
        .collect();
    let bindings = resolved
        .iter()
        .map(|binding| BindingRow {
            id: binding.id.clone(),
            kind: binding.kind.clone(),
            relative: binding.relative.clone(),
            present: binding.exists,
            entries: folders.get(&binding.id).map(Vec::len).unwrap_or(0),
            diagnostics: binding.warnings.clone(),
        })
        .collect();

    Ok(HubView {
        name: manifest.project.name.clone(),
        lang: manifest.project.lang.clone(),
        has_manifest: true,
        bindings,
        diagnostics,
    })
}

/// Upsert one recent entry; only its hash and manifest name are persisted.
pub fn record_recent(data_dir: &Path, root: &Path, name: &str) -> Result<Vec<RecentWorkspace>> {
    let hash = path_hash(root)?;
    let mut recent = read_recent(data_dir);
    recent.retain(|entry| entry.hash != hash);
    recent.insert(
        0,
        RecentWorkspace {
            hash,
            name: name.to_string(),
            opened_at: now_ms(),
            remembered: false,
        },
    );
    recent.truncate(MAX_RECENT);
    write_recent(data_dir, &recent)?;
    Ok(recent)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{open, path_hash, read_recent, record_recent, HubView, MAX_RECENT};

    const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"
future_key = "reported, not rejected"

[project]
name = "Synthetic Project"
lang = "fa"

[bindings.decisions]
kind = "table"
file = "control/decisions.md"

[bindings.notes]
kind = "folder"
path = "control"
glob = "*.md"

[bindings.missing]
kind = "file"
file = "control/absent.md"
"#;

    fn fixture() -> PathBuf {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::create_dir_all(root.join("control")).expect("control dir");
        fs::write(root.join("coresmart.toml"), MANIFEST).expect("manifest");
        fs::write(
            root.join("control/decisions.md"),
            "# Decisions\n\n| Date | Decision |\n| --- | --- |\n",
        )
        .expect("decisions file");
        root
    }

    fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            for entry in fs::read_dir(dir).expect("read dir") {
                let entry = entry.expect("entry");
                let path = entry.path();
                let name = path
                    .strip_prefix(base)
                    .expect("relative")
                    .to_string_lossy()
                    .to_string();
                if path.is_dir() {
                    walk(base, &path, out);
                } else {
                    out.push((name, fs::read(&path).expect("read file")));
                }
            }
        }
        let mut out = Vec::new();
        walk(root, root, &mut out);
        out.sort_by(|left, right| left.0.cmp(&right.0));
        out
    }

    #[test]
    fn open_builds_a_binding_driven_hub_view() {
        let view: HubView = open(&fixture()).expect("hub view");
        assert!(view.has_manifest);
        assert_eq!(view.name, "Synthetic Project");
        assert_eq!(view.lang, "fa");

        let decisions = view
            .bindings
            .iter()
            .find(|row| row.id == "decisions")
            .expect("decisions");
        assert_eq!(decisions.kind, "table");
        assert_eq!(decisions.relative, "control/decisions.md");
        assert!(decisions.present);

        let notes = view
            .bindings
            .iter()
            .find(|row| row.id == "notes")
            .expect("notes");
        assert_eq!(notes.entries, 1);

        let missing = view
            .bindings
            .iter()
            .find(|row| row.id == "missing")
            .expect("missing");
        assert!(!missing.present);

        assert!(view
            .diagnostics
            .iter()
            .any(|item| item.contains("future_key")));
    }

    #[test]
    fn opening_a_workspace_writes_nothing_into_it() {
        let root = fixture();
        let before = snapshot(&root);
        let view = open(&root).expect("hub view");
        assert!(view.has_manifest);
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn a_folder_without_manifest_is_reported_read_only() {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::write(root.join("note.md"), "# note").expect("note");
        let before = snapshot(&root);
        let view = open(&root).expect("hub view");
        assert!(!view.has_manifest);
        assert!(view.bindings.is_empty());
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn recent_entries_keep_only_a_hash_and_the_manifest_name() {
        let root = fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let view = open(&root).expect("hub view");
        record_recent(&data, &root, &view.name).expect("record");

        let raw = fs::read_to_string(data_dir_from(&data)).expect("recent file");
        assert!(!raw.contains(root.to_string_lossy().as_ref()));
        assert!(raw.contains("Synthetic Project"));
        assert_eq!(path_hash(&root).expect("hash").len(), 64);
        assert_eq!(read_recent(&data).len(), 1);
    }

    #[test]
    fn recent_list_is_newest_first_and_bounded() {
        let data = tempfile::tempdir().expect("temp dir").keep();
        let base = tempfile::tempdir().expect("temp dir").keep();
        for index in 0..(MAX_RECENT + 2) {
            let root = base.join(format!("workspace-{index}"));
            fs::create_dir_all(&root).expect("workspace dir");
            record_recent(&data, &root, &format!("Project {index}")).expect("record");
        }
        let recent = read_recent(&data);
        assert_eq!(recent.len(), MAX_RECENT);
        let newest = format!("Project {}", MAX_RECENT + 1);
        assert_eq!(recent.first().expect("newest").name, newest);
        assert!(recent
            .windows(2)
            .all(|pair| pair[0].opened_at >= pair[1].opened_at));
    }

    #[test]
    fn a_listed_project_is_recognised_when_its_folder_is_picked_again() {
        let root = fixture();
        let other = tempfile::tempdir().expect("temp dir").keep();
        let data = tempfile::tempdir().expect("temp dir").keep();
        record_recent(&data, &root, "Synthetic Project").expect("record");
        let listed = read_recent(&data).remove(0).hash;
        // The same folder through a non-canonical spelling still matches.
        let respelled = root.join(".");
        assert_eq!(path_hash(&respelled).expect("hash"), listed);
        assert_ne!(path_hash(&other).expect("hash"), listed);
    }

    #[test]
    fn path_hash_and_kernel_workspace_id_resolve_the_same_profile() {
        let root = fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let id = path_hash(&root).expect("desktop hash");
        assert_eq!(
            id,
            coresmart_core::workspace_id(&root).expect("kernel hash")
        );
        assert_eq!(
            coresmart_core::profile::profile_path(&data, &root).expect("profile path"),
            data.join("manifests").join(format!("{id}.toml"))
        );
    }

    fn data_dir_from(dir: &Path) -> PathBuf {
        dir.join(super::RECENT_FILE)
    }
}
