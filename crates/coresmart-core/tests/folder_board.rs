use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::pack::parse as parse_pack;
use coresmart_core::{build_folder_board, BoardState, Manifest};

fn root() -> PathBuf {
    tempfile::tempdir().expect("temp dir").keep()
}

fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    fs::write(path, text).expect("write");
}

fn manifest(view: &str) -> String {
    format!(
        "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"en\"\n\n[bindings.tasks]\nkind = \"folder\"\npath = \"work\"\nglob = \"**/*.md\"\n{view}"
    )
}

fn pack() -> coresmart_core::pack::Pack {
    let text = "schema = \"coresmart/pack@1\"\n\n[pack]\nid = \"smart-control\"\nversion = \"0.1.0\"\n\n[[views]]\nid = \"board-status\"\nkind = \"board\"\n\n[[views.columns]]\nid = \"todo\"\nfolder = \"todo\"\nname_key = \"pack-col-todo\"\n\n[[views.columns]]\nid = \"doing\"\nfolder = \"doing\"\nname_key = \"pack-col-doing\"\n\n[[views.columns]]\nid = \"done\"\nfolder = \"done\"\nname_key = \"pack-col-done\"\n";
    parse_pack(text).expect("pack").pack
}

fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("entry").path();
            let name = path
                .strip_prefix(base)
                .expect("relative")
                .to_string_lossy()
                .into_owned();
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
fn pack_order_empty_columns_and_front_matter_titles_are_preserved() {
    let dir = root();
    write(
        &dir,
        "coresmart.toml",
        &manifest("view = \"smart-control/board-status\"\n"),
    );
    write(&dir, "work/todo/a.md", "---\ntitle: Alpha\n---\n# A\n");
    write(&dir, "work/doing/b.md", "# B\n");
    let packs = vec![pack()];
    let before = snapshot(&dir);
    let manifest = Manifest::load(&dir).expect("manifest");

    let view = build_folder_board(&dir, &manifest, &packs).expect("folder board");

    assert_eq!(view.state, BoardState::Valid);
    assert_eq!(view.binding, "tasks");
    let statuses: Vec<&str> = view
        .columns
        .iter()
        .map(|column| column.status.as_str())
        .collect();
    assert_eq!(statuses, vec!["todo", "doing", "done"]);
    assert!(view.columns[2].cards.is_empty());
    assert_eq!(view.columns[0].cards[0].title, "Alpha");
    assert_eq!(view.columns[1].cards[0].title, "b");
    assert_eq!(view.total, 2);
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn unmapped_files_are_reported_with_relative_paths_and_no_guessing() {
    let dir = root();
    write(
        &dir,
        "coresmart.toml",
        &manifest("view = \"smart-control/board-status\"\n"),
    );
    write(&dir, "work/todo/a.md", "# A\n");
    write(&dir, "work/other/c.md", "# C\n");
    let packs = vec![pack()];
    let manifest = Manifest::load(&dir).expect("manifest");

    let view = build_folder_board(&dir, &manifest, &packs).expect("folder board");

    assert_eq!(view.state, BoardState::UnmappedFolder);
    assert!(view
        .diagnostics
        .iter()
        .any(|item| item.contains("work/other/c.md")));
    assert!(view.columns.iter().all(|column| column.status != "other"));
    assert_eq!(view.total, 1);
}

#[test]
fn a_folder_binding_without_a_view_is_a_missing_binding_state() {
    let dir = root();
    write(&dir, "coresmart.toml", &manifest(""));
    let manifest = Manifest::load(&dir).expect("manifest");

    let view = build_folder_board(&dir, &manifest, &[pack()]).expect("folder board");

    assert_eq!(view.state, BoardState::MissingBinding);
}

#[test]
fn an_unresolved_view_reference_does_not_create_a_board() {
    let dir = root();
    write(
        &dir,
        "coresmart.toml",
        &manifest("view = \"other/missing\"\n"),
    );
    let manifest = Manifest::load(&dir).expect("manifest");

    let view = build_folder_board(&dir, &manifest, &[pack()]).expect("folder board");

    assert_eq!(view.state, BoardState::UnresolvedView);
}

#[test]
fn builtin_smart_control_pack_declares_a_board_view() {
    let builtin = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/smart-control");
    let report = coresmart_core::pack::load(&builtin).expect("built-in pack");
    let view = report
        .pack
        .views
        .iter()
        .find(|item| item.id == "board-status")
        .expect("built-in board view");
    assert_eq!(view.columns.len(), 3);
}

#[test]
fn duplicate_column_folders_are_rejected_by_pack_validation() {
    let text = "schema = \"coresmart/pack@1\"\n\n[pack]\nid = \"smart-control\"\nversion = \"0.1.0\"\n\n[[views]]\nid = \"board-status\"\nkind = \"board\"\n\n[[views.columns]]\nid = \"todo\"\nfolder = \"todo\"\nname_key = \"pack-col-todo\"\n\n[[views.columns]]\nid = \"again\"\nfolder = \"todo\"\nname_key = \"pack-col-again\"\n";

    assert!(parse_pack(text).is_err());
}
