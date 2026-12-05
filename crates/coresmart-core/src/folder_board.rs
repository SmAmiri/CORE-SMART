//! Read-only folder-backed board projection (ADR-0021).

use std::path::Path;

use crate::board::{BoardCard, BoardColumn, BoardState, BoardView};
use crate::error::Result;
use crate::listing::list_folders;
use crate::manifest::Manifest;
use crate::pack::Pack;
use crate::unicode::find_path;

fn status_segment<'a>(file: &'a str, declared: &str) -> &'a str {
    let skipped = declared.split('/').filter(|part| !part.is_empty()).count();
    let segments: Vec<&str> = file.split('/').collect();
    if segments.len() > skipped + 1 {
        segments[skipped]
    } else {
        ""
    }
}

/// Build a board from a folder binding and a pack-declared board view.
pub fn build(root: &Path, manifest: &Manifest, packs: &[Pack]) -> Result<BoardView> {
    let Some((binding_id, reference)) = manifest
        .bindings
        .iter()
        .find_map(|(id, binding)| binding.view.as_ref().map(|view| (id.clone(), view.clone())))
    else {
        return Ok(BoardView::diagnostic(
            "",
            BoardState::MissingBinding,
            Vec::new(),
        ));
    };
    let unresolved = || BoardView::diagnostic(&binding_id, BoardState::UnresolvedView, Vec::new());
    let Some((pack_id, view_id)) = reference.split_once('/') else {
        return Ok(unresolved());
    };
    let Some(pack) = packs.iter().find(|item| item.pack.id == pack_id) else {
        return Ok(unresolved());
    };
    let Some(view) = pack
        .views
        .iter()
        .find(|item| item.id == view_id && item.kind == "board")
    else {
        return Ok(unresolved());
    };

    let binding = manifest
        .bindings
        .get(&binding_id)
        .expect("selected binding");
    let declared = binding.path.as_deref().unwrap_or("");
    let target = find_path(root, declared).unwrap_or_else(|| root.join(declared));
    if !target.is_dir() {
        return Ok(BoardView::diagnostic(
            &binding_id,
            BoardState::MissingFile,
            Vec::new(),
        ));
    }
    let folders = list_folders(root, manifest)?;
    let entries = folders.get(&binding_id).cloned().unwrap_or_default();

    let mut columns: Vec<BoardColumn> = view
        .columns
        .iter()
        .map(|column| BoardColumn {
            status: column.id.clone(),
            name_key: Some(column.name_key.clone()),
            cards: Vec::new(),
        })
        .collect();
    let mut diagnostics = Vec::new();
    for entry in entries {
        let first = status_segment(&entry.file, declared);
        let Some(index) = view
            .columns
            .iter()
            .position(|column| column.folder == first)
        else {
            diagnostics.push(format!("unmapped folder: {}", entry.file));
            continue;
        };
        let title = entry.title.unwrap_or_else(|| {
            Path::new(&entry.file)
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_else(|| entry.file.clone())
        });
        let status = columns[index].status.clone();
        columns[index].cards.push(BoardCard {
            id: format!("{}:{}", binding_id, entry.file),
            title,
            status,
            relative: entry.file.clone(),
            row: 0,
            row_hash: String::new(),
        });
    }
    let total = columns.iter().map(|column| column.cards.len()).sum();
    let state = if diagnostics.is_empty() {
        BoardState::Valid
    } else {
        BoardState::UnmappedFolder
    };
    Ok(BoardView {
        binding: binding_id,
        state,
        columns,
        diagnostics,
        total,
    })
}
