//! CLI tests: propose / apply / list and the optional single-file git commit.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::Parser;
use coresmart_cli::workflow::{apply, list, propose, propose_status, reject};
use coresmart_cli::{Cli, Command as CliCommand};
use coresmart_core::audit::{AuditLog, EventKind};
use coresmart_core::profile::{
    manifest_from_frontmatter_selection, save as save_profile, to_text as profile_text,
    try_resolve as try_resolve_profile, FrontMatterProfileSelection, ProfileState,
};
use coresmart_core::proposal::{sha256_hex, workspace_dir, Origin, ProposedEdit, Status, Store};
use coresmart_core::{Error, MANIFEST_FILE};
use tempfile::tempdir;

const TABLE: &str =
    "# Decisions\n\n| Date | Decision |\n| --- | --- |\n| 2026-01-01 | First |\n\nTail\n";
const ROW: &str = "| 2026-12-02 | Second |";

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
    data: PathBuf,
    target: PathBuf,
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn manifest(commit_on_apply: bool) -> String {
    format!(
        r#"
schema = "coresmart/workspace@1"

[project]
name = "Atlas"

[bindings.decisions]
kind = "table"
file = "control/decisions.md"
append = true

[git]
commit_on_apply = {commit_on_apply}
message_prefix = "coresmart: "
"#
    )
}

fn fixture(commit_on_apply: bool) -> Fixture {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control")).unwrap();
    let target = root.join("control/decisions.md");
    fs::write(&target, TABLE).unwrap();
    fs::write(root.join(MANIFEST_FILE), manifest(commit_on_apply)).unwrap();
    git(&root, &["init", "-q"]);
    git(&root, &["config", "gc.auto", "0"]);
    git(&root, &["config", "maintenance.auto", "false"]);
    git(&root, &["config", "user.name", "Test"]);
    git(&root, &["config", "user.email", "test@example.invalid"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "initial"]);
    let data = dir.path().join("CORE-SMART Data");
    Fixture {
        _dir: dir,
        root,
        data,
        target,
    }
}

fn content_snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for path in snapshot(root) {
        out.push((path.clone(), fs::read(root.join(&path)).unwrap()));
    }
    out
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

fn store_of(fixture: &Fixture) -> Store {
    Store::new(workspace_dir(&fixture.data, &fixture.root).unwrap())
}

const STATUS_TABLE: &str =
    "| Task | Status |\n| --- | --- |\n| Alpha |   open   |\n| Beta | done |\n";

fn status_fixture(text: &str) -> Fixture {
    status_fixture_named(text, "tasks.md")
}

fn status_fixture_named(text: &str, name: &str) -> Fixture {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control")).unwrap();
    let target = root.join("control").join(name);
    fs::write(&target, text).unwrap();
    let manifest = format!(
        r#"
schema = "coresmart/workspace@1"

[project]
name = "Atlas"

[bindings.tasks]
kind = "table"
file = "control/{name}"
columns = {{ status = "Status", title = "Task" }}
index = 0

[git]
commit_on_apply = false
"#
    );
    fs::write(root.join(MANIFEST_FILE), manifest).unwrap();
    let data = dir.path().join("CORE-SMART Data");
    Fixture {
        _dir: dir,
        root,
        data,
        target,
    }
}

#[test]
fn git_fixture_disables_background_maintenance() {
    let fixture = fixture(false);
    for (key, expected) in [("gc.auto", "0"), ("maintenance.auto", "false")] {
        let output = Command::new("git")
            .args(["config", "--get", key])
            .current_dir(&fixture.root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git config --get {key} must be set"
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), expected);
    }
}

fn audit_of(fixture: &Fixture) -> AuditLog {
    AuditLog::new(workspace_dir(&fixture.data, &fixture.root).unwrap())
}

