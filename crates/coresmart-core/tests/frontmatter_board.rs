//! Kernel tests: front-matter boards and byte-preserving scalar writes (ADR-0027).

use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::proposal::sha256_hex;
use coresmart_core::writer::{apply, Edit};
use coresmart_core::{build_board, frontmatter, Error, Manifest, MANIFEST_FILE};
use tempfile::tempdir;

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

fn fixture(files: &[(&str, &str)]) -> Fixture {
    let dir = tempdir().unwrap();
    let root = dir.path().join("project");
    fs::create_dir_all(root.join("notes")).unwrap();
    for (name, text) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    Fixture { _dir: dir, root }
}

fn manifest(extra: &str) -> String {
    format!(
        "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\n\n[bindings.tasks]\nkind = \"frontmatter\"\n{extra}\n"
    )
}

fn write_manifest(f: &Fixture, text: &str) {
    fs::write(f.root.join(MANIFEST_FILE), text).unwrap();
}

fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let relative = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .to_string();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                out.push((relative, fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

const FILE: &str = "---\ntitle: Alpha\nstatus: open\n---\n\nBody\n";

#[test]
fn frontmatter_board_makes_one_card_per_file() {
    let f = fixture(&[
        ("notes/a.md", "---\ntitle: First\nstatus: open\n---\n"),
        ("notes/b.md", "---\ntitle: Second\nstatus: done\n---\n"),
    ]);
    write_manifest(
        &f,
        &manifest("path = \"notes\"\nglob = \"*.md\"\ncolumns = { status = \"status\", title = \"title\" }"),
    );
    let manifest = Manifest::load(&f.root).unwrap();

    let view = build_board(&f.root, &manifest).unwrap();

    assert_eq!(view.total, 2);
    let cards: Vec<_> = view
        .columns
        .iter()
        .flat_map(|column| column.cards.clone())
        .collect();
    assert!(cards.iter().all(|card| card.row == 0));
    assert!(cards.iter().all(|card| card.row_hash.len() == 64));
    assert!(cards.iter().any(|card| card.title == "First"));
    assert!(cards.iter().any(|card| card.title == "Second"));
    assert!(view.columns.iter().any(|column| column.status == "open"));
    assert!(view.columns.iter().any(|column| column.status == "done"));
}

#[test]
fn frontmatter_board_reports_missing_and_duplicate_keys() {
    let f = fixture(&[
        ("notes/a.md", "---\ntitle: A\n---\n"),
        ("notes/b.md", "---\nstatus: open\nstatus: done\n---\n"),
        ("notes/c.md", "no front matter\n"),
    ]);
    write_manifest(
        &f,
        &manifest("path = \"notes\"\nglob = \"*.md\"\ncolumns = { status = \"status\" }"),
    );
    let manifest = Manifest::load(&f.root).unwrap();

    let view = build_board(&f.root, &manifest).unwrap();

    assert_eq!(view.total, 0);
    assert!(view
        .diagnostics
        .iter()
        .any(|item| item.contains("missing key")));
    assert!(view
        .diagnostics
        .iter()
        .any(|item| item.contains("ambiguous key")));
    let root = f.root.to_string_lossy();
    assert!(view
        .diagnostics
        .iter()
        .all(|item| !item.contains(root.as_ref())));
    assert!(!format!("{view:?}").contains(root.as_ref()));
}

#[test]
fn frontmatter_board_reports_an_unclosed_block() {
    let f = fixture(&[("notes/a.md", "---\nstatus: open\nBody\n")]);
    write_manifest(
        &f,
        &manifest("path = \"notes\"\nglob = \"*.md\"\ncolumns = { status = \"status\" }"),
    );
    let manifest = Manifest::load(&f.root).unwrap();

    let view = build_board(&f.root, &manifest).unwrap();

    assert_eq!(
        view.state,
        coresmart_core::board::BoardState::MalformedTable
    );
    assert!(view.diagnostics[0].contains("unclosed front matter"));
}

fn key_line(text: &str, key: &str) -> frontmatter::KeyLine {
    let lines = frontmatter::key_lines(text, key).unwrap();
    assert_eq!(lines.len(), 1);
    lines[0].clone()
}

#[test]
fn quoted_value_keeps_quotes_spacing_comment_and_crlf() {
    let f = fixture(&[(
        "notes/a.md",
        "---\r\ntitle: keep\r\nstatus:   \"open\"   # note\r\n---\r\nBody\r\n",
    )]);
    let text = fs::read_to_string(f.root.join("notes/a.md")).unwrap();
    let line = key_line(&text, "status");

    apply(
        &f.root,
        "notes/a.md",
        &sha256_hex(text.as_bytes()),
        &Edit::SetFrontMatter {
            key: "status".to_string(),
            line_hash: line.line_hash.clone(),
            value: "done".to_string(),
        },
    )
    .unwrap();

    assert_eq!(
        fs::read(f.root.join("notes/a.md")).unwrap(),
        b"---\r\ntitle: keep\r\nstatus:   \"done\"   # note\r\n---\r\nBody\r\n"
    );
}

#[test]
fn single_quoted_and_unquoted_values_are_replaced_in_their_own_style() {
    let f = fixture(&[("notes/a.md", "---\nstatus: 'open'\n---\n")]);
    let text = fs::read_to_string(f.root.join("notes/a.md")).unwrap();
    let line = key_line(&text, "status");
    apply(
        &f.root,
        "notes/a.md",
        &sha256_hex(text.as_bytes()),
        &Edit::SetFrontMatter {
            key: "status".to_string(),
            line_hash: line.line_hash,
            value: "done".to_string(),
        },
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(f.root.join("notes/a.md")).unwrap(),
        "---\nstatus: 'done'\n---\n"
    );

    let f = fixture(&[("notes/a.md", "---\nstatus: open\n---\n")]);
    let text = fs::read_to_string(f.root.join("notes/a.md")).unwrap();
    let line = key_line(&text, "status");
    apply(
        &f.root,
        "notes/a.md",
        &sha256_hex(text.as_bytes()),
        &Edit::SetFrontMatter {
            key: "status".to_string(),
            line_hash: line.line_hash,
            value: "در حال انجام".to_string(),
        },
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(f.root.join("notes/a.md")).unwrap(),
        "---\nstatus: در حال انجام\n---\n"
    );
}

#[test]
fn persian_value_with_a_space_and_a_persian_file_name_are_supported() {
    let f = fixture(&[("notes/وظایف.md", "---\nوضعیت: پیشرو\nعنوان: آلفا\n---\n")]);
    let text = fs::read_to_string(f.root.join("notes/وظایف.md")).unwrap();
    let line = key_line(&text, "وضعیت");

    apply(
        &f.root,
        "notes/وظایف.md",
        &sha256_hex(text.as_bytes()),
        &Edit::SetFrontMatter {
            key: "وضعیت".to_string(),
            line_hash: line.line_hash,
            value: "تکمیل شده".to_string(),
        },
    )
    .unwrap();

    assert_eq!(
        fs::read_to_string(f.root.join("notes/وظایف.md")).unwrap(),
        "---\nوضعیت: تکمیل شده\nعنوان: آلفا\n---\n"
    );
}

#[test]
fn a_file_without_front_matter_is_ambiguous_and_unchanged() {
    let f = fixture(&[("notes/a.md", "plain text\n")]);
    let text = fs::read_to_string(f.root.join("notes/a.md")).unwrap();
    let hash = sha256_hex(text.as_bytes());

    let result = apply(
        &f.root,
        "notes/a.md",
        &hash,
        &Edit::SetFrontMatter {
            key: "status".to_string(),
            line_hash: "0".repeat(64),
            value: "done".to_string(),
        },
    );

    assert!(matches!(result, Err(Error::AmbiguousRow { matches: 0 })));
    assert_eq!(fs::read_to_string(f.root.join("notes/a.md")).unwrap(), text);
}

#[test]
fn a_malformed_block_and_a_duplicate_key_are_refused() {
    let f = fixture(&[("notes/a.md", "---\nstatus: open\nBody\n")]);
    let text = fs::read_to_string(f.root.join("notes/a.md")).unwrap();
    let hash = sha256_hex(text.as_bytes());
    let result = apply(
        &f.root,
        "notes/a.md",
        &hash,
        &Edit::SetFrontMatter {
            key: "status".to_string(),
            line_hash: "0".repeat(64),
            value: "done".to_string(),
        },
    );
    assert!(matches!(result, Err(Error::UnclosedFrontMatter)));

    let f = fixture(&[("notes/a.md", "---\nstatus: open\nstatus: done\n---\n")]);
    let text = fs::read_to_string(f.root.join("notes/a.md")).unwrap();
    let result = apply(
        &f.root,
        "notes/a.md",
        &sha256_hex(text.as_bytes()),
        &Edit::SetFrontMatter {
            key: "status".to_string(),
            line_hash: "0".repeat(64),
            value: "done".to_string(),
        },
    );
    assert!(matches!(result, Err(Error::AmbiguousRow { matches: 2 })));
    assert_eq!(fs::read_to_string(f.root.join("notes/a.md")).unwrap(), text);
}

#[test]
fn a_changed_value_line_is_stale_for_that_row() {
    let f = fixture(&[("notes/a.md", FILE)]);
    let line = key_line(FILE, "status");
    fs::write(f.root.join("notes/a.md"), FILE.replace("open", "doing")).unwrap();
    let changed = fs::read_to_string(f.root.join("notes/a.md")).unwrap();

    let result = apply(
        &f.root,
        "notes/a.md",
        &sha256_hex(changed.as_bytes()),
        &Edit::SetFrontMatter {
            key: "status".to_string(),
            line_hash: line.line_hash,
            value: "done".to_string(),
        },
    );

    assert!(matches!(result, Err(Error::AmbiguousRow { matches: 1 })));
    assert_eq!(
        fs::read_to_string(f.root.join("notes/a.md")).unwrap(),
        changed
    );
}

#[test]
fn two_files_with_the_same_value_do_not_retarget() {
    let same = "---\nstatus: open\n---\n";
    let f = fixture(&[("notes/a.md", same), ("notes/b.md", same)]);
    let line = key_line(same, "status");

    apply(
        &f.root,
        "notes/b.md",
        &sha256_hex(same.as_bytes()),
        &Edit::SetFrontMatter {
            key: "status".to_string(),
            line_hash: line.line_hash,
            value: "done".to_string(),
        },
    )
    .unwrap();

    assert_eq!(fs::read_to_string(f.root.join("notes/a.md")).unwrap(), same);
    assert_eq!(
        fs::read_to_string(f.root.join("notes/b.md")).unwrap(),
        "---\nstatus: done\n---\n"
    );
}

#[test]
fn applying_writes_nothing_before_approval_and_nothing_else() {
    let f = fixture(&[("notes/a.md", FILE), ("notes/b.md", "keep me\n")]);
    let before = snapshot(&f.root);
    let line = key_line(FILE, "status");

    apply(
        &f.root,
        "notes/a.md",
        &sha256_hex(FILE.as_bytes()),
        &Edit::SetFrontMatter {
            key: "status".to_string(),
            line_hash: line.line_hash,
            value: "done".to_string(),
        },
    )
    .unwrap();

    let after = snapshot(&f.root);
    assert_eq!(after.len(), before.len());
    assert_eq!(after[0].1, FILE.replace("open", "done").into_bytes());
    assert_eq!(after[1].1, before[1].1);
}
