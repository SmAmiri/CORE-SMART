use std::path::PathBuf;

use coresmart_core::{build_folder_board, Manifest};
use coresmart_core::{LocalSearchIndex, SearchIndex};
use serde::Serialize;
use ts_rs::TS;

use crate::board::{self, BoardView};
use crate::canvas::{self, CanvasView};
use crate::cockpit::{self, CockpitView};
use crate::decision::{self, CellDiffView, DecisionTarget, ProposalView};
use crate::m7::{self, CompanionAnswer, DecisionMemoryView, SessionView};
use crate::onboard::{
    self, BoardProfileMapping, OnboardReport, ProfileSetupView, StatusPreview, TableSelection,
};
use crate::projects::{
    self, IdeationView, OpenedProject, ProjectStart, ProjectSummary, StartRequest,
};
use crate::resources::{self, ResourceContent, ResourceView};
use crate::review::{self, GitIndicator, ReviewQueue};
use crate::search::{self, SearchView};
use crate::wizard::{self, BindingInput, ManifestDraft, PackChoice};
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

/// Seven-slot cockpit projection; reads only.
#[tauri::command]
pub fn cockpit_view(path: String) -> std::result::Result<CockpitView, String> {
    cockpit::view(&PathBuf::from(path)).map_err(|error| error.to_string())
}

/// Plan → section → task → point dashboard; reads only (ADR-0029).
#[tauri::command]
pub fn dashboard_view(
    path: String,
) -> std::result::Result<crate::dashboard::DashboardView, String> {
    crate::dashboard::view(&PathBuf::from(path)).map_err(|error| error.to_string())
}

/// Read-only task board projection; reads only.
#[tauri::command]
pub fn board_view(path: String) -> std::result::Result<BoardView, String> {
    board::view(&PathBuf::from(path)).map_err(|error| error.to_string())
}

/// Read-only local search over the disposable index.
#[tauri::command]
pub fn search_view(path: String, query: String) -> std::result::Result<SearchView, String> {
    search::view(&PathBuf::from(path), &query).map_err(|error| error.to_string())
}

/// Explicitly rebuild the disposable index in application data.
#[tauri::command]
pub fn search_rebuild(path: String) -> std::result::Result<String, String> {
    let root = PathBuf::from(path);
    let index = LocalSearchIndex::new(&root, &crate::workspace::data_dir());
    let summary = index.rebuild().map_err(|error| error.to_string())?;
    Ok(format!(
        "state={} indexed={} skipped={} errors={}",
        summary.state, summary.indexed, summary.skipped, summary.errors
    ))
}

/// Read one hit target from inside the project; only relative paths accepted.
#[tauri::command]
pub fn search_open(path: String, relative: String) -> std::result::Result<String, String> {
    let root = PathBuf::from(path);
    if relative.is_empty()
        || relative.starts_with('/')
        || relative.contains('\\')
        || relative
            .split('/')
            .any(|part| part == ".." || part.is_empty())
    {
        return Err("unsafe relative path".to_string());
    }
    let target = root.join(&relative);
    if !target.is_file() {
        return Err("result file not found".to_string());
    }
    std::fs::read_to_string(&target).map_err(|_| "result file unreadable".to_string())
}

/// Read-only board over a folder binding with a pack-declared view.
#[tauri::command]
pub fn folder_board_view(path: String) -> std::result::Result<BoardView, String> {
    let root = PathBuf::from(path);
    let Some(manifest) = Manifest::try_load(&root).map_err(|error| error.to_string())? else {
        return Ok(BoardView {
            has_manifest: false,
            binding: String::new(),
            kind: String::new(),
            state: "missing-binding".to_string(),
            columns: Vec::new(),
            diagnostics: Vec::new(),
            total: 0,
        });
    };
    let packs = wizard::full_packs(&workspace::data_dir());
    let built = build_folder_board(&root, &manifest, &packs).map_err(|error| error.to_string())?;
    Ok(board::from_kernel(built, true, "folder"))
}

