//! Decision form bridge to the M2 write path.
//!
//! The form only creates proposals (ADR-0008). Apply always goes through the
//! same hash-checked, single-file workflow as the CLI (ADR-0014), and only an
//! explicit human approval reaches it.

use std::fs;
use std::path::Path;

use coresmart_cli::workflow;
use coresmart_core::proposal::{Origin, Proposal, ProposedEdit};
use coresmart_core::{
    parse_tables, replace_cell, resolve_bindings, Error, Manifest, Result, STATUS_FIELD,
};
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
    pub reason: String,
    /// Relative file to name in the plain approval confirmation.
    pub file: String,
    /// New value to name in the plain approval confirmation.
    pub value: String,
}

/// Read-only before/after of one status cell, computed with the same helper
/// the writer uses; selecting a value never writes into the workspace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct CellDiffView {
    pub binding: String,
    pub row: usize,
    pub before: String,
    pub after: String,
}

fn view(proposal: &Proposal) -> ProposalView {
    let (file, value) = match &proposal.edit {
        Some(ProposedEdit::SetFrontMatter { file, value, .. }) => (file.clone(), value.clone()),
        Some(ProposedEdit::SetCell { value, .. }) => (String::new(), value.clone()),
        None => (String::new(), proposal.content.trim_end().to_string()),
    };
    ProposalView {
        id: proposal.id.clone(),
        binding: proposal.binding.clone(),
        origin: format!("{:?}", proposal.origin).to_lowercase(),
        status: format!("{:?}", proposal.status).to_lowercase(),
        content: proposal.content.clone(),
        base_hash: proposal.base_hash.clone(),
        reason: proposal.reason.clone(),
        file,
        value,
    }
}

/// Fill in the relative file from the manifest or saved profile in force.
fn view_for(root: &Path, data_dir: &Path, proposal: &Proposal) -> ProposalView {
    let mut result = view(proposal);
    if result.file.is_empty() {
        if let Ok(resolution) = coresmart_core::profile::resolve(root, data_dir) {
            if let Some(binding) = resolution.manifest.bindings.get(&proposal.binding) {
                result.file = binding
                    .file
                    .clone()
                    .or_else(|| binding.path.clone())
                    .unwrap_or_default();
            }
        }
    }
    result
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
    Ok(view_for(root, data_dir, &proposal))
}

pub fn propose(root: &Path, binding: &str, content: &str) -> Result<ProposalView> {
    propose_in(root, &workspace::data_dir(), binding, content)
}

/// Create a human status-cell proposal from a board card; no project write.
pub fn propose_status_in(
    root: &Path,
    data_dir: &Path,
    binding: &str,
    row: usize,
    value: &str,
    reason: &str,
    file: Option<&str>,
) -> Result<ProposalView> {
    let proposal = match file {
        Some(file) => workflow::propose_status_file(
            root,
            data_dir,
            binding,
            file,
            value,
            reason,
            Origin::Human,
        )?,
        None => {
            workflow::propose_status(root, data_dir, binding, row, value, reason, Origin::Human)?
        }
    };
    Ok(view_for(root, data_dir, &proposal))
}

pub fn propose_status(
    root: &Path,
    binding: &str,
    row: usize,
    value: &str,
    reason: &str,
    file: Option<&str>,
) -> Result<ProposalView> {
    propose_status_in(
        root,
        &workspace::data_dir(),
        binding,
        row,
        value,
        reason,
        file,
    )
}

