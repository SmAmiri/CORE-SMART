use std::path::PathBuf;

use serde::Serialize;
use ts_rs::TS;

use crate::decision::{self, DecisionTarget, ProposalView};
use crate::review::{self, ReviewQueue};
use crate::workspace::{self, HubView, RecentWorkspace};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub default_locale: String,
    pub data_dir_name: String,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "CORE-SMART".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        default_locale: "fa".to_string(),
        data_dir_name: "CORE-SMART Data".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::app_info;

    #[test]
    fn app_info_is_project_independent() {
        let info = app_info();
        assert_eq!(info.name, "CORE-SMART");
        assert_eq!(info.version, "0.1.0");
        assert_eq!(info.default_locale, "fa");
        assert_eq!(info.data_dir_name, "CORE-SMART Data");
    }
}

/// Open a folder read-only and build the hub view from its manifest.
#[tauri::command]
pub fn open_workspace(path: String) -> std::result::Result<HubView, String> {
    let root = PathBuf::from(path);
    let view = workspace::open(&root).map_err(|error| error.to_string())?;
    if view.has_manifest {
        workspace::record_recent(&workspace::data_dir(), &root, &view.name)
            .map_err(|error| error.to_string())?;
    }
    Ok(view)
}

/// Recent workspace names and path hashes, never raw paths.
#[tauri::command]
pub fn list_recent_workspaces() -> std::result::Result<Vec<RecentWorkspace>, String> {
    Ok(workspace::read_recent(&workspace::data_dir()))
}

/// Read the editable region of a writable binding without touching the file.
#[tauri::command]
pub fn decision_target(
    root: String,
    binding: String,
) -> std::result::Result<DecisionTarget, String> {
    decision::target(&PathBuf::from(root), &binding).map_err(|error| error.to_string())
}

/// Create a human proposal with the exact base hash; no write into the project.
#[tauri::command]
pub fn propose_decision(
    root: String,
    binding: String,
    content: String,
) -> std::result::Result<ProposalView, String> {
    decision::propose(&PathBuf::from(root), &binding, &content).map_err(|error| error.to_string())
}

/// Explicit approval: apply one proposal on the M2 path, never auto-apply.
#[tauri::command]
pub fn approve_decision(root: String, id: String) -> std::result::Result<ProposalView, String> {
    decision::approve(&PathBuf::from(root), &id).map_err(str::to_string)
}

/// Pending, applied and stale proposals plus the append-only audit trail.
#[tauri::command]
pub fn review_queue(root: String) -> std::result::Result<ReviewQueue, String> {
    review::list(&PathBuf::from(root)).map_err(|error| error.to_string())
}
