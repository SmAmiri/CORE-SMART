//! Kernel tests: folder bindings are read-only, sorted and front matter aware.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::{list_folders, Error, Manifest, MANIFEST_FILE};
use tempfile::tempdir;

const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"

[project]
name = "Atlas"

[bindings.reports]
kind = "folder"
path = "control/reports"
glob = "*.md"

[bindings.other]
kind = "file"
file = "control/other.md"
"#;

fn workspace() -> (tempfile::TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control/reports")).unwrap();
    fs::write(root.join(MANIFEST_FILE), MANIFEST).unwrap();
    (dir, root)
}

fn snapshot(root: &Path) -> BTreeSet<String> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            out.insert(path.strip_prefix(base).unwrap().display().to_string());
            if path.is_dir() {
                walk(base, &path, out);
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn lists_only_matching_files_in_sorted_order() {
    let (_dir, root) = workspace();
    fs::write(root.join("control/reports/b.md"), "b").unwrap();
    fs::write(root.join("control/reports/a.md"), "a").unwrap();
    fs::write(root.join("control/reports/notes.txt"), "n").unwrap();
    fs::write(root.join("control/other.md"), "x").unwrap();

    let manifest = Manifest::load(&root).unwrap();
    let folders = list_folders(&root, &manifest).unwrap();
    let entries = &folders["reports"];
    let files: Vec<&str> = entries.iter().map(|entry| entry.file.as_str()).collect();
    assert_eq!(files, vec!["control/reports/a.md", "control/reports/b.md"]);
}

#[test]
fn peeks_title_and_date_from_front_matter() {
    let (_dir, root) = workspace();
    fs::write(
        root.join("control/reports/a.md"),
        "---\ntitle: Weekly review\ndate: 2026-12-02\n---\n# Body\n",
    )
    .unwrap();

    let manifest = Manifest::load(&root).unwrap();
    let folders = list_folders(&root, &manifest).unwrap();
    let entry = &folders["reports"][0];
    assert_eq!(entry.title.as_deref(), Some("Weekly review"));
    assert_eq!(entry.date.as_deref(), Some("2026-12-02"));
}

#[test]
fn recursive_glob_matches_nested_files() {
    let (_dir, root) = workspace();
    fs::create_dir_all(root.join("control/reports/2026")).unwrap();
    fs::write(root.join("control/reports/2026/dec.md"), "x").unwrap();
    let text = MANIFEST.replace("glob = \"*.md\"", "glob = \"**/*.md\"");
    fs::write(root.join(MANIFEST_FILE), text).unwrap();

    let manifest = Manifest::load(&root).unwrap();
    let folders = list_folders(&root, &manifest).unwrap();
    assert_eq!(folders["reports"].len(), 1);
    assert_eq!(folders["reports"][0].file, "control/reports/2026/dec.md");
}

#[test]
fn missing_folder_is_an_empty_list() {
    let (_dir, root) = workspace();
    fs::write(root.join("control/other.md"), "x").unwrap();

    let manifest = Manifest::load(&root).unwrap();
    let folders = list_folders(&root, &manifest).unwrap();
    assert!(folders["reports"].is_empty());
}

#[test]
fn invalid_glob_is_reported() {
    let (_dir, root) = workspace();
    let text = MANIFEST.replace("glob = \"*.md\"", "glob = \"[\"");
    fs::write(root.join(MANIFEST_FILE), text).unwrap();

    let manifest = Manifest::load(&root).unwrap();
    let err = list_folders(&root, &manifest).unwrap_err();
    assert!(matches!(err, Error::InvalidGlob { .. }));
}

#[test]
fn listing_writes_nothing_into_the_workspace() {
    let (_dir, root) = workspace();
    fs::write(root.join("control/reports/a.md"), "x").unwrap();
    fs::write(root.join("control/other.md"), "x").unwrap();
    let before = snapshot(&root);

    let manifest = Manifest::load(&root).unwrap();
    let _ = list_folders(&root, &manifest).unwrap();

    assert_eq!(snapshot(&root), before);
}