/// Read-only single-cell diff for the selected board card.
pub fn status_preview_in(
    root: &Path,
    data_dir: &Path,
    binding_id: &str,
    row: usize,
    value: &str,
    file: Option<&str>,
) -> Result<CellDiffView> {
    let manifest = coresmart_core::profile::resolve(root, data_dir)?.manifest;
    let binding = manifest
        .bindings
        .get(binding_id)
        .ok_or_else(|| Error::UnknownBinding(binding_id.to_string()))?;
    let columns = binding
        .columns
        .as_ref()
        .ok_or_else(|| Error::TargetRegionNotFound("columns map".to_string()))?;
    let header = columns
        .get(STATUS_FIELD)
        .ok_or_else(|| Error::TargetRegionNotFound("status column".to_string()))?;
    let resolved = resolve_bindings(root, &manifest)?;
    let found = resolved
        .iter()
        .find(|item| item.id == binding_id)
        .ok_or_else(|| Error::UnknownBinding(binding_id.to_string()))?;

    if binding.kind == "frontmatter" {
        let relative =
            file.ok_or_else(|| Error::TargetRegionNotFound("front-matter file".to_string()))?;
        let allowed: Vec<String> = if found.is_folder {
            coresmart_core::listing::list_binding_files(root, binding_id, binding)?
                .into_iter()
                .map(|entry| entry.file)
                .collect()
        } else {
            vec![found.relative.clone()]
        };
        if !allowed.iter().any(|item| item == relative) {
            return Err(Error::TargetRegionNotFound("front-matter file".to_string()));
        }
        let path = coresmart_core::find_path(root, relative).unwrap_or_else(|| root.join(relative));
        let text = fs::read_to_string(&path)
            .map_err(|source| Error::WriteIo(relative.to_string(), source))?;
        let lines = coresmart_core::frontmatter::key_lines(&text, header)?;
        if lines.len() != 1 {
            return Err(Error::AmbiguousRow {
                matches: lines.len(),
            });
        }
        let target = &lines[0];
        let segment = text.split_inclusive('\n').nth(target.index).unwrap_or("");
        let before = segment.trim_end_matches(['\r', '\n']);
        let after = coresmart_core::frontmatter::replace_scalar(before, target, value)
            .ok_or_else(|| Error::TargetRegionNotFound("unsafe front-matter value".to_string()))?;
        return Ok(CellDiffView {
            binding: binding_id.to_string(),
            row: 0,
            before: before.to_string(),
            after,
        });
    }

    if binding.kind != "table" {
        return Err(Error::UnsupportedWriteKind {
            id: binding_id.to_string(),
            kind: binding.kind.clone(),
        });
    }
    let text = fs::read_to_string(&found.target)
        .map_err(|source| Error::WriteIo(found.relative.clone(), source))?;
    let tables = parse_tables(&text);
    let index = binding.index.unwrap_or(0);
    let table = tables
        .get(index)
        .ok_or_else(|| Error::TargetRegionNotFound(format!("table ordinal {index}")))?;
    if row == 0 || row > table.rows.len() {
        return Err(Error::AmbiguousRow { matches: 0 });
    }
    let line_index = table.line + 1 + row;
    let before = text
        .lines()
        .nth(line_index - 1)
        .ok_or(Error::AmbiguousRow { matches: 0 })?;
    let column = table
        .header
        .iter()
        .position(|cell| cell == header)
        .ok_or_else(|| Error::TargetRegionNotFound(format!("header `{header}`")))?;
    let after = replace_cell(before, column, value).ok_or(Error::AmbiguousRow { matches: 1 })?;
    Ok(CellDiffView {
        binding: binding_id.to_string(),
        row,
        before: before.to_string(),
        after,
    })
}

pub fn status_preview(
    root: &Path,
    binding: &str,
    row: usize,
    value: &str,
    file: Option<&str>,
) -> Result<CellDiffView> {
    status_preview_in(root, &workspace::data_dir(), binding, row, value, file)
}

/// Approve and apply one proposal; errors become stable UI codes.
pub fn approve_in(
    root: &Path,
    data_dir: &Path,
    id: &str,
) -> std::result::Result<ProposalView, &'static str> {
    match workflow::apply(root, data_dir, id) {
        Ok(proposal) => Ok(view_for(root, data_dir, &proposal)),
        Err(Error::StaleHash { .. }) => Err("stale"),
        Err(Error::AmbiguousRow { .. }) => Err("ambiguous"),
        Err(Error::ProposalNotFound(_)) => Err("not-found"),
        Err(Error::ProposalNotPending(_)) => Err("not-pending"),
        Err(_) => Err("failed"),
    }
}

pub fn approve(root: &Path, id: &str) -> std::result::Result<ProposalView, &'static str> {
    approve_in(root, &workspace::data_dir(), id)
}

/// Explicit human rejection: only the proposal artifact and audit log change.
pub fn reject_in(
    root: &Path,
    data_dir: &Path,
    id: &str,
) -> std::result::Result<ProposalView, &'static str> {
    match workflow::reject(root, data_dir, id) {
        Ok(proposal) => Ok(view(&proposal)),
        Err(Error::ProposalNotFound(_)) => Err("not-found"),
        Err(Error::ProposalNotPending(_)) => Err("not-pending"),
        Err(_) => Err("failed"),
    }
}

