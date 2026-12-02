//! Kernel tests: method-pack manifest parsing and validation.
//! Fixtures are synthetic; validation must never write into the pack folder.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use coresmart_core::pack::{load, parse, PACK_FILE};
use coresmart_core::Error;
use tempfile::tempdir;

const VALID: &str = r#"
schema = "coresmart/pack@1"

[pack]
id = "smart-control"
version = "0.1.0"
name_key = "pack-smart-control-name"

[[entities]]
id = "decision"
kind = "table"
required = true

[[entities]]
id = "current-plan"
kind = "field"
required = false

[[templates]]
id = "decision-row"
path = "templates/decision-row.md"

[[views]]
id = "control-board"
kind = "board"

[[gates]]
id = "decision-has-date"
entity = "decision"
"#;

fn snapshot(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for entry in fs::read_dir(dir).unwrap() {
        out.insert(entry.unwrap().file_name().to_string_lossy().into_owned());
    }
    out
}

#[test]
fn parses_a_valid_pack_without_warnings() {
    let report = parse(VALID).unwrap();
    assert!(report.warnings.is_empty());
    assert_eq!(report.pack.pack.id, "smart-control");
    assert_eq!(report.pack.pack.version, "0.1.0");
    assert_eq!(report.pack.entities.len(), 2);
    assert_eq!(report.pack.entities[0].id, "decision");
    assert!(report.pack.entities[0].required);
    assert!(!report.pack.entities[1].required);
    assert_eq!(report.pack.templates.len(), 1);
    assert_eq!(report.pack.views.len(), 1);
    assert_eq!(report.pack.gates.len(), 1);
}

#[test]
fn rejects_an_unsupported_pack_schema() {
    let text = VALID.replace("coresmart/pack@1", "coresmart/pack@2");
    match parse(&text) {
        Err(Error::UnsupportedPackSchema { found, supported }) => {
            assert_eq!(found, "coresmart/pack@2");
            assert_eq!(supported, "coresmart/pack@1");
        }
        other => panic!("expected UnsupportedPackSchema, got {other:?}"),
    }
}

#[test]
fn rejects_a_bad_pack_id() {
    let text = VALID.replace("id = \"smart-control\"", "id = \"Smart_Control\"");
    match parse(&text) {
        Err(Error::BadPackId { section, .. }) => assert_eq!(section, "pack"),
        other => panic!("expected BadPackId, got {other:?}"),
    }
}

#[test]
fn rejects_an_empty_pack_version() {
    let text = VALID.replace("version = \"0.1.0\"", "version = \"\"");
    assert!(matches!(parse(&text), Err(Error::EmptyPackVersion)));
}

#[test]
fn rejects_a_range_version() {
    let text = VALID.replace("version = \"0.1.0\"", "version = \"^0.1\"");
    assert!(matches!(parse(&text), Err(Error::RangePackVersion(_))));
}

#[test]
fn warns_on_unknown_keys_instead_of_rejecting_the_pack() {
    let text = format!("surprise = 1\n{VALID}").replace(
        "version = \"0.1.0\"",
        "version = \"0.1.0\"\nextra_key = true",
    );
    let report = parse(&text).unwrap();
    assert!(report.warnings.iter().any(|w| w.contains("surprise")));
    assert!(report.warnings.iter().any(|w| w.contains("extra_key")));
}

#[test]
fn rejects_an_unknown_entity_kind() {
    let text = VALID.replace("kind = \"table\"", "kind = \"widget\"");
    match parse(&text) {
        Err(Error::UnknownEntityKind { id, kind }) => {
            assert_eq!(id, "decision");
            assert_eq!(kind, "widget");
        }
        other => panic!("expected UnknownEntityKind, got {other:?}"),
    }
}

#[test]
fn rejects_an_unsafe_template_path() {
    let text = VALID.replace(
        "path = \"templates/decision-row.md\"",
        "path = \"../outside.md\"",
    );
    match parse(&text) {
        Err(Error::UnsafePackPath { section, .. }) => assert_eq!(section, "template"),
        other => panic!("expected UnsafePackPath, got {other:?}"),
    }
}

#[test]
fn rejects_duplicate_entity_ids() {
    let text = VALID.replace("id = \"current-plan\"", "id = \"decision\"");
    assert!(matches!(parse(&text), Err(Error::DuplicatePackItem { .. })));
}

#[test]
fn rejects_a_gate_that_references_an_undeclared_entity() {
    let text = VALID.replace("entity = \"decision\"", "entity = \"ghost\"");
    assert!(matches!(parse(&text), Err(Error::UnknownPackEntity { .. })));
}

#[test]
fn loads_pack_toml_from_a_folder_without_writing_to_it() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join(PACK_FILE), VALID).unwrap();
    let before = snapshot(root);

    let report = load(root).unwrap();

    assert_eq!(report.pack.pack.id, "smart-control");
    assert_eq!(snapshot(root), before);
}

#[test]
fn reports_a_missing_pack_file() {
    let dir = tempdir().unwrap();
    assert!(matches!(load(dir.path()), Err(Error::PackNotFound(_))));
}

#[test]
fn json_schema_declares_the_supported_pack_schema() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/pack-1.json");
    let raw = fs::read_to_string(path).unwrap();
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(value["$id"], "schemas/pack-1.json");
    assert_eq!(value["properties"]["schema"]["const"], "coresmart/pack@1");
}

#[test]
fn json_schema_allows_table_columns_on_entities() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/pack-1.json");
    let raw = fs::read_to_string(path).unwrap();
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let columns = &value["properties"]["entities"]["items"]["properties"]["columns"];
    assert!(
        columns.is_object(),
        "schema has no entity.columns definition"
    );
}
