//! Kernel tests: proposals are sortable, durable JSON artifacts kept outside projects.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::proposal::{
    new_id, sha256_hex, workspace_dir, Origin, Proposal, ProposedEdit, RowKey, Status, Store,
    PROPOSALS_DIR,
};
use coresmart_core::Error;
use tempfile::tempdir;

const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const CONTENT: &str = "---\ntitle: Draft\n---\n\nBody\n";
const BASE_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

const LEGACY_JSON: &str = r#"{"id":"01ARZ3NDEKTSV4RRFFQ69G5FAV","origin":"human","binding":"decisions","content":"old value","base_hash":"0000000000000000000000000000000000000000000000000000000000000000","created_at":1,"status":"pending"}"#;

#[test]
fn legacy_proposal_json_without_edit_still_decodes() {
    let proposal: Proposal = serde_json::from_str(LEGACY_JSON).unwrap();
    assert_eq!(proposal.edit, None);
    assert_eq!(proposal.status, Status::Pending);
    assert_eq!(proposal.content, "old value");
    assert_eq!(proposal.reason, "");
}

#[test]
fn structured_set_front_matter_edit_roundtrips() {
    let edit = ProposedEdit::SetFrontMatter {
        binding: "tasks".to_string(),
        file: "notes/task.md".to_string(),
        key: "status".to_string(),
        line_hash: "abc".to_string(),
        value: "done".to_string(),
    };
    let proposal = Proposal::new_set_cell(
        Origin::Human,
        "tasks",
        "done",
        BASE_HASH,
        edit.clone(),
        "why",
    );
    let json = serde_json::to_string(&proposal).unwrap();
    let back: Proposal = serde_json::from_str(&json).unwrap();
    assert_eq!(back.edit, Some(edit));
    assert_eq!(back.reason, "why");
}

#[test]
fn structured_set_cell_edit_roundtrips() {
    let edit = ProposedEdit::SetCell {
        binding: "tasks".to_string(),
        index: 0,
        header: "Status".to_string(),
        key: RowKey {
            hash: "abc".to_string(),
            id: None,
        },
        value: "done".to_string(),
    };
    let proposal = Proposal::new_set_cell(
        Origin::Human,
        "tasks",
        "done",
        BASE_HASH,
        edit.clone(),
        "board review",
    );
    let json = serde_json::to_string(&proposal).unwrap();
    let back: Proposal = serde_json::from_str(&json).unwrap();
    assert_eq!(back.edit, Some(edit));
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

#[test]
fn sha256_matches_a_known_vector() {
    assert_eq!(sha256_hex(b"abc"), ABC_SHA256);
}

#[test]
fn ids_are_26_character_ulids_in_creation_order() {
    let first = new_id();
    let second = new_id();
    assert_eq!(first.len(), 26);
    assert!(first
        .bytes()
        .all(|byte| b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(&byte)));
    assert!(first < second, "later ids must sort after earlier ids");
}

#[test]
fn create_writes_exactly_one_json_file_per_proposal() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    let proposal = Proposal::new(Origin::Ai, "decisions", CONTENT, BASE_HASH);

    store.create(&proposal).unwrap();

    let files: Vec<PathBuf> = fs::read_dir(dir.path().join(PROPOSALS_DIR))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(files.len(), 1);
    assert_eq!(
        files[0].file_name().unwrap(),
        format!("{}.json", proposal.id).as_str()
    );

    let value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&files[0]).unwrap()).unwrap();
    assert_eq!(value["origin"], "ai");
    assert_eq!(value["binding"], "decisions");
    assert_eq!(value["content"], CONTENT);
    assert_eq!(value["base_hash"], BASE_HASH);
    assert_eq!(value["status"], "pending");
}

#[test]
fn get_reloads_the_exact_proposal_including_a_changed_status() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    let mut proposal = Proposal::new(Origin::Human, "current-plan", CONTENT, ABC_SHA256);
    store.create(&proposal).unwrap();

    proposal.status = Status::Stale;
    store.save(&proposal).unwrap();

    assert_eq!(store.get(&proposal.id).unwrap(), Some(proposal));
}

#[test]
fn list_returns_proposals_in_creation_order() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    let mut ids = Vec::new();
    for index in 0..3 {
        let proposal = Proposal::new(Origin::Ai, "decisions", format!("row {index}\n"), BASE_HASH);
        ids.push(proposal.id.clone());
        store.create(&proposal).unwrap();
    }

    let listed: Vec<String> = store
        .list()
        .unwrap()
        .iter()
        .map(|proposal| proposal.id.clone())
        .collect();
    assert_eq!(listed, ids);
}

#[test]
fn get_rejects_an_id_that_escapes_the_proposal_directory() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    assert!(matches!(
        store.get("../outside"),
        Err(Error::BadProposalId(_))
    ));
}

#[test]
fn workspace_dir_is_hash_named_stable_and_outside_the_project() {
    let dir = tempdir().unwrap();
    let data = dir.path().join("CORE-SMART Data");
    let root = dir.path().join("atlas");
    fs::create_dir_all(&root).unwrap();

    let workspace = workspace_dir(&data, &root).unwrap();

    assert!(workspace.starts_with(&data));
    assert!(!workspace.to_string_lossy().contains("atlas"));
    assert_eq!(workspace.file_name().unwrap().to_string_lossy().len(), 64);
    assert_eq!(workspace, workspace_dir(&data, &root).unwrap());
    assert_ne!(workspace, workspace_dir(&data, dir.path()).unwrap());
}

#[test]
fn creating_a_proposal_leaves_the_workspace_untouched() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control")).unwrap();
    fs::write(root.join("control/decisions.md"), CONTENT).unwrap();
    let before = snapshot(&root);

    let workspace = workspace_dir(&dir.path().join("CORE-SMART Data"), &root).unwrap();
    let store = Store::new(workspace);
    store
        .create(&Proposal::new(Origin::Ai, "decisions", CONTENT, BASE_HASH))
        .unwrap();

    assert_eq!(snapshot(&root), before);
}
