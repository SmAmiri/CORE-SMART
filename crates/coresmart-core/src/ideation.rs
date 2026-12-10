//! The ideation space of a project (ADR-0031): one plain folder tree at the
//! project root where the user keeps ideas freely, at any stage of the
//! project. CORE-SMART only creates the empty folders; it never reads,
//! classifies, moves or deletes anything inside them.
//!
//! Creating the tree only adds folders that are missing. Every existing file
//! or folder is left exactly as it is, so running it again is harmless.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;

/// Root folder name, exactly as specified (with the zero-width non-joiner).
pub const ROOT: &str = "ایده‌پردازی";

/// Sub-folders in their specified order.
pub const FOLDERS: [&str; 5] = [
    "ایده‌های خام",
    "الهامات و منابع",
    "توسعه و بررسی ایده‌ها",
    "ایده‌های منتخب",
    "گفت‌وگوها",
];

/// Every folder of the tree, root first, as paths relative to the project.
pub fn relative_paths() -> Vec<String> {
    let mut out = vec![ROOT.to_string()];
    out.extend(FOLDERS.iter().map(|name| format!("{ROOT}/{name}")));
    out
}

/// What one run found and did, by relative path.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct IdeationReport {
    /// Folders this run created.
    pub created: Vec<String>,
    /// Folders that were already there and were kept untouched.
    pub kept: Vec<String>,
    /// Names taken by something that is not a plain folder (a file or a
    /// link). They are left untouched and nothing is created beneath them.
    pub blocked: Vec<String>,
}

impl IdeationReport {
    /// True when every folder of the tree exists as a plain folder.
    pub fn complete(&self) -> bool {
        self.blocked.is_empty()
    }
}

/// Plain-folder state of one path without following links.
enum State {
    Missing,
    Folder,
    Other,
}

fn state(path: &Path) -> std::io::Result<State> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_dir() => Ok(State::Folder),
        Ok(_) => Ok(State::Other),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(State::Missing),
        Err(error) => Err(error),
    }
}

/// Which folders of the tree are present, missing or blocked; writes nothing.
pub fn inspect(root: &Path) -> std::io::Result<IdeationStatus> {
    let mut status = IdeationStatus::default();
    let base = root.join(ROOT);
    let base_state = state(&base)?;
    for relative in relative_paths() {
        let path = root.join(&relative);
        let current = if relative == ROOT {
            state(&path)?
        } else {
            match base_state {
                State::Folder => state(&path)?,
                State::Missing => State::Missing,
                State::Other => State::Other,
            }
        };
        match current {
            State::Missing => status.missing.push(relative),
            State::Folder => status.present.push(relative),
            State::Other => status.blocked.push(relative),
        }
    }
    Ok(status)
}

/// Read-only view of the tree for the interface.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct IdeationStatus {
    pub present: Vec<String>,
    pub missing: Vec<String>,
    pub blocked: Vec<String>,
}

impl IdeationStatus {
    pub fn complete(&self) -> bool {
        self.missing.is_empty() && self.blocked.is_empty()
    }
}

/// Create the missing folders of the tree under `root`, keeping everything
/// that exists. Uses a non-recursive create for each folder, so a folder that
/// appears meanwhile is kept rather than replaced. `root` itself must be an
/// existing folder.
pub fn ensure(root: &Path) -> std::io::Result<IdeationReport> {
    if !matches!(state(root)?, State::Folder) {
        return Err(std::io::Error::new(
            ErrorKind::NotFound,
            "project root is not a folder",
        ));
    }
    let mut report = IdeationReport::default();
    let base = root.join(ROOT);
    match create_one(&base)? {
        Outcome::Created => report.created.push(ROOT.to_string()),
        Outcome::Kept => report.kept.push(ROOT.to_string()),
        Outcome::Blocked => {
            // Never write beneath something that is not our folder.
            report.blocked.push(ROOT.to_string());
            for name in FOLDERS {
                report.blocked.push(format!("{ROOT}/{name}"));
            }
            return Ok(report);
        }
    }
    for name in FOLDERS {
        let relative = format!("{ROOT}/{name}");
        match create_one(&base.join(name))? {
            Outcome::Created => report.created.push(relative),
            Outcome::Kept => report.kept.push(relative),
            Outcome::Blocked => report.blocked.push(relative),
        }
    }
    Ok(report)
}

enum Outcome {
    Created,
    Kept,
    Blocked,
}

fn create_one(path: &Path) -> std::io::Result<Outcome> {
    match state(path)? {
        State::Folder => return Ok(Outcome::Kept),
        State::Other => return Ok(Outcome::Blocked),
        State::Missing => {}
    }
    match fs::create_dir(path) {
        Ok(()) => Ok(Outcome::Created),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => match state(path)? {
            State::Folder => Ok(Outcome::Kept),
            _ => Ok(Outcome::Blocked),
        },
        Err(error) => Err(error),
    }
}

