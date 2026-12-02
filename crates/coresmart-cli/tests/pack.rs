//! CLI tests: `coresmart pack validate <dir>`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use clap::Parser;
use coresmart_cli::{validate_pack, Cli, Command, PackCommand};
use tempfile::tempdir;

const VALID: &str = r#"
schema = "coresmart/pack@1"

[pack]
id = "decision-records"
version = "0.1.0"

[[entities]]
id = "decision"
kind = "table"
"#;

fn snapshot(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for entry in fs::read_dir(dir).unwrap() {
        out.insert(entry.unwrap().file_name().to_string_lossy().into_owned());
    }
    out
}

#[test]
fn cli_parses_pack_validate_with_an_explicit_directory() {
    let cli = Cli::try_parse_from(["coresmart", "pack", "validate", "some/pack"]).unwrap();
    match cli.command {
        Command::Pack {
            command: PackCommand::Validate { dir },
        } => assert_eq!(dir.to_string_lossy(), "some/pack"),
        other => panic!("expected pack validate, got {other:?}"),
    }
}

#[test]
fn pack_validate_reports_the_pack_and_its_warnings() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("pack.toml"),
        format!("surprise = 1\n{VALID}"),
    )
    .unwrap();
    let before = snapshot(dir.path());

    let report = validate_pack(dir.path()).unwrap();

    assert!(report.contains("decision-records 0.1.0"));
    assert!(report.contains("surprise"));
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn pack_validate_returns_an_error_for_an_invalid_pack() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("pack.toml"),
        VALID.replace("pack@1", "pack@2"),
    )
    .unwrap();
    assert!(validate_pack(dir.path()).is_err());
}

#[test]
fn cli_validates_the_bundled_packs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    for id in ["smart-control", "decision-records"] {
        let report = validate_pack(&root.join(id)).unwrap();
        assert!(report.contains(id), "missing id in report: {report}");
        assert!(
            !report.contains("diagnostics:"),
            "unexpected diagnostics for {id}: {report}"
        );
    }
}
