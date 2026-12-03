//! Read-only MCP tools over the generic kernel (ADR-0017).
//!
//! Tool results contain workspace-relative paths only, never the absolute
//! root supplied by the caller (ADR-0008, no personal data in logs).

use std::collections::HashMap;
use std::path::Path;

use coresmart_core::{list_folders, resolve_bindings, Manifest};
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolError {
    Unknown(String),
    InvalidArgs(String),
    Read(String),
}

impl ToolError {
    pub fn message(&self) -> String {
        match self {
            Self::Unknown(name) => format!("Unknown tool: {name}"),
            Self::InvalidArgs(reason) => format!("Invalid arguments: {reason}"),
            Self::Read(reason) => format!("Read failed: {reason}"),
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
    ]
}

pub fn call(name: &str, args: &Value) -> Result<Value, ToolError> {
    match name {
        "workspace_inspect" => inspect(args),
        "binding_entries" => entries(args),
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

fn manifest(root: &Path) -> Result<Manifest, ToolError> {
    Manifest::try_load(root)
        .map_err(|_| ToolError::Read("manifest could not be read".to_string()))?
        .ok_or_else(|| ToolError::Read("no manifest in workspace".to_string()))
}

fn inspect(args: &Value) -> Result<Value, ToolError> {
    let root = root_arg(args)?;
    let manifest = manifest(root)?;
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
    let manifest = manifest(root)?;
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
