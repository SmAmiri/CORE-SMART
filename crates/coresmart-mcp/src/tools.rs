//! Read-only MCP tools over the generic kernel (ADR-0017).
//!
//! Tool results contain workspace-relative paths only, never the absolute
//! root supplied by the caller (ADR-0008, no personal data in logs).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use coresmart_cli::workflow::{default_data_dir, propose, propose_status, propose_status_file};
use coresmart_core::profile;
use coresmart_core::{list_folders, resolve_bindings, Manifest};
use coresmart_core::{Origin, ProposedEdit};
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolError {
    Unknown(String),
    InvalidArgs(String),
    Read(String),
    Write(String),
}

impl ToolError {
    pub fn message(&self) -> String {
        match self {
            Self::Unknown(name) => format!("Unknown tool: {name}"),
            Self::InvalidArgs(reason) => format!("Invalid arguments: {reason}"),
            Self::Read(reason) => format!("Read failed: {reason}"),
            Self::Write(reason) => format!("Write failed: {reason}"),
        }
    }
}

pub fn list() -> Vec<Value> {
    vec![
        json!({
            "name": "workspace_inspect",
            "description": "Read the manifest and binding summary of a workspace",
            "inputSchema": {
                "type": "object",
                "required": ["root"],
                "properties": {"root": {"type": "string"}}
            }
        }),
        json!({
            "name": "binding_entries",
            "description": "List entries of a folder binding (read-only)",
            "inputSchema": {
                "type": "object",
                "required": ["root", "binding"],
                "properties": {
                    "root": {"type": "string"},
                    "binding": {"type": "string"}
                }
            }
        }),
        json!({
            "name": "create_proposal",
            "description": "Create an AI proposal in the review queue; never applies it",
            "inputSchema": {
                "type": "object",
                "required": ["root", "binding"],
                "properties": {
                    "root": {"type": "string"},
                    "binding": {"type": "string"},
                    "content": {"type": "string"},
                    "row": {"type": "integer", "minimum": 1},
                    "file": {"type": "string"},
                    "value": {"type": "string"},
                    "reason": {"type": "string"},
                    "data_dir": {"type": "string"}
                }
            }
        }),
    ]
}

pub fn call(name: &str, args: &Value) -> Result<Value, ToolError> {
    match name {
        "workspace_inspect" => inspect(args),
        "binding_entries" => entries(args),
        "create_proposal" => create(args),
        other => Err(ToolError::Unknown(other.to_string())),
    }
}

fn root_arg(args: &Value) -> Result<&Path, ToolError> {
    let root = args
        .get("root")
        .and_then(Value::as_str)
        .ok_or_else(|| ToolError::InvalidArgs("root is required".to_string()))?;
    Ok(Path::new(root))
}