#[test]
fn propose_stores_json_and_logs_without_touching_the_project() {
    let fixture = fixture(false);
    let before = snapshot(&fixture.root);

    let proposal = propose(&fixture.root, &fixture.data, "decisions", ROW, Origin::Ai).unwrap();

    assert_eq!(
        proposal.base_hash,
        sha256_hex(&fs::read(&fixture.target).unwrap())
    );
    assert_eq!(proposal.status, Status::Pending);
    assert_eq!(
        store_of(&fixture).get(&proposal.id).unwrap(),
        Some(proposal.clone())
    );
    let events = audit_of(&fixture).read_all().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, EventKind::Proposed);
    assert_eq!(snapshot(&fixture.root), before);
}

#[test]
fn propose_rejects_unknown_bindings() {
    let fixture = fixture(false);
    assert!(matches!(
        propose(&fixture.root, &fixture.data, "missing", ROW, Origin::Ai),
        Err(Error::UnknownBinding(_))
    ));
}

#[test]
fn propose_rejects_non_writable_bindings() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control/reports")).unwrap();
    fs::write(
        root.join(MANIFEST_FILE),
        r#"
schema = "coresmart/workspace@1"
[project]
name = "Atlas"
[bindings.reports]
kind = "folder"
path = "control/reports"
glob = "*.md"
"#,
    )
    .unwrap();

    assert!(matches!(
        propose(
            &root,
            &dir.path().join("CORE-SMART Data"),
            "reports",
            ROW,
            Origin::Ai
        ),
        Err(Error::UnsupportedWriteKind { .. })
    ));
}

#[test]
fn apply_writes_the_row_marks_applied_and_logs() {
    let fixture = fixture(false);
    let proposal = propose(&fixture.root, &fixture.data, "decisions", ROW, Origin::Ai).unwrap();

    let applied = apply(&fixture.root, &fixture.data, &proposal.id).unwrap();

    assert_eq!(applied.status, Status::Applied);
    assert!(fs::read_to_string(&fixture.target).unwrap().contains(ROW));
    let events = audit_of(&fixture).read_all().unwrap();
    assert_eq!(events[1].kind, EventKind::Applied);
}

#[test]
fn apply_marks_stale_and_logs_when_the_target_changed_after_proposal() {
    let fixture = fixture(false);
    let proposal = propose(&fixture.root, &fixture.data, "decisions", ROW, Origin::Ai).unwrap();
    fs::write(&fixture.target, "# Changed entirely\n").unwrap();

    let error = apply(&fixture.root, &fixture.data, &proposal.id).unwrap_err();

    assert!(matches!(error, Error::StaleHash { .. }));
    assert_eq!(
        store_of(&fixture)
            .get(&proposal.id)
            .unwrap()
            .unwrap()
            .status,
        Status::Stale
    );
    assert_eq!(
        audit_of(&fixture).read_all().unwrap()[1].kind,
        EventKind::Stale
    );
    assert_eq!(
        fs::read_to_string(&fixture.target).unwrap(),
        "# Changed entirely\n"
    );
}

#[test]
fn a_proposal_cannot_be_applied_twice() {
    let fixture = fixture(false);
    let proposal = propose(&fixture.root, &fixture.data, "decisions", ROW, Origin::Ai).unwrap();
    apply(&fixture.root, &fixture.data, &proposal.id).unwrap();

    let error = apply(&fixture.root, &fixture.data, &proposal.id).unwrap_err();
    assert!(matches!(error, Error::ProposalNotPending(_)));
}

#[test]
fn commit_on_apply_commits_only_the_changed_file() {
    let fixture = fixture(true);
    let other = fixture.root.join("control/other.md");
    fs::write(&other, "uncommitted work\n").unwrap();
    let proposal = propose(&fixture.root, &fixture.data, "decisions", ROW, Origin::Ai).unwrap();

    apply(&fixture.root, &fixture.data, &proposal.id).unwrap();

    let names = Command::new("git")
        .args(["show", "--pretty=format:", "--name-only", "HEAD"])
        .current_dir(&fixture.root)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&names.stdout).trim(),
        "control/decisions.md"
    );
    let status = Command::new("git")
        .args(["status", "--short"])
        .current_dir(&fixture.root)
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&status.stdout).contains("control/other.md"));
    let message = Command::new("git")
        .args(["log", "-1", "--pretty=format:%s"])
        .current_dir(&fixture.root)
        .output()
        .unwrap();
    let subject = String::from_utf8_lossy(&message.stdout);
    assert!(subject.starts_with("coresmart: "));
    assert!(subject.contains(&proposal.id));
}