pub fn reject(root: &Path, id: &str) -> std::result::Result<ProposalView, &'static str> {
    reject_in(root, &workspace::data_dir(), id)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use coresmart_cli::workflow;
    use coresmart_core::proposal::{sha256_hex, ProposedEdit};

    use super::{
        approve_in, propose_in, propose_status_in, reject_in, status_preview_in, target,
        ProposalView,
    };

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

    const STATUS_TABLE: &str =
        "| Task | Status |\n| --- | --- |\n| Alpha | open |\n| Beta | done |\n";

    fn status_fixture() -> PathBuf {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::create_dir_all(root.join("control")).expect("control dir");
        let manifest = r#"
schema = "coresmart/workspace@1"

[project]
name = "Synthetic Project"

[bindings.tasks]
kind = "table"
file = "control/tasks.md"
columns = { status = "Status", title = "Task" }
index = 0
"#;
        fs::write(root.join("coresmart.toml"), manifest).expect("manifest");
        fs::write(root.join("control/tasks.md"), STATUS_TABLE).expect("table");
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

    #[test]
    fn a_status_proposal_from_a_board_card_carries_edit_and_reason() {
        let root = status_fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let before = snapshot(&root);

        let proposal = propose_status_in(
            &root,
            &data,
            "tasks",
            1,
            "in progress",
            "board review",
            None,
        )
        .expect("status proposal");

        assert_eq!(proposal.origin, "human");
        assert_eq!(proposal.status, "pending");
        assert_eq!(proposal.reason, "board review");
        let stored = workflow::list(&root, &data).expect("list");
        assert!(matches!(stored[0].edit, Some(ProposedEdit::SetCell { .. })));
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn status_preview_shows_one_row_before_and_after_without_writing() {
        let root = status_fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let before = snapshot(&root);

        let preview = status_preview_in(&root, &data, "tasks", 1, "done", None).expect("preview");

        assert_eq!(preview.before, "| Alpha | open |");
        assert_eq!(preview.after, "| Alpha | done |");
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn approving_a_status_proposal_changes_exactly_one_cell() {
        let root = status_fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let proposal = propose_status_in(
            &root,
            &data,
            "tasks",
            1,
            "in progress",
            "board review",
            None,
        )
        .unwrap();

        let applied = approve_in(&root, &data, &proposal.id).expect("apply");

        assert_eq!(applied.status, "applied");
        assert_eq!(
            fs::read_to_string(root.join("control/tasks.md")).unwrap(),
            "| Task | Status |\n| --- | --- |\n| Alpha | in progress |\n| Beta | done |\n"
        );
    }

    fn frontmatter_fixture() -> PathBuf {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::create_dir_all(root.join("notes")).expect("notes");
        let manifest = r#"
schema = "coresmart/workspace@1"

[project]
name = "Synthetic Project"

[bindings.tasks]
kind = "frontmatter"
file = "notes/task.md"
columns = { status = "status", title = "title" }
"#;
        fs::write(root.join("coresmart.toml"), manifest).expect("manifest");
        fs::write(
            root.join("notes/task.md"),
            "---\ntitle: Alpha\nstatus: open\n---\n",
        )
        .expect("task");
        root
    }

    #[test]
    fn approval_result_names_the_file_and_the_new_value() {
        let root = status_fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let proposal = propose_status_in(
            &root,
            &data,
            "tasks",
            1,
            "in progress",
            "board review",
            None,
        )
        .expect("proposal");
        assert_eq!(proposal.file, "control/tasks.md");
        assert_eq!(proposal.value, "in progress");

        let applied = approve_in(&root, &data, &proposal.id).expect("apply");
        assert_eq!(applied.file, "control/tasks.md");
        assert_eq!(applied.value, "in progress");
    }

    #[test]
    fn frontmatter_status_preview_and_proposal_use_the_value_line() {
        let root = frontmatter_fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let before = snapshot(&root);

        let preview = status_preview_in(&root, &data, "tasks", 0, "done", Some("notes/task.md"))
            .expect("preview");
        assert_eq!(preview.before, "status: open");
        assert_eq!(preview.after, "status: done");
        assert_eq!(snapshot(&root), before);

        let proposal = propose_status_in(
            &root,
            &data,
            "tasks",
            0,
            "done",
            "front-matter review",
            Some("notes/task.md"),
        )
        .expect("proposal");
        assert_eq!(proposal.reason, "front-matter review");
        let stored = workflow::list(&root, &data).expect("list");
        assert!(matches!(
            stored[0].edit,
            Some(ProposedEdit::SetFrontMatter { .. })
        ));
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn rejecting_a_status_proposal_leaves_the_workspace_untouched() {
        let root = status_fixture();
        let data = tempfile::tempdir().expect("temp dir").keep();
        let before = snapshot(&root);
        let proposal =
            propose_status_in(&root, &data, "tasks", 1, "done", "board review", None).unwrap();

        let rejected = reject_in(&root, &data, &proposal.id).expect("reject");

        assert_eq!(rejected.status, "rejected");
        assert_eq!(snapshot(&root), before);
        assert_eq!(approve_in(&root, &data, &proposal.id), Err("not-pending"));
    }
}
