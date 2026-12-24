//! Project registry for the desktop shell (ADR-0028).
//!
//! The registry lives in `CORE-SMART Data/projects.json` and is never written
//! into a project. Each entry keeps the workspace hash and a display name; the
//! raw folder path is stored only when the user explicitly chose it (a
//! remembered folder, or the folder picked while opening, ADR-0035), and
//! "forget" clears that path without removing the entry. Creating a
//! new project makes one new folder holding only the empty ideation tree
//! (ADR-0031) and saves its profile in application data; no file is written
//! inside the new folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::workspace::{self, HubView};

const REGISTRY_FILE: &str = "projects.json";
const REGISTRY_VERSION: u32 = 1;
const MAX_NAME_BYTES: usize = 255;

/// Stable error codes the interface maps onto localized messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectError {
    NotFound,
    PathNotSaved,
    FolderMissing,
    NotADirectory,
    AlreadyRegistered,
    InvalidName,
    ParentMissing,
    FolderExists,
    CreateFailed,
    ProfileFailed,
    RegistryCorrupt,
    RegistryWrite,
    OpenFailed,
    CopyFailed,
}

impl ProjectError {
    pub fn code(self) -> &'static str {
        match self {
            Self::NotFound => "project-not-found",
            Self::PathNotSaved => "project-path-not-saved",
            Self::FolderMissing => "project-folder-missing",
            Self::NotADirectory => "project-not-a-directory",
            Self::AlreadyRegistered => "project-already-registered",
            Self::InvalidName => "project-invalid-name",
            Self::ParentMissing => "project-parent-missing",
            Self::FolderExists => "project-folder-exists",
            Self::CreateFailed => "project-create-failed",
            Self::ProfileFailed => "project-profile-failed",
            Self::RegistryCorrupt => "project-registry-corrupt",
            Self::RegistryWrite => "project-registry-write",
            Self::OpenFailed => "project-open-failed",
            Self::CopyFailed => "project-copy-failed",
        }
    }
}

impl std::fmt::Display for ProjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

pub type ProjectResult<T> = std::result::Result<T, ProjectError>;

/// How the project entered the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export, export_to = "../../src/generated/")]
pub enum ProjectOrigin {
    Existing,
    Created,
}

/// Which way the user started (ADR-0030): the four answers of the start screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export, export_to = "../../src/generated/")]
pub enum StartPath {
    DefinedIdea,
    PartialIdea,
    NoIdea,
    Existing,
}

/// Whether the project name is settled. Only `definite` names the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export, export_to = "../../src/generated/")]
pub enum NameStatus {
    Definite,
    Temporary,
    None,
}

/// What the user already has; absent when the start path does not ask it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export, export_to = "../../src/generated/")]
pub enum DocumentsStatus {
    FromScratch,
    Outline,
    Files,
    PartlyBuilt,
}

/// The start answers, kept in the registry (application data) only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ProjectStart {
    pub path: StartPath,
    pub name_status: NameStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub documents: Option<DocumentsStatus>,
}

/// What the interface sees. A raw path is returned for created projects and
/// for existing projects whose folder the user chose (ADR-0035); other
/// existing projects follow ADR-0028 opt-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub origin: ProjectOrigin,
    pub path_saved: bool,
    #[ts(type = "number")]
    pub last_opened_at: u64,
    pub start: Option<ProjectStart>,
    /// The saved path the user chose (ADR-0035).
    #[ts(optional)]
    pub path: Option<String>,
    /// Read-only folder-existence check (ADR-0035 decision 5).
    pub folder_missing: bool,
}

/// A project opened in the dashboard. `path` is held in memory only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct OpenedProject {
    pub project: ProjectSummary,
    pub path: String,
    pub view: HubView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct StoredProject {
    id: String,
    name: String,
    workspace_hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    saved_path: Option<String>,
    origin: ProjectOrigin,
    added_at: u64,
    last_opened_at: u64,
    /// A name the user gave in CORE-SMART; wins over the folder or profile
    /// name and never renames the folder (ADR-0030).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    start: Option<ProjectStart>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Registry {
    version: u32,
    projects: Vec<StoredProject>,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            version: REGISTRY_VERSION,
            projects: Vec::new(),
        }
    }
}

impl StoredProject {
    fn summary(&self) -> ProjectSummary {
        let folder_missing = match &self.saved_path {
            Some(saved) => canonical_dir(Path::new(saved)).is_err(),
            None => false,
        };
        ProjectSummary {
            id: self.id.clone(),
            name: self
                .display_name
                .clone()
                .unwrap_or_else(|| self.name.clone()),
            origin: self.origin,
            path_saved: self.saved_path.is_some(),
            last_opened_at: self.last_opened_at,
            start: self.start,
            // A path the user chose is shown back, whatever the origin
            // (ADR-0035); an existing project without one keeps the
            // ADR-0028 opt-in state as a plain "not saved".
            path: self.saved_path.clone(),
            folder_missing,
        }
    }
}

pub fn registry_path(data_dir: &Path) -> PathBuf {
    data_dir.join(REGISTRY_FILE)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or_default()
}

fn read_registry(data_dir: &Path) -> ProjectResult<Registry> {
    match fs::read_to_string(registry_path(data_dir)) {
        Ok(raw) => serde_json::from_str(&raw).map_err(|_| ProjectError::RegistryCorrupt),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Registry::default()),
        Err(_) => Err(ProjectError::RegistryCorrupt),
    }
}

/// Atomic replace: a temporary file in the data directory, then rename.
fn write_registry(data_dir: &Path, registry: &Registry) -> ProjectResult<()> {
    fs::create_dir_all(data_dir).map_err(|_| ProjectError::RegistryWrite)?;
    let raw = serde_json::to_string_pretty(registry).map_err(|_| ProjectError::RegistryWrite)?;
    let target = registry_path(data_dir);
    let temp = data_dir.join(format!("{REGISTRY_FILE}.tmp"));
    fs::write(&temp, raw).map_err(|_| ProjectError::RegistryWrite)?;
    fs::rename(&temp, &target).map_err(|_| {
        let _ = fs::remove_file(&temp);
        ProjectError::RegistryWrite
    })
}

fn canonical_dir(root: &Path) -> ProjectResult<PathBuf> {
    let canonical = root
        .canonicalize()
        .map_err(|_| ProjectError::FolderMissing)?;
    if !canonical.is_dir() {
        return Err(ProjectError::NotADirectory);
    }
    Ok(canonical)
}

fn new_id(hash: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    format!("{}-{:x}", &hash[..12.min(hash.len())], nanos)
}

