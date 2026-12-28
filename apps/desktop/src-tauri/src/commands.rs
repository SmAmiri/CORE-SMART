use std::path::PathBuf;

use coresmart_core::design_ideation::{
    CloseTaskInput, DecisionPatch, Design, DesignPatch, DesignSummary, ItemPatch, LinkPatch,
    MigrationReport, NewDecisionInput, NewDesignInput, NewItemInput, NewLinkInput, NewPartInput,
    NewProblemInput, NewSubPartInput, NewTaskInput, Part as DesignPart, PartPatch, PartStatus,
    ProblemPatch, SubPartPatch, TaskPatch,
};
use coresmart_core::outline::{Outline, OutlinePlan, OutlineStore};
use coresmart_core::workshop::{
    CompareRow, Idea, NextWork, NoteKey, Part, RankedIdea, SectionKey, Workshop,
};
use coresmart_core::{build_folder_board, Manifest};
use coresmart_core::{LocalSearchIndex, SearchIndex};
use serde::Serialize;
use ts_rs::TS;

use crate::board::{self, BoardView};
use crate::cockpit::{self, CockpitView};
use crate::decision::{self, CellDiffView, DecisionTarget, ProposalView};
use crate::design_ideation::{self, IdeationError};
use crate::m7::{self, CompanionAnswer, DecisionMemoryView, SessionView};
use crate::onboard::{
    self, BoardProfileMapping, OnboardReport, ProfileSetupView, StatusPreview, TableSelection,
};
use crate::projects::{
    self, IdeationView, OpenedProject, ProjectStart, ProjectSummary, StartRequest,
};
use crate::review::{self, GitIndicator, ReviewQueue};
use crate::search::{self, SearchView};
use crate::wizard::{self, BindingInput, ManifestDraft, PackChoice};
use crate::workshop::{self, ReportLabels, WorkshopConversion};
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

/// Inspect a chosen folder read-only for "add existing"; writes nothing.
#[tauri::command]
pub fn inspect_existing_project(
    path: String,
) -> std::result::Result<projects::InspectExistingProject, String> {
    projects::inspect_existing(&workspace::data_dir(), &PathBuf::from(path))
        .map_err(|error| error.code().to_string())
}