#[test]
fn commit_on_apply_includes_existing_edits_in_the_target_file() {
    let fixture = fixture(true);
    let mut text = fs::read_to_string(&fixture.target).unwrap();
    text.push_str("| 2026-01-02 | Pre-existing edit |\n");
    fs::write(&fixture.target, text).unwrap();
    let proposal = propose(&fixture.root, &fixture.data, "decisions", ROW, Origin::Ai).unwrap();

    apply(&fixture.root, &fixture.data, &proposal.id).unwrap();

    let shown = Command::new("git")
        .args(["show", "HEAD:control/decisions.md"])
        .current_dir(&fixture.root)
        .output()
        .unwrap();
    let committed = String::from_utf8_lossy(&shown.stdout);
    assert!(committed.contains("Pre-existing edit"));
    assert!(committed.contains("Second"));
}

#[test]
fn no_commit_is_created_when_the_setting_is_off() {
    let fixture = fixture(false);
    let proposal = propose(&fixture.root, &fixture.data, "decisions", ROW, Origin::Ai).unwrap();

    apply(&fixture.root, &fixture.data, &proposal.id).unwrap();

    let log = Command::new("git")
        .args(["rev-list", "--count", "HEAD"])
        .current_dir(&fixture.root)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&log.stdout).trim(), "1");
}

#[test]
fn list_returns_proposals_oldest_first() {
    let fixture = fixture(false);
    let first = propose(&fixture.root, &fixture.data, "decisions", ROW, Origin::Ai).unwrap();
    let second = propose(
        &fixture.root,
        &fixture.data,
        "decisions",
        "| 2026-12-03 | Third |",
        Origin::Human,
    )
    .unwrap();

    let listed = list(&fixture.root, &fixture.data).unwrap();

    assert_eq!(
        listed
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>(),
        vec![first.id.as_str(), second.id.as_str()]
    );
}

#[test]
fn field_binding_uses_its_label_and_match_from_the_manifest() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control")).unwrap();
    let target = root.join("control/plan.md");
    fs::write(&target, "Current plan (draft): Old\nBody\n").unwrap();
    fs::write(
        root.join(MANIFEST_FILE),
        r#"
schema = "coresmart/workspace@1"
[project]
name = "Atlas"
[bindings.current-plan]
kind = "field"
file = "control/plan.md"
label = "Current plan"
match = "prefix"
"#,
    )
    .unwrap();
    let data = dir.path().join("CORE-SMART Data");
    let proposal = propose(&root, &data, "current-plan", "New", Origin::Human).unwrap();

    apply(&root, &data, &proposal.id).unwrap();

    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "Current plan (draft): New\nBody\n"
    );
}

#[test]
fn cli_parses_the_three_write_commands() {
    let parsed = Cli::try_parse_from([
        "coresmart",
        "--data-dir",
        "/tmp/data",
        "propose",
        "--binding",
        "decisions",
        "--content-file",
        "row.md",
    ])
    .unwrap();
    assert!(matches!(parsed.command, CliCommand::Propose { .. }));

    let parsed = Cli::try_parse_from(["coresmart", "apply", "01K0"]).unwrap();
    assert!(matches!(parsed.command, CliCommand::Apply { .. }));

    let parsed = Cli::try_parse_from(["coresmart", "list"]).unwrap();
    assert!(matches!(parsed.command, CliCommand::List { .. }));

    let parsed = Cli::try_parse_from([
        "coresmart",
        "propose-status",
        "--binding",
        "tasks",
        "--row",
        "1",
        "--value",
        "done",
        "--reason",
        "board review",
    ])
    .unwrap();
    assert!(matches!(parsed.command, CliCommand::ProposeStatus { .. }));
}

