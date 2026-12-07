//! Read-only review queue: proposals and their audit trail.
//!
//! Events and proposal rows never carry local paths or personal data
//! (ADR-0014, ADR-0016); the shell only shows stable ids and binding ids.

use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use coresmart_cli::workflow;
use coresmart_core::proposal::workspace_dir;
use coresmart_core::AuditLog;
use serde::Serialize;
use ts_rs::TS;

use crate::workspace;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ReviewItem {
    pub id: String,
    pub binding: String,
    pub origin: String,
    pub status: String,
    pub created_at: u64,
    pub preview: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct AuditEntry {
    pub timestamp: u64,
    pub kind: String,
    pub proposal_id: String,
    pub origin: String,
    pub binding: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ReviewQueue {
    pub items: Vec<ReviewItem>,
    pub audit: Vec<AuditEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct GitIndicator {
    pub state: String,
    #[ts(type = "number | null")]
    pub last_commit_seconds: Option<u32>,
    pub commit_on_apply: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GitState {
    Clean,
    DirtyOther,
    DirtyTarget,
    NotRepository,
}

fn git_output(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn git_state_in(root: &Path, target: &str) -> GitState {
    let inside = git_output(root, &["rev-parse", "--show-toplevel"]);
    if inside.is_none() {
        return GitState::NotRepository;
    }
    let status =
        git_output(root, &["status", "--porcelain", "--untracked-files=all"]).unwrap_or_default();
    if status.is_empty() {
        return GitState::Clean;
    }
    if target.is_empty() {
        return GitState::DirtyOther;
    }
    let target_dirty = git_output(root, &["status", "--porcelain", "--", target])
        .map(|result| !result.is_empty())
        .unwrap_or(false);
    if target_dirty {
        GitState::DirtyTarget
    } else {
        GitState::DirtyOther
    }
}

fn indicator_in(
    root: &Path,
    data_dir: &Path,
    target: &str,
) -> coresmart_core::Result<GitIndicator> {
    let commit_on_apply = coresmart_core::profile::resolve(root, data_dir)
        .ok()
        .and_then(|resolution| resolution.manifest.extra.get("git").cloned())
        .and_then(|git| git.get("commit_on_apply").and_then(toml::Value::as_bool))
        .unwrap_or(false);
    let state = git_state_in(root, target);
    let last_commit_seconds = if state == GitState::Clean {
        git_output(root, &["log", "-1", "--format=%ct"])
            .and_then(|stamp| stamp.trim().parse::<u64>().ok())
            .map(|stamp| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
                    .saturating_sub(stamp) as u32
            })
    } else {
        None
    };
    Ok(GitIndicator {
        state: match state {
            GitState::Clean => "clean",
            GitState::DirtyOther => "dirty-other",
            GitState::DirtyTarget => "dirty-target",
            GitState::NotRepository => "not-repository",
        }
        .to_string(),
        last_commit_seconds,
        commit_on_apply,
    })
}

fn preview(content: &str) -> String {
    let short: String = content.chars().take(80).collect();
    if content.chars().count() > 80 {
        format!("{short}…")
    } else {
        short
    }
}

pub fn list_in(root: &Path, data_dir: &Path) -> coresmart_core::Result<ReviewQueue> {
    let proposals = workflow::list(root, data_dir)?;
    let events = AuditLog::new(workspace_dir(data_dir, root)?).read_all()?;

    Ok(ReviewQueue {
        items: proposals
            .iter()
            .map(|proposal| ReviewItem {
                id: proposal.id.clone(),
                binding: proposal.binding.clone(),
                origin: format!("{:?}", proposal.origin).to_lowercase(),
                status: format!("{:?}", proposal.status).to_lowercase(),
                created_at: proposal.created_at,
                preview: preview(&proposal.content),
                reason: proposal.reason.clone(),
            })
            .collect(),
        audit: events
            .iter()
            .map(|event| AuditEntry {
                timestamp: event.timestamp,
                kind: format!("{:?}", event.kind).to_lowercase(),
                proposal_id: event.proposal_id.clone(),
                origin: format!("{:?}", event.origin).to_lowercase(),
                binding: event.binding.clone(),
            })
            .collect(),
    })
}

pub fn list(root: &Path) -> coresmart_core::Result<ReviewQueue> {
    list_in(root, &workspace::data_dir())
}

pub fn git_indicator(root: &Path, id: &str) -> coresmart_core::Result<GitIndicator> {
    let data_dir = workspace::data_dir();
    let target = workflow::proposal_target(root, &data_dir, id)?;
    indicator_in(root, &data_dir, &target)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use coresmart_cli::workflow;
    use coresmart_core::proposal::{
        sha256_hex, workspace_dir, Origin, Proposal, ProposedEdit, RowKey, Store,
    };

    use super::list_in;
    use crate::decision::{approve_in, propose_in};

    const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"

[project]
name = "Synthetic Project"

[bindings.status]
kind = "field"
file = "control/status.md"
label = "Status"
match = "exact"
"#;

    fn fixture() -> PathBuf {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::create_dir_all(root.join("control")).expect("control dir");
        fs::write(root.join("coresmart.toml"), MANIFEST).expect("manifest");
        fs::write(root.join("control/status.md"), "Status: old\n").expect("status file");
        root
    }

    fn status_fixture(text: &str) -> PathBuf {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::create_dir_all(root.join("control")).expect("control dir");
        fs::write(
            root.join("coresmart.toml"),
            r#"
schema = "coresmart/workspace@1"

[project]
name = "Synthetic Project"

[bindings.tasks]
kind = "table"
file = "control/tasks.md"
columns = { status = "Status", title = "Task" }
index = 0
"#,
        )
        .expect("manifest");
        fs::write(root.join("control/tasks.md"), text).expect("table");
        root
    }

    #[test]
    fn queue_shows_statuses_origin_and_audit_without_paths() {
        let root = fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let first = propose_in(&root, &data, "status", "approved text").expect("first proposal");
        approve_in(&root, &data, &first.id).expect("apply");
        let second =
            propose_in(&root, &data, "status", "stale candidate").expect("second proposal");
        fs::write(root.join("control/status.md"), "Status: external\n").expect("external edit");
        let _ = approve_in(&root, &data, &second.id);
        propose_in(&root, &data, "status", "still pending").expect("third proposal");

        let queue = list_in(&root, &data).expect("queue");
        let statuses: Vec<&str> = queue
            .items
            .iter()
            .map(|item| item.status.as_str())
            .collect();
        assert!(statuses.contains(&"applied"));
        assert!(statuses.contains(&"pending"));
        assert!(statuses.contains(&"stale"));
        assert!(queue.items.iter().all(|item| item.origin == "human"));

        let kinds: Vec<&str> = queue
            .audit
            .iter()
            .map(|entry| entry.kind.as_str())
            .collect();
        assert!(kinds.contains(&"proposed"));
        assert!(kinds.contains(&"applied"));
        assert!(kinds.contains(&"stale"));

        let raw = serde_json::to_string(&queue).expect("json");
        assert!(!raw.contains(root.to_string_lossy().as_ref()));
        assert!(!raw.contains("status.md"));
    }

    #[test]
    fn dirty_target_file_with_commit_on_apply_keeps_approval_available() {
        let root = fixture();
        let data = tempfile::tempdir().expect("data dir").keep();
        let git = |args: &[&str]| {
            let output = std::process::Command::new("git")
                .args(args)
                .current_dir(&root)
                .output()
                .expect("git command");
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        git(&["init", "-q"]);
        git(&["config", "user.name", "Synthetic"]);
        git(&["config", "user.email", "synthetic@example.invalid"]);
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "initial"]);
        fs::write(
            root.join("coresmart.toml"),
            format!(
                "{}[git]\ncommit_on_apply = true\n\n[bindings.status]{}",
                MANIFEST.split("[bindings.status]").next().unwrap(),
                MANIFEST.split("[bindings.status]").nth(1).unwrap()
            ),
        )
        .expect("enable apply commit");
        git(&["add", "coresmart.toml"]);
        git(&["commit", "-q", "-m", "enable apply commit"]);
        fs::write(root.join("control/status.md"), "Status: external edit\n").expect("target edit");
        let proposal = propose_in(&root, &data, "status", "approved").expect("proposal");
        let proposal_file = "control/status.md";
        let before = fs::read(root.join(proposal_file)).expect("target before");

        let target = workflow::proposal_target(&root, &data, &proposal.id).expect("target");
        let state = super::git_state_in(&root, &target);
        let indicator = super::indicator_in(&root, &data, &target).expect("indicator");

        assert_eq!(target, proposal_file);
        assert_eq!(state, super::GitState::DirtyTarget);
        assert!(indicator.commit_on_apply);
        assert_eq!(proposal.status, "pending");
        assert_eq!(
            fs::read(root.join(proposal_file)).expect("target after"),
            before
        );
        assert_eq!(
            git_output(&root, &["rev-list", "--count", "HEAD"]).trim(),
            "2"
        );
    }

    fn git_output(root: &std::path::Path, args: &[&str]) -> String {
        let output = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git output");
        assert!(output.status.success());
        String::from_utf8_lossy(&output.stdout).to_string()
    }

    #[test]
    fn git_indicator_distinguishes_all_four_repository_states_using_synthetic_fixtures() {
        let root = fixture();
        let data = tempfile::tempdir().expect("data dir").keep();
        let run_git = |args: &[&str]| {
            let output = std::process::Command::new("git")
                .args(args)
                .current_dir(&root)
                .output()
                .expect("git command");
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.name", "Synthetic"]);
        run_git(&["config", "user.email", "synthetic@example.invalid"]);
        run_git(&["add", "."]);
        run_git(&["commit", "-q", "-m", "initial"]);

        let clean = super::indicator_in(&root, &data, "control/status.md").expect("clean state");
        assert_eq!(clean.state, "clean");
        assert!(clean.last_commit_seconds.is_some());

        fs::write(root.join("control/other.md"), "untracked\n").expect("other change");
        let other = super::indicator_in(&root, &data, "control/status.md").expect("other state");
        assert_eq!(other.state, "dirty-other");
        assert!(other.last_commit_seconds.is_none());

        fs::remove_file(root.join("control/other.md")).expect("remove other change");
        fs::write(root.join("control/status.md"), "Status: changed\n").expect("target change");
        let target = super::indicator_in(&root, &data, "control/status.md").expect("target state");
        assert_eq!(target.state, "dirty-target");

        let outside = tempfile::tempdir().expect("outside folder");
        let outside_data = tempfile::tempdir().expect("outside data");
        fs::write(outside.path().join("file.md"), "content\n").expect("outside file");
        let not_repo = super::indicator_in(outside.path(), outside_data.path(), "file.md")
            .expect("not repository");
        assert_eq!(not_repo.state, "not-repository");
        assert_eq!(not_repo.last_commit_seconds, None);
    }

    #[test]
    fn an_empty_workspace_has_an_empty_queue() {
        let root = fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let queue = list_in(&root, &data).expect("queue");
        assert!(queue.items.is_empty());
        assert!(queue.audit.is_empty());
    }

    #[test]
    fn queue_shows_reason_ambiguous_and_rejected_without_paths() {
        let text = "| Task | Status |\n| --- | --- |\n| Alpha | open |\n| Alpha | open |\n";
        let root = status_fixture(text);
        let data = tempfile::tempdir().expect("temp dir").keep();
        // Two identical rows cannot be proposed by M9.3; an externally crafted
        // proposal with that key must still end as ambiguous on apply.
        let bytes = fs::read(root.join("control/tasks.md")).expect("bytes");
        let reason_proposal = Proposal::new_set_cell(
            Origin::Human,
            "tasks",
            "done",
            sha256_hex(&bytes),
            ProposedEdit::SetCell {
                binding: "tasks".to_string(),
                index: 0,
                header: "Status".to_string(),
                key: RowKey {
                    hash: coresmart_core::row_hash("| Alpha | open |"),
                    id: None,
                },
                value: "done".to_string(),
            },
            "board review",
        );
        Store::new(workspace_dir(&data, &root).expect("workspace"))
            .create(&reason_proposal)
            .expect("store");
        let _ = approve_in(&root, &data, &reason_proposal.id);
        let rejected = Proposal::new_set_cell(
            Origin::Human,
            "tasks",
            "done",
            sha256_hex(&bytes),
            ProposedEdit::SetCell {
                binding: "tasks".to_string(),
                index: 0,
                header: "Status".to_string(),
                key: RowKey {
                    hash: coresmart_core::row_hash("| Alpha | open |"),
                    id: None,
                },
                value: "done".to_string(),
            },
            "second review",
        );
        Store::new(workspace_dir(&data, &root).expect("workspace"))
            .create(&rejected)
            .expect("store");
        workflow::reject(&root, &data, &rejected.id).expect("reject");

        let queue = list_in(&root, &data).expect("queue");
        assert!(queue
            .items
            .iter()
            .any(|item| item.reason == "board review" && item.status == "ambiguous"));
        assert!(queue.items.iter().any(|item| item.status == "rejected"));
        let kinds: Vec<&str> = queue
            .audit
            .iter()
            .map(|entry| entry.kind.as_str())
            .collect();
        assert!(kinds.contains(&"ambiguous"));
        assert!(kinds.contains(&"rejected"));
        let raw = serde_json::to_string(&queue).expect("json");
        assert!(!raw.contains(root.to_string_lossy().as_ref()));
        assert!(!raw.contains("tasks.md"));
    }
}
