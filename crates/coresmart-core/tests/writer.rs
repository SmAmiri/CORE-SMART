//! Kernel tests: the write path verifies base hashes and replaces files atomically.

use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::proposal::{sha256_hex, Origin, Proposal, RowId, RowKey, Status, Store};
use coresmart_core::writer::{apply, Edit, FieldMatch};
use coresmart_core::{resolve_bindings, row_hash, Error, Manifest, MANIFEST_FILE};
use tempfile::tempdir;

const TABLE: &str =
    "# Decisions\n\n| Date | Decision |\n| --- | --- |\n| 2026-01-01 | First |\n\nTail\n";
const FIELD_FILE: &str = "Title: Old value\nother: keep\n\nBody\n";
const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"

[project]
name = "Atlas"

[bindings.decisions]
kind = "table"
file = "control/decisions.md"
append = true

[bindings.current-plan]
kind = "field"
file = "control/current-plan.md"
label = "Title"
"#;

fn workspace() -> (tempfile::TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control")).unwrap();
    (dir, root)
}

fn write_target(root: &Path, name: &str, text: &str) -> PathBuf {
    let target = root.join("control").join(name);
    fs::write(&target, text).unwrap();
    target
}

fn hash_of(path: &Path) -> String {
    sha256_hex(&fs::read(path).unwrap())
}

fn append_row(row: &str) -> Edit {
    Edit::AppendRow {
        row: row.to_string(),
    }
}

#[test]
fn stale_hash_is_rejected_and_nothing_is_written() {
    let (_dir, root) = workspace();
    let target = write_target(&root, "decisions.md", TABLE);
    let before = fs::read(&target).unwrap();

    let result = apply(
        &root,
        "control/decisions.md",
        &sha256_hex(b"some older content"),
        &append_row("| 2026-12-02 | Second |"),
    );

    assert!(matches!(result, Err(Error::StaleHash { .. })));
    assert_eq!(fs::read(&target).unwrap(), before);
    let entries: Vec<_> = fs::read_dir(root.join("control"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec!["decisions.md"]);
}

#[test]
fn stale_rejection_can_be_recorded_on_the_proposal() {
    let store_dir = tempdir().unwrap();
    let store = Store::new(store_dir.path().to_path_buf());
    let (_dir, root) = workspace();
    let target = write_target(&root, "decisions.md", TABLE);
    let mut proposal = Proposal::new(
        Origin::Ai,
        "decisions",
        "| 2026-12-02 | Second |",
        sha256_hex(b"older content"),
    );
    store.create(&proposal).unwrap();

    assert!(apply(
        &root,
        "control/decisions.md",
        &proposal.base_hash,
        &append_row("| 2026-12-02 | Second |"),
    )
    .is_err());

    proposal.mark_stale();
    store.save(&proposal).unwrap();

    assert_eq!(
        store.get(&proposal.id).unwrap().unwrap().status,
        Status::Stale
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), TABLE);
}

#[test]
fn matching_hash_appends_exactly_one_row_and_leaves_no_temp_file() {
    let (_dir, root) = workspace();
    let target = write_target(&root, "decisions.md", TABLE);
    let hash = hash_of(&target);

    apply(
        &root,
        "control/decisions.md",
        &hash,
        &append_row("| 2026-12-02 | Second |"),
    )
    .unwrap();

    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "# Decisions\n\n| Date | Decision |\n| --- | --- |\n| 2026-01-01 | First |\n| 2026-12-02 | Second |\n\nTail\n"
    );
    let entries: Vec<_> = fs::read_dir(root.join("control"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec!["decisions.md"]);
}

#[cfg(unix)]
#[test]
fn replacement_is_a_rename_that_preserves_permissions() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    let (_dir, root) = workspace();
    let target = write_target(&root, "decisions.md", TABLE);
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    let inode_before = fs::metadata(&target).unwrap().ino();
    let hash = hash_of(&target);

    apply(
        &root,
        "control/decisions.md",
        &hash,
        &append_row("| 2026-12-02 | Second |"),
    )
    .unwrap();

    let metadata = fs::metadata(&target).unwrap();
    assert_ne!(metadata.ino(), inode_before, "a rename replaces the inode");
    assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
}

