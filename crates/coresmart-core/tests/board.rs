use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::{build_board, BoardState, Manifest, UNKNOWN_STATUS};

fn fixture(manifest: &str) -> PathBuf {
    let root = tempfile::tempdir().expect("temp dir").keep();
    fs::write(root.join("coresmart.toml"), manifest).expect("manifest");
    root
}

fn board_manifest(file: &str, columns: &str) -> String {
    format!("schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"en\"\n\n[bindings.tasks]\nkind = \"table\"\nfile = \"{file}\"\ncolumns = {{{columns}}}\n")
}

fn english_table() -> &'static str {
    "# Tasks\n\n| Task | Status |\n| --- | --- |\n| Alpha | doing |\n| Beta | todo |\n| Gamma | doing |\n| Delta | |\n"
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
fn english_table_builds_sorted_columns_and_grouped_cards() {
    let root = fixture(&board_manifest(
        "control/tasks.md",
        "status = \"Status\", title = \"Task\"",
    ));
    fs::create_dir_all(root.join("control")).expect("control dir");
    fs::write(root.join("control/tasks.md"), english_table()).expect("table");
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_board(&root, &manifest).expect("board");

    assert_eq!(view.state, BoardState::Valid);
    assert_eq!(view.binding, "tasks");
    assert_eq!(view.total, 4);
    let statuses: Vec<&str> = view
        .columns
        .iter()
        .map(|column| column.status.as_str())
        .collect();
    assert_eq!(statuses, vec!["doing", "todo", UNKNOWN_STATUS]);
    let doing = &view.columns[0].cards;
    assert_eq!(doing.len(), 2);
    assert_eq!(doing[0].title, "Alpha");
    assert_eq!(doing[0].id, "tasks:1");
    assert_eq!(doing[0].relative, "control/tasks.md");
    assert!(view
        .diagnostics
        .iter()
        .any(|item| item == "empty status value"));
}

#[test]
fn persian_unicode_table_uses_data_values_without_hard_coding() {
    let root = fixture(&board_manifest(
        "کنترل/کارها.md",
        "status = \"وضعیت\", title = \"کار\"",
    ));
    fs::create_dir_all(root.join("کنترل")).expect("unicode dir");
    fs::write(
        root.join("کنترل/کارها.md"),
        "# کارها\n\n| کار | وضعیت |\n| --- | --- |\n| طراحی | درحالانجام |\n| آزمون | انجامشده |\n",
    )
    .expect("table");
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_board(&root, &manifest).expect("board");

    assert_eq!(view.state, BoardState::Valid);
    let statuses: Vec<&str> = view
        .columns
        .iter()
        .map(|column| column.status.as_str())
        .collect();
    assert_eq!(statuses, vec!["انجامشده", "درحالانجام"]);
    assert_eq!(view.columns[1].cards[0].title, "طراحی");
    assert!(view.columns[0].cards[0].relative.contains("کنترل/"));
}

#[test]
fn empty_table_is_an_explicit_state() {
    let root = fixture(&board_manifest(
        "control/tasks.md",
        "status = \"Status\", title = \"Task\"",
    ));
    fs::create_dir_all(root.join("control")).expect("control dir");
    fs::write(
        root.join("control/tasks.md"),
        "| Task | Status |\n| --- | --- |\n",
    )
    .expect("table");
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_board(&root, &manifest).expect("board");
    assert_eq!(view.state, BoardState::Empty);
    assert!(view.columns.is_empty());
    assert_eq!(view.total, 0);
}

#[test]
fn missing_binding_and_missing_status_mapping_are_separate_states() {
    let empty = fixture(
        "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"en\"\n",
    );
    let manifest = Manifest::load(&empty).expect("manifest");
    assert_eq!(
        build_board(&empty, &manifest).expect("board").state,
        BoardState::MissingBinding
    );

    let root = fixture(&board_manifest("control/tasks.md", "title = \"Task\""));
    fs::create_dir_all(root.join("control")).expect("control dir");
    fs::write(root.join("control/tasks.md"), english_table()).expect("table");
    let manifest = Manifest::load(&root).expect("manifest");
    assert_eq!(
        build_board(&root, &manifest).expect("board").state,
        BoardState::MissingStatusMapping
    );
}

#[test]
fn ambiguous_binding_is_reported_without_guessing() {
    let manifest = "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"en\"\n\n[bindings.tasks]\nkind = \"table\"\nfile = \"a.md\"\ncolumns = { status = \"Status\" }\n\n[bindings.issues]\nkind = \"table\"\nfile = \"b.md\"\ncolumns = { status = \"Status\" }\n".to_string();
    let root = fixture(&manifest);
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_board(&root, &manifest).expect("board");
    assert_eq!(view.state, BoardState::AmbiguousBinding);
    assert!(view.diagnostics[0].contains("issues"));
    assert!(view.diagnostics[0].contains("tasks"));
}

#[test]
fn malformed_and_unreadable_tables_do_not_abort() {
    let root = fixture(&board_manifest(
        "control/tasks.md",
        "status = \"Status\", title = \"Task\"",
    ));
    fs::create_dir_all(root.join("control")).expect("control dir");
    fs::write(
        root.join("control/tasks.md"),
        "| Task | Status |\n| --- | --- |\n| Alpha | todo | extra |\n",
    )
    .expect("table");
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_board(&root, &manifest).expect("board");
    assert_eq!(view.state, BoardState::MalformedTable);
    assert!(view.diagnostics[0].contains("expected 2"));

    let root = fixture(&board_manifest(
        "control/tasks.md",
        "status = \"Status\", title = \"Task\"",
    ));
    fs::create_dir_all(root.join("control")).expect("control dir");
    fs::write(root.join("control/tasks.md"), [0xff, 0xfe, 0x00]).expect("binary file");
    let manifest = Manifest::load(&root).expect("manifest");
    assert_eq!(
        build_board(&root, &manifest).expect("board").state,
        BoardState::UnreadableFile
    );
}

#[test]
fn building_a_board_writes_nothing_into_the_workspace() {
    let root = fixture(&board_manifest(
        "control/tasks.md",
        "status = \"Status\", title = \"Task\"",
    ));
    fs::create_dir_all(root.join("control")).expect("control dir");
    fs::write(root.join("control/tasks.md"), english_table()).expect("table");
    let before = snapshot(&root);
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_board(&root, &manifest).expect("board");
    assert_eq!(view.state, BoardState::Valid);
    assert_eq!(snapshot(&root), before);
}

#[test]
fn board_cards_keep_symbol_and_bold_status_values_verbatim() {
    let root = fixture(&board_manifest(
        "control/tasks.md",
        "status = \"وضعیت\", title = \"عنوان\"",
    ));
    fs::create_dir_all(root.join("control")).unwrap();
    fs::write(
        root.join("control/tasks.md"),
        "| عنوان | وضعیت |\n| --- | --- |\n| آلفا | ● **جاری** |\n| بتا | ○ پیشرو |\n",
    )
    .unwrap();
    let manifest = Manifest::load(&root).unwrap();

    let view = build_board(&root, &manifest).unwrap();

    let statuses: Vec<&str> = view
        .columns
        .iter()
        .map(|column| column.status.as_str())
        .collect();
    assert!(statuses.contains(&"● **جاری**"));
    assert!(statuses.contains(&"○ پیشرو"));
    assert!(statuses.iter().all(|status| !status.contains('<')));
}