fn folder_name(root: &Path) -> String {
    root.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| root.display().to_string())
}

fn open_view(data_dir: &Path, root: &Path) -> ProjectResult<HubView> {
    workspace::open_in(root, data_dir).map_err(|_| ProjectError::OpenFailed)
}

fn display_name(view: &HubView, root: &Path) -> String {
    if view.has_manifest && !view.name.trim().is_empty() {
        view.name.clone()
    } else {
        folder_name(root)
    }
}

/// Resolve a registered project's folder from its id without opening or
/// changing anything. Used by commands that key project data by registry id.
pub fn registered_root(data_dir: &Path, id: &str) -> ProjectResult<PathBuf> {
    let registry = read_registry(data_dir)?;
    let entry = registry
        .projects
        .iter()
        .find(|entry| entry.id == id)
        .ok_or(ProjectError::NotFound)?;
    let saved = entry
        .saved_path
        .as_deref()
        .ok_or(ProjectError::PathNotSaved)?;
    let root = canonical_dir(Path::new(saved))?;
    let hash = workspace::path_hash(&root).map_err(|_| ProjectError::FolderMissing)?;
    if hash != entry.workspace_hash {
        return Err(ProjectError::FolderMissing);
    }
    Ok(root)
}

/// Every registered project, most recently opened first.
pub fn list(data_dir: &Path) -> ProjectResult<Vec<ProjectSummary>> {
    let mut projects: Vec<ProjectSummary> = read_registry(data_dir)?
        .projects
        .iter()
        .map(StoredProject::summary)
        .collect();
    projects.sort_by_key(|project| std::cmp::Reverse(project.last_opened_at));
    Ok(projects)
}

/// Open an existing folder and register it. The path is stored only when
/// `remember` is true; re-adding with `remember = false` clears a saved path.
pub fn add_existing(data_dir: &Path, root: &Path, remember: bool) -> ProjectResult<OpenedProject> {
    let root = canonical_dir(root)?;
    let mut registry = read_registry(data_dir)?;
    let view = open_view(data_dir, &root)?;
    let hash = workspace::path_hash(&root).map_err(|_| ProjectError::FolderMissing)?;
    let name = display_name(&view, &root);
    let now = now_ms();
    let saved_path = remember.then(|| root.display().to_string());

    let index = match registry
        .projects
        .iter()
        .position(|entry| entry.workspace_hash == hash)
    {
        Some(index) => {
            let entry = &mut registry.projects[index];
            entry.name = name;
            entry.saved_path = saved_path;
            entry.last_opened_at = now;
            index
        }
        None => {
            registry.projects.push(StoredProject {
                id: new_id(&hash),
                name,
                workspace_hash: hash,
                saved_path,
                origin: ProjectOrigin::Existing,
                added_at: now,
                last_opened_at: now,
                display_name: None,
                start: None,
            });
            registry.projects.len() - 1
        }
    };
    write_registry(data_dir, &registry)?;
    Ok(OpenedProject {
        project: registry.projects[index].summary(),
        path: root.display().to_string(),
        view,
    })
}

/// Open a registered project from its saved path, without asking for a folder.
pub fn open_saved(data_dir: &Path, id: &str) -> ProjectResult<OpenedProject> {
    let mut registry = read_registry(data_dir)?;
    let index = registry
        .projects
        .iter()
        .position(|entry| entry.id == id)
        .ok_or(ProjectError::NotFound)?;
    let saved = registry.projects[index]
        .saved_path
        .clone()
        .ok_or(ProjectError::PathNotSaved)?;
    let root = canonical_dir(Path::new(&saved))?;
    let hash = workspace::path_hash(&root).map_err(|_| ProjectError::FolderMissing)?;
    if hash != registry.projects[index].workspace_hash {
        // The saved path now resolves somewhere else (for example a symlink
        // that was re-pointed); treat it as moved rather than mixing data.
        return Err(ProjectError::FolderMissing);
    }
    let view = open_view(data_dir, &root)?;
    let entry = &mut registry.projects[index];
    entry.name = display_name(&view, &root);
    entry.last_opened_at = now_ms();
    // Opening only touches last_opened_at; the name shown on the home is the
    // display name, so it is refreshed here without any other write. The
    // outline itself is never created or written by opening (ADR-0034).
    write_registry(data_dir, &registry)?;
    Ok(OpenedProject {
        project: registry.projects[index].summary(),
        path: root.display().to_string(),
        view,
    })
}

/// Point a registered project at a folder the user chose again, for a path
/// that was not saved or a folder that moved. A successful choice is always
/// remembered (ADR-0035), so the next open does not ask again; the origin is
/// not changed. The folder must not already be another registered project,
/// so no two entries share data.
pub fn reconnect(
    data_dir: &Path,
    id: &str,
    root: &Path,
    _remember: bool,
) -> ProjectResult<OpenedProject> {
    let root = canonical_dir(root)?;
    let mut registry = read_registry(data_dir)?;
    let index = registry
        .projects
        .iter()
        .position(|entry| entry.id == id)
        .ok_or(ProjectError::NotFound)?;
    let hash = workspace::path_hash(&root).map_err(|_| ProjectError::FolderMissing)?;
    if registry
        .projects
        .iter()
        .any(|entry| entry.id != id && entry.workspace_hash == hash)
    {
        return Err(ProjectError::AlreadyRegistered);
    }
    let old_hash = registry.projects[index].workspace_hash.clone();
    if old_hash != hash {
        carry_profile(data_dir, &old_hash, &hash);
        // The home outline travels the same way (ADR-0034): copied to the
        // new identity only when none exists there yet.
        coresmart_core::outline::copy_for_move(data_dir, &old_hash, &hash)
            .map_err(|_| ProjectError::CopyFailed)?;
        // The project's ideation workshop travels the same way (ADR-0036):
        // copied to the new identity only when none exists there yet.
        coresmart_core::workshop::copy_for_move(data_dir, &old_hash, &hash)
            .map_err(|_| ProjectError::CopyFailed)?;
        // The project's design ideation document travels the same way
        // (ADR-0038): copied to the new identity only when none exists yet.
        coresmart_core::design_ideation::copy_for_move(data_dir, &old_hash, &hash)
            .map_err(|_| ProjectError::CopyFailed)?;
    }
    let view = open_view(data_dir, &root)?;
    let entry = &mut registry.projects[index];
    entry.workspace_hash = hash;
    entry.name = display_name(&view, &root);
    // A folder the user picked while opening is always kept (ADR-0035),
    // whatever the origin: the next open goes straight to it. Reconnect
    // also moves the folder, so the new location replaces the old one.
    entry.saved_path = Some(root.display().to_string());
    entry.last_opened_at = now_ms();
    write_registry(data_dir, &registry)?;
    Ok(OpenedProject {
        project: registry.projects[index].summary(),
        path: root.display().to_string(),
        view,
    })
}

