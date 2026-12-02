//! Decision form bridge to the M2 write path.
//!
//! The form only creates proposals (ADR-0008). Apply always goes through the
//! same hash-checked, single-file workflow as the CLI (ADR-0014), and only an
//! explicit human approval reaches it.

use std::fs;
use std::path::Path;

use coresmart_cli::workflow;
use coresmart_core::proposal::{Origin, Proposal};
use coresmart_core::{resolve_bindings, Error, Manifest, Result};
use serde::Serialize;
use ts_rs::TS;

use crate::workspace;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct DecisionTarget {
    pub binding: String,
    pub kind: String,
    pub current: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ProposalView {
    pub id: String,
    pub binding: String,
    pub origin: String,
    pub status: String,
    pub content: String,
    pub base_hash: String,
}

fn view(proposal: &Proposal) -> ProposalView {
    ProposalView {
        id: proposal.id.clone(),
        binding: proposal.binding.clone(),
        origin: format!("{:?}", proposal.origin).to_lowercase(),
        status: format!("{:?}", proposal.status).to_lowercase(),
        content: proposal.content.clone(),
        base_hash: proposal.base_hash.clone(),
    }
}

fn writable(kind: &str, binding: &str) -> Result<()> {
    if kind == "field" || kind == "table" {
        Ok(())
    } else {
        Err(Error::UnsupportedWriteKind {
            id: binding.to_string(),
            kind: kind.to_string(),
        })
    }
}

/// Read the region a human would edit. This never writes into the workspace.
pub fn target(root: &Path, binding_id: &str) -> Result<DecisionTarget> {
    let manifest = Manifest::load(root)?;
    let binding = manifest
        .bindings
        .get(binding_id)
        .ok_or_else(|| Error::UnknownBinding(binding_id.to_string()))?;
    writable(&binding.kind, binding_id)?;

    let resolved = resolve_bindings(root, &manifest)?;
    let found = resolved
        .iter()
        .find(|item| item.id == binding_id)
        .ok_or_else(|| Error::UnknownBinding(binding_id.to_string()))?;
    let bytes =
        fs::read(&found.target).map_err(|source| Error::WriteIo(found.relative.clone(), source))?;
    let text =
        std::str::from_utf8(&bytes).map_err(|_| Error::TargetNotUtf8(found.relative.clone()))?;

    let current = if binding.kind == "field" {
        let label = binding
            .label
            .clone()
            .ok_or_else(|| Error::TargetRegionNotFound("field label".to_string()))?;
        let prefix_mode = binding.match_.as_deref() == Some("prefix");
        text.lines()
            .find(|line| {
                let Some((left, _)) = line.split_once(':') else {
                    return false;
                };
                let left = left.trim();
                if prefix_mode {
                    left.starts_with(&label)
                } else {
                    left == label
                }
            })
            .and_then(|line| line.split_once(':'))
            .map(|(_, value)| value.trim().to_string())
            .ok_or_else(|| Error::TargetRegionNotFound(format!("field `{label}`")))?
    } else {
        let mut last_row = None;
        for line in text.lines().rev() {
            let trimmed = line.trim();
            if !trimmed.starts_with('|') {
                continue;
            }
            if trimmed
                .chars()
                .all(|char| matches!(char, '|' | '-' | ':' | ' ' | '\t'))
            {
                continue;
            }
            last_row = Some(trimmed.trim_matches('|').trim().to_string());
            break;
        }
        last_row.unwrap_or_default()
    };

    Ok(DecisionTarget {
        binding: binding_id.to_string(),
        kind: binding.kind.clone(),
        current,
    })
}

pub fn propose_in(
    root: &Path,
    data_dir: &Path,
    binding: &str,
    content: &str,
) -> Result<ProposalView> {
    let proposal = workflow::propose(root, data_dir, binding, content, Origin::Human)?;
    Ok(view(&proposal))
}

pub fn propose(root: &Path, binding: &str, content: &str) -> Result<ProposalView> {
    propose_in(root, &workspace::data_dir(), binding, content)
}

/// Approve and apply one proposal; errors become stable UI codes.
pub fn approve_in(
    root: &Path,
    data_dir: &Path,
    id: &str,
) -> std::result::Result<ProposalView, &'static str> {
    match workflow::apply(root, data_dir, id) {
        Ok(proposal) => Ok(view(&proposal)),
        Err(Error::StaleHash { .. }) => Err("stale"),
        Err(Error::ProposalNotFound(_)) => Err("not-found"),
        Err(Error::ProposalNotPending(_)) => Err("not-pending"),
        Err(_) => Err("failed"),
    }
}