#[test]
fn relative_path_escape_is_rejected() {
    let (_dir, root) = workspace();
    let outside = root.parent().unwrap().join("outside.md");
    fs::write(&outside, TABLE).unwrap();
    let before = fs::read(&outside).unwrap();

    let result = apply(
        &root,
        "../outside.md",
        &sha256_hex(&before),
        &append_row("| 2026-12-02 | Second |"),
    );

    assert!(matches!(result, Err(Error::WriteTargetEscape(_))));
    assert_eq!(fs::read(&outside).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn symlink_escape_is_rejected() {
    use std::os::unix::fs::symlink;

    let dir = tempdir().unwrap();
    let outside = dir.path().join("outside.md");
    fs::write(&outside, TABLE).unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control")).unwrap();
    symlink(&outside, root.join("control/alias.md")).unwrap();
    let before = fs::read(&outside).unwrap();

    let result = apply(
        &root,
        "control/alias.md",
        &sha256_hex(&before),
        &append_row("| 2026-12-02 | Second |"),
    );

    assert!(matches!(result, Err(Error::WriteTargetEscape(_))));
    assert_eq!(fs::read(&outside).unwrap(), before);
}

#[test]
fn field_edit_changes_only_the_value() {
    let (_dir, root) = workspace();
    let target = write_target(&root, "current-plan.md", FIELD_FILE);
    let hash = hash_of(&target);

    apply(
        &root,
        "control/current-plan.md",
        &hash,
        &Edit::Field {
            label: "Title".to_string(),
            value: "New value".to_string(),
            match_mode: FieldMatch::Exact,
        },
    )
    .unwrap();

    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "Title: New value\nother: keep\n\nBody\n"
    );
}

#[test]
fn prefix_field_edit_keeps_the_note_before_the_colon() {
    let (_dir, root) = workspace();
    let target = write_target(
        &root,
        "current-plan.md",
        "Current plan (draft): Old\nBody\n",
    );
    let hash = hash_of(&target);

    apply(
        &root,
        "control/current-plan.md",
        &hash,
        &Edit::Field {
            label: "Current plan".to_string(),
            value: "New".to_string(),
            match_mode: FieldMatch::Prefix,
        },
    )
    .unwrap();

    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "Current plan (draft): New\nBody\n"
    );
}

#[test]
fn crlf_line_endings_are_preserved() {
    let (_dir, root) = workspace();
    let target = write_target(&root, "current-plan.md", "Title: Old\r\nBody\r\n");
    let hash = hash_of(&target);

    apply(
        &root,
        "control/current-plan.md",
        &hash,
        &Edit::Field {
            label: "Title".to_string(),
            value: "New".to_string(),
            match_mode: FieldMatch::Exact,
        },
    )
    .unwrap();

    assert_eq!(fs::read(&target).unwrap(), b"Title: New\r\nBody\r\n");
}

#[test]
fn missing_target_region_is_an_error_without_writing() {
    let (_dir, root) = workspace();
    let target = write_target(&root, "current-plan.md", FIELD_FILE);
    let hash = hash_of(&target);

    let result = apply(
        &root,
        "control/current-plan.md",
        &hash,
        &Edit::Field {
            label: "Missing".to_string(),
            value: "New".to_string(),
            match_mode: FieldMatch::Exact,
        },
    );

    assert!(matches!(result, Err(Error::TargetRegionNotFound(_))));
    assert_eq!(fs::read_to_string(&target).unwrap(), FIELD_FILE);
}