/// Discover candidate tables without touching the workspace.
#[tauri::command]
pub fn onboard_scan(path: String) -> std::result::Result<OnboardReport, String> {
    onboard::scan(&PathBuf::from(path)).map_err(|error| error.to_string())
}

/// Read-only board setup candidates from the profile/manifest in force.
#[tauri::command]
pub fn board_setup_scan(root: String) -> std::result::Result<OnboardReport, String> {
    onboard::scan_with_profile(&PathBuf::from(root), &workspace::data_dir())
        .map_err(|error| error.to_string())
}

/// Save a human table and column mapping outside the opened project.
#[tauri::command]
pub fn board_setup_save(
    root: String,
    mapping: BoardProfileMapping,
) -> std::result::Result<ProfileSetupView, String> {
    onboard::save_profile(&PathBuf::from(root), &workspace::data_dir(), mapping)
        .map_err(|error| error.to_string())
}

/// Guided thinking steps over the read-only cockpit.
#[tauri::command]
pub fn session_view(path: String) -> std::result::Result<SessionView, String> {
    m7::session(&PathBuf::from(path)).map_err(|error| error.to_string())
}

/// Read-only decision memory from the bound decisions slot.
#[tauri::command]
pub fn decision_memory_view(path: String) -> std::result::Result<DecisionMemoryView, String> {
    m7::memory(&PathBuf::from(path)).map_err(|error| error.to_string())
}

/// Ask the read-only companion; it never applies a change.
#[tauri::command]
pub fn companion_ask(
    path: String,
    question: String,
) -> std::result::Result<CompanionAnswer, String> {
    m7::companion(&PathBuf::from(path), &question).map_err(|error| error.to_string())
}

/// Count status values before rendering a temporary board.
#[tauri::command]
pub fn onboard_distinct(
    path: String,
    selection: TableSelection,
) -> std::result::Result<StatusPreview, String> {
    onboard::distinct(&PathBuf::from(path), selection).map_err(|error| error.to_string())
}