/// A moved folder keeps the profile saved for this same project: copy it to
/// the new identity when none exists there yet. The old file is left intact.
fn carry_profile(data_dir: &Path, old_hash: &str, new_hash: &str) {
    let dir = data_dir.join("manifests");
    let from = dir.join(format!("{old_hash}.toml"));
    let to = dir.join(format!("{new_hash}.toml"));
    if from.is_file() && !to.exists() {
        let _ = fs::copy(from, to);
    }
}

/// Clear the saved path only; the entry and every project file stay.
pub fn forget_path(data_dir: &Path, id: &str) -> ProjectResult<ProjectSummary> {
    let mut registry = read_registry(data_dir)?;
    let entry = registry
        .projects
        .iter_mut()
        .find(|entry| entry.id == id)
        .ok_or(ProjectError::NotFound)?;
    entry.saved_path = None;
    let summary = entry.summary();
    write_registry(data_dir, &registry)?;
    Ok(summary)
}

/// Remove one entry from the list only. The project's folder and every file
/// in it stay exactly as they are; only CORE-SMART's own registry changes.
pub fn remove(data_dir: &Path, id: &str) -> ProjectResult<()> {
    let mut registry = read_registry(data_dir)?;
    let before = registry.projects.len();
    registry.projects.retain(|entry| entry.id != id);
    if registry.projects.len() == before {
        return Err(ProjectError::NotFound);
    }
    write_registry(data_dir, &registry)
}

fn valid_name(name: &str) -> ProjectResult<&str> {
    let trimmed = name.trim();
    let bad = trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.len() > MAX_NAME_BYTES
        || trimmed.chars().any(|c| {
            matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control()
        });
    if bad {
        Err(ProjectError::InvalidName)
    } else {
        Ok(trimmed)
    }
}

fn empty_profile(name: &str, lang: &str) -> String {
    let mut table = toml::value::Table::new();
    table.insert(
        "schema".into(),
        toml::Value::String("coresmart/workspace@1".into()),
    );
    let mut project = toml::value::Table::new();
    project.insert("name".into(), toml::Value::String(name.to_string()));
    project.insert("lang".into(), toml::Value::String(lang.to_string()));
    project.insert("root".into(), toml::Value::String(".".into()));
    table.insert("project".into(), toml::Value::Table(project));
    toml::to_string_pretty(&toml::Value::Table(table)).expect("serialise empty profile")
}

/// Create `parent/name` with its empty ideation tree, save its profile in application
/// data and register it. On any failure nothing is left registered and the
/// folder this call created is removed again.
pub fn create_new(
    data_dir: &Path,
    parent: &Path,
    name: &str,
    lang: &str,
    _remember: bool,
) -> ProjectResult<OpenedProject> {
    let name = valid_name(name)?;
    let lang = if lang == "en" { "en" } else { "fa" };
    let parent = parent
        .canonicalize()
        .map_err(|_| ProjectError::ParentMissing)?;
    if !parent.is_dir() {
        return Err(ProjectError::ParentMissing);
    }
    let mut registry = read_registry(data_dir)?;
    let target = parent.join(name);
    if fs::symlink_metadata(&target).is_ok() {
        return Err(ProjectError::FolderExists);
    }
    // create_dir (not create_dir_all) fails if the folder appeared meanwhile,
    // so an existing folder is never adopted or overwritten.
    fs::create_dir(&target).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            ProjectError::FolderExists
        } else {
            ProjectError::CreateFailed
        }
    })?;
    // Every new project starts with the ideation space (ADR-0031). The
    // folder is brand new, so this only ever creates empty folders.
    let ideation = match coresmart_core::ideation::ensure(&target) {
        Ok(report) if report.complete() => report,
        Ok(report) => {
            coresmart_core::ideation::undo(&target, &report);
            let _ = fs::remove_dir(&target);
            return Err(ProjectError::CreateFailed);
        }
        Err(_) => {
            // Brand-new folder: remove whatever empty folders got created.
            for relative in coresmart_core::ideation::relative_paths().iter().rev() {
                let _ = fs::remove_dir(target.join(relative));
            }
            let _ = fs::remove_dir(&target);
            return Err(ProjectError::CreateFailed);
        }
    };
    let rollback = |profile_saved: bool| {
        if profile_saved {
            let _ = coresmart_core::profile::delete(&target, data_dir);
        }
        coresmart_core::ideation::undo(&target, &ideation);
        let _ = fs::remove_dir(&target);
    };

    let hash = match workspace::path_hash(&target) {
        Ok(hash) => hash,
        Err(_) => {
            rollback(false);
            return Err(ProjectError::CreateFailed);
        }
    };
    if coresmart_core::profile::save(&target, data_dir, &empty_profile(name, lang)).is_err() {
        rollback(false);
        return Err(ProjectError::ProfileFailed);
    }
    let view = match open_view(data_dir, &target) {
        Ok(view) if view.has_manifest => view,
        _ => {
            rollback(true);
            return Err(ProjectError::ProfileFailed);
        }
    };
    let now = now_ms();
    registry
        .projects
        .retain(|entry| entry.workspace_hash != hash);
    registry.projects.push(StoredProject {
        id: new_id(&hash),
        name: name.to_string(),
        workspace_hash: hash,
        // Created projects always save their path (ADR-0035 decision 2).
        saved_path: Some(target.display().to_string()),
        origin: ProjectOrigin::Created,
        added_at: now,
        last_opened_at: now,
        display_name: None,
        start: None,
    });
    if let Err(error) = write_registry(data_dir, &registry) {
        rollback(true);
        return Err(error);
    }
    let summary = registry.projects.last().expect("just pushed").summary();
    Ok(OpenedProject {
        project: summary,
        path: target.display().to_string(),
        view,
    })
}

/// A name shown in CORE-SMART only: any text except control characters.
fn valid_display_name(name: &str) -> ProjectResult<&str> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_NAME_BYTES || trimmed.chars().any(char::is_control)
    {
        Err(ProjectError::InvalidName)
    } else {
        Ok(trimmed)
    }
}

/// Folder base used when the name is temporary or not chosen yet.
pub fn default_folder_base(lang: &str) -> &'static str {
    if lang == "en" {
        "New project"
    } else {
        "پروژه جدید"
    }
}

