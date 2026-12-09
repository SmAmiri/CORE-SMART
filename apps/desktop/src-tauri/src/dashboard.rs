//! Read-only project dashboard command (ADR-0029).
//!
//! Maps the kernel plan → section → task → point projection to a UI model.
//! It never writes into the project (ADR-0006) and never formats locale text
//! (ADR-0010): the UI maps state and diagnostic codes to Fluent strings.

use std::path::Path;

use coresmart_core::{build_dashboard, FieldLevel, LevelList, Result};
use serde::Serialize;
use ts_rs::TS;

use crate::workspace;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct DashboardField {
    pub binding: String,
    pub relative: String,
    pub value: Option<String>,
    pub date: Option<String>,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct DashboardRow {
    pub key: String,
    pub row: usize,
    pub label: String,
    pub title: String,
    pub status: String,
    pub current: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct DashboardList {
    pub binding: String,
    pub relative: String,
    pub date: Option<String>,
    pub state: String,
    pub rows: Vec<DashboardRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct DashboardFile {
    pub relative: String,
    pub role: String,
    pub source: String,
    pub is_folder: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct DashboardView {
    pub has_manifest: bool,
    pub plans: DashboardList,
    pub current_plan: DashboardField,
    pub sections: DashboardList,
    pub current_section: DashboardField,
    pub tasks: DashboardList,
    pub tasks_section: Option<String>,
    pub current_task: DashboardField,
    pub current_point: DashboardField,
    pub related: Vec<DashboardFile>,
    pub diagnostics: Vec<String>,
}

fn field(level: FieldLevel) -> DashboardField {
    DashboardField {
        binding: level.binding,
        relative: level.relative,
        value: level.value,
        date: level.date,
        state: level.state,
    }
}

fn list(level: LevelList) -> DashboardList {
    DashboardList {
        binding: level.binding,
        relative: level.relative,
        date: level.date,
        state: level.state,
        rows: level
            .rows
            .into_iter()
            .map(|row| DashboardRow {
                key: row.key,
                row: row.row,
                label: row.label,
                title: row.title,
                status: row.status,
                current: row.current,
            })
            .collect(),
    }
}

fn empty_list(id: &str) -> DashboardList {
    DashboardList {
        binding: id.to_string(),
        relative: String::new(),
        date: None,
        state: "missing-binding".to_string(),
        rows: Vec::new(),
    }
}

fn empty_field(id: &str) -> DashboardField {
    DashboardField {
        binding: id.to_string(),
        relative: String::new(),
        value: None,
        date: None,
        state: "missing-binding".to_string(),
    }
}

/// Build the dashboard without touching the workspace.
pub fn view(root: &Path) -> Result<DashboardView> {
    view_in(root, &workspace::data_dir())
}

/// Dashboard with an explicit application-data directory. A folder opened
/// through a saved profile reads its bindings from that profile.
pub fn view_in(root: &Path, data_dir: &Path) -> Result<DashboardView> {
    let Some(manifest) = workspace::manifest_in_force(root, data_dir)? else {
        return Ok(DashboardView {
            has_manifest: false,
            plans: empty_list("plans"),
            current_plan: empty_field("current-plan"),
            sections: empty_list("sections"),
            current_section: empty_field("current-section"),
            tasks: empty_list("tasks"),
            tasks_section: None,
            current_task: empty_field("current-task"),
            current_point: empty_field("current-point"),
            related: Vec::new(),
            diagnostics: Vec::new(),
        });
    };
    let built = build_dashboard(root, &manifest)?;
    Ok(DashboardView {
        has_manifest: true,
        plans: list(built.plans),
        current_plan: field(built.current_plan),
        sections: list(built.sections),
        current_section: field(built.current_section),
        tasks: list(built.tasks),
        tasks_section: built.tasks_section,
        current_task: field(built.current_task),
        current_point: field(built.current_point),
        related: built
            .related
            .into_iter()
            .map(|file| DashboardFile {
                relative: file.relative,
                role: file.role,
                source: file.source,
                is_folder: file.is_folder,
            })
            .collect(),
        diagnostics: built.diagnostics,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::view_in;

    fn write(root: &Path, relative: &str, text: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
        fs::write(path, text).expect("write");
    }

    const PROFILE: &str = r#"schema = "coresmart/workspace@1"

[project]
name = "Synthetic"
lang = "en"

[bindings.current-plan]
kind = "field"
file = "control/plan.md"
label = "Current plan"

[bindings.sections]
kind = "table"
file = "control/sections.md"
columns = { title = "Title", status = "Status" }

[bindings.current-section]
kind = "field"
file = "control/sections.md"
label = "Current section"
"#;

    #[test]
    fn a_saved_profile_feeds_the_dashboard_without_a_project_manifest() {
        let root = tempfile::tempdir().expect("root").keep();
        let data = tempfile::tempdir().expect("data").keep();
        write(
            &root,
            "control/plan.md",
            "**Current plan:** First prototype\n",
        );
        write(
            &root,
            "control/sections.md",
            "**Current section:** Interior\n\n| Title | Status |\n|---|---|\n| Frame | done |\n| Interior | current |\n",
        );
        coresmart_core::profile::save(&root, &data, PROFILE).expect("save profile");
        let view = view_in(&root, &data).expect("dashboard");
        assert!(view.has_manifest);
        assert_eq!(view.current_plan.value.as_deref(), Some("First prototype"));
        assert_eq!(view.sections.rows.len(), 2);
        assert!(view.sections.rows[1].current);
        assert!(!root.join("coresmart.toml").exists());
    }

    #[test]
    fn a_folder_without_manifest_or_profile_reports_missing_bindings() {
        let root = tempfile::tempdir().expect("root").keep();
        let data = tempfile::tempdir().expect("data").keep();
        let view = view_in(&root, &data).expect("dashboard");
        assert!(!view.has_manifest);
        assert_eq!(view.sections.state, "missing-binding");
    }
}
