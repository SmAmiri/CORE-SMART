use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::{build_board, build_dashboard, BoardState, Manifest};

const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"

[project]
name = "Synthetic"
lang = "en"

[bindings.plans]
kind = "table"
file = "path/plans.md"
columns = { title = "Plan", status = "State" }

[bindings.current-plan]
kind = "field"
file = "status/plan.md"
label = "Current plan"

[bindings.sections]
kind = "table"
file = "status/sections.md"
columns = { id = "Section", title = "Title", status = "Status" }

[bindings.current-section]
kind = "field"
file = "status/sections.md"
label = "Current section"

[bindings.tasks]
kind = "table"
file = "tasks.md"
columns = { id = "Task", title = "Title", status = "Status" }

[bindings.current-task]
kind = "field"
file = "tasks.md"
label = "Current task"

[bindings.current-point]
kind = "file"
file = "status/point.md"
"#;

const SECTIONS: &str = "---\ndate: 2026-10-08\n---\n\n**Current plan:** First prototype\n**Current section:** Interior (section 5)\n\n| Section | Title | Status |\n|---|---|---|\n| 1 | Frame | ✓ done |\n| 5 | Interior | ● **current** (since 2026-10-08) |\n| 6 | Testing | ○ next |\n";

const TASKS: &str = "---\ndate: 2026-10-08\n---\n\n**Current task:** Water system design\n\nSource: `docs/interior/` and [[point]].\n\n| Task | Title | Status |\n|---|---|---|\n| 1 | Water system design | ● **current** |\n| 2 | Interior layout | ○ next |\n\n**Current task:** Old task\n";

fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
    fs::write(path, text).expect("write");
}

fn fixture() -> PathBuf {
    let root = tempfile::tempdir().expect("temp dir").keep();
    write(&root, "coresmart.toml", MANIFEST);
    write(
        &root,
        "path/plans.md",
        "| Plan | State |\n|---|---|\n| Base form | valid |\n| Smart layer | valid |\n",
    );
    write(
        &root,
        "status/plan.md",
        "---\ndate: 2026-10-04\n---\n\n**Current plan:** First prototype\n",
    );
    write(&root, "status/sections.md", SECTIONS);
    write(&root, "tasks.md", TASKS);
    write(
        &root,
        "status/point.md",
        "---\ndate: 2026-10-09\n---\n\nDesign not started.\n",
    );
    write(&root, "docs/interior/input.md", "# input\n");
    root
}

fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("entry").path();
            let name = path
                .strip_prefix(base)
                .expect("relative")
                .to_string_lossy()
                .to_string();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                out.push((name, fs::read(&path).expect("read")));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

#[test]
fn chain_reads_plan_sections_tasks_and_point_from_files() {
    let root = fixture();
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_dashboard(&root, &manifest).expect("dashboard");

    assert_eq!(view.current_plan.value.as_deref(), Some("First prototype"));
    assert_eq!(view.current_plan.date.as_deref(), Some("2026-10-04"));
    assert_eq!(view.plans.rows.len(), 2);
    assert!(view.plans.rows.iter().all(|row| !row.current));

    assert_eq!(view.sections.state, "valid");
    assert_eq!(view.sections.rows.len(), 3);
    let current: Vec<_> = view
        .sections
        .rows
        .iter()
        .filter(|row| row.current)
        .collect();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].title, "Interior");
    assert_eq!(current[0].label, "5");
    assert_eq!(current[0].status, "● current (since 2026-10-08)");
    assert_eq!(view.tasks_section.as_deref(), Some(current[0].key.as_str()));

    // The first matching line is the current value; history below is ignored.
    assert_eq!(
        view.current_task.value.as_deref(),
        Some("Water system design")
    );
    let task: Vec<_> = view.tasks.rows.iter().filter(|row| row.current).collect();
    assert_eq!(task.len(), 1);
    assert_eq!(task[0].label, "1");
    assert_eq!(view.current_point.state, "valid");
    assert_eq!(view.current_point.date.as_deref(), Some("2026-10-09"));
    assert!(view.diagnostics.is_empty(), "{:?}", view.diagnostics);
}

