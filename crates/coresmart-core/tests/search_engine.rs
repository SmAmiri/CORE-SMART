use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::search_engine::{LocalSearchIndex, SearchIndex, MAX_INDEX_FILE_BYTES};
use coresmart_core::search_query::parse;

const REVIEW: &str = r#"---
title: Authentication Review
---

# Decision

This page discusses a reviewable proposal in ordinary prose and more text.

## Open questions

- [ ] finish authentication failure investigation
- [x] recorded authentication decision
"#;

const CHANGED: &str = r#"# Decision
brandnew token here
"#;

const PERSIAN: &str = r#"# تصمیم

یک تصمیم مهم درباره احراز هویت و reviewable proposal ثبت شد.
"#;

const ARCHIVE: &str = "deprecated flow is kept here for history";

fn fixture() -> (PathBuf, PathBuf) {
    let root = tempfile::tempdir().expect("temp dir").keep();
    let data = tempfile::tempdir().expect("data dir").keep();
    fs::create_dir_all(root.join("docs")).expect("docs dir");
    fs::create_dir_all(root.join("archive")).expect("archive dir");
    fs::create_dir_all(root.join("node_modules/pkg")).expect("module dir");
    fs::create_dir_all(root.join(".git")).expect("git dir");
    fs::write(root.join("docs/review-file.md"), REVIEW).expect("review");
    fs::write(root.join("notes.md"), PERSIAN).expect("notes");
    fs::write(root.join("archive/old.md"), ARCHIVE).expect("archive");
    fs::write(
        root.join("node_modules/pkg/readme.md"),
        "secret token never-indexed",
    )
    .expect("module");
    fs::write(root.join(".git/config"), "secret token never-indexed").expect("git config");
    (root, data)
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
fn initial_index_ranks_title_above_body_and_keeps_exact_locations() {
    let (root, data) = fixture();
    let before = snapshot(&root);
    let index = LocalSearchIndex::new(&root, &data);

    let summary = index.rebuild().expect("rebuild");
    assert_eq!(summary.indexed, 3);
    assert!(summary.scanned >= 3);
    assert!(summary.skipped >= 2);

    let hits = index
        .search(&parse("authentication").expect("query"), 20)
        .expect("search");
    assert!(!hits.is_empty());
    assert!(hits
        .iter()
        .all(|hit| !hit.location.relative_path.starts_with('/')));
    assert!(hits.iter().all(|hit| hit.location.line >= 1));
    assert_eq!(
        hits.first().expect("top hit").location.relative_path,
        "docs/review-file.md"
    );
    assert_eq!(snapshot(&root), before);
}

#[test]
fn structural_filters_and_negation_are_enforced() {
    let (root, data) = fixture();
    let index = LocalSearchIndex::new(&root, &data);
    index.rebuild().expect("rebuild");

    let path_hits = index
        .search(&parse("path:docs authentication").expect("query"), 20)
        .expect("search");
    assert!(path_hits
        .iter()
        .all(|hit| hit.location.relative_path.starts_with("docs/")));

    let section_hits = index
        .search(
            &parse("section:decision authentication").expect("query"),
            20,
        )
        .expect("search");
    assert!(section_hits.iter().all(|hit| hit
        .location
        .section
        .to_lowercase()
        .contains("decision")));

    let open = index
        .search(&parse("task:open authentication").expect("query"), 20)
        .expect("search");
    assert!(open.iter().all(|hit| hit.kind == "task" && hit.task_open));
    let done = index
        .search(&parse("task:done authentication").expect("query"), 20)
        .expect("search");
    assert!(done.iter().all(|hit| hit.kind == "task" && !hit.task_open));
    let any = index
        .search(&parse("task:any authentication").expect("query"), 20)
        .expect("search");
    assert_eq!(any.len(), 2);

    let negated = index
        .search(&parse("-path:archive token").expect("query"), 20)
        .expect("search");
    assert!(negated
        .iter()
        .all(|hit| !hit.location.relative_path.starts_with("archive/")));

    let or_hits = index
        .search(&parse("authentication OR تصمیم").expect("query"), 20)
        .expect("search");
    assert!(!or_hits.is_empty());
}

#[test]
fn persian_query_and_mixed_text_return_hits() {
    let (root, data) = fixture();
    let index = LocalSearchIndex::new(&root, &data);
    index.rebuild().expect("rebuild");
    let hits = index
        .search(&parse("تصمیم").expect("query"), 20)
        .expect("search");
    assert!(!hits.is_empty());
    let mixed = index
        .search(&parse("reviewable تصمیم").expect("query"), 20)
        .expect("search");
    assert!(!mixed.is_empty());
}

#[test]
fn incremental_update_and_deletion_keep_index_in_sync() {
    let (root, data) = fixture();
    let index = LocalSearchIndex::new(&root, &data);
    index.rebuild().expect("rebuild");

    fs::write(root.join("docs/review-file.md"), CHANGED).expect("change");
    fs::remove_file(root.join("archive/old.md")).expect("remove");
    let summary = index.update().expect("update");
    assert_eq!(summary.indexed, 1);
    assert_eq!(summary.removed, 1);

    assert!(!index
        .search(&parse("brandnew").expect("query"), 20)
        .expect("search")
        .is_empty());
    assert!(index
        .search(&parse("deprecated").expect("query"), 20)
        .expect("search")
        .is_empty());
}

#[test]
fn a_corrupt_index_is_rebuilt_without_touching_the_workspace() {
    let (root, data) = fixture();
    let index = LocalSearchIndex::new(&root, &data);
    index.rebuild().expect("rebuild");
    let path = index.index_path();
    fs::write(&path, b"not a database").expect("corrupt");
    let before = snapshot(&root);

    let summary = index.rebuild().expect("rebuild after corruption");
    assert_eq!(summary.indexed, 3);
    assert!(!index
        .search(&parse("authentication").expect("query"), 20)
        .expect("search")
        .is_empty());
    assert_eq!(snapshot(&root), before);
}

#[test]
fn oversized_binary_and_gitignored_paths_are_skipped_with_diagnostics() {
    let (root, data) = fixture();
    fs::write(root.join("huge.md"), vec![b'a'; MAX_INDEX_FILE_BYTES + 1]).expect("huge");
    fs::write(root.join("binary.md"), [0xffu8, 0xfe, 0xfd]).expect("binary");
    fs::write(root.join(".gitignore"), "ignored.md").expect("gitignore");
    fs::write(root.join("ignored.md"), "ignoretoken here").expect("ignored");

    let index = LocalSearchIndex::new(&root, &data);
    let summary = index.rebuild().expect("rebuild");
    assert!(summary.skipped >= 3);
    assert!(!summary.diagnostics.is_empty());
    assert!(index
        .search(&parse("ignoretoken").expect("query"), 20)
        .expect("search")
        .is_empty());
    assert!(index
        .search(&parse("secrettoken").expect("query"), 20)
        .expect("search")
        .is_empty());
}

#[cfg(unix)]
#[test]
fn symlinks_never_leave_the_project_root() {
    let (root, data) = fixture();
    let outside = tempfile::tempdir().expect("outside dir").keep();
    fs::write(outside.join("outside.md"), "outsid secret token").expect("outside");
    std::os::unix::fs::symlink(outside.join("outside.md"), root.join("link.md")).expect("symlink");

    let index = LocalSearchIndex::new(&root, &data);
    index.rebuild().expect("rebuild");
    assert!(index
        .search(&parse("outsid").expect("query"), 20)
        .expect("search")
        .is_empty());
}

#[test]
fn status_reports_state_and_counts_and_fuzzy_hits_rank_below_exact() {
    let (root, data) = fixture();
    let index = LocalSearchIndex::new(&root, &data);
    index.rebuild().expect("rebuild");
    let status = index.status().expect("status");
    assert_eq!(status.state, "ready");
    assert_eq!(status.indexed, 3);

    let exact = index
        .search(&parse("reviewable").expect("query"), 20)
        .expect("exact");
    assert!(!exact.is_empty());
    assert!(exact.iter().all(|hit| !hit.fuzzy));
    let fuzzy = index
        .search(&parse("reviewabel").expect("query"), 20)
        .expect("fuzzy");
    assert!(fuzzy.iter().any(|hit| hit.fuzzy));
    let top_exact_score = exact.first().expect("exact").score;
    let fuzzy_score = fuzzy.iter().find(|hit| hit.fuzzy).expect("fuzzy hit").score;
    assert!(fuzzy_score < top_exact_score);
}

#[test]
fn empty_query_returns_no_hits_and_never_lists_the_whole_project() {
    let (root, data) = fixture();
    let index = LocalSearchIndex::new(&root, &data);
    index.rebuild().expect("rebuild");
    assert!(index
        .search(&parse("  ").expect("query"), 20)
        .expect("search")
        .is_empty());
}