#[test]
fn propose_status_writes_only_into_the_data_dir() {
    let fixture = status_fixture(STATUS_TABLE);
    let before = snapshot(&fixture.root);

    let proposal = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "in progress",
        "reviewed in the board",
        Origin::Human,
    )
    .unwrap();

    assert!(matches!(proposal.edit, Some(ProposedEdit::SetCell { .. })));
    assert_eq!(proposal.status, Status::Pending);
    assert_eq!(snapshot(&fixture.root), before);
    assert_eq!(fs::read_to_string(&fixture.target).unwrap(), STATUS_TABLE);
    let events = audit_of(&fixture).read_all().unwrap();
    assert_eq!(events[0].kind, EventKind::Proposed);
    let detail = events[0].detail.as_deref().unwrap_or("");
    assert!(detail.contains("kind=set-cell"));
    assert!(detail.contains("status=Status"));
    assert!(!detail.contains('/'));
}

#[test]
fn apply_of_a_status_proposal_changes_only_the_target_cell() {
    let fixture = status_fixture(STATUS_TABLE);
    let proposal = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "in progress",
        "reviewed in the board",
        Origin::Human,
    )
    .unwrap();

    apply(&fixture.root, &fixture.data, &proposal.id).unwrap();

    assert_eq!(
        fs::read_to_string(&fixture.target).unwrap(),
        "| Task | Status |\n| --- | --- |\n| Alpha |   in progress   |\n| Beta | done |\n"
    );
    assert_eq!(
        store_of(&fixture)
            .get(&proposal.id)
            .unwrap()
            .unwrap()
            .status,
        Status::Applied
    );
    assert_eq!(
        audit_of(&fixture).read_all().unwrap()[1].kind,
        EventKind::Applied
    );
}

#[test]
fn apply_of_a_status_proposal_rejects_a_stale_file() {
    let fixture = status_fixture(STATUS_TABLE);
    let proposal = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "done",
        "approved after review",
        Origin::Human,
    )
    .unwrap();
    fs::write(
        &fixture.target,
        "| Task | Status |\n| --- | --- |\n| Gamma | open |\n",
    )
    .unwrap();
    let changed = fs::read_to_string(&fixture.target).unwrap();

    let error = apply(&fixture.root, &fixture.data, &proposal.id).unwrap_err();

    assert!(matches!(error, Error::StaleHash { .. }));
    assert_eq!(fs::read_to_string(&fixture.target).unwrap(), changed);
    assert_eq!(
        store_of(&fixture)
            .get(&proposal.id)
            .unwrap()
            .unwrap()
            .status,
        Status::Stale
    );
    assert_eq!(
        audit_of(&fixture).read_all().unwrap()[1].kind,
        EventKind::Stale
    );
}

#[test]
fn propose_refuses_an_ambiguous_row_and_writes_nothing() {
    let text = "| Task | Status |\n| --- | --- |\n| Alpha | open |\n| Alpha | open |\n";
    let fixture = status_fixture(text);
    let error = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "done",
        "approved after review",
        Origin::Human,
    )
    .unwrap_err();

    assert!(matches!(error, Error::AmbiguousRow { matches: 2 }));
    assert_eq!(fs::read_to_string(&fixture.target).unwrap(), text);
    assert!(store_of(&fixture).list().unwrap().is_empty());
}

