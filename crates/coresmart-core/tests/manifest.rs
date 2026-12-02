//! Kernel tests: manifest parsing, validation, path safety and resolution.
//! All fixtures are synthetic; the kernel must be independent of any real
//! project, and must tolerate Unicode (e.g. RTL) file names a foreign
//! project may already use.

use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::{Error, Manifest, MANIFEST_FILE};
use tempfile::tempdir;

const VALID: &str = r#"
schema = "coresmart/workspace@1"

[project]
id    = "atlas"
name  = "Atlas"
root  = "."
lang  = "en"

[[packs]]
id      = "smart-control"
version = "^0.1"

[bindings.current-plan]
kind  = "field"
file  = "control/current-plan.md"
label = "Current plan"
match = "prefix"

[bindings.decisions]
kind    = "table"
file    = "control/decisions.md"
columns = { date = "Date" }
append  = true

[bindings.reports]
kind = "folder"
path = "control/reports"
glob = "*.md"
"#;

fn write_manifest(root: &Path, text: &str) {
    fs::write(root.join(MANIFEST_FILE), text).unwrap();
}

fn workspace() -> (tempfile::TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(&root).unwrap();
    (dir, root)
}

#[test]
fn parses_a_valid_manifest() {
    let (_dir, root) = workspace();
    write_manifest(&root, VALID);
    let manifest = Manifest::load(&root).unwrap();
    assert_eq!(manifest.project.name, "Atlas");
    assert_eq!(manifest.project.lang, "en");
    assert_eq!(manifest.packs.len(), 1);
    assert_eq!(manifest.bindings.len(), 3);
    assert_eq!(
        manifest.bindings["decisions"].columns.as_ref().unwrap()["date"],
        "Date"
    );
}

#[test]
fn missing_manifest_is_none_for_try_load() {
    let (_dir, root) = workspace();
    assert!(Manifest::try_load(&root).unwrap().is_none());
    match Manifest::load(&root) {
        Err(Error::ManifestNotFound(_)) => {}
        other => panic!("expected ManifestNotFound, got {other:?}"),
    }
}

#[test]
fn rejects_an_unknown_schema() {
    let (_dir, root) = workspace();
    write_manifest(&root, &VALID.replace("workspace@1", "workspace@2"));
    match Manifest::load(&root) {
        Err(Error::UnsupportedSchema { .. }) => {}
        other => panic!("expected UnsupportedSchema, got {other:?}"),
    }
}

#[test]
fn rejects_an_empty_project_name() {
    let (_dir, root) = workspace();
    write_manifest(&root, &VALID.replace("name  = \"Atlas\"", "name  = \"\""));
    match Manifest::load(&root) {
        Err(Error::EmptyProjectName) => {}
        other => panic!("expected EmptyProjectName, got {other:?}"),
    }
}

#[test]
fn rejects_an_unsupported_project_root() {
    let (_dir, root) = workspace();
    write_manifest(&root, &VALID.replace("root  = \".\"", "root  = \"sub\""));
    match Manifest::load(&root) {
        Err(Error::UnsupportedRoot(_)) => {}
        other => panic!("expected UnsupportedRoot, got {other:?}"),
    }
}

#[test]
fn rejects_bad_binding_ids() {
    for bad in ["Bad_ID", "-x", "x-", "todo--item", "ünicode"] {
        let (_dir, root) = workspace();
        let header = format!("[bindings.\"{bad}\"]");
        write_manifest(&root, &VALID.replace("[bindings.reports]", &header));
        assert!(
            matches!(Manifest::load(&root), Err(Error::BadBindingId(_))),
            "expected BadBindingId for {bad:?}"
        );
    }
}

#[test]
fn rejects_unsafe_paths() {
    for bad in ["/etc/passwd", "a/../b", "a//b", "trailing/", "", "a\\b"] {
        let (_dir, root) = workspace();
        let text = VALID.replace(
            "file    = \"control/decisions.md\"",
            // TOML literal string (single quotes): no escape processing, so a
            // backslash stays a backslash.
            &format!("file    = '{bad}'"),
        );
        write_manifest(&root, &text);
        assert!(
            matches!(Manifest::load(&root), Err(Error::UnsafeBindingPath { .. })),
            "expected UnsafeBindingPath for {bad:?}"
        );
    }
}

