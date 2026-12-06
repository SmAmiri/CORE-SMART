//! Read-only board command: maps the kernel projection to a UI model.
//!
//! The board never writes into a workspace and never formats locale text
//! (ADR-0005, ADR-0006, ADR-0010).

use std::path::Path;

use coresmart_core::{build_board, profile, ProfileState, Result};
use serde::Serialize;
use ts_rs::TS;

use crate::workspace;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct BoardCard {
    pub id: String,
    pub title: String,
    pub status: String,
    pub relative: String,
    pub row: usize,
    pub row_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct BoardColumn {
    pub status: String,
    pub name_key: Option<String>,
    pub cards: Vec<BoardCard>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct BoardView {
    pub has_manifest: bool,
    pub binding: String,
    /// Kernel binding kind, for example `table`, `folder` or `frontmatter`.
    pub kind: String,
    pub state: String,
    pub columns: Vec<BoardColumn>,
    pub diagnostics: Vec<String>,
    pub total: usize,
}

/// Build a board view without touching the workspace.
pub fn view(root: &Path) -> Result<BoardView> {
    view_in(root, &workspace::data_dir())
}

/// Board view with an explicit application-data directory, for tests and CLI reuse.
pub fn view_in(root: &Path, data_dir: &std::path::Path) -> Result<BoardView> {
    let Some(resolution) = profile::try_resolve(root, data_dir)? else {
        return Ok(BoardView {
            has_manifest: false,
            binding: String::new(),
            kind: String::new(),
            state: "missing-binding".to_string(),
            columns: Vec::new(),
            diagnostics: Vec::new(),
            total: 0,
        });
    };
    if matches!(
        resolution.state,
        ProfileState::Stale | ProfileState::Ambiguous
    ) {
        let state = if resolution.state == ProfileState::Stale {
            "stale-profile"
        } else {
            "ambiguous-profile"
        };
        return Ok(BoardView {
            has_manifest: true,
            binding: String::new(),
            kind: String::new(),
            state: state.to_string(),
            columns: Vec::new(),
            diagnostics: vec!["re-run board setup".to_string()],
            total: 0,
        });
    }
    let mut built = build_board(root, &resolution.manifest)?;
    if resolution.state == ProfileState::Shadowed {
        built
            .diagnostics
            .push("saved profile is shadowed by the in-project manifest".to_string());
    }
    let kind = resolution
        .manifest
        .bindings
        .get(&built.binding)
        .map(|binding| binding.kind.clone())
        .unwrap_or_default();
    Ok(from_kernel(built, true, &kind))
}

/// Map a kernel board projection to the typed IPC model.
pub fn from_kernel(built: coresmart_core::BoardView, has_manifest: bool, kind: &str) -> BoardView {
    BoardView {
        has_manifest,
        binding: built.binding,
        kind: kind.to_string(),
        state: built.state.as_str().to_string(),
        columns: built
            .columns
            .into_iter()
            .map(|column| BoardColumn {
                status: column.status,
                name_key: column.name_key,
                cards: column
                    .cards
                    .into_iter()
                    .map(|card| BoardCard {
                        id: card.id,
                        title: card.title,
                        status: card.status,
                        relative: card.relative,
                        row: card.row,
                        row_hash: card.row_hash,
                    })
                    .collect(),
            })
            .collect(),
        diagnostics: built.diagnostics,
        total: built.total,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::view;

    const MANIFEST: &str = "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"en\"\n\n[bindings.tasks]\nkind = \"table\"\nfile = \"control/tasks.md\"\ncolumns = { status = \"Status\", title = \"Task\" }\n";

    fn fixture() -> PathBuf {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::create_dir_all(root.join("control")).expect("control dir");
        fs::write(root.join("coresmart.toml"), MANIFEST).expect("manifest");
        fs::write(
            root.join("control/tasks.md"),
            "| Task | Status |\n| --- | --- |\n| Alpha | doing |\n| Beta | todo |\n",
        )
        .expect("table");
        root
    }

    fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            for entry in fs::read_dir(dir).expect("read dir") {
                let entry = entry.expect("entry");
                let path = entry.path();
                let name = path
                    .strip_prefix(base)
                    .expect("relative")
                    .to_string_lossy()
                    .to_string();
                if path.is_dir() {
                    walk(base, &path, out);
                } else {
                    out.push((name, fs::read(&path).expect("read file")));
                }
            }
        }
        let mut out = Vec::new();
        walk(root, root, &mut out);
        out.sort_by(|left, right| left.0.cmp(&right.0));
        out
    }

    #[test]
    fn view_maps_kernel_rows_to_stable_ui_values() {
        let view = view(&fixture()).expect("board view");
        assert!(view.has_manifest);
        assert_eq!(view.binding, "tasks");
        assert_eq!(view.state, "valid");
        assert_eq!(view.total, 2);
        assert_eq!(view.columns[0].status, "doing");
        assert_eq!(view.columns[0].cards[0].title, "Alpha");
        assert_eq!(view.columns[1].status, "todo");
    }

    #[test]
    fn view_of_a_folder_without_manifest_is_a_missing_binding_state() {
        let root = tempfile::tempdir().expect("temp dir").keep();
        fs::write(root.join("note.md"), "# note").expect("note");
        let before = snapshot(&root);
        let view = view(&root).expect("board view");
        assert!(!view.has_manifest);
        assert_eq!(view.state, "missing-binding");
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn building_the_view_writes_nothing_into_the_workspace() {
        let root = fixture();
        let before = snapshot(&root);
        let view = view(&root).expect("board view");
        assert_eq!(view.total, 2);
        assert_eq!(snapshot(&root), before);
    }
}