#[test]
fn apply_of_a_hand_made_ambiguous_proposal_logs_and_marks_it() {
    use coresmart_core::proposal::{workspace_dir, Proposal, ProposedEdit, RowKey};
    use coresmart_core::row_hash;

    let text = "| Task | Status |\n| --- | --- |\n| Alpha | open |\n| Alpha | open |\n";
    let fixture = status_fixture(text);
    let bytes = fs::read(&fixture.target).unwrap();
    let proposal = Proposal::new_set_cell(
        Origin::Human,
        "tasks",
        "done",
        sha256_hex(&bytes),
        ProposedEdit::SetCell {
            binding: "tasks".to_string(),
            index: 0,
            header: "Status".to_string(),
            key: RowKey {
                hash: row_hash("| Alpha | open |"),
                id: None,
            },
            value: "done".to_string(),
        },
        "hand made",
    );
    Store::new(workspace_dir(&fixture.data, &fixture.root).unwrap())
        .create(&proposal)
        .unwrap();

    let error = apply(&fixture.root, &fixture.data, &proposal.id).unwrap_err();

    assert!(matches!(error, Error::AmbiguousRow { matches: 2 }));
    assert_eq!(fs::read_to_string(&fixture.target).unwrap(), text);
    assert_eq!(
        store_of(&fixture)
            .get(&proposal.id)
            .unwrap()
            .unwrap()
            .status,
        Status::Ambiguous
    );
    let events = audit_of(&fixture).read_all().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, EventKind::Ambiguous);
}

fn frontmatter_fixture() -> Fixture {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("notes")).unwrap();
    let target = root.join("notes/task.md");
    fs::write(&target, "---\ntitle: Alpha\nstatus: open\n---\n\nBody\n").unwrap();
    fs::write(
        root.join(MANIFEST_FILE),
        r#"
schema = "coresmart/workspace@1"

[project]
name = "Atlas"

[bindings.tasks]
kind = "frontmatter"
file = "notes/task.md"
columns = { status = "status", title = "title" }

[git]
commit_on_apply = false
"#,
    )
    .unwrap();
    let data = dir.path().join("CORE-SMART Data");
    Fixture {
        _dir: dir,
        root,
        data,
        target,
    }
}

#[test]
fn a_frontmatter_status_change_goes_through_propose_and_apply() {
    let fixture = frontmatter_fixture();
    let before = snapshot(&fixture.root);

    let proposal = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "done",
        "front-matter review",
        Origin::Human,
    )
    .unwrap();

    assert_eq!(proposal.reason, "front-matter review");
    assert!(matches!(
        proposal.edit,
        Some(ProposedEdit::SetFrontMatter { .. })
    ));
    assert_eq!(snapshot(&fixture.root), before);
    let events = audit_of(&fixture).read_all().unwrap();
    assert_eq!(events[0].kind, EventKind::Proposed);
    let detail = events[0].detail.as_deref().unwrap_or("");
    assert_eq!(detail, "kind=set-front-matter key=status");

    apply(&fixture.root, &fixture.data, &proposal.id).unwrap();

    assert_eq!(
        fs::read_to_string(&fixture.target).unwrap(),
        "---\ntitle: Alpha\nstatus: done\n---\n\nBody\n"
    );
    assert_eq!(
        store_of(&fixture)
            .get(&proposal.id)
            .unwrap()
            .unwrap()
            .status,
        Status::Applied
    );
    assert_eq!(
        audit_of(&fixture).read_all().unwrap()[1].kind,
        EventKind::Applied
    );
}

#[test]
fn a_frontmatter_proposal_for_a_named_file_selects_that_file() {
    let fixture = frontmatter_fixture();
    let second = fixture.root.join("notes/second.md");
    fs::write(&second, "---\nstatus: open\n---\n").unwrap();
    let manifest_path = fixture.root.join(MANIFEST_FILE);
    let manifest = fs::read_to_string(&manifest_path).unwrap().replace(
        "file = \"notes/task.md\"",
        "path = \"notes\"\nglob = \"*.md\"",
    );
    fs::write(&manifest_path, manifest).unwrap();

    let proposal = coresmart_cli::workflow::propose_status_file(
        &fixture.root,
        &fixture.data,
        "tasks",
        "notes/second.md",
        "done",
        "named file",
        Origin::Human,
    )
    .unwrap();
    apply(&fixture.root, &fixture.data, &proposal.id).unwrap();

    assert_eq!(
        fs::read_to_string(&second).unwrap(),
        "---\nstatus: done\n---\n"
    );
    assert_eq!(
        fs::read_to_string(&fixture.target).unwrap(),
        "---\ntitle: Alpha\nstatus: open\n---\n\nBody\n"
    );
}

