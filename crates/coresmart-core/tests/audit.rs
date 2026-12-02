//! Kernel tests: the audit trail is append-only JSON Lines outside the project.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use coresmart_core::audit::{AuditLog, Event, EventKind, AUDIT_FILE};
use coresmart_core::proposal::{workspace_dir, Origin};
use coresmart_core::Error;
use tempfile::tempdir;

const PROPOSAL_ID: &str = "01K00000000000000000000000";

fn event(kind: EventKind) -> Event {
    Event {
        timestamp: 1_765_000_000_000,
        kind,
        proposal_id: PROPOSAL_ID.to_string(),
        origin: Origin::Ai,
        binding: "decisions".to_string(),
        detail: None,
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

#[test]
fn append_writes_one_complete_json_object_per_line() {
    let dir = tempdir().unwrap();
    let log = AuditLog::new(dir.path().to_path_buf());

    log.append(&event(EventKind::Proposed)).unwrap();
    log.append(&event(EventKind::Applied)).unwrap();

    let text = fs::read_to_string(log.path()).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    let parsed: Vec<Event> = lines
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(parsed[0].kind, EventKind::Proposed);
    assert_eq!(parsed[1].kind, EventKind::Applied);
}

#[test]
fn append_only_adds_to_the_end() {
    let dir = tempdir().unwrap();
    let log = AuditLog::new(dir.path().to_path_buf());
    log.append(&event(EventKind::Proposed)).unwrap();
    let before = fs::read_to_string(log.path()).unwrap();

    log.append(&event(EventKind::Applied)).unwrap();

    let after = fs::read_to_string(log.path()).unwrap();
    assert!(after.starts_with(&before));
    assert_eq!(after.lines().count(), 2);
}

#[test]
fn read_all_returns_events_in_append_order() {
    let dir = tempdir().unwrap();
    let log = AuditLog::new(dir.path().to_path_buf());
    log.append(&event(EventKind::Proposed)).unwrap();
    log.append(&event(EventKind::Stale)).unwrap();

    let events = log.read_all().unwrap();

    assert_eq!(events.len(), 2);
    assert_eq!(events[0].kind, EventKind::Proposed);
    assert_eq!(events[1].kind, EventKind::Stale);
}

#[test]
fn an_empty_log_returns_no_events() {
    let dir = tempdir().unwrap();
    let log = AuditLog::new(dir.path().to_path_buf());
    assert!(log.read_all().unwrap().is_empty());
    assert!(!log.path().exists());
}

#[test]
fn a_corrupt_line_reports_its_line_number() {
    let dir = tempdir().unwrap();
    let log = AuditLog::new(dir.path().to_path_buf());
    fs::write(
        log.path(),
        format!(
            "{}\nnot json\n",
            serde_json::to_string(&event(EventKind::Proposed)).unwrap()
        ),
    )
    .unwrap();

    let error = log.read_all().unwrap_err();
    assert!(matches!(error, Error::AuditDecode { line: 2, .. }));
}

#[test]
fn event_json_carries_identity_without_paths_or_personal_data() {
    let value = serde_json::to_value(event(EventKind::Applied)).unwrap();
    assert_eq!(value["kind"], "applied");
    assert_eq!(value["origin"], "ai");
    assert_eq!(value["proposal_id"], PROPOSAL_ID);
    assert_eq!(value["binding"], "decisions");
    assert!(value.get("path").is_none());
}

#[test]
fn new_event_stamps_the_action() {
    let recorded = Event::new(
        EventKind::Rejected,
        PROPOSAL_ID,
        Origin::Human,
        "current-plan",
        Some("human decision".to_string()),
    );

    assert!(recorded.timestamp >= 1_700_000_000_000);
    assert_eq!(recorded.kind, EventKind::Rejected);
    assert_eq!(recorded.detail.as_deref(), Some("human decision"));
}

#[test]
fn the_log_lives_in_the_data_dir_and_leaves_the_project_untouched() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control")).unwrap();
    let before = snapshot(&root);
    let data = dir.path().join("CORE-SMART Data");
    let log = AuditLog::new(workspace_dir(&data, &root).unwrap());

    assert_eq!(log.path().file_name().unwrap(), AUDIT_FILE);
    assert!(log.path().starts_with(&data));
    log.append(&event(EventKind::Proposed)).unwrap();

    assert_eq!(snapshot(&root), before);
}
