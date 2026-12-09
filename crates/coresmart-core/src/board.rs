//! Read-only task board projection over a table binding.
//!
//! A board is a projection, never a source of truth (ADR-0005). Columns and
//! cards are derived from the manifest columns map and the bound Markdown
//! table. Nothing is written into the workspace (ADR-0006).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::error::{Error, Result};
use crate::manifest::{Binding, Manifest, Project, SUPPORTED_SCHEMA};
use crate::paths::{ensure_entity_path, resolve_bindings, ResolvedBinding};
use crate::table::{parse_all, row_hash, ParsedTable};
use crate::unicode::find_path;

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
    UnmappedFolder,
    UnresolvedView,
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
            Self::UnmappedFolder => "unmapped-folder",
            Self::UnresolvedView => "unresolved-view",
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
    /// SHA-256 of the exact source row, used to key a status-cell proposal.
    pub row_hash: String,
}

/// One board column, derived from a distinct status value in the data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardColumn {
    pub status: String,
    pub name_key: Option<String>,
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
    pub(crate) fn diagnostic(binding: &str, state: BoardState, diagnostics: Vec<String>) -> Self {
        Self {
            binding: binding.to_string(),
            state,
            columns: Vec::new(),
            diagnostics,
            total: 0,
        }
    }
}

fn candidate(binding: &ResolvedBinding, manifest: &Manifest) -> bool {
    if binding.kind != "table" && binding.kind != "frontmatter" {
        return false;
    }
    manifest
        .bindings
        .get(&binding.id)
        .is_some_and(|entry| entry.columns.is_some())
}

/// Group cards by status and finish the projection. Used by every board kind.
fn finish(binding_id: &str, cards: Vec<BoardCard>, diagnostics: Vec<String>) -> BoardView {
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
                name_key: None,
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
    BoardView {
        binding: binding_id.to_string(),
        state,
        columns: columns_out,
        diagnostics,
        total,
    }
}

/// Project a front-matter binding: one card per file, status from one key.
///
/// Qualification is strict: only a closed opening block counts, a duplicate
/// key is ambiguous and a missing key is diagnosed. Nothing is guessed.
fn build_frontmatter(
    root: &Path,
    manifest: &Manifest,
    binding: &ResolvedBinding,
) -> Result<BoardView> {
    let entry = manifest
        .bindings
        .get(&binding.id)
        .expect("front-matter candidate has a manifest entry");
    let columns = entry.columns.as_ref().expect("candidate has columns");
    let status_key = columns.get(STATUS_FIELD).expect("candidate maps status");
    if columns
        .values()
        .filter(|value| *value == status_key)
        .count()
        > 1
    {
        return Ok(BoardView::diagnostic(
            &binding.id,
            BoardState::AmbiguousStatusMapping,
            Vec::new(),
        ));
    }
    let files: Vec<String> = if binding.is_folder {
        crate::listing::list_binding_files(root, &binding.id, entry)?
            .into_iter()
            .map(|found| found.file)
            .collect()
    } else if binding.exists {
        vec![binding.relative.clone()]
    } else {
        return Ok(BoardView::diagnostic(
            &binding.id,
            BoardState::MissingFile,
            Vec::new(),
        ));
    };

    let mut diagnostics = Vec::new();
    let mut cards = Vec::new();
    for relative in files {
        let target = find_path(root, &relative).unwrap_or_else(|| root.join(&relative));
        let text = match fs::read_to_string(&target) {
            Ok(text) => text,
            Err(_) => {
                diagnostics.push(format!("unreadable file: {relative}"));
                continue;
            }
        };
        let found = match crate::frontmatter::key_lines(&text, status_key) {
            Ok(found) => found,
            Err(_) => {
                return Ok(BoardView::diagnostic(
                    &binding.id,
                    BoardState::MalformedTable,
                    vec![format!("unclosed front matter: {relative}")],
                ))
            }
        };
        if found.len() > 1 {
            diagnostics.push(format!("ambiguous key `{status_key}`: {relative}"));
            continue;
        }
        let Some(line) = found.first() else {
            diagnostics.push(format!("missing key `{status_key}`: {relative}"));
            continue;
        };
        let status = if line.value.is_empty() {
            UNKNOWN_STATUS.to_string()
        } else {
            line.value.clone()
        };
        let title = columns
            .get(TITLE_FIELD)
            .and_then(|key| crate::frontmatter::key_lines(&text, key).ok())
            .and_then(|lines| lines.first().map(|item| item.value.clone()))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| {
                Path::new(&relative)
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_else(|| relative.clone())
            });
        cards.push(BoardCard {
            id: format!("{}:{}", binding.id, relative),
            title,
            status,
            relative,
            row: 0,
            row_hash: line.line_hash.clone(),
        });
    }
    Ok(finish(&binding.id, cards, diagnostics))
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
    // Dashboard level lists (ADR-0028) map a status column too, but they are
    // not task boards: `sections` and `plans` never compete for the board.
    let level_lists = ["sections", "plans"];
    let candidates: Vec<&ResolvedBinding> = if with_status.len() > 1 {
        let rest: Vec<&ResolvedBinding> = with_status
            .iter()
            .copied()
            .filter(|binding| !level_lists.contains(&binding.id.as_str()))
            .collect();
        if rest.is_empty() {
            with_status
        } else {
            rest
        }
    } else {
        with_status
    };
    if candidates.len() > 1 {
        let ids: Vec<String> = candidates.iter().map(|item| item.id.clone()).collect();
        return Ok(BoardView::diagnostic(
            "",
            BoardState::AmbiguousBinding,
            vec![format!("candidate bindings: {}", ids.join(", "))],
        ));
    }

    let binding = candidates[0];
    if binding.kind == "frontmatter" {
        return build_frontmatter(root, manifest, binding);
    }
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
    let entry = manifest
        .bindings
        .get(&binding.id)
        .and_then(|entry| entry.columns.as_ref())
        .expect("candidate has a columns map");
    let columns = entry;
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
    let ordinal = manifest
        .bindings
        .get(&binding.id)
        .and_then(|entry| entry.index)
        .unwrap_or(0);
    let Some(parsed) = parse_all(&text).into_iter().nth(ordinal) else {
        return Ok(BoardView::diagnostic(
            &binding.id,
            BoardState::MalformedTable,
            Vec::new(),
        ));
    };
    let header = &parsed.header;
    let rows = &parsed.rows;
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
        let source_line = parsed.line + 1 + offset;
        let hash = text
            .lines()
            .nth(source_line - 1)
            .map(row_hash)
            .unwrap_or_default();
        cards.push(BoardCard {
            id: format!("{}:{}", binding.id, offset + 1),
            title,
            status,
            relative: binding.relative.clone(),
            row: offset + 1,
            row_hash: hash,
        });
    }

    Ok(finish(&binding.id, cards, diagnostics))
}

