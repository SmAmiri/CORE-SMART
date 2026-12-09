//! Read-only cockpit command: maps the kernel projection to a UI model.
//!
//! It never writes into the project (ADR-0006) and never formats locale text
//! (ADR-0010): the UI maps ids and codes to Fluent strings.

use std::path::Path;

use coresmart_core::{build_cockpit, Result};

use crate::workspace;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct CockpitRow {
    pub id: String,
    pub kind: String,
    pub relative: String,
    pub present: bool,
    pub entries: usize,
    pub date: Option<String>,
    pub freshness: String,
    pub anomalies: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct CockpitView {
    pub has_manifest: bool,
    pub slots: Vec<CockpitRow>,
    pub anomalies: Vec<String>,
}

/// Build a cockpit view without touching the workspace.
pub fn view(root: &Path) -> Result<CockpitView> {
    view_in(root, &workspace::data_dir())
}

/// Cockpit with an explicit application-data directory. A folder opened
/// through a saved profile reads its bindings from that profile.
pub fn view_in(root: &Path, data_dir: &Path) -> Result<CockpitView> {
    let Some(manifest) = workspace::manifest_in_force(root, data_dir)? else {
        return Ok(CockpitView {
            has_manifest: false,
            slots: Vec::new(),
            anomalies: Vec::new(),
        });
    };
    let built = build_cockpit(root, &manifest)?;
    Ok(CockpitView {
        has_manifest: true,
        slots: built
            .slots
            .into_iter()
            .map(|slot| CockpitRow {
                id: slot.id,
                kind: slot.kind,
                relative: slot.relative,
                present: slot.present,
                entries: slot.entries,
                date: slot.date,
                freshness: slot.freshness.as_str().to_string(),
                anomalies: slot.anomalies,
            })
            .collect(),
        anomalies: built.anomalies,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::view;

    const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"

[project]
name = "Synthetic Project"
lang = "fa"

[bindings.current-plan]
kind = "field"
file = "control/current-plan.md"
label = "Current plan"
match = "prefix"

[bindings.reports]
kind = "folder"
path = "control/reports"
glob = "*.md"
"#;

    fn fixture() -> PathBuf {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::create_dir_all(root.join("control/reports")).expect("control dirs");
        fs::write(root.join("coresmart.toml"), MANIFEST).expect("manifest");
        fs::write(
            root.join("control/current-plan.md"),
            "Current plan: ship M7\n",
        )
        .expect("plan");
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
    fn view_maps_kernel_slots_to_stable_ui_values() {
        let view = view(&fixture()).expect("cockpit view");
        assert!(view.has_manifest);
        assert_eq!(view.slots.len(), 7);
        assert_eq!(view.slots[0].id, "current-plan");
        assert_eq!(view.slots[0].freshness, "fresh");
        assert!(view.slots[0].anomalies.is_empty());
        assert_eq!(view.slots[6].id, "reports");
        assert_eq!(view.slots[6].freshness, "stale");
        assert!(view.anomalies.contains(&"missing-binding".to_string()));
    }

    #[test]
    fn view_of_a_folder_without_manifest_is_read_only() {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::write(root.join("note.md"), "# note").expect("note");
        let before = snapshot(&root);
        let view = view(&root).expect("cockpit view");
        assert!(!view.has_manifest);
        assert!(view.slots.is_empty());
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn a_saved_profile_feeds_the_cockpit_without_a_project_manifest() {
        let root = tempfile::tempdir().expect("root").keep();
        let data = tempfile::tempdir().expect("data").keep();
        fs::create_dir_all(root.join("control/reports")).expect("dirs");
        fs::write(
            root.join("control/current-plan.md"),
            "**Current plan:** ship M7\n",
        )
        .expect("plan");
        coresmart_core::profile::save(&root, &data, MANIFEST).expect("profile");
        let before = snapshot(&root);
        let view = super::view_in(&root, &data).expect("cockpit");
        assert!(view.has_manifest);
        assert_eq!(view.slots[0].freshness, "fresh");
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn building_the_view_writes_nothing_into_the_workspace() {
        let root = fixture();
        let before = snapshot(&root);
        let view = view(&root).expect("cockpit view");
        assert_eq!(view.slots.len(), 7);
        assert_eq!(snapshot(&root), before);
    }
}
