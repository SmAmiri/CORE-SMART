//! Read-only decision memory over the bound decisions slot (M7.3).

use std::fs;
use std::path::Path;

use crate::error::Result;
use crate::manifest::Manifest;
use crate::table::parse_all;
use crate::unicode::find_path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionRecord {
    pub id: String,
    pub relative: String,
    pub title: String,
    pub detail: String,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionMemoryView {
    pub state: String,
    pub records: Vec<DecisionRecord>,
}

fn empty(state: &str) -> DecisionMemoryView {
    DecisionMemoryView {
        state: state.to_string(),
        records: Vec::new(),
    }
}

/// Read decisions from a table or a plain text binding; never writes.
pub fn build(root: &Path, manifest: &Manifest) -> Result<DecisionMemoryView> {
    let Some((id, binding)) = manifest
        .bindings
        .iter()
        .find(|(id, _)| *id == "decisions" || *id == "decision")
    else {
        return Ok(empty("missing-binding"));
    };
    let Some(relative) = binding.file.as_deref() else {
        return Ok(empty("missing-binding"));
    };
    let target = find_path(root, relative).unwrap_or_else(|| root.join(relative));
    if !target.is_file() {
        return Ok(empty("missing-file"));
    }
    let text = fs::read_to_string(&target).map_err(|source| crate::error::Error::EntryRead {
        path: relative.to_string(),
        source,
    })?;
    let mut records = Vec::new();
    let tables = parse_all(&text);
    if tables.is_empty() {
        let mut lines = text.lines();
        if let Some(title) = lines.next() {
            if !title.trim().is_empty() {
                records.push(DecisionRecord {
                    id: format!("{id}:1"),
                    relative: relative.to_string(),
                    title: title.trim().to_string(),
                    detail: lines.collect::<Vec<_>>().join(" ").trim().to_string(),
                    line: 1,
                });
            }
        }
    } else {
        for table in tables {
            for (index, row) in table.rows.iter().enumerate() {
                let title = row.first().cloned().unwrap_or_default();
                if title.trim().is_empty() {
                    continue;
                }
                records.push(DecisionRecord {
                    id: format!("{id}:{}", table.line + index + 2),
                    relative: relative.to_string(),
                    title,
                    detail: row.iter().skip(1).cloned().collect::<Vec<_>>().join(" · "),
                    line: table.line + index + 2,
                });
            }
        }
    }
    let state = if records.is_empty() { "empty" } else { "valid" };
    Ok(DecisionMemoryView {
        state: state.to_string(),
        records,
    })
}