/// A human-made mapping from one discovered table to the board projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableSelection {
    pub relative: String,
    pub line: usize,
    pub status_header: String,
    pub title_header: Option<String>,
}

/// Distinct status count shown before a temporary board is rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusPreview {
    pub distinct: usize,
    pub rows: usize,
}

fn table_by_line(root: &Path, selection: &TableSelection) -> Result<(usize, ParsedTable)> {
    ensure_entity_path("onboard", &selection.relative)?;
    let target =
        find_path(root, &selection.relative).unwrap_or_else(|| root.join(&selection.relative));
    let text = fs::read_to_string(&target).map_err(|source| Error::EntryRead {
        path: selection.relative.clone(),
        source,
    })?;
    parse_all(&text)
        .into_iter()
        .enumerate()
        .find(|(_, table)| table.line == selection.line)
        .ok_or_else(|| Error::TableNotFound {
            path: selection.relative.clone(),
            line: selection.line,
        })
}

fn selection_manifest(selection: &TableSelection, ordinal: usize) -> Manifest {
    let mut columns = std::collections::BTreeMap::new();
    columns.insert(STATUS_FIELD.to_string(), selection.status_header.clone());
    if let Some(title) = &selection.title_header {
        columns.insert(TITLE_FIELD.to_string(), title.clone());
    }
    let binding = Binding {
        kind: "table".to_string(),
        file: Some(selection.relative.clone()),
        path: None,
        glob: None,
        label: None,
        match_: None,
        heading: None,
        level: None,
        columns: Some(columns),
        append: None,
        index: Some(ordinal),
        view: None,
        keys: None,
        extra: std::collections::BTreeMap::new(),
    };
    Manifest {
        schema: SUPPORTED_SCHEMA.to_string(),
        project: Project {
            id: None,
            name: "Onboard".to_string(),
            lang: "en".to_string(),
            root: ".".to_string(),
        },
        packs: Vec::new(),
        bindings: std::collections::BTreeMap::from([("onboard".to_string(), binding)]),
        extra: std::collections::BTreeMap::new(),
    }
}

/// Project a human selection through the same path as a declared table binding.
pub fn build_selection(root: &Path, selection: &TableSelection) -> Result<BoardView> {
    let (ordinal, _) = table_by_line(root, selection)?;
    build(root, &selection_manifest(selection, ordinal))
}

/// Count distinct status values without returning any cell content.
pub fn distinct_statuses(root: &Path, selection: &TableSelection) -> Result<StatusPreview> {
    let (_, table) = table_by_line(root, selection)?;
    let Some(status_index) = table
        .header
        .iter()
        .position(|cell| cell == &selection.status_header)
    else {
        return Err(Error::TableHeaderNotFound {
            path: selection.relative.clone(),
            header: selection.status_header.clone(),
        });
    };
    let values: BTreeSet<&str> = table
        .rows
        .iter()
        .filter(|row| row.len() == table.header.len())
        .filter_map(|row| row.get(status_index).map(|value| value.as_str()))
        .collect();
    Ok(StatusPreview {
        distinct: values.len(),
        rows: table.rows.len(),
    })
}
