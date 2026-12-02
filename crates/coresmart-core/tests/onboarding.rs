//! Tests for the M3 onboarding recipe and its manifest example.
//! The recipe must be executable: its TOML example has to load, resolve and
//! describe a project with Unicode file names without writing into it.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::{resolve_bindings, Manifest, MANIFEST_FILE};
use tempfile::tempdir;

fn docs_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

fn recipe() -> String {
    fs::read_to_string(docs_dir().join("ONBOARDING.md")).unwrap()
}

fn example_manifest() -> String {
    let mut block = Vec::new();
    let mut inside = false;
    let text = recipe();
    for line in text.lines() {
        if line.trim() == "```toml" {
            inside = true;
            continue;
        }
        if inside && line.trim() == "```" {
            break;
        }
        if inside {
            block.push(line);
        }
    }
    assert!(!block.is_empty(), "ONBOARDING.md has no TOML example");
    block.join("\n")
}

fn snapshot(root: &Path) -> BTreeSet<String> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let relative = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                out.insert(relative);
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn onboarding_example_manifest_is_loadable_and_maps_unicode_paths() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join(MANIFEST_FILE), example_manifest()).unwrap();

    let manifest = Manifest::load(root).unwrap();

    assert_eq!(manifest.packs.len(), 2);
    assert!(manifest.packs.iter().all(|pack| pack.version == "0.1.0"));
    assert_eq!(manifest.bindings.len(), 7);
    let unicode = manifest
        .bindings
        .values()
        .filter(|binding| {
            !binding
                .file
                .as_ref()
                .or(binding.path.as_ref())
                .unwrap()
                .is_ascii()
        })
        .count();
    assert_eq!(unicode, 7, "all example paths should be non-ASCII");

    for binding in manifest.bindings.values() {
        if let Some(file) = &binding.file {
            let target = root.join(file);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(&target, "").unwrap();
        }
        if let Some(path) = &binding.path {
            fs::create_dir_all(root.join(path)).unwrap();
        }
    }
    let before = snapshot(root);

    let resolved = resolve_bindings(root, &manifest).unwrap();

    assert!(
        resolved.iter().all(|binding| binding.exists),
        "unresolved bindings: {:?}",
        resolved
            .iter()
            .filter(|binding| !binding.exists)
            .map(|binding| binding.id.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(snapshot(root), before);
}

#[test]
fn onboarding_recipe_names_packs_and_validation_commands() {
    let text = recipe();
    for token in [
        "smart-control",
        "decision-records",
        "coresmart inspect",
        "coresmart pack validate",
        "CORE-SMART Data",
        "zero footprint",
        "NFC",
    ] {
        assert!(text.contains(token), "recipe is missing {token}");
    }
}

#[test]
fn onboarding_recipe_stays_project_independent() {
    let text = recipe();
    for token in ["GG-SMART", "/home/", "C:\\Users", "Mohsen"] {
        assert!(!text.contains(token), "recipe leaked {token}");
    }
}

#[test]
fn handoff_and_readme_link_to_the_recipe() {
    let handoff = fs::read_to_string(docs_dir().join("HANDOFF.md")).unwrap();
    assert!(handoff.contains("[ONBOARDING.md](ONBOARDING.md)"));
    let readme = fs::read_to_string(docs_dir().join("../README.md")).unwrap();
    assert!(readme.contains("[docs/ONBOARDING.md](docs/ONBOARDING.md)"));
}