#[test]
fn a_frontmatter_proposal_rejects_a_changed_file_as_stale() {
    let fixture = frontmatter_fixture();
    let proposal = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "done",
        "front-matter review",
        Origin::Human,
    )
    .unwrap();
    fs::write(
        &fixture.target,
        "---\ntitle: Alpha\nstatus: doing\n---\n\nBody\n",
    )
    .unwrap();
    let changed = fs::read_to_string(&fixture.target).unwrap();

    let error = apply(&fixture.root, &fixture.data, &proposal.id).unwrap_err();

    assert!(matches!(error, Error::StaleHash { .. }));
    assert_eq!(fs::read_to_string(&fixture.target).unwrap(), changed);
    assert_eq!(
        store_of(&fixture)
            .get(&proposal.id)
            .unwrap()
            .unwrap()
            .status,
        Status::Stale
    );
}

#[test]
fn a_legacy_proposal_without_a_structured_edit_still_applies() {
    let fixture = status_fixture(STATUS_TABLE);
    let old = propose(
        &fixture.root,
        &fixture.data,
        "tasks",
        "| Gamma | open |",
        Origin::Human,
    )
    .unwrap();

    apply(&fixture.root, &fixture.data, &old.id).unwrap();

    assert!(fs::read_to_string(&fixture.target)
        .unwrap()
        .contains("| Gamma | open |"));
}

#[test]
fn status_artifacts_and_cli_output_carry_no_absolute_path() {
    let fixture = status_fixture(STATUS_TABLE);
    let proposal = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "in progress",
        "board review",
        Origin::Human,
    )
    .unwrap();
    let data = workspace_dir(&fixture.data, &fixture.root).unwrap();
    let json =
        fs::read_to_string(data.join("proposals").join(format!("{}.json", proposal.id))).unwrap();
    let audit = fs::read_to_string(data.join("audit.jsonl")).unwrap();
    assert_eq!(proposal.reason, "board review");
    assert!(json.contains("board review"));

    let output = Command::new(env!("CARGO_BIN_EXE_coresmart"))
        .args([
            "--data-dir",
            fixture.data.to_str().unwrap(),
            "list",
            fixture.root.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let cli = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let absolute = fixture.root.to_string_lossy();
    assert!(!json.contains(absolute.as_ref()));
    assert!(!audit.contains(absolute.as_ref()));
    assert!(!cli.contains(absolute.as_ref()));
}

#[test]
fn a_status_proposal_supports_a_persian_bound_file_name() {
    let fixture = status_fixture_named(STATUS_TABLE, "وظایف.md");
    let proposal = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "done",
        "دلیل بازبینی",
        Origin::Human,
    )
    .unwrap();

    apply(&fixture.root, &fixture.data, &proposal.id).unwrap();

    assert_eq!(
        fs::read_to_string(&fixture.target).unwrap(),
        "| Task | Status |\n| --- | --- |\n| Alpha |   done   |\n| Beta | done |\n"
    );
    assert_eq!(
        store_of(&fixture)
            .get(&proposal.id)
            .unwrap()
            .unwrap()
            .reason,
        "دلیل بازبینی"
    );
}

#[test]
fn a_disagreeing_content_and_edit_value_is_refused() {
    let fixture = status_fixture(STATUS_TABLE);
    let proposal = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "in progress",
        "board review",
        Origin::Human,
    )
    .unwrap();
    let data = workspace_dir(&fixture.data, &fixture.root).unwrap();
    let path = data.join("proposals").join(format!("{}.json", proposal.id));
    let mut json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    json["content"] = serde_json::Value::String("a different value".to_string());
    fs::write(&path, serde_json::to_string_pretty(&json).unwrap()).unwrap();

    let error = apply(&fixture.root, &fixture.data, &proposal.id).unwrap_err();

    assert!(matches!(error, Error::EditDisagreement));
    assert_eq!(fs::read_to_string(&fixture.target).unwrap(), STATUS_TABLE);
    assert_eq!(
        store_of(&fixture)
            .get(&proposal.id)
            .unwrap()
            .unwrap()
            .status,
        Status::Pending
    );
}