/// Open an existing folder and register it. A valid CORE-SMART folder is
/// added without writing inside; an ordinary folder gets only the minimal
/// `coresmart.toml` (previewed first). Its path is saved only on consent.
#[tauri::command]
pub fn add_existing_project(
    path: String,
    remember: bool,
    name: Option<String>,
) -> std::result::Result<OpenedProject, String> {
    projects::add_existing_with_name(
        &workspace::data_dir(),
        &PathBuf::from(path),
        name.as_deref(),
        remember,
    )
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

/// Remove one project from the list; its folder and files are never touched.
#[tauri::command]
pub fn remove_project(id: String) -> std::result::Result<(), String> {
    projects::remove(&workspace::data_dir(), &id).map_err(|error| error.code().to_string())
}

/// Create one new folder with only its minimal `coresmart.toml` manifest
/// (written last) and register it. No ideation tree or profile is created.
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

/// Read the CORE-SMART-owned home outline. Reading never creates its file.
#[tauri::command]
pub fn outline_view(root: String) -> std::result::Result<Outline, String> {
    let mut store = OutlineStore::new(&workspace::data_dir(), &PathBuf::from(root))
        .map_err(|error| error.to_string())?;
    store.load().map_err(|error| error.to_string())
}

/// Save the core summary. The core title has its own path: the existing
/// registry rename (`rename_project`), so there is one project name only.
#[tauri::command]
pub fn outline_save_summary(root: String, summary: String) -> std::result::Result<Outline, String> {
    let mut store = OutlineStore::new(&workspace::data_dir(), &PathBuf::from(root))
        .map_err(|error| error.to_string())?;
    store
        .save_project_summary(summary)
        .map_err(|error| error.to_string())
}

/// The "+" of the home: one new plan, stored in application data.
#[tauri::command]
pub fn outline_add_plan(
    root: String,
    title: String,
    summary: String,
) -> std::result::Result<OutlinePlan, String> {
    let mut store = OutlineStore::new(&workspace::data_dir(), &PathBuf::from(root))
        .map_err(|error| error.to_string())?;
    store
        .add_plan(title, summary)
        .map_err(|error| error.to_string())
}

/// Save one plan's title and summary from its own overview edit.
#[tauri::command]
pub fn outline_save_plan(
    root: String,
    id: String,
    title: String,
    summary: String,
) -> std::result::Result<Outline, String> {
    let mut store = OutlineStore::new(&workspace::data_dir(), &PathBuf::from(root))
        .map_err(|error| error.to_string())?;
    store
        .rename_plan(&id, title, summary)
        .map_err(|error| error.to_string())
}

/// Read the project workshop; reading never creates its file (ADR-0036).
#[tauri::command]
pub fn workshop_load(project_id: String) -> std::result::Result<Workshop, String> {
    workshop::load(&workspace::data_dir(), &project_id)
}

/// Counters and next stage for the project workshop; reads only.
#[tauri::command]
pub fn workshop_next_work(project_id: String) -> std::result::Result<NextWork, String> {
    workshop::next_work(&workspace::data_dir(), &project_id)
}

/// Suggested picks for the project workshop; reads only.
#[tauri::command]
pub fn workshop_suggest_pick(project_id: String) -> std::result::Result<Vec<RankedIdea>, String> {
    workshop::suggest_pick(&workspace::data_dir(), &project_id)
}

/// Comparison rows for the project workshop; reads only.
#[tauri::command]
pub fn workshop_compare_rows(project_id: String) -> std::result::Result<Vec<CompareRow>, String> {
    workshop::compare_rows(&workspace::data_dir(), &project_id)
}

/// Set the workshop's free description; `None` clears it.
#[tauri::command]
pub fn workshop_set_description(
    project_id: String,
    text: Option<String>,
) -> std::result::Result<Workshop, String> {
    workshop::set_description(&workspace::data_dir(), &project_id, text)
}

/// Add one idea and return the created idea.
#[tauri::command]
pub fn workshop_add_idea(project_id: String, text: String) -> std::result::Result<Idea, String> {
    workshop::add_idea(&workspace::data_dir(), &project_id, text)
}

/// Rename one idea; empty text is refused by the kernel.
#[tauri::command]
pub fn workshop_rename_idea(
    project_id: String,
    id: String,
    text: String,
) -> std::result::Result<Workshop, String> {
    workshop::rename_idea(&workspace::data_dir(), &project_id, &id, text)
}

/// Delete one idea and strip its links.
#[tauri::command]
pub fn workshop_delete_idea(
    project_id: String,
    id: String,
) -> std::result::Result<Workshop, String> {
    workshop::delete_idea(&workspace::data_dir(), &project_id, &id)
}

/// Set one idea's free-form tag.
#[tauri::command]
pub fn workshop_set_tag(
    project_id: String,
    id: String,
    tag: String,
) -> std::result::Result<Workshop, String> {
    workshop::set_tag(&workspace::data_dir(), &project_id, &id, tag)
}

/// Set one idea's value and difficulty scores.
#[tauri::command]
pub fn workshop_set_scores(
    project_id: String,
    id: String,
    value: i32,
    difficulty: i32,
) -> std::result::Result<Workshop, String> {
    workshop::set_scores(&workspace::data_dir(), &project_id, &id, value, difficulty)
}

/// Park or unpark one idea.
#[tauri::command]
pub fn workshop_set_parked(
    project_id: String,
    id: String,
    parked: bool,
) -> std::result::Result<Workshop, String> {
    workshop::set_parked(&workspace::data_dir(), &project_id, &id, parked)
}

/// Pick or unpick one idea.
#[tauri::command]
pub fn workshop_set_picked(
    project_id: String,
    id: String,
    picked: bool,
) -> std::result::Result<Workshop, String> {
    workshop::set_picked(&workspace::data_dir(), &project_id, &id, picked)
}

/// Link two ideas.
#[tauri::command]
pub fn workshop_link_ideas(
    project_id: String,
    first: String,
    second: String,
) -> std::result::Result<Workshop, String> {
    workshop::link_ideas(&workspace::data_dir(), &project_id, &first, &second)
}

/// Remove a link between two ideas.
#[tauri::command]
pub fn workshop_unlink_ideas(
    project_id: String,
    first: String,
    second: String,
) -> std::result::Result<Workshop, String> {
    workshop::unlink_ideas(&workspace::data_dir(), &project_id, &first, &second)
}

/// Set one design-section text; `None` clears it.
#[tauri::command]
pub fn workshop_set_section_text(
    project_id: String,
    key: SectionKey,
    text: Option<String>,
) -> std::result::Result<Workshop, String> {
    workshop::set_section_text(&workspace::data_dir(), &project_id, key, text)
}

/// Add one design part and return the created part.
#[tauri::command]
pub fn workshop_add_part(
    project_id: String,
    text: String,
    shared: bool,
) -> std::result::Result<Part, String> {
    workshop::add_part(&workspace::data_dir(), &project_id, text, shared)
}

/// Rename one design part; empty text is refused by the kernel.
#[tauri::command]
pub fn workshop_rename_part(
    project_id: String,
    id: String,
    text: String,
) -> std::result::Result<Workshop, String> {
    workshop::rename_part(&workspace::data_dir(), &project_id, &id, text)
}

/// Mark one design part as shared or exclusive.
#[tauri::command]
pub fn workshop_set_part_shared(
    project_id: String,
    id: String,
    shared: bool,
) -> std::result::Result<Workshop, String> {
    workshop::set_part_shared(&workspace::data_dir(), &project_id, &id, shared)
}

/// Delete one design part.
#[tauri::command]
pub fn workshop_delete_part(
    project_id: String,
    id: String,
) -> std::result::Result<Workshop, String> {
    workshop::delete_part(&workspace::data_dir(), &project_id, &id)
}

/// Set the user's note for one stage; `None` clears it.
#[tauri::command]
pub fn workshop_set_note(
    project_id: String,
    key: NoteKey,
    text: Option<String>,
) -> std::result::Result<Workshop, String> {
    workshop::set_note(&workspace::data_dir(), &project_id, key, text)
}

/// Convert the workshop into one fresh plan in application data.
#[tauri::command]
pub fn workshop_convert_to_plan(
    project_id: String,
    title: String,
    summary: String,
) -> std::result::Result<WorkshopConversion, workshop::WorkshopConvertError> {
    workshop::convert_to_plan(&workspace::data_dir(), &project_id, &title, &summary)
}

/// Retry recording an existing unrecorded plan from the workshop; creates no plan.
#[tauri::command]
pub fn workshop_record_conversion(
    project_id: String,
    plan_id: String,
) -> std::result::Result<WorkshopConversion, workshop::WorkshopConvertError> {
    workshop::record_conversion(&workspace::data_dir(), &project_id, &plan_id)
}

/// Read a local `.txt`/`.md` file for import; never stores or writes anything.
#[tauri::command]
pub fn workshop_read_import_file(path: String) -> std::result::Result<String, String> {
    workshop::read_import_file(&path)
}

/// Export the Markdown report to an explicit absolute file path.
#[tauri::command]
pub fn workshop_export_report(
    project_id: String,
    path: String,
    labels: ReportLabels,
) -> std::result::Result<String, String> {
    workshop::export_report(&workspace::data_dir(), &project_id, &path, labels)
}

/// Build the Markdown report string for copying to the clipboard.
#[tauri::command]
pub fn workshop_report(
    project_id: String,
    labels: ReportLabels,
) -> std::result::Result<String, String> {
    workshop::report(&workspace::data_dir(), &project_id, labels)
}

/// Build the build-instruction text for copying to the clipboard.
#[tauri::command]
pub fn workshop_instruction_text(
    project_id: String,
    prefix: String,
    labels: ReportLabels,
) -> std::result::Result<String, String> {
    workshop::instruction_text(&workspace::data_dir(), &project_id, &prefix, labels)
}

/// Migrate legacy outline plans/sections once, with a byte-for-byte backup
/// and old-to-new id mapping. Safe to call again: existing data is a no-op.
#[tauri::command]
pub fn design_ideation_migrate(
    project_id: String,
) -> std::result::Result<MigrationReport, IdeationError> {
    design_ideation::migrate(&workspace::data_dir(), &project_id)
}

/// List the design summaries of one registered project.
#[tauri::command]
pub fn design_ideation_list_designs(
    project_id: String,
) -> std::result::Result<Vec<DesignSummary>, IdeationError> {
    design_ideation::list_designs(&workspace::data_dir(), &project_id)
}

/// Read one design with derived `partIds`; reading creates no file.
#[tauri::command]
pub fn design_ideation_get_design(
    project_id: String,
    design_id: String,
) -> std::result::Result<Design, IdeationError> {
    design_ideation::get_design(&workspace::data_dir(), &project_id, &design_id)
}

/// Create one design in the registered project.
#[tauri::command]
pub fn design_ideation_create_design(
    project_id: String,
    input: NewDesignInput,
) -> std::result::Result<Design, IdeationError> {
    design_ideation::create_design(&workspace::data_dir(), &project_id, input)
}

/// Validate and save the supplied editable fields of one design.
#[tauri::command]
pub fn design_ideation_update_design(
    project_id: String,
    design_id: String,
    patch: DesignPatch,
) -> std::result::Result<Design, IdeationError> {
    design_ideation::update_design(&workspace::data_dir(), &project_id, &design_id, patch)
}

/// Delete one design and remove only its id from part membership.
#[tauri::command]
pub fn design_ideation_delete_design(
    project_id: String,
    design_id: String,
) -> std::result::Result<(), IdeationError> {
    design_ideation::delete_design(&workspace::data_dir(), &project_id, &design_id)
}

/// List all parts of a project; membership lives in `usedByDesignIds`.
#[tauri::command]
pub fn design_ideation_list_parts(
    project_id: String,
) -> std::result::Result<Vec<DesignPart>, IdeationError> {
    design_ideation::list_parts(&workspace::data_dir(), &project_id)
}

/// Read one part by id.
#[tauri::command]
pub fn design_ideation_get_part(
    project_id: String,
    part_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::get_part(&workspace::data_dir(), &project_id, &part_id)
}

/// Create a dedicated part and return its stored record.
#[tauri::command]
pub fn design_ideation_create_part(
    project_id: String,
    design_id: String,
    input: NewPartInput,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::create_part(&workspace::data_dir(), &project_id, &design_id, input)
}

/// Update a dedicated part's name and role.
#[tauri::command]
pub fn design_ideation_update_part(
    project_id: String,
    part_id: String,
    patch: PartPatch,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::update_part(&workspace::data_dir(), &project_id, &part_id, patch)
}

/// Attach an existing project part to a design.
#[tauri::command]
pub fn design_ideation_attach_part(
    project_id: String,
    design_id: String,
    part_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::attach_part(&workspace::data_dir(), &project_id, &design_id, &part_id)
}

/// Detach a part from one design and drop that design's cells for it.
#[tauri::command]
pub fn design_ideation_detach_part(
    project_id: String,
    design_id: String,
    part_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::detach_part(&workspace::data_dir(), &project_id, &design_id, &part_id)
}

/// Delete a dedicated (non-shared) part and its matrix cells.
#[tauri::command]
pub fn design_ideation_delete_part(
    project_id: String,
    part_id: String,
) -> std::result::Result<(), IdeationError> {
    design_ideation::delete_part(&workspace::data_dir(), &project_id, &part_id)
}

/// Add an item to a part or subpart; the first item moves an empty target to working.
#[tauri::command]
pub fn design_ideation_add_item(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    input: NewItemInput,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::add_item(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        input,
    )
}

/// Update supplied item fields, preserving hidden kind/done fields.
#[tauri::command]
pub fn design_ideation_update_item(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    item_id: String,
    patch: ItemPatch,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::update_item(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &item_id,
        patch,
    )
}

/// Delete one item from a part or subpart.
#[tauri::command]
pub fn design_ideation_delete_item(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    item_id: String,
) -> std::result::Result<(), IdeationError> {
    design_ideation::delete_item(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &item_id,
    )
}

/// Add an optional one-level subpart under a part.
#[tauri::command]
pub fn design_ideation_add_sub_part(
    project_id: String,
    part_id: String,
    input: NewSubPartInput,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::add_sub_part(&workspace::data_dir(), &project_id, &part_id, input)
}

/// Update a subpart's free name and description.
#[tauri::command]
pub fn design_ideation_update_sub_part(
    project_id: String,
    part_id: String,
    sub_part_id: String,
    patch: SubPartPatch,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::update_sub_part(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        &sub_part_id,
        patch,
    )
}

/// Delete one subpart; its contents are removed with it.
#[tauri::command]
pub fn design_ideation_delete_sub_part(
    project_id: String,
    part_id: String,
    sub_part_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::delete_sub_part(&workspace::data_dir(), &project_id, &part_id, &sub_part_id)
}

/// Set manual status when no tasks exist in the selected scope.
#[tauri::command]
pub fn design_ideation_set_status(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    status: PartStatus,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::set_status(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        status,
    )
}

/// Add an ordered task to a part or subpart.
#[tauri::command]
pub fn design_ideation_add_task(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    input: NewTaskInput,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::add_task(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        input,
    )
}

/// Update a task's name or current point.
#[tauri::command]
pub fn design_ideation_update_task(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    task_id: String,
    patch: TaskPatch,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::update_task(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &task_id,
        patch,
    )
}

/// Delete one task from a part or subpart.
#[tauri::command]
pub fn design_ideation_delete_task(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    task_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::delete_task(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &task_id,
    )
}

/// Reorder all tasks of the selected scope by supplying every id once.
#[tauri::command]
pub fn design_ideation_reorder_tasks(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    ordered_ids: Vec<String>,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::reorder_tasks(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        ordered_ids,
    )
}

/// Make one task current across the whole part and its subparts.
#[tauri::command]
pub fn design_ideation_set_current_task(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    task_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::set_current_task(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &task_id,
    )
}

/// Close a task with a verdict; pass requires result and evidence.
#[tauri::command]
pub fn design_ideation_close_task(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    task_id: String,
    input: CloseTaskInput,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::close_task(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &task_id,
        input,
    )
}

/// Reopen a closed task, clearing its verdict and done flag.
#[tauri::command]
pub fn design_ideation_reopen_task(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    task_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::reopen_task(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &task_id,
    )
}

/// Add a decision to a part or subpart.
#[tauri::command]
pub fn design_ideation_add_decision(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    input: NewDecisionInput,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::add_decision(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        input,
    )
}

/// Update a decision's text, answer or closed state.
#[tauri::command]
pub fn design_ideation_update_decision(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    decision_id: String,
    patch: DecisionPatch,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::update_decision(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &decision_id,
        patch,
    )
}

/// Delete one decision from a part or subpart.
#[tauri::command]
pub fn design_ideation_delete_decision(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    decision_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::delete_decision(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &decision_id,
    )
}

/// Add a problem to a part or subpart.
#[tauri::command]
pub fn design_ideation_add_problem(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    input: NewProblemInput,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::add_problem(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        input,
    )
}

/// Update a problem's text, answer or closed state.
#[tauri::command]
pub fn design_ideation_update_problem(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    problem_id: String,
    patch: ProblemPatch,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::update_problem(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &problem_id,
        patch,
    )
}

/// Delete one problem from a part or subpart.
#[tauri::command]
pub fn design_ideation_delete_problem(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    problem_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::delete_problem(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &problem_id,
    )
}

/// Add a text-only document link; files are never read, copied or modified.
#[tauri::command]
pub fn design_ideation_add_link(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    input: NewLinkInput,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::add_link(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        input,
    )
}

/// Update a document link's role, name or target text.
#[tauri::command]
pub fn design_ideation_update_link(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    link_id: String,
    patch: LinkPatch,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::update_link(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &link_id,
        patch,
    )
}

/// Delete one document link from a part or subpart.
#[tauri::command]
pub fn design_ideation_delete_link(
    project_id: String,
    part_id: String,
    sub_part_id: Option<String>,
    link_id: String,
) -> std::result::Result<DesignPart, IdeationError> {
    design_ideation::delete_link(
        &workspace::data_dir(),
        &project_id,
        &part_id,
        sub_part_id.as_deref(),
        &link_id,
    )
}
