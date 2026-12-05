use std::fs;
use std::path::PathBuf;

use clap::Parser;
use coresmart_cli::{run, search_report, Cli};
use coresmart_core::search_engine::{LocalSearchIndex, SearchIndex};

const DOC: &str = r#"---
title: Authentication Review
---

# Decision

reviewable proposal about authentication failure

- [ ] open authentication task
"#;

fn fixture() -> (PathBuf, PathBuf) {
    let root = tempfile::tempdir().expect("root").keep();
    let data = tempfile::tempdir().expect("data").keep();
    fs::write(root.join("review.md"), DOC).expect("doc");
    (root, data)
}

#[test]
fn search_report_shows_relative_path_line_section_and_snippet() {
    let (root, data) = fixture();
    LocalSearchIndex::new(&root, &data)
        .rebuild()
        .expect("rebuild");
    let report = search_report(&root, &data, "authentication", 10, false).expect("report");
    assert!(report.starts_with("search: hits="));
    assert!(report.contains("review.md"));
    assert!(report.contains("line="));
    assert!(report.contains("section="));
    assert!(!report.contains(root.to_string_lossy().as_ref()));
}

#[test]
fn search_report_has_a_zero_result_state() {
    let (root, data) = fixture();
    LocalSearchIndex::new(&root, &data)
        .rebuild()
        .expect("rebuild");
    let report = search_report(&root, &data, "nonexistenttoken", 10, false).expect("report");
    assert!(report.starts_with("search: hits=0"));
}

#[test]
fn search_report_can_emit_json_in_the_existing_contract() {
    let (root, data) = fixture();
    LocalSearchIndex::new(&root, &data)
        .rebuild()
        .expect("rebuild");
    let report = search_report(&root, &data, "authentication", 10, true).expect("report");
    let value: serde_json::Value = serde_json::from_str(&report).expect("json");
    assert!(value["hits"].is_array());
    assert!(!report.contains(root.to_string_lossy().as_ref()));
}

#[test]
fn cli_exit_codes_distinguish_success_invalid_query_and_bad_project() {
    let (root, data) = fixture();
    LocalSearchIndex::new(&root, &data)
        .rebuild()
        .expect("rebuild");
    let data_arg = data.to_string_lossy().into_owned();
    let root_arg = root.to_string_lossy().into_owned();

    let cli = Cli::try_parse_from([
        "coresmart",
        "--data-dir",
        &data_arg,
        "search",
        "authentication",
        &root_arg,
    ])
    .expect("parse");
    assert_eq!(run(cli), 0);

    let cli = Cli::try_parse_from([
        "coresmart",
        "--data-dir",
        &data_arg,
        "search",
        "widget:foo",
        &root_arg,
    ])
    .expect("parse");
    assert_ne!(run(cli), 0);

    let missing = data.join("missing-project");
    let missing_arg = missing.to_string_lossy().into_owned();
    let cli = Cli::try_parse_from([
        "coresmart",
        "--data-dir",
        &data_arg,
        "search",
        "authentication",
        &missing_arg,
    ])
    .expect("parse");
    assert_ne!(run(cli), 0);
}
#[test]
fn zero_result_report_states_index_status_and_indexed_count() {
    let (root, data) = fixture();
    let missing = search_report(&root, &data, "nonexistenttoken", 10, false).expect("report");
    assert!(missing.starts_with("search: hits=0 state=missing"));
    assert!(missing.contains("indexed=0"));

    LocalSearchIndex::new(&root, &data)
        .rebuild()
        .expect("rebuild");
    let ready = search_report(&root, &data, "nonexistenttoken", 10, false).expect("report");
    assert!(ready.starts_with("search: hits=0 state=ready"));
    assert!(ready.contains("indexed=1"));
}