pub fn approve(root: &Path, id: &str) -> std::result::Result<ProposalView, &'static str> {
    approve_in(root, &workspace::data_dir(), id)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use coresmart_cli::workflow;
    use coresmart_core::proposal::sha256_hex;

    use super::{approve_in, propose_in, target, ProposalView};

    const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"

[project]
name = "Synthetic Project"

[bindings.status]
kind = "field"
file = "control/status.md"
label = "Status"
match = "exact"

[bindings.decisions]
kind = "table"
file = "control/decisions.md"
"#;

    fn fixture() -> PathBuf {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::create_dir_all(root.join("control")).expect("control dir");
        fs::write(root.join("coresmart.toml"), MANIFEST).expect("manifest");
        fs::write(
            root.join("control/status.md"),
            "Note: untouched\nStatus: old\n",
        )
        .expect("status file");
        fs::write(
            root.join("control/decisions.md"),
            "# Decisions\n\n| Date | Decision |\n| --- | --- |\n",
        )
        .expect("decisions file");
        root
    }

    fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            for entry in fs::read_dir(dir).expect("read dir") {
                let entry = entry.expect("entry");
                let path = entry.path();
                let name = path
                    .strip_prefix(base)
                    .expect("relative")
                    .to_string_lossy()
                    .to_string();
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
    fn target_reads_the_current_field_value() {
        let current = target(&fixture(), "status").expect("target");
        assert_eq!(current.kind, "field");
        assert_eq!(current.current, "old");
    }

    #[test]
    fn proposal_is_based_on_the_exact_file_bytes() {
        let root = fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let bytes = fs::read(root.join("control/status.md")).expect("bytes");
        let proposal: ProposalView = propose_in(&root, &data, "status", "new").expect("proposal");

        assert_eq!(proposal.base_hash, sha256_hex(&bytes));
        assert_eq!(proposal.origin, "human");
        assert_eq!(proposal.status, "pending");
        assert_eq!(snapshot(&root)[1].1, bytes);
    }

    #[test]
    fn approval_changes_only_the_target_file() {
        let root = fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let before = snapshot(&root);
        let proposal = propose_in(&root, &data, "status", "approved").expect("proposal");
        let applied = approve_in(&root, &data, &proposal.id).expect("apply");

        assert_eq!(applied.status, "applied");
        let after = snapshot(&root);
        assert_eq!(after.len(), before.len());
        assert_eq!(after[0].0, "control/decisions.md");
        assert_eq!(after[0].1, before[0].1);
        assert!(String::from_utf8_lossy(&after[1].1).contains("Status: approved"));
        assert!(String::from_utf8_lossy(&after[1].1).contains("Note: untouched"));
    }

    #[test]
    fn a_stale_proposal_is_rejected_without_writing() {
        let root = fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let proposal = propose_in(&root, &data, "status", "new").expect("proposal");
        fs::write(
            root.join("control/status.md"),
            "Note: untouched\nStatus: changed\n",
        )
        .expect("external edit");
        let changed = fs::read(root.join("control/status.md")).expect("changed bytes");

        assert_eq!(approve_in(&root, &data, &proposal.id), Err("stale"));
        assert_eq!(
            fs::read(root.join("control/status.md")).expect("after"),
            changed
        );
        let proposals = workflow::list(&root, &data).expect("list");
        assert_eq!(format!("{:?}", proposals[0].status), "Stale");
    }
}