fn data_dir_arg(args: &Value) -> PathBuf {
    args.get("data_dir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(default_data_dir)
}

fn manifest(root: &Path, data_dir: &Path) -> Result<Manifest, ToolError> {
    profile::manifest(root, data_dir)
        .map_err(|_| ToolError::Read("manifest or saved profile could not be read".to_string()))
}

fn inspect(args: &Value) -> Result<Value, ToolError> {
    let root = root_arg(args)?;
    let manifest = manifest(root, &data_dir_arg(args))?;
    let resolved = resolve_bindings(root, &manifest)
        .map_err(|_| ToolError::Read("bindings could not be resolved".to_string()))?;
    let exists: HashMap<&str, bool> = resolved
        .iter()
        .map(|binding| (binding.id.as_str(), binding.exists))
        .collect();
    let bindings: Vec<Value> = manifest
        .bindings
        .iter()
        .map(|(id, binding)| {
            let relative = binding
                .file
                .as_deref()
                .or(binding.path.as_deref())
                .unwrap_or("");
            json!({
                "id": id,
                "kind": binding.kind,
                "relative": relative,
                "exists": exists.get(id.as_str()).copied().unwrap_or(false),
            })
        })
        .collect();
    Ok(json!({
        "project": {"name": manifest.project.name, "lang": manifest.project.lang},
        "bindings": bindings,
    }))
}

fn entries(args: &Value) -> Result<Value, ToolError> {
    let root = root_arg(args)?;
    let id = args
        .get("binding")
        .and_then(Value::as_str)
        .ok_or_else(|| ToolError::InvalidArgs("binding is required".to_string()))?;
    let manifest = manifest(root, &data_dir_arg(args))?;
    let binding = manifest
        .bindings
        .get(id)
        .ok_or_else(|| ToolError::InvalidArgs("unknown binding".to_string()))?;
    if binding.kind != "folder" {
        return Err(ToolError::InvalidArgs(
            "binding is not a folder".to_string(),
        ));
    }
    let mut folders = list_folders(root, &manifest)
        .map_err(|_| ToolError::Read("binding entries could not be listed".to_string()))?;
    let items = folders.remove(id).unwrap_or_default();
    let entries: Vec<Value> = items
        .iter()
        .map(|entry| {
            json!({
                "file": entry.file,
                "title": entry.title,
                "date": entry.date,
            })
        })
        .collect();
    Ok(json!({"binding": id, "entries": entries}))
}

fn create(args: &Value) -> Result<Value, ToolError> {
    let root = root_arg(args)?;
    let binding = args
        .get("binding")
        .and_then(Value::as_str)
        .ok_or_else(|| ToolError::InvalidArgs("binding is required".to_string()))?;
    let content = args.get("content").and_then(Value::as_str);
    let file = args.get("file").and_then(Value::as_str);
    let structured = file.is_some()
        || args.get("row").is_some()
        || args.get("value").is_some()
        || args.get("reason").is_some();
    let data_dir = data_dir_arg(args);

    let root_absolute = std::path::absolute(root)
        .map_err(|_| ToolError::InvalidArgs("root must be a valid path".to_string()))?;
    let data_absolute = std::path::absolute(&data_dir)
        .map_err(|_| ToolError::InvalidArgs("data_dir must be a valid path".to_string()))?;
    if data_absolute.starts_with(&root_absolute) {
        return Err(ToolError::InvalidArgs(
            "data_dir must stay outside the workspace".to_string(),
        ));
    }

    let proposal = if structured {
        let value = args.get("value").and_then(Value::as_str).ok_or_else(|| {
            ToolError::InvalidArgs("value is required for a status change".to_string())
        })?;
        let reason = args.get("reason").and_then(Value::as_str).ok_or_else(|| {
            ToolError::InvalidArgs("reason is required for a status change".to_string())
        })?;
        if let Some(file) = file {
            propose_status_file(root, &data_dir, binding, file, value, reason, Origin::Ai)
                .map_err(|error| ToolError::Write(error.to_string()))?
        } else {
            let row = args.get("row").and_then(Value::as_u64).ok_or_else(|| {
                ToolError::InvalidArgs("row or file is required for a status change".to_string())
            })?;
            propose_status(
                root,
                &data_dir,
                binding,
                row as usize,
                value,
                reason,
                Origin::Ai,
            )
            .map_err(|error| ToolError::Write(error.to_string()))?
        }
    } else {
        let content =
            content.ok_or_else(|| ToolError::InvalidArgs("content is required".to_string()))?;
        propose(root, &data_dir, binding, content, Origin::Ai)
            .map_err(|error| ToolError::Write(error.to_string()))?
    };
    let edit_kind = match proposal.edit {
        Some(ProposedEdit::SetCell { .. }) => "set_cell",
        Some(ProposedEdit::SetFrontMatter { .. }) => "set_front_matter",
        None => "content",
    };
    Ok(json!({
        "id": proposal.id,
        "binding": binding,
        "status": "pending",
        "origin": "ai",
        "applied": false,
        "reason": proposal.reason,
        "edit_kind": edit_kind,
    }))
}
