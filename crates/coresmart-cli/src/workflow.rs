//! CLI workflows for the M2 write path: propose, apply and list.
//!
//! Every proposal and audit entry is written in CORE-SMART's data directory,
//! never in the project. Applying a proposal is always an explicit human
//! action and only the target file may enter a git commit (ADR-0014).

use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::audit::{AuditLog, Event, EventKind};
use coresmart_core::proposal::{sha256_hex, workspace_dir, Origin, Proposal, Status, Store};
use coresmart_core::{
    resolve_bindings, writer, Edit, Error, FieldMatch, Manifest, ResolvedBinding, Result,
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
    let manifest = Manifest::load(root)?;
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

fn edit_for(manifest: &Manifest, proposal: &Proposal) -> Result<Edit> {
    let binding = manifest
        .bindings
        .get(&proposal.binding)
        .ok_or_else(|| Error::UnknownBinding(proposal.binding.clone()))?;
    let value = proposal.content.trim_end().to_string();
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
        Err(error) => Err(error),
    }
}

/// List stored proposals, oldest first.
pub fn list(root: &Path, data_dir: &Path) -> Result<Vec<Proposal>> {
    let (_manifest, _bindings, store, _audit) = prepare(root, data_dir)?;
    store.list()
}