#[test]
fn reject_is_explicit_and_never_touches_the_project() {
    let fixture = status_fixture(STATUS_TABLE);
    let before = snapshot(&fixture.root);
    let proposal = propose_status(
        &fixture.root,
        &fixture.data,
        "tasks",
        1,
        "done",
        "board review",
        Origin::Human,
    )
    .unwrap();

    let rejected = reject(&fixture.root, &fixture.data, &proposal.id).unwrap();

    assert_eq!(rejected.status, Status::Rejected);
    assert_eq!(
        audit_of(&fixture).read_all().unwrap()[1].kind,
        EventKind::Rejected
    );
    assert_eq!(snapshot(&fixture.root), before);
    assert!(matches!(
        apply(&fixture.root, &fixture.data, &proposal.id),
        Err(Error::ProposalNotPending(_))
    ));
}

#[test]
fn a_missing_reason_is_rejected_at_proposal_time() {
    let fixture = status_fixture(STATUS_TABLE);
    assert!(matches!(
        propose_status(
            &fixture.root,
            &fixture.data,
            "tasks",
            1,
            "done",
            "   ",
            Origin::Human,
        ),
        Err(Error::MissingReason)
    ));
}

#[test]
fn cli_parses_both_board_profile_selection_kinds() {
    let parsed = Cli::try_parse_from([
        "coresmart",
        "board-profile",
        "select",
        ".",
        "--key",
        "status",
        "--glob",
        "notes/*.md",
    ])
    .unwrap();
    assert!(matches!(parsed.command, CliCommand::BoardProfile { .. }));

    let parsed = Cli::try_parse_from([
        "coresmart",
        "board-profile",
        "select",
        ".",
        "--file",
        "tasks.md",
        "--line",
        "1",
        "--status-header",
        "Status",
        "--title-header",
        "Task",
    ])
    .unwrap();
    assert!(matches!(parsed.command, CliCommand::BoardProfile { .. }));
}

#[test]
fn a_frontmatter_profile_runs_end_to_end_and_writes_nothing_until_apply() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("notes")).unwrap();
    for (name, status) in [("a.md", "open"), ("b.md", "doing"), ("c.md", "done")] {
        fs::write(
            root.join("notes").join(name),
            format!("---\nstatus: {status}\n---\n"),
        )
        .unwrap();
    }
    let data = dir.path().join("CORE-SMART Data");
    let selection = FrontMatterProfileSelection {
        key: "status".to_string(),
        glob: Some("notes/*.md".to_string()),
        title_key: None,
    };
    let manifest = manifest_from_frontmatter_selection(&root, &selection).unwrap();
    save_profile(&root, &data, &profile_text(&manifest).unwrap()).unwrap();
    let resolution = try_resolve_profile(&root, &data).unwrap().unwrap();
    assert_eq!(resolution.state, ProfileState::Active);

    let before = content_snapshot(&root);
    let proposal = coresmart_cli::workflow::propose_status_file(
        &root,
        &data,
        "board-frontmatter",
        "notes/a.md",
        "closed",
        "front-matter review",
        Origin::Human,
    )
    .unwrap();
    assert_eq!(content_snapshot(&root), before);
    reject(&root, &data, &proposal.id).unwrap();
    assert_eq!(content_snapshot(&root), before);

    let proposal = coresmart_cli::workflow::propose_status_file(
        &root,
        &data,
        "board-frontmatter",
        "notes/a.md",
        "closed",
        "front-matter review",
        Origin::Human,
    )
    .unwrap();
    apply(&root, &data, &proposal.id).unwrap();

    assert_eq!(
        fs::read_to_string(root.join("notes/a.md")).unwrap(),
        "---\nstatus: closed\n---\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("notes/b.md")).unwrap(),
        "---\nstatus: doing\n---\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("notes/c.md")).unwrap(),
        "---\nstatus: done\n---\n"
    );
}