/// Remove only the folders a report says this run created, deepest first,
/// and only while they are still empty. Used to roll back a failed project
/// creation; never touches anything the user added.
pub fn undo(root: &Path, report: &IdeationReport) {
    for relative in report.created.iter().rev() {
        let _ = fs::remove_dir(root.join(relative));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> std::path::PathBuf {
        tempfile::tempdir().expect("temp").keep()
    }

    #[test]
    fn names_are_exactly_as_specified_with_zero_width_non_joiners() {
        assert_eq!(ROOT, "ایده\u{200c}پردازی");
        assert_eq!(FOLDERS[0], "ایده\u{200c}های خام");
        assert_eq!(FOLDERS[1], "الهامات و منابع");
        assert_eq!(FOLDERS[2], "توسعه و بررسی ایده\u{200c}ها");
        assert_eq!(FOLDERS[3], "ایده\u{200c}های منتخب");
        assert_eq!(FOLDERS[4], "گفت\u{200c}وگوها");
        for name in std::iter::once(ROOT).chain(FOLDERS) {
            assert_eq!(crate::unicode::nfc(name), name, "stored in NFC: {name}");
        }
    }

    #[test]
    fn creates_the_whole_tree_in_an_empty_folder() {
        let root = temp();
        let report = ensure(&root).expect("ensure");
        assert_eq!(report.created, relative_paths());
        assert!(report.kept.is_empty() && report.complete());
        for relative in relative_paths() {
            let path = root.join(&relative);
            assert!(path.is_dir(), "{relative}");
            if relative != ROOT {
                assert_eq!(fs::read_dir(&path).expect("read").count(), 0);
            }
        }
        let names: Vec<String> = fs::read_dir(root.join(ROOT))
            .expect("read")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        for name in FOLDERS {
            assert!(names.contains(&name.to_string()), "listed back as {name}");
        }
        assert!(inspect(&root).expect("inspect").complete());
    }

    #[test]
    fn running_again_keeps_everything_and_creates_nothing() {
        let root = temp();
        ensure(&root).expect("first");
        let note = root.join(ROOT).join(FOLDERS[0]).join("یادداشت.md");
        fs::write(&note, "ایدهٔ نیمه‌کاره\n").expect("note");
        let again = ensure(&root).expect("again");
        assert!(again.created.is_empty());
        assert_eq!(again.kept, relative_paths());
        assert_eq!(fs::read_to_string(&note).expect("note"), "ایدهٔ نیمه‌کاره\n");
    }

    #[test]
    fn only_missing_folders_are_added_to_a_partial_tree() {
        let root = temp();
        fs::create_dir_all(root.join(ROOT).join(FOLDERS[4])).expect("partial");
        fs::write(root.join(ROOT).join(FOLDERS[4]).join("جلسه.md"), "x").expect("file");
        fs::write(root.join(ROOT).join("extra.txt"), "keep").expect("extra");
        let status = inspect(&root).expect("inspect");
        assert_eq!(status.missing.len(), 4);
        let report = ensure(&root).expect("ensure");
        assert_eq!(report.created.len(), 4);
        assert_eq!(
            report.kept,
            vec![ROOT.to_string(), format!("{ROOT}/{}", FOLDERS[4])]
        );
        assert_eq!(
            fs::read_to_string(root.join(ROOT).join("extra.txt")).expect("extra"),
            "keep"
        );
        assert_eq!(
            fs::read_to_string(root.join(ROOT).join(FOLDERS[4]).join("جلسه.md")).expect("file"),
            "x"
        );
    }

    #[test]
    fn a_file_with_a_folder_name_is_left_alone_and_reported() {
        let root = temp();
        fs::write(root.join(ROOT), "not a folder").expect("file");
        let report = ensure(&root).expect("ensure");
        assert!(report.created.is_empty());
        assert_eq!(report.blocked.len(), 6);
        assert_eq!(
            fs::read_to_string(root.join(ROOT)).expect("file"),
            "not a folder"
        );

        let other = temp();
        fs::create_dir(other.join(ROOT)).expect("root");
        fs::write(other.join(ROOT).join(FOLDERS[1]), "file").expect("file");
        let report = ensure(&other).expect("ensure");
        assert_eq!(report.blocked, vec![format!("{ROOT}/{}", FOLDERS[1])]);
        assert_eq!(report.created.len(), 4);
        assert_eq!(
            fs::read_to_string(other.join(ROOT).join(FOLDERS[1])).expect("file"),
            "file"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_place_of_the_root_is_never_followed() {
        let root = temp();
        let elsewhere = temp();
        std::os::unix::fs::symlink(&elsewhere, root.join(ROOT)).expect("link");
        let report = ensure(&root).expect("ensure");
        assert!(report.created.is_empty());
        assert_eq!(fs::read_dir(&elsewhere).expect("read").count(), 0);
    }

    #[test]
    fn undo_removes_only_what_this_run_created_and_only_while_empty() {
        let root = temp();
        fs::create_dir(root.join(ROOT)).expect("root");
        let report = ensure(&root).expect("ensure");
        fs::write(root.join(ROOT).join(FOLDERS[2]).join("keep.md"), "x").expect("file");
        undo(&root, &report);
        assert!(root.join(ROOT).is_dir(), "pre-existing root kept");
        assert!(root.join(ROOT).join(FOLDERS[2]).join("keep.md").is_file());
        assert!(!root.join(ROOT).join(FOLDERS[0]).exists());
    }

    #[test]
    fn a_missing_root_is_an_error_and_creates_nothing() {
        let parent = temp();
        assert!(ensure(&parent.join("absent")).is_err());
        assert_eq!(fs::read_dir(&parent).expect("read").count(), 0);
    }
}
