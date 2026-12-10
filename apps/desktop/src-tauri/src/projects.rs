//! Project list: remembered folder paths, re-linking a moved project and
//! creating a new project (ADR-0029, accepted 1B and 2A).
//!
//! Everything here lives in application data. A path is stored only after an
//! explicit "remember" action, in its own file beside the recent list, and is
//! removed by "forget" without touching the list entry or the project. Creating
//! a project makes one empty folder and saves its profile in application data;
//! nothing is written inside the folder.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::wizard;
use crate::workspace::{self, path_hash, read_recent, record_recent, RecentWorkspace};

const PATHS_FILE: &str = "project-paths.json";

/// A stable failure code the shell maps to a sentence, plus a detail for logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectError {
    pub code: &'static str,
    pub detail: String,
}

impl ProjectError {
    fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for ProjectError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.code)
    }
}

pub type Result<T> = std::result::Result<T, ProjectError>;

/// Where a listed project is, as far as application data knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum ListedLocation {
    /// The remembered folder exists and is still this project.
    Ready { path: String },
    /// No path is remembered: the folder has to be picked again.
    NotRemembered,
    /// A path is remembered but the folder is gone or is no longer this project.
    Missing,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct StoredPaths {
    #[serde(default)]
    paths: BTreeMap<String, String>,
}

fn paths_file(data_dir: &Path) -> PathBuf {
    data_dir.join(PATHS_FILE)
}

fn read_paths(data_dir: &Path) -> BTreeMap<String, String> {
    fs::read_to_string(paths_file(data_dir))
        .ok()
        .and_then(|raw| serde_json::from_str::<StoredPaths>(&raw).ok())
        .map(|stored| stored.paths)
        .unwrap_or_default()
}

fn write_paths(data_dir: &Path, paths: BTreeMap<String, String>) -> Result<()> {
    fs::create_dir_all(data_dir)
        .map_err(|error| ProjectError::new("data-io", error.to_string()))?;
    let raw = serde_json::to_string_pretty(&StoredPaths { paths }).expect("serialise paths");
    fs::write(paths_file(data_dir), raw)
        .map_err(|error| ProjectError::new("data-io", error.to_string()))
}

fn hash_of(root: &Path) -> Result<String> {
    path_hash(root).map_err(|error| ProjectError::new("folder-missing", error.to_string()))
}

/// The recent list with each entry's remembered flag filled in.
pub fn list(data_dir: &Path) -> Vec<RecentWorkspace> {
    let paths = read_paths(data_dir);
    read_recent(data_dir)
        .into_iter()
        .map(|mut entry| {
            entry.remembered = paths.contains_key(&entry.hash);
            entry
        })
        .collect()
}

/// Remember the folder of a listed project (explicit user action only).
pub fn remember(data_dir: &Path, root: &Path) -> Result<()> {
    let canonical = root
        .canonicalize()
        .map_err(|error| ProjectError::new("folder-missing", error.to_string()))?;
    let hash = hash_of(&canonical)?;
    if !read_recent(data_dir).iter().any(|entry| entry.hash == hash) {
        return Err(ProjectError::new(
            "not-listed",
            "project is not in the list",
        ));
    }
    let mut paths = read_paths(data_dir);
    paths.insert(hash, canonical.to_string_lossy().into_owned());
    write_paths(data_dir, paths)
}

/// Forget a remembered path. The list entry, the profile and the project stay.
pub fn forget(data_dir: &Path, hash: &str) -> Result<()> {
    let mut paths = read_paths(data_dir);
    if paths.remove(hash).is_some() {
        write_paths(data_dir, paths)?;
    }
    Ok(())
}

/// Drop remembered paths whose project left the bounded recent list.
pub fn prune(data_dir: &Path) -> Result<()> {
    let listed: Vec<String> = read_recent(data_dir)
        .into_iter()
        .map(|entry| entry.hash)
        .collect();
    let mut paths = read_paths(data_dir);
    let before = paths.len();
    paths.retain(|hash, _| listed.contains(hash));
    if paths.len() != before {
        write_paths(data_dir, paths)?;
    }
    Ok(())
}

/// Where a listed project is now. Reads only.
pub fn locate(data_dir: &Path, hash: &str) -> ListedLocation {
    let Some(stored) = read_paths(data_dir).get(hash).cloned() else {
        return ListedLocation::NotRemembered;
    };
    let path = PathBuf::from(&stored);
    match path_hash(&path) {
        Ok(found) if found == hash && path.is_dir() => ListedLocation::Ready { path: stored },
        _ => ListedLocation::Missing,
    }
}

