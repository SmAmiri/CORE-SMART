//! Read-only task board projection over a table binding.
//!
//! A board is a projection, never a source of truth (ADR-0005). Columns and
//! cards are derived from the manifest columns map and the bound Markdown
//! table. Nothing is written into the workspace (ADR-0006).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::error::Result;
use crate::manifest::Manifest;
use crate::paths::{resolve_bindings, ResolvedBinding};

/// Canonical entity field used for board columns.
pub const STATUS_FIELD: &str = "status";
/// Preferred canonical entity field used for card titles.
pub const TITLE_FIELD: &str = "title";
/// Fallback column label when a row has no status value.
pub const UNKNOWN_STATUS: &str = "unknown";

/// Explicit state of a board projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardState {
    Valid,
    Empty,
    MissingBinding,
    MissingFile,
    MissingStatusMapping,
    MalformedTable,
    UnreadableFile,
    AmbiguousBinding,
    AmbiguousStatusMapping,
}

impl BoardState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Empty => "empty",
            Self::MissingBinding => "missing-binding",
            Self::MissingFile => "missing-file",
            Self::MissingStatusMapping => "missing-status-mapping",
            Self::MalformedTable => "malformed-table",
            Self::UnreadableFile => "unreadable-file",
            Self::AmbiguousBinding => "ambiguous-binding",
            Self::AmbiguousStatusMapping => "ambiguous-status-mapping",
        }
    }
}

/// One card in a board column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardCard {
    pub id: String,
    pub title: String,
    pub status: String,
    pub relative: String,
    pub row: usize,
}

/// One board column, derived from a distinct status value in the data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardColumn {
    pub status: String,
    pub cards: Vec<BoardCard>,
}

/// A complete, read-only board projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardView {
    pub binding: String,
    pub state: BoardState,
    pub columns: Vec<BoardColumn>,
    pub diagnostics: Vec<String>,
    pub total: usize,
}

impl BoardView {
    fn diagnostic(binding: &str, state: BoardState, diagnostics: Vec<String>) -> Self {
        Self {
            binding: binding.to_string(),
            state,
            columns: Vec::new(),
            diagnostics,
            total: 0,
        }
    }
}

fn split_cells(line: &str) -> Vec<String> {
    let trimmed = line.trim().trim_start_matches('|').trim_end_matches('|');
    trimmed
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

fn is_separator(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with('|')
        && trimmed.ends_with('|')
        && trimmed.contains('-')
        && trimmed.chars().all(is_separator_char)
}

fn is_separator_char(value: char) -> bool {
    matches!(value, '|' | '-' | ':' | ' ' | '\t')
}

fn parse_table(text: &str) -> Option<(Vec<String>, Vec<Vec<String>>)> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.trim_start().starts_with('|'))?;
    let separator = lines.get(start + 1).copied()?;
    if !is_separator(separator) {
        return None;
    }
    let header = split_cells(lines[start]);
    if header.is_empty() || header.iter().all(|cell| cell.is_empty()) {
        return None;
    }
    let mut rows = Vec::new();
    for line in lines.iter().skip(start + 2) {
        if !line.trim_start().starts_with('|') {
            break;
        }
        rows.push(split_cells(line));
    }
    Some((header, rows))
}

fn candidate(binding: &ResolvedBinding, manifest: &Manifest) -> bool {
    if binding.kind != "table" {
        return false;
    }
    manifest
        .bindings
        .get(&binding.id)
        .is_some_and(|entry| entry.columns.is_some())
}

