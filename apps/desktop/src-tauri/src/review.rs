//! Read-only review queue: proposals and their audit trail.
//!
//! Events and proposal rows never carry local paths or personal data
//! (ADR-0014, ADR-0016); the shell only shows stable ids and binding ids.

use std::path::Path;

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