/// Re-link a listed project whose remembered folder is gone to the folder the
/// person picked: its saved profile and list entry move to the new identity.
/// Refused while the old folder still exists, or when the picked folder is
/// already a listed project or has a profile of its own.
pub fn relink(data_dir: &Path, old_hash: &str, new_root: &Path) -> Result<String> {
    if locate(data_dir, old_hash) != ListedLocation::Missing {
        return Err(ProjectError::new(
            "not-missing",
            "the listed folder is not missing",
        ));
    }
    let canonical = new_root
        .canonicalize()
        .map_err(|error| ProjectError::new("folder-missing", error.to_string()))?;
    let new_hash = hash_of(&canonical)?;
    let mut recent = read_recent(data_dir);
    if recent.iter().any(|entry| entry.hash == new_hash) {
        return Err(ProjectError::new(
            "already-listed",
            "picked folder is already listed",
        ));
    }
    let Some(position) = recent.iter().position(|entry| entry.hash == old_hash) else {
        return Err(ProjectError::new(
            "not-listed",
            "project is not in the list",
        ));
    };
    let profiles = data_dir.join(coresmart_core::profile::PROFILES_DIR);
    let old_profile = profiles.join(format!("{old_hash}.toml"));
    let new_profile = profiles.join(format!("{new_hash}.toml"));
    if new_profile.exists() {
        return Err(ProjectError::new(
            "already-listed",
            "picked folder has its own profile",
        ));
    }
    if old_profile.exists() {
        fs::rename(&old_profile, &new_profile)
            .map_err(|error| ProjectError::new("data-io", error.to_string()))?;
    }
    let name = recent[position].name.clone();
    recent.remove(position);
    write_recent_list(data_dir, recent)?;
    record_recent(data_dir, &canonical, &name)
        .map_err(|error| ProjectError::new("data-io", error.to_string()))?;
    let mut paths = read_paths(data_dir);
    paths.remove(old_hash);
    paths.insert(new_hash.clone(), canonical.to_string_lossy().into_owned());
    write_paths(data_dir, paths)?;
    Ok(new_hash)
}

fn write_recent_list(data_dir: &Path, recent: Vec<RecentWorkspace>) -> Result<()> {
    let raw = serde_json::to_string_pretty(&recent).expect("serialise recent workspaces");
    fs::write(workspace::recent_path(data_dir), raw)
        .map_err(|error| ProjectError::new("data-io", error.to_string()))
}

fn valid_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let bad = name.is_empty()
        || name == "."
        || name == ".."
        || name
            .chars()
            .any(|character| matches!(character, '/' | '\\' | '\0'));
    if bad {
        Err(ProjectError::new(
            "bad-name",
            "project name is not a single folder name",
        ))
    } else {
        Ok(name)
    }
}

