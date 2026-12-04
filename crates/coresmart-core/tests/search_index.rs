use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::search_index::{
    index_path, rebuild, search, status, IndexState, CODE_INDEX_STALE, CODE_MISSING_INDEX,
};
use coresmart_core::Manifest;

const MANIFEST: &str = r#"schema = "coresmart/workspace@1"

[project]
name = "Synthetic"
lang = "en"

[bindings.notes]
kind = "file"
file = "notes.md"

[bindings.docs]
kind = "folder"
path = "docs"
glob = "**/*.md"
"#;

const NOTES: &str = r#"# Notes
alpha omega
"#;

const BOUND: &str = r#"# Bound
beta omega
"#;

const OUTSIDE: &str = "gammaomega unbound";

fn fixture() -> (PathBuf, PathBuf, PathBuf) {
    let root = tempfile::tempdir().expect("temp dir").keep();
    let data = tempfile::tempdir().expect("data dir").keep();
    fs::write(root.join("coresmart.toml"), MANIFEST).expect("manifest");
    fs::write(root.join("notes.md"), NOTES).expect("notes");
    fs::create_dir_all(root.join("docs")).expect("docs folder");
    fs::write(root.join("docs/bound.md"), BOUND).expect("bound file");
    fs::write(root.join("outside.md"), OUTSIDE).expect("unbound file");
    let path = index_path(&data, &root);
    (root, data, path)
}

fn manifest(root: &Path) -> Manifest {
    Manifest::try_load(root)
        .expect("load manifest")
        .expect("manifest exists")
}

fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("entry").path();
            let name = path
                .strip_prefix(base)
                .expect("relative")
                .to_string_lossy()
                .into_owned();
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
fn rebuild_indexes_only_bound_files_and_leaves_workspace_unchanged() {
    let (root, data, path) = fixture();
    let before = snapshot(&root);

    let summary = rebuild(&root, &manifest(&root), &data).expect("rebuild");
    assert_eq!(summary.files, 2);
    assert!(summary.lines >= 4);
    assert!(path.is_file());

    let hits = search(&root, &data, "omega", 20).expect("search");
    let paths: Vec<&str> = hits.iter().map(|hit| hit.relative.as_str()).collect();
    assert!(paths.contains(&"notes.md"));
    assert!(paths.contains(&"docs/bound.md"));
    assert!(!paths.contains(&"outside.md"));
    assert!(hits.iter().all(|hit| hit.line > 0));

    assert!(search(&root, &data, "gammaomega", 20)
        .expect("search")
        .is_empty());
    assert_eq!(snapshot(&root), before);
}

#[test]
fn status_reports_missing_index_without_creating_a_file() {
    let (root, data, path) = fixture();

    let status = status(&root, &data).expect("status");
    assert_eq!(status.state, IndexState::Missing);
    assert!(status
        .diagnostics
        .iter()
        .any(|code| code == CODE_MISSING_INDEX));
    assert!(!path.exists());
}

#[test]
fn status_reports_index_stale_after_a_bound_file_changes() {
    let (root, data, _) = fixture();
    rebuild(&root, &manifest(&root), &data).expect("rebuild");
    assert_eq!(
        status(&root, &data).expect("status").state,
        IndexState::Ready
    );

    fs::write(root.join("notes.md"), BOUND).expect("change");

    let status = status(&root, &data).expect("status");
    assert_eq!(status.state, IndexState::Stale);
    assert!(status
        .diagnostics
        .iter()
        .any(|code| code == CODE_INDEX_STALE));
}

#[test]
fn rebuild_is_explicit_and_idempotent() {
    let (root, data, _) = fixture();
    let first = rebuild(&root, &manifest(&root), &data).expect("first rebuild");
    let second = rebuild(&root, &manifest(&root), &data).expect("second rebuild");
    assert_eq!(first.files, second.files);
    let hits = search(&root, &data, "omega", 20).expect("search");
    assert_eq!(hits.len(), 2);
}

#[test]
fn search_treats_query_operators_as_literal_tokens() {
    let (root, data, _) = fixture();
    rebuild(&root, &manifest(&root), &data).expect("rebuild");

    let hits = search(&root, &data, "omega OR gammaomega", 20).expect("search");
    assert!(hits.is_empty());
    assert_eq!(search(&root, &data, "omega", 20).expect("search").len(), 2);
}
