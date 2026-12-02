//! Safe path handling and binding resolution.
//!
//! Opening a workspace only *reads* it: existence checks are the only file
//! system access performed here (ADR-0006, zero footprint).

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::manifest::Manifest;

/// Validate one path declaration. Paths must be relative, use `/` as the
/// separator, and contain no `..`, empty segments or backslashes. Unicode
/// paths (e.g. a project that uses RTL file names) are fully supported.
pub fn ensure_entity_path(id: &str, relative: &str) -> Result<()> {
    let unsafe_path = relative.is_empty()
        || relative.starts_with('/')
        || relative.contains('\\')
        || relative
            .split('/')
            .any(|segment| segment == ".." || segment.is_empty());
    if unsafe_path {
        return Err(Error::UnsafeBindingPath {
            id: id.to_string(),
            path: relative.to_string(),
        });
    }
    Ok(())
}

/// A resolved binding: stable id + target path + existence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedBinding {
    pub id: String,
    pub kind: String,
    /// The declared relative path (`file` or `path`).
    pub relative: String,
    /// Absolute target inside the workspace.
    pub target: PathBuf,
    pub is_folder: bool,
    pub exists: bool,
    /// Diagnostics for this binding (e.g. unknown declared keys).
    pub warnings: Vec<String>,
}

/// Resolve every declared binding against `root`. Never writes anything.
pub fn resolve_bindings(root: &Path, manifest: &Manifest) -> Result<Vec<ResolvedBinding>> {
    let mut resolved = Vec::new();
    for (id, binding) in &manifest.bindings {
        let (relative, is_folder) = match (&binding.file, &binding.path) {
            (Some(file), None) => (file.as_str(), false),
            (None, Some(path)) => (path.as_str(), true),
            // Already rejected by `Manifest::validate`.
            _ => continue,
        };
        // Resolve the declared path under NFC equivalence (spec rule): a file
        // stored in a different Unicode normalisation form than the manifest
        // declares must still resolve. Falls back to the declared join so the
        // caller can report a clean "missing" target.
        let target =
            crate::unicode::find_path(root, relative).unwrap_or_else(|| root.join(relative));
        let exists = if is_folder {
            target.is_dir()
        } else {
            target.is_file()
        };
        let mut warnings = Vec::new();
        if !binding.extra.is_empty() {
            let keys: Vec<String> = binding.extra.keys().cloned().collect();
            warnings.push(format!(
                "unchecked key(s) in binding `{id}`: {}",
                keys.join(", ")
            ));
        }
        resolved.push(ResolvedBinding {
            id: id.clone(),
            kind: binding.kind.clone(),
            relative: relative.to_string(),
            target,
            is_folder,
            exists,
            warnings,
        });
    }
    resolved.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(resolved)
}
