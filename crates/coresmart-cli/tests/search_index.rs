use std::fs;
use std::path::{Path, PathBuf};

use clap::Parser;
use coresmart_cli::{index_rebuild_report, index_search_report, index_status_report, Cli, Command};

const MANIFEST: &str = r#"schema = "coresmart/workspace@1"

[project]
name = "Synthetic"
lang = "en"

[bindings.notes]
kind = "file"
file = "notes.md"
"#;

const NOTES: &str = r#"# Notes
delta omega
"#;

fn fixture() -> (PathBuf, PathBuf) {
    let root = tempfile::tempdir().expect("temp dir").keep();
    let data = tempfile::tempdir().expect("data dir").keep();
    fs::write(root.join("coresmart.toml"), MANIFEST).expect("manifest");
    fs::write(root.join("notes.md"), NOTES).expect("notes");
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
fn index_reports_are_read_only_and_searchable() {
    let (root, data) = fixture();
    let before = snapshot(&root);

    let status = index_status_report(&root, &data).expect("status before rebuild");
    assert!(status.contains("state=missing"));
    assert!(status.contains("missing-index"));

    let rebuild = index_rebuild_report(&root, &data).expect("rebuild");
    assert!(rebuild.contains("state=ready"));
    assert!(rebuild.contains("files=1"));
    assert!(index_status_report(&root, &data)
        .expect("status")
        .contains("state=ready"));

    let search = index_search_report(&root, &data, "omega", 10).expect("search");
    assert!(search.contains("hits=1"));
    assert!(search.contains("notes.md line=2"));

    assert_eq!(snapshot(&root), before);
}

#[test]
fn cli_parses_index_subcommands() {
    let cli = Cli::try_parse_from(["coresmart", "index", "rebuild", "."]).expect("parse");
    assert!(matches!(cli.command, Command::Index { .. }));
    let cli = Cli::try_parse_from([
        "coresmart",
        "index",
        "search",
        ".",
        "--query",
        "omega",
        "--limit",
        "10",
    ])
    .expect("parse search");
    assert!(matches!(cli.command, Command::Index { .. }));
}
