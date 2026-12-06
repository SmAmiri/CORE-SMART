//! Read-only workspace onboarding: discovery, diagnostics, limits and mapping.

use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::board::{build_selection, distinct_statuses, TableSelection};
use coresmart_core::{
    build_board, onboard_scan, onboard_scan_with, Manifest, OnboardReport, ScanLimits,
    CODE_AMBIGUOUS_HEADER, CODE_MISSING_BINDING, CODE_MISSING_FILE, CODE_UNICODE_MISMATCH,
    CODE_UNREADABLE_TABLE,
};

fn root() -> PathBuf {
    tempfile::tempdir().expect("temp dir").keep()
}

fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    fs::write(path, text).expect("write");
}

fn manifest(file: &str, columns: &str) -> String {
    format!(
        "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"en\"\n\n[bindings.tasks]\nkind = \"table\"\nfile = \"{file}\"\ncolumns = {{{columns}}}\n"
    )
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

fn codes(report: &OnboardReport) -> Vec<&str> {
    report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect()
}

#[test]
fn discovers_tables_with_relative_paths_lines_and_exact_status_hint() {
    let dir = root();
    write(
        &dir,
        "coresmart.toml",
        &manifest("control/tasks.md", "status = \"Status\", title = \"Task\""),
    );
    write(
        &dir,
        "control/tasks.md",
        "# Tasks\n\n| Task | Status |\n| --- | --- |\n| Alpha | doing |\n| Beta | todo |\n",
    );
    let before = snapshot(&dir);

    let report = onboard_scan(&dir).expect("scan");

    assert_eq!(report.candidates.len(), 1);
    let candidate = &report.candidates[0];
    assert_eq!(candidate.relative, "control/tasks.md");
    assert_eq!(candidate.line, 3);
    assert_eq!(candidate.headers, vec!["Task", "Status"]);
    assert_eq!(candidate.rows, 2);
    assert!(candidate.bound);
    assert_eq!(candidate.status_hint.as_deref(), Some("Status"));
    assert!(candidate.usable);
    assert!(candidate.reasons.contains(&"status-exact"));
    assert!(report.diagnostics.is_empty());
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn unbound_table_is_a_candidate_with_a_missing_binding_diagnostic() {
    let dir = root();
    write(
        &dir,
        "notes.md",
        "| Task | Status |\n| --- | --- |\n| Alpha | doing |\n",
    );

    let report = onboard_scan(&dir).expect("scan");

    assert!(!report.has_manifest);
    assert!(codes(&report).contains(&CODE_MISSING_BINDING));
    assert_eq!(report.candidates.len(), 1);
    assert!(!report.candidates[0].bound);
    assert!(report.candidates[0].usable);
    assert!(report.candidates[0].reasons.contains(&"unbound"));
}

#[test]
fn duplicate_header_is_ambiguous_and_never_guessed() {
    let dir = root();
    write(
        &dir,
        "coresmart.toml",
        &manifest("tasks.md", "status = \"Status\""),
    );
    write(
        &dir,
        "tasks.md",
        "| Task | Status | Status |\n| --- | --- | --- |\n| A | todo | doing |\n",
    );

    let report = onboard_scan(&dir).expect("scan");

    assert!(codes(&report).contains(&CODE_AMBIGUOUS_HEADER));
    let diagnostic = report
        .diagnostics
        .iter()
        .find(|item| item.code == CODE_AMBIGUOUS_HEADER)
        .expect("diagnostic");
    assert_eq!(diagnostic.relative, "tasks.md");
    assert_eq!(diagnostic.line, 1);
    assert_eq!(report.candidates[0].status_hint, None);
    assert!(!report.candidates[0].usable);
}

#[test]
fn unreadable_file_is_diagnosed_and_scan_continues() {
    let dir = root();
    let bad = dir.join("bad.md");
    fs::write(&bad, [0xff, 0xfe, 0x00]).expect("binary");
    write(&dir, "good.md", "| Status |\n| --- |\n| todo |\n");

    let report = onboard_scan(&dir).expect("scan");

    assert!(codes(&report).contains(&CODE_UNREADABLE_TABLE));
    assert!(report
        .candidates
        .iter()
        .any(|item| item.relative == "good.md"));
}

#[test]
fn unicode_normalisation_mismatch_is_reported_without_absolute_paths() {
    let dir = root();
    let on_disk = "caf\u{e9}.md";
    let declared = "cafe\u{301}.md";
    write(
        &dir,
        on_disk,
        "| Task | Status |\n| --- | --- |\n| A | doing |\n",
    );
    write(
        &dir,
        "coresmart.toml",
        &manifest(declared, "status = \"Status\""),
    );

    let report = onboard_scan(&dir).expect("scan");

    assert!(codes(&report).contains(&CODE_UNICODE_MISMATCH));
    assert!(report
        .candidates
        .iter()
        .any(|item| item.relative == on_disk && item.bound));
    assert!(report
        .diagnostics
        .iter()
        .all(|item| !item.relative.starts_with('/')));
}

#[test]
fn missing_declared_file_has_its_own_diagnostic() {
    let dir = root();
    write(
        &dir,
        "coresmart.toml",
        &manifest("control/missing.md", "status = \"Status\""),
    );

    let report = onboard_scan(&dir).expect("scan");

    assert!(codes(&report).contains(&CODE_MISSING_FILE));
    let diagnostic = report
        .diagnostics
        .iter()
        .find(|item| item.code == CODE_MISSING_FILE)
        .expect("diagnostic");
    assert_eq!(diagnostic.relative, "control/missing.md");
    assert!(report.candidates.is_empty());
}

#[test]
#[cfg(unix)]
fn limits_skip_noise_directories_and_symlinks() {
    use std::os::unix::fs::symlink;

    let dir = root();
    let outside = root();
    write(&outside, "secret.md", "| Status |\n| --- |\n| todo |\n");
    symlink(outside.as_path(), dir.join("linked")).expect("symlink");
    write(&dir, ".git/notes.md", "| Status |\n| --- |\n| todo |\n");
    write(
        &dir,
        "node_modules/notes.md",
        "| Status |\n| --- |\n| todo |\n",
    );
    write(&dir, "a.md", "| Status |\n| --- |\n| todo |\n");
    write(&dir, "b.md", "| Status |\n| --- |\n| doing |\n");
    write(&dir, "c.md", "| Status |\n| --- |\n| done |\n");
    write(&dir, "d.md", "| Status |\n| --- |\n| todo |\n");
    let limits = ScanLimits {
        max_files: 3,
        max_bytes: 1_000_000,
        max_depth: 2,
    };

    let report = onboard_scan_with(&dir, &limits).expect("scan");

    assert!(report.truncated);
    assert!(report.candidates.iter().all(|item| {
        !item.relative.starts_with(".git/")
            && !item.relative.starts_with("node_modules/")
            && !item.relative.starts_with("linked/")
    }));
    assert!(report
        .candidates
        .iter()
        .all(|item| item.relative.split('/').count() <= limits.max_depth));
}

#[test]
fn diagnostics_never_carry_cell_content() {
    let dir = root();
    write(
        &dir,
        "tasks.md",
        "| Task | Status |\n| --- | --- |\n| private-token-xyz | doing |\n",
    );

    let report = onboard_scan(&dir).expect("scan");

    assert!(!format!("{report:?}").contains("private-token-xyz"));
}

#[test]
fn table_without_a_canonical_key_stays_human_selectable() {
    let dir = root();
    write(
        &dir,
        "tasks.md",
        "| کار | وضعیت |\n| --- | --- |\n| الف | doing |\n| ب | todo |\n",
    );

    let report = onboard_scan(&dir).expect("scan");

    assert_eq!(report.candidates.len(), 1);
    assert!(report.candidates[0].usable);
    assert_eq!(report.candidates[0].status_hint, None);
    assert!(report.candidates[0].reasons.contains(&"status-absent"));
    let selection = TableSelection {
        relative: "tasks.md".into(),
        line: 1,
        status_header: "وضعیت".into(),
        title_header: Some("کار".into()),
    };
    let view = build_selection(&dir, &selection).expect("selected board");
    assert_eq!(view.total, 2);
}

#[test]
fn hinted_table_sorts_first_but_every_candidate_stays_visible() {
    let dir = root();
    write(
        &dir,
        "a-plain.md",
        "| Qty | Note |\n| --- | --- |\n| 1 | one |\n",
    );
    write(
        &dir,
        "z-tasks.md",
        "| Task | Status |\n| --- | --- |\n| Alpha | open |\n",
    );
    let before = snapshot(&dir);

    let report = onboard_scan(&dir).expect("scan");

    assert_eq!(report.candidates.len(), 2);
    assert_eq!(report.candidates[0].relative, "z-tasks.md");
    assert_eq!(report.candidates[0].hints.status.as_deref(), Some("Status"));
    assert_eq!(report.candidates[0].hints.title.as_deref(), Some("Task"));
    assert_eq!(report.candidates[1].relative, "a-plain.md");
    assert_eq!(report.candidates[1].hints.rank(), 0);
    assert_eq!(snapshot(&dir), before);
    assert!(!dir.join("coresmart.toml").exists());
}

#[test]
fn persian_status_and_title_headers_are_detected() {
    let dir = root();
    write(
        &dir,
        "tasks.md",
        "| کار | وضعیت | شناسه |\n| --- | --- | --- |\n| الف | doing | 1 |\n",
    );

    let report = onboard_scan(&dir).expect("scan");

    let hints = &report.candidates[0].hints;
    assert_eq!(hints.status.as_deref(), Some("وضعیت"));
    assert_eq!(hints.title.as_deref(), Some("کار"));
    assert_eq!(hints.id.as_deref(), Some("شناسه"));
    // The exact `status` canonical key is still absent: the hint is advisory.
    assert_eq!(report.candidates[0].status_hint, None);
    assert!(report.candidates[0].reasons.contains(&"status-absent"));
}

#[test]
fn hints_never_select_and_never_carry_a_path() {
    let dir = root();
    write(
        &dir,
        "tasks.md",
        "| Task | Status |\n| --- | --- |\n| Alpha | open |\n",
    );
    let before = snapshot(&dir);

    let report = onboard_scan(&dir).expect("scan");

    assert!(report.candidates[0].hints.status.is_some());
    assert!(!dir.join("coresmart.toml").exists());
    assert_eq!(snapshot(&dir), before);
    let rendered = format!("{:?}", report.candidates[0].hints);
    assert!(!rendered.contains(dir.to_string_lossy().as_ref()));
    assert!(!rendered.contains("open"));
}

#[test]
fn compound_headers_match_on_word_boundaries() {
    let dir = root();
    write(
        &dir,
        "a.md",
        "| مجوز/وضعیت | مرحلهٔ چرخه |\n| --- | --- |\n| MIT | one |\n",
    );

    let report = onboard_scan(&dir).expect("scan");

    // Both headers are status-like, so the table is ambiguous and gets no hint.
    assert_eq!(report.candidates[0].hints.status, None);

    let dir2 = root();
    write(
        &dir2,
        "b.md",
        "| Status 2026 | Owner |\n| --- | --- |\n| open | A |\n",
    );
    let report = onboard_scan(&dir2).expect("scan");
    assert_eq!(
        report.candidates[0].hints.status.as_deref(),
        Some("Status 2026")
    );
    assert_eq!(report.candidates[0].hints.title, None);
}

#[test]
fn duplicate_status_like_headers_get_no_hint() {
    let dir = root();
    write(
        &dir,
        "tasks.md",
        "| Status | Status |\n| --- | --- |\n| open | done |\n",
    );

    let report = onboard_scan(&dir).expect("scan");

    assert_eq!(report.candidates[0].hints.status, None);
    assert!(!report.candidates[0].usable);
}

#[test]
fn human_selection_uses_the_same_projection_as_a_bound_manifest() {
    let dir = root();
    write(
        &dir,
        "coresmart.toml",
        &manifest("control/tasks.md", "status = \"Status\", title = \"Task\""),
    );
    write(
        &dir,
        "control/tasks.md",
        "# Tasks\n\n| Task | Status |\n| --- | --- |\n| Alpha | doing |\n| Beta | todo |\n",
    );
    let before = snapshot(&dir);
    let manifest = Manifest::load(&dir).expect("manifest");
    let bound = build_board(&dir, &manifest).expect("bound board");
    let selection = TableSelection {
        relative: "control/tasks.md".into(),
        line: 3,
        status_header: "Status".into(),
        title_header: Some("Task".into()),
    };

    let selected = build_selection(&dir, &selection).expect("selected board");

    let selected_cards: Vec<(String, String)> = selected
        .columns
        .iter()
        .flat_map(|column| {
            column
                .cards
                .iter()
                .map(|card| (card.status.clone(), card.title.clone()))
        })
        .collect();
    let bound_cards: Vec<(String, String)> = bound
        .columns
        .iter()
        .flat_map(|column| {
            column
                .cards
                .iter()
                .map(|card| (card.status.clone(), card.title.clone()))
        })
        .collect();
    assert_eq!(selected_cards, bound_cards);
    assert_eq!(selected.total, bound.total);
    assert_eq!(selected.state, bound.state);
    let preview = distinct_statuses(&dir, &selection).expect("preview");
    assert_eq!(preview.distinct, 2);
    assert_eq!(preview.rows, 2);
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn frontmatter_keys_are_counted_once_per_file_and_status_like_keys_sort_first() {
    let dir = root();
    write(&dir, "a.md", "---\nstatus: open\ntitle: A\n---\n");
    write(&dir, "b.md", "---\nstatus: done\n---\n");
    write(&dir, "c.md", "---\ntitle: C\nowner: X\n---\n");
    write(&dir, "d.md", "---\nstatus: open\nstatus: done\n---\n");
    write(&dir, "e.md", "---\nstatus: unclosed\n");
    let snapshot_before = snapshot(&dir);

    let report = onboard_scan(&dir).expect("scan");

    assert_eq!(snapshot(&dir), snapshot_before);
    assert_eq!(report.frontmatter[0].key, "status");
    assert!(report.frontmatter[0].hinted);
    assert_eq!(report.frontmatter[0].files, 3);
    let title = report
        .frontmatter
        .iter()
        .find(|candidate| candidate.key == "title")
        .expect("title key");
    assert_eq!(title.files, 2);
    assert!(!title.hinted);
    assert!(report
        .frontmatter
        .iter()
        .any(|candidate| candidate.key == "owner"));
}