#[test]
fn appends_a_row_to_a_synthetic_decisions_table_binding() {
    let (_dir, root) = workspace();
    fs::write(root.join(MANIFEST_FILE), MANIFEST).unwrap();
    let target = write_target(&root, "decisions.md", TABLE);
    let manifest = Manifest::load(&root).unwrap();
    let binding = resolve_bindings(&root, &manifest)
        .unwrap()
        .into_iter()
        .find(|binding| binding.id == "decisions")
        .unwrap();
    assert_eq!(binding.kind, "table");

    apply(
        &root,
        &binding.relative,
        &hash_of(&target),
        &append_row("| 2026-12-02 | Second |"),
    )
    .unwrap();

    let text = fs::read_to_string(&target).unwrap();
    assert_eq!(text.lines().filter(|line| line.starts_with('|')).count(), 4);
    assert!(text.contains("| 2026-12-02 | Second |"));
}

const TASKS: &str =
    "# Tasks\n\n| Task | Status |\n| --- | --- |\n| Alpha |   open   |\n| Beta | done |\n\nTail\n";

fn cell_edit(_text: &str, row: &str, value: &str) -> Edit {
    Edit::SetCell {
        index: 0,
        header: "Status".to_string(),
        key: RowKey {
            hash: row_hash(row),
            id: None,
        },
        value: value.to_string(),
    }
}

#[test]
fn set_cell_replaces_only_one_cell_and_preserves_every_other_byte() {
    let (_dir, root) = workspace();
    let target = write_target(&root, "tasks.md", TASKS);
    let hash = hash_of(&target);
    let row = TASKS.lines().nth(4).unwrap();

    apply(
        &root,
        "control/tasks.md",
        &hash,
        &cell_edit(TASKS, row, "in progress"),
    )
    .unwrap();

    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "# Tasks\n\n| Task | Status |\n| --- | --- |\n| Alpha |   in progress   |\n| Beta | done |\n\nTail\n"
    );
}

#[test]
fn set_cell_preserves_crlf_and_table_spacing() {
    let (_dir, root) = workspace();
    let text = TASKS.replace('\n', "\r\n");
    let target = write_target(&root, "tasks.md", &text);
    let hash = hash_of(&target);
    let row = text.lines().nth(4).unwrap();

    apply(
        &root,
        "control/tasks.md",
        &hash,
        &cell_edit(&text, row, "done"),
    )
    .unwrap();

    assert_eq!(
        fs::read(&target).unwrap(),
        text.replace("   open   ", "   done   ").into_bytes()
    );
}

#[test]
fn set_cell_rejects_a_stale_file_hash_without_writing() {
    let (_dir, root) = workspace();
    let target = write_target(&root, "tasks.md", TASKS);
    let row = TASKS.lines().nth(4).unwrap();

    let result = apply(
        &root,
        "control/tasks.md",
        &sha256_hex(b"older bytes"),
        &cell_edit(TASKS, row, "done"),
    );

    assert!(matches!(result, Err(Error::StaleHash { .. })));
    assert_eq!(fs::read_to_string(&target).unwrap(), TASKS);
}

#[test]
fn set_cell_reports_a_missing_row_as_ambiguous() {
    let (_dir, root) = workspace();
    let target = write_target(&root, "tasks.md", TASKS);
    let hash = hash_of(&target);

    let result = apply(
        &root,
        "control/tasks.md",
        &hash,
        &cell_edit(TASKS, "| Gamma | open |", "done"),
    );

    assert!(matches!(result, Err(Error::AmbiguousRow { matches: 0 })));
    assert_eq!(fs::read_to_string(&target).unwrap(), TASKS);
}

#[test]
fn set_cell_reports_two_identical_rows_as_ambiguous() {
    let (_dir, root) = workspace();
    let text = "# Tasks\n\n| Task | Status |\n| --- | --- |\n| Alpha | open |\n| Alpha | open |\n";
    let target = write_target(&root, "tasks.md", text);
    let hash = hash_of(&target);
    let row = text.lines().nth(4).unwrap();

    let result = apply(
        &root,
        "control/tasks.md",
        &hash,
        &cell_edit(text, row, "done"),
    );

    assert!(matches!(result, Err(Error::AmbiguousRow { matches: 2 })));
    assert_eq!(fs::read_to_string(&target).unwrap(), text);
}