/// Build a board from the single table binding that maps a status field.
pub fn build(root: &Path, manifest: &Manifest) -> Result<BoardView> {
    let resolved = resolve_bindings(root, manifest)?;
    let tables: Vec<&ResolvedBinding> = resolved
        .iter()
        .filter(|binding| candidate(binding, manifest))
        .collect();
    let with_status: Vec<&ResolvedBinding> = tables
        .iter()
        .copied()
        .filter(|binding| {
            manifest
                .bindings
                .get(&binding.id)
                .and_then(|entry| entry.columns.as_ref())
                .is_some_and(|columns| columns.contains_key(STATUS_FIELD))
        })
        .collect();

    if with_status.is_empty() && tables.is_empty() {
        return Ok(BoardView::diagnostic(
            "",
            BoardState::MissingBinding,
            Vec::new(),
        ));
    }
    if with_status.is_empty() {
        return Ok(BoardView::diagnostic(
            &tables[0].id,
            BoardState::MissingStatusMapping,
            Vec::new(),
        ));
    }
    let candidates = with_status;
    if candidates.len() > 1 {
        let ids: Vec<String> = candidates.iter().map(|item| item.id.clone()).collect();
        return Ok(BoardView::diagnostic(
            "",
            BoardState::AmbiguousBinding,
            vec![format!("candidate bindings: {}", ids.join(", "))],
        ));
    }

    let binding = candidates[0];
    if !binding.exists {
        return Ok(BoardView::diagnostic(
            &binding.id,
            BoardState::MissingFile,
            Vec::new(),
        ));
    }
    let text = match fs::read_to_string(&binding.target) {
        Ok(text) => text,
        Err(_) => {
            return Ok(BoardView::diagnostic(
                &binding.id,
                BoardState::UnreadableFile,
                Vec::new(),
            ));
        }
    };
    let columns = manifest
        .bindings
        .get(&binding.id)
        .and_then(|entry| entry.columns.as_ref())
        .expect("candidate has a columns map");
    let status_header = columns.get(STATUS_FIELD).expect("candidate maps status");
    if columns
        .values()
        .filter(|header| *header == status_header)
        .count()
        > 1
    {
        return Ok(BoardView::diagnostic(
            &binding.id,
            BoardState::AmbiguousStatusMapping,
            Vec::new(),
        ));
    }
    let Some((header, rows)) = parse_table(&text) else {
        return Ok(BoardView::diagnostic(
            &binding.id,
            BoardState::MalformedTable,
            Vec::new(),
        ));
    };
    let status_index = header.iter().position(|cell| cell == status_header);
    let Some(status_index) = status_index else {
        return Ok(BoardView::diagnostic(
            &binding.id,
            BoardState::MissingStatusMapping,
            Vec::new(),
        ));
    };
    let title_header = columns.get(TITLE_FIELD);
    let title_index = title_header
        .and_then(|wanted| header.iter().position(|cell| cell == wanted))
        .or_else(|| {
            header
                .iter()
                .enumerate()
                .find(|(index, _)| *index != status_index)
                .map(|(index, _)| index)
        })
        .unwrap_or(status_index);

    let mut diagnostics = Vec::new();
    let mut cards = Vec::new();
    for (offset, row) in rows.iter().enumerate() {
        if row.len() != header.len() {
            return Ok(BoardView::diagnostic(
                &binding.id,
                BoardState::MalformedTable,
                vec![format!(
                    "row {} has {} cells, expected {}",
                    offset + 1,
                    row.len(),
                    header.len()
                )],
            ));
        }
        let status = row[status_index].clone();
        if status.is_empty() && !diagnostics.iter().any(|item| item == "empty status value") {
            diagnostics.push("empty status value".to_string());
        }
        let status = if status.is_empty() {
            UNKNOWN_STATUS.to_string()
        } else {
            status
        };
        let title = row[title_index].clone();
        let title = if title.is_empty() {
            status.clone()
        } else {
            title
        };
        cards.push(BoardCard {
            id: format!("{}:{}", binding.id, offset + 1),
            title,
            status,
            relative: binding.relative.clone(),
            row: offset + 1,
        });
    }

    let statuses: BTreeSet<String> = cards.iter().map(|card| card.status.clone()).collect();
    let columns_out: Vec<BoardColumn> = statuses
        .into_iter()
        .map(|status| {
            let matching = cards
                .iter()
                .filter(|card| card.status == status)
                .cloned()
                .collect();
            BoardColumn {
                status,
                cards: matching,
            }
        })
        .collect();
    let total = cards.len();
    let state = if total == 0 {
        BoardState::Empty
    } else {
        BoardState::Valid
    };
    Ok(BoardView {
        binding: binding.id.clone(),
        state,
        columns: columns_out,
        diagnostics,
        total,
    })
}