fn localized_number(value: usize, lang: &str) -> String {
    if lang == "en" {
        return value.to_string();
    }
    value
        .to_string()
        .chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => char::from_u32(0x06F0 + d).unwrap_or(c),
            None => c,
        })
        .collect()
}

/// First free folder name under `parent`: `base`, then `base 2`, `base 3`...
fn free_folder_name(parent: &Path, base: &str, lang: &str) -> ProjectResult<String> {
    for n in 1..=999usize {
        let candidate = if n == 1 {
            base.to_string()
        } else {
            format!("{base} {}", localized_number(n, lang))
        };
        if fs::symlink_metadata(parent.join(&candidate)).is_err() {
            return Ok(candidate);
        }
    }
    Err(ProjectError::FolderExists)
}

/// A new project from the start screen (ADR-0030).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct StartRequest {
    /// The name the user typed; ignored when `start.name_status` is `none`.
    pub name: String,
    pub start: ProjectStart,
}

/// Create a project from the start screen. A definite name names the folder
/// (and an existing folder of that name is refused, as in `create_new`); a
/// temporary or missing name gets the first free default folder name, so a
/// later rename never has to move the folder. The answers and the display
/// name are kept in the registry only.
pub fn start_new(
    data_dir: &Path,
    parent: &Path,
    request: &StartRequest,
    lang: &str,
    remember: bool,
) -> ProjectResult<OpenedProject> {
    let mut start = request.start;
    if start.path == StartPath::Existing {
        return Err(ProjectError::InvalidName);
    }
    if start.path == StartPath::NoIdea {
        start.documents = None;
    }
    let typed = request.name.trim();
    let display = match start.name_status {
        NameStatus::None => None,
        _ if typed.is_empty() => {
            // A name option without a name is treated as "no name yet".
            start.name_status = NameStatus::None;
            None
        }
        NameStatus::Definite => Some(valid_name(typed)?.to_string()),
        NameStatus::Temporary => Some(valid_display_name(typed)?.to_string()),
    };
    let folder = match start.name_status {
        NameStatus::Definite => display.clone().expect("definite name"),
        _ => {
            let parent_dir = parent
                .canonicalize()
                .map_err(|_| ProjectError::ParentMissing)?;
            free_folder_name(&parent_dir, default_folder_base(lang), lang)?
        }
    };
    let mut opened = create_new(data_dir, parent, &folder, lang, remember)?;
    let shown = display.unwrap_or_else(|| folder.clone());
    let mut registry = read_registry(data_dir)?;
    let entry = registry
        .projects
        .iter_mut()
        .find(|entry| entry.id == opened.project.id)
        .ok_or(ProjectError::NotFound)?;
    entry.start = Some(start);
    if shown != folder {
        entry.display_name = Some(shown.clone());
        set_profile_name(data_dir, Path::new(&opened.path), &shown);
        opened.view.name = shown;
    }
    opened.project = entry.summary();
    write_registry(data_dir, &registry)?;
    Ok(opened)
}

/// Keep the profile name in application data in step with the display name.
/// Only a profile CORE-SMART saved itself is touched; nothing in the project.
fn set_profile_name(data_dir: &Path, root: &Path, name: &str) {
    let Ok(path) = coresmart_core::profile::profile_path(data_dir, root) else {
        return;
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return;
    };
    let Ok(mut value) = raw.parse::<toml::Value>() else {
        return;
    };
    if let Some(project) = value.get_mut("project").and_then(toml::Value::as_table_mut) {
        project.insert("name".into(), toml::Value::String(name.to_string()));
        if let Ok(text) = toml::to_string_pretty(&value) {
            let _ = coresmart_core::profile::save(root, data_dir, &text);
        }
    }
}

/// Rename a project in CORE-SMART only: the folder, its path and its files
/// stay as they are. For a created project the saved profile follows, when
/// the folder can be found.
pub fn rename(data_dir: &Path, id: &str, name: &str) -> ProjectResult<ProjectSummary> {
    let name = valid_display_name(name)?.to_string();
    let mut registry = read_registry(data_dir)?;
    let entry = registry
        .projects
        .iter_mut()
        .find(|entry| entry.id == id)
        .ok_or(ProjectError::NotFound)?;
    entry.display_name = Some(name.clone());
    if entry.origin == ProjectOrigin::Created {
        if let Some(saved) = entry.saved_path.clone() {
            let root = PathBuf::from(saved);
            if workspace::path_hash(&root).ok().as_deref() == Some(entry.workspace_hash.as_str()) {
                set_profile_name(data_dir, &root, &name);
            }
        }
    }
    let summary = entry.summary();
    write_registry(data_dir, &registry)?;
    Ok(summary)
}

/// Complete or change the start answers later; the project is not touched.
pub fn update_start(
    data_dir: &Path,
    id: &str,
    start: ProjectStart,
) -> ProjectResult<ProjectSummary> {
    let mut registry = read_registry(data_dir)?;
    let entry = registry
        .projects
        .iter_mut()
        .find(|entry| entry.id == id)
        .ok_or(ProjectError::NotFound)?;
    entry.start = Some(start);
    let summary = entry.summary();
    write_registry(data_dir, &registry)?;
    Ok(summary)
}

/// The ideation space of an open project, for the interface (ADR-0031).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct IdeationView {
    /// Folders present, missing or taken by a file or link, relative to the
    /// project root.
    pub present: Vec<String>,
    pub missing: Vec<String>,
    pub blocked: Vec<String>,
    /// Folders the last action created (empty for a status read).
    pub created: Vec<String>,
}

/// Read which ideation folders exist; writes nothing.
pub fn ideation_status(root: &Path) -> ProjectResult<IdeationView> {
    let root = canonical_dir(root)?;
    let status = coresmart_core::ideation::inspect(&root).map_err(|_| ProjectError::OpenFailed)?;
    Ok(IdeationView {
        present: status.present,
        missing: status.missing,
        blocked: status.blocked,
        created: Vec::new(),
    })
}