/// Create a new project: one empty folder under `parent` and its profile in
/// application data. Nothing is written inside the folder. An existing folder
/// is never reused or overwritten; on any later failure the empty folder and
/// the profile are removed, so the project is not listed as ready.
pub fn create(
    data_dir: &Path,
    parent: &Path,
    name: &str,
    lang: &str,
    remember_path: bool,
) -> Result<PathBuf> {
    let name = valid_name(name)?;
    if !parent.is_dir() {
        return Err(ProjectError::new(
            "parent-missing",
            "location is not a folder",
        ));
    }
    let target = parent.join(name);
    if target.exists() || target.symlink_metadata().is_ok() {
        return Err(ProjectError::new(
            "exists",
            "a file or folder with this name exists",
        ));
    }
    fs::create_dir(&target).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            ProjectError::new("exists", error.to_string())
        } else {
            ProjectError::new("create-failed", error.to_string())
        }
    })?;
    let undo = |target: &Path| {
        if let Ok(profile) = coresmart_core::profile::profile_path(data_dir, target) {
            let _ = fs::remove_file(profile);
        }
        // remove_dir only removes an empty folder: never anything else.
        let _ = fs::remove_dir(target);
    };
    let packs: Vec<String> = wizard::list(data_dir)
        .into_iter()
        .filter(|pack| pack.source == "builtin")
        .map(|pack| pack.id)
        .collect();
    let saved = wizard::build(name, lang, &packs, &[])
        .and_then(|draft| wizard::save(&target, data_dir, &draft.text));
    if let Err(error) = saved {
        undo(&target);
        return Err(ProjectError::new("profile-failed", error.to_string()));
    }
    if let Err(error) = record_recent(data_dir, &target, name) {
        undo(&target);
        return Err(ProjectError::new("profile-failed", error.to_string()));
    }
    let canonical = target.canonicalize().unwrap_or(target);
    if remember_path {
        remember(data_dir, &canonical)?;
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::{create, forget, list, locate, relink, remember, ListedLocation};
    use crate::workspace::{path_hash, read_recent, record_recent};

    fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
        let mut out = Vec::new();
        for entry in walk(root) {
            out.push((
                entry.display().to_string(),
                fs::read(&entry).unwrap_or_default(),
            ));
        }
        out.sort();
        out
    }

    fn walk(root: &Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        if let Ok(entries) = fs::read_dir(root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    out.push(path.clone());
                    out.extend(walk(&path));
                } else {
                    out.push(path);
                }
            }
        }
        out
    }

    fn project(base: &Path, name: &str) -> std::path::PathBuf {
        let root = base.join(name);
        fs::create_dir_all(root.join("control")).expect("project");
        fs::write(
            root.join("control/plan.md"),
            "# Plan\n\nCurrent plan: synthetic\n",
        )
        .expect("file");
        root
    }

    #[test]
    fn a_remembered_project_opens_without_picking_and_survives_a_restart() {
        let data = tempfile::tempdir().expect("data").keep();
        let base = tempfile::tempdir().expect("base").keep();
        let root = project(&base, "first");
        let before = snapshot(&root);
        record_recent(&data, &root, "First").expect("record");
        let hash = path_hash(&root).expect("hash");
        assert_eq!(locate(&data, &hash), ListedLocation::NotRemembered);

        remember(&data, &root).expect("remember");
        // A restart reads the same files again: nothing is held in memory.
        let listed = list(&data);
        assert!(listed[0].remembered);
        assert_eq!(
            locate(&data, &hash),
            ListedLocation::Ready {
                path: root
                    .canonicalize()
                    .expect("canonical")
                    .to_string_lossy()
                    .into_owned()
            }
        );
        // The recent list itself still holds no path (ADR-0016 for the list).
        let recent_raw = fs::read_to_string(data.join("recent-workspaces.json")).expect("recent");
        assert!(!recent_raw.contains(root.to_string_lossy().as_ref()));
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn forgetting_clears_only_the_path() {
        let data = tempfile::tempdir().expect("data").keep();
        let base = tempfile::tempdir().expect("base").keep();
        let root = project(&base, "first");
        let before = snapshot(&root);
        record_recent(&data, &root, "First").expect("record");
        remember(&data, &root).expect("remember");
        let hash = path_hash(&root).expect("hash");

        forget(&data, &hash).expect("forget");
        assert_eq!(locate(&data, &hash), ListedLocation::NotRemembered);
        let listed = list(&data);
        assert_eq!(listed.len(), 1);
        assert!(!listed[0].remembered);
        assert_eq!(snapshot(&root), before);
        let raw = fs::read_to_string(data.join("project-paths.json")).expect("paths");
        assert!(!raw.contains(root.to_string_lossy().as_ref()));
    }

    #[test]
    fn only_listed_projects_can_be_remembered() {
        let data = tempfile::tempdir().expect("data").keep();
        let base = tempfile::tempdir().expect("base").keep();
        let root = project(&base, "unlisted");
        assert_eq!(
            remember(&data, &root).expect_err("refused").code,
            "not-listed"
        );
    }

    #[test]
    fn a_moved_project_is_reported_and_can_be_relinked() {
        let data = tempfile::tempdir().expect("data").keep();
        let base = tempfile::tempdir().expect("base").keep();
        let root = project(&base, "first");
        record_recent(&data, &root, "First").expect("record");
        let old = path_hash(&root).expect("hash");
        crate::wizard::save(&root, &data, "schema = \"coresmart/workspace@1\"\n[project]\nname = \"First\"\nlang = \"fa\"\nroot = \".\"\n").expect("profile");
        remember(&data, &root).expect("remember");

        let moved = base.join("moved");
        fs::rename(&root, &moved).expect("move");
        assert_eq!(locate(&data, &old), ListedLocation::Missing);
        let before = snapshot(&moved);

        let new = relink(&data, &old, &moved).expect("relink");
        assert_eq!(
            locate(&data, &new),
            ListedLocation::Ready {
                path: moved
                    .canonicalize()
                    .expect("canonical")
                    .to_string_lossy()
                    .into_owned()
            }
        );
        assert_eq!(locate(&data, &old), ListedLocation::NotRemembered);
        let recent = read_recent(&data);
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].name, "First");
        assert!(crate::wizard::load_saved(&moved, &data).is_some());
        assert_eq!(snapshot(&moved), before);
    }

    #[test]
    fn relinking_is_refused_while_the_folder_exists_or_onto_a_listed_project() {
        let data = tempfile::tempdir().expect("data").keep();
        let base = tempfile::tempdir().expect("base").keep();
        let first = project(&base, "first");
        let second = project(&base, "second");
        record_recent(&data, &first, "First").expect("record");
        record_recent(&data, &second, "Second").expect("record");
        remember(&data, &first).expect("remember");
        let hash = path_hash(&first).expect("hash");
        assert_eq!(
            relink(&data, &hash, &second).expect_err("present").code,
            "not-missing"
        );
        fs::remove_dir_all(&first).expect("delete");
        assert_eq!(
            relink(&data, &hash, &second).expect_err("listed").code,
            "already-listed"
        );
    }

    #[test]
    fn creating_a_project_makes_one_empty_folder_and_a_profile_only() {
        let data = tempfile::tempdir().expect("data").keep();
        let parent = tempfile::tempdir().expect("parent").keep();
        let root = create(&data, &parent, "پروژه تازه", "fa", true).expect("create");
        assert!(root.is_dir());
        assert_eq!(fs::read_dir(&root).expect("dir").count(), 0);
        let manifest = crate::wizard::load_saved(&root, &data).expect("profile");
        assert_eq!(manifest.project.name, "پروژه تازه");
        let listed = list(&data);
        assert_eq!(listed[0].name, "پروژه تازه");
        assert!(listed[0].remembered);
        assert!(matches!(
            locate(&data, &listed[0].hash),
            ListedLocation::Ready { .. }
        ));
        // The new project opens with a dashboard that reports what is not set.
        let view = crate::workspace::open_in(&root, &data).expect("hub");
        assert!(view.has_manifest);
        assert_eq!(fs::read_dir(&root).expect("dir").count(), 0);
    }

    #[test]
    fn creating_without_remembering_lists_the_project_but_stores_no_path() {
        let data = tempfile::tempdir().expect("data").keep();
        let parent = tempfile::tempdir().expect("parent").keep();
        let root = create(&data, &parent, "Second", "en", false).expect("create");
        let listed = list(&data);
        assert!(!listed[0].remembered);
        assert!(
            !data.join("project-paths.json").exists()
                || !fs::read_to_string(data.join("project-paths.json"))
                    .expect("paths")
                    .contains(root.to_string_lossy().as_ref())
        );
    }

    #[test]
    fn an_existing_folder_or_a_bad_name_is_refused_and_nothing_is_overwritten() {
        let data = tempfile::tempdir().expect("data").keep();
        let parent = tempfile::tempdir().expect("parent").keep();
        let existing = project(&parent, "taken");
        let before = snapshot(&existing);
        assert_eq!(
            create(&data, &parent, "taken", "fa", true)
                .expect_err("exists")
                .code,
            "exists"
        );
        assert_eq!(snapshot(&existing), before);
        fs::write(parent.join("file"), "x").expect("file");
        assert_eq!(
            create(&data, &parent, "file", "fa", false)
                .expect_err("file")
                .code,
            "exists"
        );
        for bad in ["", "  ", ".", "..", "a/b", "a\\b"] {
            assert_eq!(
                create(&data, &parent, bad, "fa", false)
                    .expect_err("bad")
                    .code,
                "bad-name"
            );
        }
        assert_eq!(
            create(&data, &parent.join("absent"), "x", "fa", false)
                .expect_err("parent")
                .code,
            "parent-missing"
        );
        assert!(list(&data).is_empty());
        assert!(!data.join("manifests").exists());
    }

    #[test]
    fn a_failed_profile_leaves_no_folder_and_no_listed_project() {
        let data_parent = tempfile::tempdir().expect("data").keep();
        // Application data is a file, so neither the profile nor the list can be written.
        let data = data_parent.join("not-a-dir");
        fs::write(&data, "x").expect("blocker");
        let parent = tempfile::tempdir().expect("parent").keep();
        let error = create(&data, &parent, "fails", "fa", false).expect_err("fails");
        assert_eq!(error.code, "profile-failed");
        assert!(!parent.join("fails").exists());
    }
}
