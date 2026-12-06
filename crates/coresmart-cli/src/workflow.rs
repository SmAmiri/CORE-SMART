//! CLI workflows for the M2 write path: propose, apply and list.
//!
//! Every proposal and audit entry is written in CORE-SMART's data directory,
//! never in the project. Applying a proposal is always an explicit human
//! action and only the target file may enter a git commit (ADR-0014).

use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::audit::{AuditLog, Event, EventKind};
use coresmart_core::proposal::{
    sha256_hex, workspace_dir, Origin, Proposal, ProposedEdit, RowId, RowKey, Status, Store,
};
use coresmart_core::{
    parse_tables, profile, resolve_bindings, row_hash, writer, Edit, Error, FieldMatch, Manifest,
    ResolvedBinding, Result, STATUS_FIELD,
};

use crate::git;

/// Resolve the application data directory: explicit override, then XDG, then HOME.
pub fn default_data_dir() -> PathBuf {
    if let Some(value) = std::env::var_os("CORESMART_DATA_DIR") {
        return PathBuf::from(value);
    }
    if let Some(value) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(value).join("CORE-SMART Data");
    }
    if let Some(value) = std::env::var_os("HOME") {
        return PathBuf::from(value).join(".local/share/CORE-SMART Data");
    }
    PathBuf::from("CORE-SMART Data")
}

fn prepare(
    root: &Path,
    data_dir: &Path,
) -> Result<(Manifest, Vec<ResolvedBinding>, Store, AuditLog)> {
    let resolution = profile::resolve(root, data_dir)?;
    resolution.writable()?;
    let manifest = resolution.manifest;
    let bindings = resolve_bindings(root, &manifest)?;
    let workspace = workspace_dir(data_dir, root)?;
    Ok((
        manifest,
        bindings,
        Store::new(workspace.clone()),
        AuditLog::new(workspace),
    ))
}

fn find_binding<'a>(bindings: &'a [ResolvedBinding], id: &str) -> Result<&'a ResolvedBinding> {
    bindings
        .iter()
        .find(|binding| binding.id == id)
        .ok_or_else(|| Error::UnknownBinding(id.to_string()))
}

fn entry_index(manifest: &Manifest, id: &str) -> Result<usize> {
    manifest
        .bindings
        .get(id)
        .and_then(|entry| entry.index)
        .ok_or_else(|| Error::TargetRegionNotFound("table index".to_string()))
}

fn edit_detail(proposal: &Proposal) -> Option<String> {
    proposal
        .edit
        .as_ref()
        .map(|ProposedEdit::SetCell { header, .. }| format!("kind=set-cell status={header}"))
}

