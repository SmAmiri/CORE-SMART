//! Read-only listing of folder bindings.
//!
//! A folder binding declares a path and a glob. Matching files are returned
//! in sorted order with the small scalar front matter fields needed by hub
//! views. Nothing in the workspace is modified (ADR-0006).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::error::{Error, Result};
use crate::manifest::{Binding, Manifest};
use crate::unicode::find_path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderEntry {
    /// Workspace-relative path with forward slashes.
    pub file: String,
    pub title: Option<String>,
    pub date: Option<String>,
}

/// List every folder binding of a manifest, keyed by binding id.
pub fn list_folders(
    root: &Path,
    manifest: &Manifest,
) -> Result<BTreeMap<String, Vec<FolderEntry>>> {
    let mut out = BTreeMap::new();
    for (id, binding) in &manifest.bindings {
        if binding.kind == "folder" {
            out.insert(id.clone(), list_folder(root, id, binding)?);
        }
    }
    Ok(out)
}

/// List the files of any binding that declares a folder `path` and `glob`.
/// Used by front-matter boards as well as folder bindings; read-only.
pub fn list_binding_files(root: &Path, id: &str, binding: &Binding) -> Result<Vec<FolderEntry>> {
    list_folder(root, id, binding)
}

fn list_folder(root: &Path, id: &str, binding: &Binding) -> Result<Vec<FolderEntry>> {
    let Some(relative) = binding.path.as_deref() else {
        return Ok(Vec::new());
    };
    let folder = find_path(root, relative).unwrap_or_else(|| root.join(relative));
    if !folder.is_dir() {
        return Ok(Vec::new());
    }

    let pattern = binding.glob.as_deref().unwrap_or("*");
    let full_pattern = folder.join(pattern).to_string_lossy().into_owned();
    let options = glob::MatchOptions {
        case_sensitive: true,
        require_literal_separator: true,
        require_literal_leading_dot: false,
    };
    let paths = glob::glob_with(&full_pattern, options).map_err(|err| Error::InvalidGlob {
        id: id.to_string(),
        pattern: pattern.to_string(),
        reason: err.to_string(),
    })?;

    let mut entries = Vec::new();
    for item in paths {
        let path = item.map_err(|err| Error::GlobWalk {
            id: id.to_string(),
            reason: err.to_string(),
        })?;
        if !path.is_file() {
            continue;
        }
        let file = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let text = fs::read_to_string(&path).map_err(|source| Error::EntryRead {
            path: file.clone(),
            source,
        })?;
        // A malformed block only loses the optional title/date peek; the
        // board reports the explicit state for that file.
        let front_matter = crate::frontmatter::parse(&text).unwrap_or_default();
        entries.push(FolderEntry {
            file,
            title: front_matter.get("title").map(str::to_string),
            date: front_matter.get("date").map(str::to_string),
        });
    }
    entries.sort_by(|left, right| left.file.cmp(&right.file));
    Ok(entries)
}