/// Create the missing ideation folders of an existing project on the user's
/// explicit request. Existing files and folders are never changed.
pub fn ensure_ideation(root: &Path) -> ProjectResult<IdeationView> {
    let root = canonical_dir(root)?;
    let report = coresmart_core::ideation::ensure(&root).map_err(|_| ProjectError::CreateFailed)?;
    let mut view = ideation_status(&root)?;
    view.created = report.created;
    Ok(view)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::*;

    const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"

[project]
name = "Synthetic Alpha"
lang = "fa"

[bindings.tasks]
kind = "file"
file = "control/tasks.md"
"#;

    fn temp() -> PathBuf {
        tempfile::tempdir().expect("temp dir").keep()
    }

    fn project(name: &str) -> PathBuf {
        let root = temp().join(name);
        fs::create_dir_all(root.join("control")).expect("control");
        fs::write(
            root.join("coresmart.toml"),
            MANIFEST.replace("Synthetic Alpha", name),
        )
        .expect("manifest");
        fs::write(root.join("control/tasks.md"), "# Tasks\n").expect("tasks");
        root
    }

    fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            for entry in fs::read_dir(dir).expect("read dir") {
                let path = entry.expect("entry").path();
                let name = path
                    .strip_prefix(base)
                    .expect("relative")
                    .to_string_lossy()
                    .to_string();
                if path.is_dir() {
                    out.push((format!("{name}/"), Vec::new()));
                    walk(base, &path, out);
                } else {
                    out.push((name, fs::read(&path).expect("read")));
                }
            }
        }
        let mut out = Vec::new();
        walk(root, root, &mut out);
        out.sort();
        out
    }

    #[test]
    fn adding_an_existing_project_lists_it_and_writes_nothing_into_it() {
        let data = temp();
        let root = project("Alpha");
        let before = snapshot(&root);
        let opened = add_existing(&data, &root, false).expect("add");
        assert_eq!(opened.project.name, "Alpha");
        assert!(opened.view.has_manifest);
        assert_eq!(list(&data).expect("list").len(), 1);
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn a_remembered_path_reopens_without_choosing_the_folder_again() {
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, true).expect("add");
        assert!(added.project.path_saved);
        let reopened = open_saved(&data, &added.project.id).expect("reopen");
        assert_eq!(reopened.view.name, "Alpha");
        assert_eq!(
            PathBuf::from(&reopened.path),
            root.canonicalize().expect("canonical")
        );
    }

    #[test]
    fn a_folder_chosen_on_open_is_remembered_for_next_time() {
        // Added without consent: the first open still asks for the folder...
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, false).expect("add");
        assert!(!added.project.path_saved);
        assert!(added.project.path.is_none());
        let raw = fs::read_to_string(registry_path(&data)).expect("registry");
        assert!(!raw.contains(root.to_string_lossy().as_ref()));
        assert_eq!(
            open_saved(&data, &added.project.id),
            Err(ProjectError::PathNotSaved)
        );
        // ...but a successful choice is saved (ADR-0035)...
        let again = reconnect(&data, &added.project.id, &root, false).expect("reconnect");
        assert_eq!(again.project.id, added.project.id);
        assert!(again.project.path_saved);
        assert_eq!(again.project.origin, ProjectOrigin::Existing);
        assert_eq!(
            PathBuf::from(again.project.path.expect("path")),
            root.canonicalize().expect("canonical")
        );
        // ...so the next open goes straight there without asking.
        let reopened = open_saved(&data, &added.project.id).expect("reopen");
        assert_eq!(
            PathBuf::from(&reopened.path),
            root.canonicalize().expect("canonical")
        );
        assert_eq!(list(&data).expect("list").len(), 1);
    }

    #[test]
    fn a_missing_saved_folder_is_replaced_by_the_folder_chosen_again() {
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, true).expect("add");
        let moved = root.parent().expect("parent").join("Alpha-moved");
        fs::rename(&root, &moved).expect("move");
        let listed = list(&data).expect("list");
        assert!(listed[0].folder_missing);
        assert_eq!(
            open_saved(&data, &added.project.id),
            Err(ProjectError::FolderMissing)
        );
        let again = reconnect(&data, &added.project.id, &moved, false).expect("reconnect");
        assert_eq!(
            PathBuf::from(again.project.path.expect("path")),
            moved.canonicalize().expect("canonical")
        );
        // The new location replaced the old one in the registry.
        let registry = read_registry(&data).expect("registry");
        assert_eq!(
            registry.projects[0].saved_path.as_deref(),
            Some(
                moved
                    .canonicalize()
                    .expect("canonical")
                    .to_string_lossy()
                    .as_ref()
            )
        );
        assert!(open_saved(&data, &added.project.id).is_ok());
    }

    #[test]
    fn forgetting_clears_only_the_path_and_keeps_the_entry_and_files() {
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, true).expect("add");
        let before = snapshot(&root);
        let forgotten = forget_path(&data, &added.project.id).expect("forget");
        assert!(!forgotten.path_saved);
        let listed = list(&data).expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, added.project.id);
        assert!(!fs::read_to_string(registry_path(&data))
            .expect("registry")
            .contains(root.to_string_lossy().as_ref()));
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn forgetting_one_project_leaves_the_others_saved() {
        let data = temp();
        let alpha = add_existing(&data, &project("Alpha"), true).expect("alpha");
        let beta = add_existing(&data, &project("Beta"), true).expect("beta");
        forget_path(&data, &alpha.project.id).expect("forget");
        let listed = list(&data).expect("list");
        let beta_row = listed
            .iter()
            .find(|row| row.id == beta.project.id)
            .expect("beta");
        assert!(beta_row.path_saved);
        assert!(open_saved(&data, &beta.project.id).is_ok());
    }

    #[test]
    fn removing_deletes_only_the_registration_and_leaves_the_folder_untouched() {
        let data = temp();
        let root = project("Alpha");
        // A real ideation tree with a file inside it, the thing most at risk.
        fs::create_dir_all(root.join("ایده‌پردازی/ایده‌های خام")).expect("ideation");
        fs::write(root.join("ایده‌پردازی/ایده‌های خام/idea.md"), "keep me\n").expect("idea");
        let added = add_existing(&data, &root, true).expect("add");
        let before = snapshot(&root);
        remove(&data, &added.project.id).expect("remove");
        assert!(list(&data).expect("list").is_empty());
        assert_eq!(
            open_saved(&data, &added.project.id),
            Err(ProjectError::NotFound)
        );
        // Byte for byte, including the nested ideation file.
        assert_eq!(snapshot(&root), before);
        assert!(root.join("ایده‌پردازی/ایده‌های خام/idea.md").is_file());
        assert_eq!(
            fs::read_to_string(root.join("ایده‌پردازی/ایده‌های خام/idea.md")).expect("read"),
            "keep me\n"
        );
    }

    #[test]
    fn removing_one_project_leaves_the_others_working() {
        let data = temp();
        let alpha = add_existing(&data, &project("Alpha"), true).expect("alpha");
        let beta = add_existing(&data, &project("Beta"), true).expect("beta");
        remove(&data, &alpha.project.id).expect("remove");
        let listed = list(&data).expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, beta.project.id);
        assert!(open_saved(&data, &beta.project.id).is_ok());
    }

    #[test]
    fn removing_an_unknown_project_fails_and_changes_nothing() {
        let data = temp();
        add_existing(&data, &project("Alpha"), true).expect("add");
        assert_eq!(remove(&data, "no-such-id"), Err(ProjectError::NotFound));
        assert_eq!(list(&data).expect("list").len(), 1);
    }

    #[test]
    fn a_moved_folder_reports_a_clear_error_and_can_be_chosen_again() {
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, true).expect("add");
        let moved = root.parent().expect("parent").join("Alpha-moved");
        fs::rename(&root, &moved).expect("move");
        assert_eq!(
            open_saved(&data, &added.project.id),
            Err(ProjectError::FolderMissing)
        );
        let again = reconnect(&data, &added.project.id, &moved, true).expect("reconnect");
        assert!(again.project.path_saved);
        assert!(open_saved(&data, &added.project.id).is_ok());
        assert_eq!(list(&data).expect("list").len(), 1);
    }

    #[test]
    fn reconnecting_a_moved_folder_copies_the_workshop_when_none_exists_yet() {
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, true).expect("add");
        let mut old_store =
            coresmart_core::workshop::WorkshopStore::new(&data, &root).expect("old store");
        old_store.add_idea("ایدهٔ کارگاه".to_string()).expect("idea");
        let moved = root.parent().expect("parent").join("Alpha-moved");
        fs::rename(&root, &moved).expect("move");
        reconnect(&data, &added.project.id, &moved, true).expect("reconnect");
        let mut new_store =
            coresmart_core::workshop::WorkshopStore::new(&data, &moved).expect("new store");
        assert_eq!(new_store.load().expect("load").ideas.len(), 1);
        assert_eq!(old_store.load().expect("old kept").ideas.len(), 1);
    }

    #[test]
    fn reconnecting_a_moved_folder_fails_when_the_workshop_copy_fails() {
        use std::os::unix::fs::PermissionsExt;
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, true).expect("add");
        let mut old_store =
            coresmart_core::workshop::WorkshopStore::new(&data, &root).expect("old store");
        old_store.add_idea("ایدهٔ کارگاه".to_string()).expect("idea");
        let moved = root.parent().expect("parent").join("Alpha-moved");
        fs::rename(&root, &moved).expect("move");
        let workshops_dir = data.join(coresmart_core::WORKSHOPS_DIR);
        fs::set_permissions(&workshops_dir, fs::Permissions::from_mode(0o555)).expect("read-only");
        let result = reconnect(&data, &added.project.id, &moved, true);
        fs::set_permissions(&workshops_dir, fs::Permissions::from_mode(0o755)).expect("restore");
        assert_eq!(result, Err(ProjectError::CopyFailed));
        // The registry was not updated: the saved path still points at
        // the old folder, so the project still reports a missing folder.
        assert_eq!(
            open_saved(&data, &added.project.id),
            Err(ProjectError::FolderMissing)
        );
    }

    #[test]
    fn reconnecting_a_moved_folder_copies_design_ideation_when_none_exists_yet() {
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, true).expect("add");
        let mut old_store = coresmart_core::design_ideation::DesignIdeationStore::new(&data, &root)
            .expect("old store");
        let design = old_store
            .create_design(
                &added.project.id,
                coresmart_core::design_ideation::NewDesignInput {
                    name: "طرح آزمون".to_string(),
                    ..Default::default()
                },
            )
            .expect("design");
        let moved = root.parent().expect("parent").join("Alpha-moved");
        fs::rename(&root, &moved).expect("move");
        reconnect(&data, &added.project.id, &moved, true).expect("reconnect");
        let new_store = coresmart_core::design_ideation::DesignIdeationStore::new(&data, &moved)
            .expect("new store");
        assert_eq!(
            new_store.get_design(&design.id).expect("load").name,
            "طرح آزمون"
        );
        assert_eq!(
            old_store.get_design(&design.id).expect("old kept").name,
            "طرح آزمون"
        );
    }

    #[test]
    fn a_deleted_folder_reports_a_clear_error() {
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, true).expect("add");
        fs::remove_dir_all(&root).expect("delete");
        assert_eq!(
            open_saved(&data, &added.project.id),
            Err(ProjectError::FolderMissing)
        );
        assert_eq!(list(&data).expect("list").len(), 1);
    }

    #[test]
    fn an_invalid_path_is_rejected_without_registering() {
        let data = temp();
        let missing = temp().join("does-not-exist");
        assert_eq!(
            add_existing(&data, &missing, true).map(|_| ()),
            Err(ProjectError::FolderMissing)
        );
        let file = temp().join("file.md");
        fs::write(&file, "# x").expect("file");
        assert_eq!(
            add_existing(&data, &file, true).map(|_| ()),
            Err(ProjectError::NotADirectory)
        );
        assert!(list(&data).expect("list").is_empty());
    }

    #[test]
    fn reconnecting_to_another_registered_folder_is_refused() {
        let data = temp();
        let alpha = add_existing(&data, &project("Alpha"), true).expect("alpha");
        let beta_root = project("Beta");
        add_existing(&data, &beta_root, true).expect("beta");
        assert_eq!(
            reconnect(&data, &alpha.project.id, &beta_root, true).map(|_| ()),
            Err(ProjectError::AlreadyRegistered)
        );
    }

    #[test]
    fn the_registry_survives_a_restart() {
        let data = temp();
        let alpha = add_existing(&data, &project("Alpha"), true).expect("alpha");
        let beta = add_existing(&data, &project("Beta"), false).expect("beta");
        // A restart is a fresh read of the same data directory.
        let listed = list(&data).expect("list");
        let row = |id: &str| listed.iter().find(|row| row.id == id).expect("row").clone();
        assert!(row(&alpha.project.id).path_saved);
        assert!(!row(&beta.project.id).path_saved);
        assert!(open_saved(&data, &alpha.project.id).is_ok());
    }

    #[test]
    fn creating_a_project_makes_one_empty_folder_and_a_profile_in_app_data() {
        let data = temp();
        let parent = temp();
        let opened = create_new(&data, &parent, "Gamma", "fa", true).expect("create");
        let folder = parent.join("Gamma");
        assert!(folder.is_dir());
        assert_only_ideation(&folder);
        assert!(opened.view.has_manifest);
        assert_eq!(opened.view.name, "Gamma");
        assert_eq!(opened.project.origin, ProjectOrigin::Created);
        assert!(coresmart_core::profile::profile_path(&data, &folder)
            .expect("profile path")
            .is_file());
        assert_eq!(list(&data).expect("list").len(), 1);
        assert!(open_saved(&data, &opened.project.id).is_ok());
    }

    #[test]
    fn creating_over_an_existing_folder_is_refused_and_overwrites_nothing() {
        let data = temp();
        let parent = temp();
        let existing = parent.join("Gamma");
        fs::create_dir(&existing).expect("existing");
        fs::write(existing.join("keep.md"), "keep").expect("keep");
        let before = snapshot(&existing);
        assert_eq!(
            create_new(&data, &parent, "Gamma", "fa", true).map(|_| ()),
            Err(ProjectError::FolderExists)
        );
        assert_eq!(snapshot(&existing), before);
        assert!(list(&data).expect("list").is_empty());
    }

    #[test]
    fn creating_with_a_bad_name_or_parent_is_refused() {
        let data = temp();
        let parent = temp();
        for name in ["", "  ", ".", "..", "a/b", "a\\b"] {
            assert_eq!(
                create_new(&data, &parent, name, "fa", true).map(|_| ()),
                Err(ProjectError::InvalidName),
                "{name:?}"
            );
        }
        assert_eq!(
            create_new(&data, &parent.join("missing"), "Gamma", "fa", true).map(|_| ()),
            Err(ProjectError::ParentMissing)
        );
        assert!(list(&data).expect("list").is_empty());
        assert_eq!(fs::read_dir(&parent).expect("read").count(), 0);
    }

    #[test]
    fn a_failed_registry_write_registers_nothing_and_removes_the_new_folder() {
        use std::os::unix::fs::PermissionsExt;
        let parent = temp();
        let data = temp();
        // The profile directory stays writable; the registry file cannot be
        // written, so the failure happens after the folder and profile exist.
        fs::create_dir_all(data.join("manifests")).expect("manifests");
        fs::set_permissions(&data, fs::Permissions::from_mode(0o555)).expect("read-only");
        let result = create_new(&data, &parent, "Gamma", "fa", true);
        fs::set_permissions(&data, fs::Permissions::from_mode(0o755)).expect("restore");
        assert_eq!(result.map(|_| ()), Err(ProjectError::RegistryWrite));
        assert!(!parent.join("Gamma").exists());
        assert!(!registry_path(&data).exists());
        assert_eq!(
            fs::read_dir(data.join("manifests")).expect("read").count(),
            0
        );
    }

    #[test]
    fn a_corrupt_registry_is_reported_and_never_overwritten() {
        let data = temp();
        fs::create_dir_all(&data).expect("data");
        fs::write(registry_path(&data), "{ not json").expect("corrupt");
        assert_eq!(list(&data), Err(ProjectError::RegistryCorrupt));
        assert_eq!(
            add_existing(&data, &project("Alpha"), true).map(|_| ()),
            Err(ProjectError::RegistryCorrupt)
        );
        assert_eq!(
            fs::read_to_string(registry_path(&data)).expect("raw"),
            "{ not json"
        );
    }

    #[test]
    fn switching_between_projects_keeps_each_view_and_both_folders_untouched() {
        let data = temp();
        let alpha_root = project("Alpha");
        let beta_root = project("Beta");
        let alpha_before = snapshot(&alpha_root);
        let beta_before = snapshot(&beta_root);
        let alpha = add_existing(&data, &alpha_root, true).expect("alpha");
        let beta = add_existing(&data, &beta_root, true).expect("beta");
        assert_eq!(
            open_saved(&data, &beta.project.id).expect("b").view.name,
            "Beta"
        );
        assert_eq!(
            open_saved(&data, &alpha.project.id).expect("a").view.name,
            "Alpha"
        );
        assert_ne!(alpha.project.id, beta.project.id);
        assert_eq!(snapshot(&alpha_root), alpha_before);
        assert_eq!(snapshot(&beta_root), beta_before);
    }

    fn start(path: StartPath, name_status: NameStatus) -> StartRequest {
        StartRequest {
            name: String::new(),
            start: ProjectStart {
                path,
                name_status,
                documents: Some(DocumentsStatus::FromScratch),
            },
        }
    }

    #[test]
    fn starting_without_a_name_makes_a_real_default_folder_and_lists_it() {
        let data = temp();
        let parent = temp();
        let opened = start_new(
            &data,
            &parent,
            &start(StartPath::NoIdea, NameStatus::None),
            "fa",
            true,
        )
        .expect("start");
        assert!(parent.join("پروژه جدید").is_dir());
        assert_eq!(opened.project.name, "پروژه جدید");
        let saved = opened.project.start.expect("start answers");
        assert_eq!(saved.name_status, NameStatus::None);
        assert_eq!(
            saved.documents, None,
            "no-idea path does not keep documents"
        );
        assert_only_ideation(&parent.join("پروژه جدید"));
        let listed = list(&data).expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].start, Some(saved));
    }

    #[test]
    fn a_second_unnamed_project_gets_the_next_free_folder() {
        let data = temp();
        let parent = temp();
        let request = start(StartPath::NoIdea, NameStatus::None);
        start_new(&data, &parent, &request, "fa", true).expect("first");
        let second = start_new(&data, &parent, &request, "fa", true).expect("second");
        assert!(parent.join("پروژه جدید ۲").is_dir());
        assert_eq!(second.project.name, "پروژه جدید ۲");
        let english = start_new(&data, &parent, &request, "en", true).expect("english");
        assert_eq!(english.project.name, "New project");
        assert_eq!(list(&data).expect("list").len(), 3);
    }

    #[test]
    fn a_temporary_name_is_shown_but_does_not_name_the_folder() {
        let data = temp();
        let parent = temp();
        let mut request = start(StartPath::PartialIdea, NameStatus::Temporary);
        request.name = "باغ: نسخهٔ اول؟".into();
        let opened = start_new(&data, &parent, &request, "fa", true).expect("start");
        assert_eq!(opened.project.name, "باغ: نسخهٔ اول؟");
        assert_eq!(opened.view.name, "باغ: نسخهٔ اول؟");
        assert!(parent.join("پروژه جدید").is_dir());
        // The registry and the profile survive a restart under the shown name.
        let reopened = open_saved(&data, &opened.project.id).expect("reopen");
        assert_eq!(reopened.project.name, "باغ: نسخهٔ اول؟");
        assert_eq!(reopened.view.name, "باغ: نسخهٔ اول؟");
        assert_eq!(
            PathBuf::from(&reopened.path),
            parent.join("پروژه جدید").canonicalize().expect("canonical")
        );
    }

    #[test]
    fn a_definite_name_names_the_folder_and_refuses_an_existing_one() {
        let data = temp();
        let parent = temp();
        let mut request = start(StartPath::DefinedIdea, NameStatus::Definite);
        request.name = "Delta".into();
        let opened = start_new(&data, &parent, &request, "en", false).expect("start");
        assert!(parent.join("Delta").is_dir());
        assert_eq!(opened.project.name, "Delta");
        // Created projects always save their path (ADR-0035).
        assert!(opened.project.path_saved);
        assert!(opened.project.path.is_some());
        assert_eq!(
            start_new(&data, &parent, &request, "en", false).map(|_| ()),
            Err(ProjectError::FolderExists)
        );
        request.name = "a/b".into();
        assert_eq!(
            start_new(&data, &parent, &request, "en", false).map(|_| ()),
            Err(ProjectError::InvalidName)
        );
        assert_eq!(list(&data).expect("list").len(), 1);
    }

    #[test]
    fn renaming_keeps_the_folder_path_and_files() {
        let data = temp();
        let parent = temp();
        let opened = start_new(
            &data,
            &parent,
            &start(StartPath::NoIdea, NameStatus::None),
            "fa",
            true,
        )
        .expect("start");
        let folder = PathBuf::from(&opened.path);
        let renamed = rename(&data, &opened.project.id, "  نهال  ").expect("rename");
        assert_eq!(renamed.name, "نهال");
        assert!(folder.is_dir());
        let reopened = open_saved(&data, &opened.project.id).expect("reopen");
        assert_eq!(reopened.project.name, "نهال");
        assert_eq!(reopened.view.name, "نهال");
        assert_eq!(PathBuf::from(&reopened.path), folder);
        assert_eq!(
            rename(&data, &opened.project.id, " \n ").map(|_| ()),
            Err(ProjectError::InvalidName)
        );
        // An existing project keeps every file; only the registry changes.
        let root = project("Alpha");
        let before = snapshot(&root);
        let added = add_existing(&data, &root, true).expect("add");
        assert_eq!(
            rename(&data, &added.project.id, "آلفا")
                .expect("rename")
                .name,
            "آلفا"
        );
        assert_eq!(
            open_saved(&data, &added.project.id)
                .expect("reopen")
                .project
                .name,
            "آلفا"
        );
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn start_answers_can_be_completed_later() {
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, false).expect("add");
        assert_eq!(added.project.start, None);
        let answers = ProjectStart {
            path: StartPath::Existing,
            name_status: NameStatus::Definite,
            documents: Some(DocumentsStatus::PartlyBuilt),
        };
        assert_eq!(
            update_start(&data, &added.project.id, answers)
                .expect("update")
                .start,
            Some(answers)
        );
        assert_eq!(list(&data).expect("list")[0].start, Some(answers));
    }

    #[test]
    fn a_registry_from_before_the_start_screen_still_loads() {
        let data = temp();
        fs::write(
            registry_path(&data),
            r#"{"version":1,"projects":[{"id":"x","name":"Old","workspace_hash":"h","origin":"existing","added_at":1,"last_opened_at":2}]}"#,
        )
        .expect("write");
        let listed = list(&data).expect("list");
        assert_eq!(listed[0].name, "Old");
        assert_eq!(listed[0].start, None);
    }

    #[test]
    fn the_existing_path_is_not_a_new_project() {
        let data = temp();
        let parent = temp();
        assert_eq!(
            start_new(
                &data,
                &parent,
                &start(StartPath::Existing, NameStatus::None),
                "fa",
                true
            )
            .map(|_| ()),
            Err(ProjectError::InvalidName)
        );
        assert_eq!(fs::read_dir(&parent).expect("dir").count(), 0);
    }

    fn assert_only_ideation(folder: &Path) {
        let mut found: Vec<String> = Vec::new();
        fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
            for entry in fs::read_dir(dir).expect("read") {
                let path = entry.expect("entry").path();
                assert!(path.is_dir(), "only folders: {}", path.display());
                out.push(
                    path.strip_prefix(base)
                        .expect("rel")
                        .to_string_lossy()
                        .to_string(),
                );
                walk(base, &path, out);
            }
        }
        walk(folder, folder, &mut found);
        found.sort();
        let mut expected = coresmart_core::ideation::relative_paths();
        expected.sort();
        assert_eq!(found, expected);
    }

    #[test]
    fn adding_an_existing_project_does_not_create_the_ideation_space() {
        let data = temp();
        let root = project("Alpha");
        add_existing(&data, &root, true).expect("add");
        assert!(!root.join(coresmart_core::ideation::ROOT).exists());
        let status = ideation_status(&root).expect("status");
        assert_eq!(status.missing.len(), 6);
        assert!(status.present.is_empty());
    }

    #[test]
    fn the_ideation_space_is_added_to_an_existing_project_on_request_only() {
        let data = temp();
        let root = project("Alpha");
        let ideas = root.join(coresmart_core::ideation::ROOT);
        fs::create_dir(&ideas).expect("partial root");
        fs::write(ideas.join("old.md"), "keep").expect("old");
        let before = snapshot(&root);
        add_existing(&data, &root, false).expect("add");
        assert_eq!(snapshot(&root), before, "opening writes nothing");
        let view = ensure_ideation(&root).expect("ensure");
        assert_eq!(view.created.len(), 5);
        assert!(view.missing.is_empty() && view.blocked.is_empty());
        assert_eq!(
            fs::read_to_string(ideas.join("old.md")).expect("old"),
            "keep"
        );
        // Everything that existed before is byte-identical.
        let after = snapshot(&root);
        for item in &before {
            assert!(after.contains(item), "kept: {}", item.0);
        }
        // Running it again changes nothing.
        let again = ensure_ideation(&root).expect("again");
        assert!(again.created.is_empty());
        assert_eq!(snapshot(&root), after);
    }

    #[test]
    fn creating_over_an_existing_folder_adds_no_ideation_space_to_it() {
        let data = temp();
        let parent = temp();
        fs::create_dir(parent.join("Gamma")).expect("existing");
        assert_eq!(
            create_new(&data, &parent, "Gamma", "fa", true).map(|_| ()),
            Err(ProjectError::FolderExists)
        );
        assert_eq!(fs::read_dir(parent.join("Gamma")).expect("read").count(), 0);
    }
}
