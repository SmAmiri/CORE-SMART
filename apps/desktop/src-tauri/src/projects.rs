//! Project registry for the desktop shell (ADR-0028).
//!
//! The registry lives in `CORE-SMART Data/projects.json` and is never written
//! into a project. Each entry keeps the workspace hash and a display name; the
//! raw folder path is stored only when the user explicitly chose to remember
//! it, and "forget" clears that path without removing the entry. Creating a
//! new project makes one empty folder and saves its profile in application
//! data; no file is written inside the new folder.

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

/// What the interface sees: never the raw path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub origin: ProjectOrigin,
    pub path_saved: bool,
    #[ts(type = "number")]
    pub last_opened_at: u64,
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
        ProjectSummary {
            id: self.id.clone(),
            name: self.name.clone(),
            origin: self.origin,
            path_saved: self.saved_path.is_some(),
            last_opened_at: self.last_opened_at,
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
    write_registry(data_dir, &registry)?;
    Ok(OpenedProject {
        project: registry.projects[index].summary(),
        path: root.display().to_string(),
        view,
    })
}

/// Point a registered project at a folder the user chose again, for a path
/// that was not saved or a folder that moved. The folder must not already be
/// another registered project, so no two entries share data.
pub fn reconnect(
    data_dir: &Path,
    id: &str,
    root: &Path,
    remember: bool,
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
    }
    let view = open_view(data_dir, &root)?;
    let entry = &mut registry.projects[index];
    entry.workspace_hash = hash;
    entry.name = display_name(&view, &root);
    entry.saved_path = remember.then(|| root.display().to_string());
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

/// Create `parent/name` as one empty folder, save its profile in application
/// data and register it. On any failure nothing is left registered and the
/// folder this call created is removed again.
pub fn create_new(
    data_dir: &Path,
    parent: &Path,
    name: &str,
    lang: &str,
    remember: bool,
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
    let rollback = |profile_saved: bool| {
        if profile_saved {
            let _ = coresmart_core::profile::delete(&target, data_dir);
        }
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
        saved_path: remember.then(|| target.display().to_string()),
        origin: ProjectOrigin::Created,
        added_at: now,
        last_opened_at: now,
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
    fn without_consent_no_path_is_stored_and_the_folder_is_asked_again() {
        let data = temp();
        let root = project("Alpha");
        let added = add_existing(&data, &root, false).expect("add");
        assert!(!added.project.path_saved);
        let raw = fs::read_to_string(registry_path(&data)).expect("registry");
        assert!(!raw.contains(root.to_string_lossy().as_ref()));
        assert_eq!(
            open_saved(&data, &added.project.id),
            Err(ProjectError::PathNotSaved)
        );
        let again = reconnect(&data, &added.project.id, &root, false).expect("reconnect");
        assert_eq!(again.project.id, added.project.id);
        assert_eq!(list(&data).expect("list").len(), 1);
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
        assert_eq!(fs::read_dir(&folder).expect("read").count(), 0);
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
}
