//! CLI tests: manifest-free folders use saved profiles end to end.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use coresmart_cli::workflow::{apply, propose_status, reject};
use coresmart_core::proposal::{workspace_dir, Origin, Status, Store};
use coresmart_core::{BoardProfileSelection, Error};
use tempfile::tempdir;

const TABLE: &str = "| Task | Status |\n| --- | --- |\n| Alpha | open |\n| Beta | done |\n";

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
    data: PathBuf,
}

fn fixture() -> Fixture {
    let dir = tempdir().unwrap();
    let root = dir.path().join("plain-folder");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("tasks.md"), TABLE).unwrap();
    let data = dir.path().join("CORE-SMART Data");
    Fixture {
        _dir: dir,
        root,
        data,
    }
}

fn selection() -> BoardProfileSelection {
    BoardProfileSelection {
        relative: "tasks.md".to_string(),
        line: 1,
        status_header: "Status".to_string(),
        title_header: "Task".to_string(),
        id_header: None,
    }
}

fn snapshot(root: &Path) -> BTreeSet<String> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let relative = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                out.insert(relative);
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(root, root, &mut out);
    out
}

fn save_profile(f: &Fixture) {
    let manifest = coresmart_core::profile::manifest_from_selection(&f.root, &selection()).unwrap();
    let text = coresmart_core::profile::to_text(&manifest).unwrap();
    coresmart_core::profile::save(&f.root, &f.data, &text).unwrap();
}

#[test]
fn onboard_lists_the_candidate_with_ordinal_and_headers() {
    let f = fixture();
    let report = coresmart_cli::onboard_report_in(&f.root, &f.data).unwrap();
    assert!(report.contains("ordinal=0"));
    assert!(report.contains("headers=Task|Status"));
    assert!(report.contains("bound=false"));
    assert_eq!(snapshot(&f.root).len(), 1);
}

#[test]
fn a_manifest_free_folder_reaches_an_applied_status_change() {
    let f = fixture();
    let before = snapshot(&f.root);
    save_profile(&f);

    let board = coresmart_cli::board_report(&f.root, &f.data).unwrap();
    assert!(board.contains("state=valid"));
    assert!(board.contains("card: board:1 row=1 title=Alpha"));

    let proposal = propose_status(
        &f.root,
        &f.data,
        "board",
        1,
        "done",
        "board review",
        Origin::Human,
    )
    .unwrap();
    assert_eq!(proposal.reason, "board review");
    assert_eq!(snapshot(&f.root), before);

    reject(&f.root, &f.data, &proposal.id).unwrap();
    assert_eq!(snapshot(&f.root), before);

    let second = propose_status(
        &f.root,
        &f.data,
        "board",
        1,
        "done",
        "second review",
        Origin::Human,
    )
    .unwrap();
    apply(&f.root, &f.data, &second.id).unwrap();
    assert_eq!(
        fs::read_to_string(f.root.join("tasks.md")).unwrap(),
        "| Task | Status |\n| --- | --- |\n| Alpha | done |\n| Beta | done |\n"
    );
    assert_eq!(
        Store::new(workspace_dir(&f.data, &f.root).unwrap())
            .get(&second.id)
            .unwrap()
            .unwrap()
            .status,
        Status::Applied
    );
}

#[test]
fn a_stale_profile_blocks_propose_without_writing() {
    let f = fixture();
    save_profile(&f);
    fs::write(f.root.join("tasks.md"), TABLE.replace("Status", "State")).unwrap();
    let before = fs::read(f.root.join("tasks.md")).unwrap();

    let error = propose_status(
        &f.root,
        &f.data,
        "board",
        1,
        "done",
        "board review",
        Origin::Human,
    )
    .unwrap_err();

    assert!(matches!(error, Error::ProfileStale(_)));
    assert_eq!(fs::read(f.root.join("tasks.md")).unwrap(), before);
}

#[test]
fn cli_output_has_no_absolute_path() {
    let f = fixture();
    save_profile(&f);
    let commands = [
        vec!["onboard", f.root.to_str().unwrap()],
        vec!["board", f.root.to_str().unwrap()],
        vec!["list", f.root.to_str().unwrap()],
    ];
    for args in commands {
        let output = Command::new(env!("CARGO_BIN_EXE_coresmart"))
            .arg("--data-dir")
            .arg(f.data.to_str().unwrap())
            .args(&args)
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!text.contains(f.root.to_string_lossy().as_ref()));
    }
}