#[test]
fn related_files_list_bindings_then_named_references() {
    let root = fixture();
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_dashboard(&root, &manifest).expect("dashboard");
    let paths: Vec<(&str, &str)> = view
        .related
        .iter()
        .map(|file| (file.relative.as_str(), file.role.as_str()))
        .collect();
    assert!(paths.contains(&("tasks.md", "binding")));
    assert!(paths.contains(&("status/sections.md", "binding")));
    assert!(paths.contains(&("docs/interior", "reference")));
    // `[[point]]` resolves by stem, but the file already feeds a binding.
    assert_eq!(
        paths
            .iter()
            .filter(|(path, _)| *path == "status/point.md")
            .count(),
        1
    );
    let folder = view
        .related
        .iter()
        .find(|file| file.relative == "docs/interior")
        .expect("folder");
    assert!(folder.is_folder);
}

#[test]
fn missing_bindings_are_explicit_states() {
    let root = tempfile::tempdir().expect("temp dir").keep();
    write(&root, "coresmart.toml", "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Bare\"\nlang = \"en\"\n\n[bindings.current-plan]\nkind = \"field\"\nfile = \"plan.md\"\nlabel = \"Current plan\"\n");
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_dashboard(&root, &manifest).expect("dashboard");
    assert_eq!(view.current_plan.state, "missing-file");
    assert_eq!(view.sections.state, "missing-binding");
    assert_eq!(view.tasks.state, "missing-binding");
    assert_eq!(view.current_point.state, "missing-binding");
    assert!(view.tasks_section.is_none());
}

#[test]
fn an_unmatched_or_ambiguous_current_value_is_never_guessed() {
    let root = fixture();
    write(&root, "status/sections.md", "**Current section:** Unknown\n\n| Section | Title | Status |\n|---|---|---|\n| 1 | Frame | done |\n");
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_dashboard(&root, &manifest).expect("dashboard");
    assert!(view.sections.rows.iter().all(|row| !row.current));
    assert!(view.tasks_section.is_none());
    assert!(view
        .diagnostics
        .contains(&"unmatched-current:sections".to_string()));

    write(&root, "status/sections.md", "**Current section:** Frame and glass\n\n| Section | Title | Status |\n|---|---|---|\n| 1 | Frame | done |\n| 2 | glass | done |\n");
    let view = build_dashboard(&root, &manifest).expect("dashboard");
    assert!(view.sections.rows.iter().all(|row| !row.current));
    assert!(view
        .diagnostics
        .contains(&"ambiguous-current:sections".to_string()));
}

#[test]
fn persian_names_and_bold_labels_are_read_as_written() {
    let root = tempfile::tempdir().expect("temp dir").keep();
    write(&root, "coresmart.toml", "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"fa\"\n\n[bindings.sections]\nkind = \"table\"\nfile = \"کنترل/بخش‌ها.md\"\ncolumns = { title = \"عنوان\", status = \"وضعیت\" }\n\n[bindings.current-section]\nkind = \"field\"\nfile = \"کنترل/بخش‌ها.md\"\nlabel = \"بخش جاری\"\n");
    write(&root, "کنترل/بخش‌ها.md", "**بخش جاری:** بخش دوم (بخش ۲)\n\n| بخش | عنوان | وضعیت |\n|---|---|---|\n| بخش ۱ | بخش اول | ✓ تکمیل‌شده |\n| بخش ۲ | بخش دوم | ● **جاری** |\n");
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_dashboard(&root, &manifest).expect("dashboard");
    assert_eq!(
        view.current_section.value.as_deref(),
        Some("بخش دوم (بخش ۲)")
    );
    let current: Vec<_> = view
        .sections
        .rows
        .iter()
        .filter(|row| row.current)
        .collect();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].title, "بخش دوم");
    assert_eq!(current[0].status, "● جاری");
}

#[test]
fn building_the_dashboard_writes_nothing() {
    let root = fixture();
    let before = snapshot(&root);
    let manifest = Manifest::load(&root).expect("manifest");
    build_dashboard(&root, &manifest).expect("dashboard");
    assert_eq!(snapshot(&root), before);
}

#[test]
fn sections_and_plans_never_compete_with_tasks_for_the_board() {
    let root = fixture();
    let manifest = Manifest::load(&root).expect("manifest");
    let board = build_board(&root, &manifest).expect("board");
    assert_eq!(board.state, BoardState::Valid);
    assert_eq!(board.binding, "tasks");
    assert_eq!(board.total, 2);
}