#[test]
fn folder_bindings_need_a_glob() {
    let (_dir, root) = workspace();
    let text = VALID.replace("glob = \"*.md\"", "");
    write_manifest(&root, &text);
    match Manifest::load(&root) {
        Err(Error::MissingGlob(_)) => {}
        other => panic!("expected MissingGlob, got {other:?}"),
    }
}

#[test]
fn unknown_top_level_keys_are_reported() {
    let (_dir, root) = workspace();
    write_manifest(&root, &format!("future = \"x\"\n{VALID}"));
    let manifest = Manifest::load(&root).unwrap();
    assert_eq!(manifest.unknown_keys(), vec!["future".to_string()]);
}

#[test]
fn resolves_bindings_and_reports_existence() {
    let (_dir, root) = workspace();
    fs::create_dir_all(root.join("control")).unwrap();
    fs::write(root.join("control/current-plan.md"), "# Current plan\n").unwrap();
    write_manifest(&root, VALID);

    let manifest = Manifest::load(&root).unwrap();
    let resolved = coresmart_core::resolve_bindings(&root, &manifest).unwrap();

    assert_eq!(resolved.len(), 3);
    let current_plan = resolved.iter().find(|b| b.id == "current-plan").unwrap();
    assert!(current_plan.exists);
    assert!(
        current_plan.warnings.is_empty(),
        "declared spec keys must not warn"
    );
    let reports = resolved.iter().find(|b| b.id == "reports").unwrap();
    assert!(reports.is_folder);
    assert!(!reports.exists);
    // Sorted by id: current-plan < decisions < reports.
    let ids: Vec<&str> = resolved.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, vec!["current-plan", "decisions", "reports"]);
}

#[test]
fn unicode_paths_are_supported() {
    let (_dir, root) = workspace();
    fs::create_dir_all(root.join("پروژه")).unwrap();
    fs::write(
        root.join("پروژه/تصمیمات.md"),
        "| تاریخ | تصمیم |\n|---|---|\n",
    )
    .unwrap();
    let text = r#"
schema = "coresmart/workspace@1"

[project]
name = "Atlas"

[bindings.decisions]
kind = "table"
file = "پروژه/تصمیمات.md"
"#;
    write_manifest(&root, text);
    let manifest = Manifest::load(&root).unwrap();
    let resolved = coresmart_core::resolve_bindings(&root, &manifest).unwrap();
    assert_eq!(resolved.len(), 1);
    assert!(resolved[0].exists);
}

#[test]
fn binding_paths_resolve_across_nfc_forms() {
    use unicode_normalization::UnicodeNormalization;

    let (_dir, root) = workspace();
    // A Persian (already-composed) folder, and a file stored decomposed (NFD):
    // "cafe" + combining acute.
    fs::create_dir_all(root.join("پروژه")).unwrap();
    let on_disk = "cafe\u{301}.md";
    let composed: String = on_disk.nfc().collect();
    assert_ne!(
        on_disk, composed,
        "fixture must differ in normalisation form"
    );
    fs::write(root.join("پروژه").join(on_disk), "# Decisions\n").unwrap();

    // The manifest declares the composed (NFC) form.
    let text = format!(
        r#"
schema = "coresmart/workspace@1"

[project]
name = "Atlas"

[bindings.decisions]
kind = "file"
file = "پروژه/{composed}"
"#
    );
    write_manifest(&root, &text);
    let manifest = Manifest::load(&root).unwrap();
    let resolved = coresmart_core::resolve_bindings(&root, &manifest).unwrap();
    assert_eq!(resolved.len(), 1);
    assert!(
        resolved[0].exists,
        "NFC-declared path must resolve an NFD file on disk"
    );
    // The resolved target points at the real on-disk file.
    assert!(resolved[0].target.is_file());
}