/// Build a board view from the human-made, in-memory mapping.
#[tauri::command]
pub fn onboard_preview(
    path: String,
    selection: TableSelection,
) -> std::result::Result<BoardView, String> {
    onboard::preview(&PathBuf::from(path), selection).map_err(|error| error.to_string())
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

/// Read-only single-cell diff for a board card selection.
#[tauri::command]
pub fn status_preview(
    root: String,
    binding: String,
    row: usize,
    value: String,
    file: Option<String>,
) -> std::result::Result<CellDiffView, String> {
    decision::status_preview(&PathBuf::from(root), &binding, row, &value, file.as_deref())
        .map_err(|error| error.to_string())
}

/// Create a human status proposal from the board; never writes the project.
#[tauri::command]
pub fn propose_status(
    root: String,
    binding: String,
    row: usize,
    value: String,
    reason: String,
    file: Option<String>,
) -> std::result::Result<ProposalView, String> {
    decision::propose_status(
        &PathBuf::from(root),
        &binding,
        row,
        &value,
        &reason,
        file.as_deref(),
    )
    .map_err(|error| error.to_string())
}

/// Explicit approval: apply one proposal on the M2 path, never auto-apply.
#[tauri::command]
pub fn approve_decision(root: String, id: String) -> std::result::Result<ProposalView, String> {
    decision::approve(&PathBuf::from(root), &id).map_err(str::to_string)
}

/// Explicit human rejection: no project write and no later approval.
#[tauri::command]
pub fn reject_decision(root: String, id: String) -> std::result::Result<ProposalView, String> {
    decision::reject(&PathBuf::from(root), &id).map_err(str::to_string)
}

/// Pending, applied and stale proposals plus the append-only audit trail.
#[tauri::command]
pub fn review_queue(root: String) -> std::result::Result<ReviewQueue, String> {
    review::list(&PathBuf::from(root)).map_err(|error| error.to_string())
}

/// Git state shown beside approval; this command only reads repository data.
#[tauri::command]
pub fn git_indicator(root: String, id: String) -> std::result::Result<GitIndicator, String> {
    review::git_indicator(&PathBuf::from(root), &id).map_err(|error| error.to_string())
}

/// Built-in and user packs available to the wizard.
#[tauri::command]
pub fn list_wizard_packs() -> Vec<PackChoice> {
    wizard::list(&workspace::data_dir())
}

/// Validate a generated manifest without writing it anywhere.
#[tauri::command]
pub fn build_wizard_manifest(
    name: String,
    lang: String,
    packs: Vec<String>,
    bindings: Vec<BindingInput>,
) -> std::result::Result<ManifestDraft, String> {
    wizard::build(&name, &lang, &packs, &bindings).map_err(|error| error.to_string())
}

/// Save the draft in the data directory; never in the project.
#[tauri::command]
pub fn save_wizard_manifest(root: String, text: String) -> std::result::Result<(), String> {
    wizard::save(&PathBuf::from(root), &workspace::data_dir(), &text)
        .map_err(|error| error.to_string())
}

/// Explicit opt-in export of coresmart.toml into the project.
#[tauri::command]
pub fn export_wizard_manifest(root: String, text: String) -> std::result::Result<(), String> {
    wizard::export(&PathBuf::from(root), &text).map_err(|error| error.to_string())
}

/// Registered projects, newest first; paths are never returned (ADR-0028).
#[tauri::command]
pub fn list_projects() -> std::result::Result<Vec<ProjectSummary>, String> {
    projects::list(&workspace::data_dir()).map_err(|error| error.code().to_string())
}

/// Open an existing folder and register it; its path is saved only on consent.
#[tauri::command]
pub fn add_existing_project(
    path: String,
    remember: bool,
) -> std::result::Result<OpenedProject, String> {
    projects::add_existing(&workspace::data_dir(), &PathBuf::from(path), remember)
        .map_err(|error| error.code().to_string())
}

/// Open a registered project from its saved path.
#[tauri::command]
pub fn open_saved_project(id: String) -> std::result::Result<OpenedProject, String> {
    projects::open_saved(&workspace::data_dir(), &id).map_err(|error| error.code().to_string())
}

/// Point a registered project at a folder the user chose again.
#[tauri::command]
pub fn reconnect_project(
    id: String,
    path: String,
    remember: bool,
) -> std::result::Result<OpenedProject, String> {
    projects::reconnect(&workspace::data_dir(), &id, &PathBuf::from(path), remember)
        .map_err(|error| error.code().to_string())
}

/// Clear one project's saved path; the entry and its files stay.
#[tauri::command]
pub fn forget_project_path(id: String) -> std::result::Result<ProjectSummary, String> {
    projects::forget_path(&workspace::data_dir(), &id).map_err(|error| error.code().to_string())
}

/// Create one new folder with its empty ideation tree (ADR-0031), save its
/// profile in application data, register it.
#[tauri::command]
pub fn create_project(
    parent: String,
    name: String,
    lang: String,
    remember: bool,
) -> std::result::Result<OpenedProject, String> {
    projects::create_new(
        &workspace::data_dir(),
        &PathBuf::from(parent),
        &name,
        &lang,
        remember,
    )
    .map_err(|error| error.code().to_string())
}

/// Create a project from the start screen (ADR-0030): a real folder from the
/// first moment, named by a definite name or a free default name.
#[tauri::command]
pub fn start_project(
    parent: String,
    request: StartRequest,
    lang: String,
    remember: bool,
) -> std::result::Result<OpenedProject, String> {
    projects::start_new(
        &workspace::data_dir(),
        &PathBuf::from(parent),
        &request,
        &lang,
        remember,
    )
    .map_err(|error| error.code().to_string())
}

/// Rename a project inside CORE-SMART only; its folder is never renamed.
#[tauri::command]
pub fn rename_project(id: String, name: String) -> std::result::Result<ProjectSummary, String> {
    projects::rename(&workspace::data_dir(), &id, &name).map_err(|error| error.code().to_string())
}

/// Complete or change a project's start answers; nothing is written into it.
#[tauri::command]
pub fn update_project_start(
    id: String,
    start: ProjectStart,
) -> std::result::Result<ProjectSummary, String> {
    projects::update_start(&workspace::data_dir(), &id, start)
        .map_err(|error| error.code().to_string())
}

/// Which ideation folders the open project has (ADR-0031); reads only.
#[tauri::command]
pub fn ideation_status(root: String) -> std::result::Result<IdeationView, String> {
    projects::ideation_status(&PathBuf::from(root)).map_err(|error| error.code().to_string())
}

/// Create the missing ideation folders on the user's explicit request; keeps
/// every existing file and folder.
#[tauri::command]
pub fn ensure_ideation(root: String) -> std::result::Result<IdeationView, String> {
    projects::ensure_ideation(&PathBuf::from(root)).map_err(|error| error.code().to_string())
}

/// Read the ideation canvas (ADR-0032, proposed); writes nothing.
#[tauri::command]
pub fn ideation_canvas_load(root: String) -> std::result::Result<CanvasView, String> {
    canvas::load(&PathBuf::from(root)).map_err(|error| error.code().to_string())
}

/// Save the ideation canvas after an edit by the user. Refused when the
/// board changed on disk since `expected` was read.
#[tauri::command]
pub fn ideation_canvas_save(
    root: String,
    text: String,
    expected: Option<String>,
) -> std::result::Result<CanvasView, String> {
    canvas::save(&PathBuf::from(root), &text, expected.as_deref())
        .map_err(|error| error.code().to_string())
}

/// Copy an image the user chose into the ideation folder; returns its
/// project-relative path.
#[tauri::command]
pub fn ideation_canvas_add_image(
    root: String,
    source: String,
) -> std::result::Result<String, String> {
    canvas::add_image(&PathBuf::from(root), &PathBuf::from(source))
        .map_err(|error| error.code().to_string())
}

/// An image on the canvas as a data URL.
#[tauri::command]
pub fn ideation_canvas_image(
    root: String,
    relative: String,
) -> std::result::Result<String, String> {
    canvas::image(&PathBuf::from(root), &relative).map_err(|error| error.code().to_string())
}

/// Every resource file of the ideation space (ADR-0033, proposed); writes
/// nothing.
#[tauri::command]
pub fn ideation_resources_list(root: String) -> std::result::Result<Vec<ResourceView>, String> {
    resources::list(&PathBuf::from(root)).map_err(|error| error.code().to_string())
}

/// Copy a file the user chose into `الهامات و منابع` under a free name.
#[tauri::command]
pub fn ideation_resource_add(
    root: String,
    source: String,
) -> std::result::Result<ResourceView, String> {
    resources::add(&PathBuf::from(root), &PathBuf::from(source))
        .map_err(|error| error.code().to_string())
}

/// A resource's content for viewing inside the application.
#[tauri::command]
pub fn ideation_resource_content(
    root: String,
    relative: String,
) -> std::result::Result<ResourceContent, String> {
    resources::content(&PathBuf::from(root), &relative).map_err(|error| error.code().to_string())
}

/// Delete a resource file at the user's explicit request. While the board
/// refers to it, `confirmed` must say the user agreed.
#[tauri::command]
pub fn ideation_resource_delete(
    root: String,
    relative: String,
    confirmed: bool,
) -> std::result::Result<(), String> {
    resources::delete(&PathBuf::from(root), &relative, confirmed).map_err(|error| match error {
        coresmart_core::ideation_resources::ResourceError::InUse(count) => {
            format!("resource-in-use:{count}")
        }
        other => other.code().to_string(),
    })
}

/// Open a resource with the system's own application.
#[tauri::command]
pub fn ideation_resource_open(root: String, relative: String) -> std::result::Result<(), String> {
    resources::open_external(&PathBuf::from(root), &relative)
        .map_err(|error| error.code().to_string())
}

/// Show the folder holding a resource in the system's file manager.
#[tauri::command]
pub fn ideation_resource_show_folder(
    root: String,
    relative: String,
) -> std::result::Result<(), String> {
    resources::show_folder(&PathBuf::from(root), &relative)
        .map_err(|error| error.code().to_string())
}