fn git_bool(manifest: &Manifest, key: &str) -> bool {
    manifest
        .extra
        .get("git")
        .and_then(|value| value.get(key))
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

fn git_string(manifest: &Manifest, key: &str, fallback: &str) -> String {
    manifest
        .extra
        .get("git")
        .and_then(|value| value.get(key))
        .and_then(|value| value.as_str())
        .unwrap_or(fallback)
        .to_string()
}

/// Create a proposal against the exact bytes currently in the target file.
pub fn propose(
    root: &Path,
    data_dir: &Path,
    binding_id: &str,
    content: &str,
    origin: Origin,
) -> Result<Proposal> {
    let (_manifest, bindings, store, audit) = prepare(root, data_dir)?;
    let binding = find_binding(&bindings, binding_id)?;
    if binding.kind != "field" && binding.kind != "table" {
        return Err(Error::UnsupportedWriteKind {
            id: binding_id.to_string(),
            kind: binding.kind.clone(),
        });
    }
    let bytes = fs::read(&binding.target)
        .map_err(|source| Error::WriteIo(binding.relative.clone(), source))?;
    let proposal = Proposal::new(origin, binding_id, content, sha256_hex(&bytes));
    store.create(&proposal)?;
    audit.append(&Event::new(
        EventKind::Proposed,
        proposal.id.clone(),
        origin,
        binding_id,
        None,
    ))?;
    Ok(proposal)
}

/// Propose a status-cell change on one existing row without writing the project.
pub fn propose_status(
    root: &Path,
    data_dir: &Path,
    binding_id: &str,
    row: usize,
    value: &str,
    reason: &str,
    origin: Origin,
) -> Result<Proposal> {
    if reason.trim().is_empty() {
        return Err(Error::MissingReason);
    }
    let (manifest, bindings, store, audit) = prepare(root, data_dir)?;
    let binding = find_binding(&bindings, binding_id)?;
    if binding.kind != "table" {
        return Err(Error::UnsupportedWriteKind {
            id: binding_id.to_string(),
            kind: binding.kind.clone(),
        });
    }
    let entry = manifest
        .bindings
        .get(binding_id)
        .ok_or_else(|| Error::UnknownBinding(binding_id.to_string()))?;
    let columns = entry
        .columns
        .as_ref()
        .ok_or_else(|| Error::TargetRegionNotFound("columns map".to_string()))?;
    let header = columns
        .get(STATUS_FIELD)
        .ok_or_else(|| Error::TargetRegionNotFound("status column".to_string()))?;
    let bytes = fs::read(&binding.target)
        .map_err(|source| Error::WriteIo(binding.relative.clone(), source))?;
    let text =
        std::str::from_utf8(&bytes).map_err(|_| Error::TargetNotUtf8(binding.relative.clone()))?;
    let tables = parse_tables(text);
    let index = entry.index.unwrap_or(0);
    let table = tables
        .get(index)
        .ok_or_else(|| Error::TargetRegionNotFound(format!("table ordinal {index}")))?;
    if row == 0 || row > table.rows.len() {
        return Err(Error::AmbiguousRow { matches: 0 });
    }
    let source_line = table.line + 1 + row;
    let raw = text.lines().nth(source_line - 1).unwrap_or("");
    let id = columns
        .get("id")
        .and_then(|id_header| {
            table
                .header
                .iter()
                .position(|cell| cell == id_header)
                .map(|position| (id_header, position))
        })
        .and_then(|(id_header, position)| {
            table
                .rows
                .get(row - 1)
                .and_then(|cells| cells.get(position))
                .map(|value| RowId {
                    header: id_header.clone(),
                    value: value.clone(),
                })
        });
    let key = RowKey {
        hash: row_hash(raw),
        id,
    };
    let matches = (0..table.rows.len())
        .filter(|offset| {
            let line = text.lines().nth(table.line + 1 + *offset).unwrap_or("");
            if row_hash(line) != key.hash {
                return false;
            }
            key.id.as_ref().is_none_or(|id| {
                table
                    .header
                    .iter()
                    .position(|cell| cell == &id.header)
                    .and_then(|position| table.rows[*offset].get(position))
                    == Some(&id.value)
            })
        })
        .count();
    if matches != 1 {
        return Err(Error::AmbiguousRow { matches });
    }
    let edit = ProposedEdit::SetCell {
        binding: binding_id.to_string(),
        index,
        header: header.clone(),
        key,
        value: value.to_string(),
    };
    let proposal =
        Proposal::new_set_cell(origin, binding_id, value, sha256_hex(&bytes), edit, reason);
    store.create(&proposal)?;
    audit.append(&Event::new(
        EventKind::Proposed,
        proposal.id.clone(),
        origin,
        binding_id,
        Some(format!("kind=set-cell status={header}")),
    ))?;
    Ok(proposal)
}

fn edit_for(manifest: &Manifest, proposal: &Proposal) -> Result<Edit> {
    let binding = manifest
        .bindings
        .get(&proposal.binding)
        .ok_or_else(|| Error::UnknownBinding(proposal.binding.clone()))?;
    let value = proposal.content.trim_end().to_string();
    if let Some(ProposedEdit::SetCell {
        binding: target,
        index,
        header,
        key,
        value: cell,
    }) = &proposal.edit
    {
        if target != &proposal.binding || binding.kind != "table" {
            return Err(Error::TargetRegionNotFound("set-cell binding".to_string()));
        }
        let columns = binding
            .columns
            .as_ref()
            .ok_or_else(|| Error::TargetRegionNotFound("columns map".to_string()))?;
        let resolved = columns
            .get(STATUS_FIELD)
            .ok_or_else(|| Error::TargetRegionNotFound("status column".to_string()))?;
        if header != resolved || entry_index(manifest, &proposal.binding)? != *index {
            return Err(Error::TargetRegionNotFound(
                "status header or table index".to_string(),
            ));
        }
        if value != *cell {
            return Err(Error::EditDisagreement);
        }
        return Ok(Edit::SetCell {
            index: *index,
            header: header.clone(),
            key: key.clone(),
            value: cell.clone(),
        });
    }
    match binding.kind.as_str() {
        "table" => Ok(Edit::AppendRow { row: value }),
        "field" => {
            let label = binding
                .label
                .clone()
                .ok_or_else(|| Error::TargetRegionNotFound("field label".to_string()))?;
            let match_mode = if binding.match_.as_deref() == Some("prefix") {
                FieldMatch::Prefix
            } else {
                FieldMatch::Exact
            };
            Ok(Edit::Field {
                label,
                value,
                match_mode,
            })
        }
        kind => Err(Error::UnsupportedWriteKind {
            id: proposal.binding.clone(),
            kind: kind.to_string(),
        }),
    }
}

/// Apply an approved proposal: write, record the outcome, optionally commit one file.
pub fn apply(root: &Path, data_dir: &Path, id: &str) -> Result<Proposal> {
    let (manifest, bindings, store, audit) = prepare(root, data_dir)?;
    let mut proposal = store
        .get(id)?
        .ok_or_else(|| Error::ProposalNotFound(id.to_string()))?;
    if proposal.status != Status::Pending {
        return Err(Error::ProposalNotPending(id.to_string()));
    }
    let target = find_binding(&bindings, &proposal.binding)?;
    let edit = edit_for(&manifest, &proposal)?;

    match writer::apply(root, &target.relative, &proposal.base_hash, &edit) {
        Ok(()) => {
            proposal.status = Status::Applied;
            store.save(&proposal)?;
            audit.append(&Event::new(
                EventKind::Applied,
                proposal.id.clone(),
                proposal.origin,
                proposal.binding.clone(),
                None,
            ))?;
            if git_bool(&manifest, "commit_on_apply") {
                let prefix = git_string(&manifest, "message_prefix", "coresmart: ");
                git::commit_single_file(
                    root,
                    &target.relative,
                    &format!("{prefix}apply {}", proposal.id),
                )?;
            }
            Ok(proposal)
        }
        Err(error @ Error::StaleHash { .. }) => {
            proposal.mark_stale();
            store.save(&proposal)?;
            audit.append(&Event::new(
                EventKind::Stale,
                proposal.id.clone(),
                proposal.origin,
                proposal.binding.clone(),
                None,
            ))?;
            Err(error)
        }
        Err(error @ Error::AmbiguousRow { .. }) => {
            proposal.mark_ambiguous();
            store.save(&proposal)?;
            let detail = edit_detail(&proposal).unwrap_or_else(|| "kind=set-cell".to_string());
            audit.append(&Event::new(
                EventKind::Ambiguous,
                proposal.id.clone(),
                proposal.origin,
                proposal.binding.clone(),
                Some(detail),
            ))?;
            Err(error)
        }
        Err(error) => Err(error),
    }
}

/// Explicit human rejection: change only the proposal artifact and audit log.
pub fn reject(root: &Path, data_dir: &Path, id: &str) -> Result<Proposal> {
    let (_manifest, _bindings, store, audit) = prepare(root, data_dir)?;
    let mut proposal = store
        .get(id)?
        .ok_or_else(|| Error::ProposalNotFound(id.to_string()))?;
    if proposal.status != Status::Pending {
        return Err(Error::ProposalNotPending(id.to_string()));
    }
    proposal.status = Status::Rejected;
    store.save(&proposal)?;
    let detail = edit_detail(&proposal);
    audit.append(&Event::new(
        EventKind::Rejected,
        proposal.id.clone(),
        proposal.origin,
        proposal.binding.clone(),
        detail,
    ))?;
    Ok(proposal)
}

/// List stored proposals, oldest first.
pub fn list(root: &Path, data_dir: &Path) -> Result<Vec<Proposal>> {
    let (_manifest, _bindings, store, _audit) = prepare(root, data_dir)?;
    store.list()
}