#[test]
fn set_cell_does_not_retarget_after_rows_are_reordered() {
    let (_dir, root) = workspace();
    let reordered =
        "# Tasks\n\n| Task | Status |\n| --- | --- |\n| Beta | done |\n| Alpha |   open   |\n";
    let target = write_target(&root, "tasks.md", reordered);
    let hash = hash_of(&target);
    let alpha_row = TASKS.lines().nth(4).unwrap();

    apply(
        &root,
        "control/tasks.md",
        &hash,
        &cell_edit(reordered, alpha_row, "done"),
    )
    .unwrap();

    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "# Tasks\n\n| Task | Status |\n| --- | --- |\n| Beta | done |\n| Alpha |   done   |\n"
    );
}

#[test]
fn set_cell_uses_the_mapped_id_column_when_present() {
    let (_dir, root) = workspace();
    let text = "| Id | Task | Status |\n| --- | --- | --- |\n| t-1 | Alpha | open |\n| t-1 | Beta | done |\n";
    let target = write_target(&root, "tasks.md", text);
    let hash = hash_of(&target);
    let row = text.lines().nth(2).unwrap();

    let result = apply(
        &root,
        "control/tasks.md",
        &hash,
        &Edit::SetCell {
            index: 0,
            header: "Status".to_string(),
            key: RowKey {
                hash: row_hash(row),
                id: Some(RowId {
                    header: "Id".to_string(),
                    value: "t-2".to_string(),
                }),
            },
            value: "done".to_string(),
        },
    );

    assert!(matches!(result, Err(Error::AmbiguousRow { matches: 0 })));
    assert_eq!(fs::read_to_string(&target).unwrap(), text);
}

#[test]
fn set_cell_handles_persian_rtl_values_and_a_persian_file_name() {
    let (_dir, root) = workspace();
    let text = "| کار | وضعیت |\n| --- | --- |\n| آلفا | پیشرو |\n";
    let target = write_target(&root, "وظایف.md", text);
    let hash = hash_of(&target);
    let row = text.lines().nth(2).unwrap();

    let result = apply(
        &root,
        "control/وظایف.md",
        &hash,
        &Edit::SetCell {
            index: 0,
            header: "وضعیت".to_string(),
            key: RowKey {
                hash: row_hash(row),
                id: None,
            },
            value: "تکمیلشده".to_string(),
        },
    );

    result.unwrap();
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "| کار | وضعیت |\n| --- | --- |\n| آلفا | تکمیلشده |\n"
    );
}

#[test]
fn set_cell_keeps_symbol_bold_and_persian_text_exactly() {
    // Reproduces the synthetic pattern of a status cell carrying a symbol and
    // bold Markdown around Persian text (no project content, ADR-0008).
    let (_dir, root) = workspace();
    let text = "| کار | عنوان | وضعیت |\n| --- | --- | --- |\n| کار ۱ | آلفا | ● **جاری** |\n| کار ۲ | بتا | ○ پیشرو |\n";
    let target = write_target(&root, "وظایف.md", text);
    let hash = hash_of(&target);
    let row = text.lines().nth(2).unwrap();

    apply(
        &root,
        "control/وظایف.md",
        &hash,
        &Edit::SetCell {
            index: 0,
            header: "وضعیت".to_string(),
            key: RowKey {
                hash: row_hash(row),
                id: None,
            },
            value: "● **تکمیلشده**".to_string(),
        },
    )
    .unwrap();

    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "| کار | عنوان | وضعیت |\n| --- | --- | --- |\n| کار ۱ | آلفا | ● **تکمیلشده** |\n| کار ۲ | بتا | ○ پیشرو |\n"
    );
}
