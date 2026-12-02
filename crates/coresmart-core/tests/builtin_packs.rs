//! Tests for the built-in method packs shipped under `packs/`.
//! Packs are data: they must validate through the same generic API as user packs.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::pack::load;

const PACK_IDS: [&str; 2] = ["smart-control", "decision-records"];

fn packs_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs")
}

fn fluent_ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(id, _)| id.trim().to_string())
        .filter(|id| id.starts_with(|ch: char| ch.is_ascii_lowercase()))
        .collect()
}

#[test]
fn smart_control_declares_the_canonical_seven_entities() {
    let report = load(&packs_dir().join("smart-control")).unwrap();
    assert!(
        report.warnings.is_empty(),
        "warnings: {:?}",
        report.warnings
    );
    assert_eq!(report.pack.pack.id, "smart-control");
    assert_eq!(report.pack.pack.version, "0.1.0");
    let ids: Vec<&str> = report.pack.entities.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "decision",
            "current-plan",
            "current-point",
            "problem",
            "task",
            "report",
            "blocker"
        ]
    );
    let required: Vec<&str> = report
        .pack
        .entities
        .iter()
        .filter(|e| e.required)
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(required, ["decision", "current-plan", "current-point"]);
}

#[test]
fn decision_records_declares_the_workspace_spec_shape() {
    let report = load(&packs_dir().join("decision-records")).unwrap();
    assert!(
        report.warnings.is_empty(),
        "warnings: {:?}",
        report.warnings
    );
    assert_eq!(report.pack.pack.id, "decision-records");
    let decision = report
        .pack
        .entities
        .iter()
        .find(|e| e.id == "decision")
        .unwrap();
    assert_eq!(decision.kind, "table");
    let raw = fs::read_to_string(packs_dir().join("decision-records/pack.toml")).unwrap();
    let value: toml::Value = toml::from_str(&raw).unwrap();
    let columns = &value["entities"][0]["columns"];
    assert_eq!(columns["date"].as_str(), Some("Date"));
    assert_eq!(columns["decision"].as_str(), Some("Decision"));
    assert_eq!(columns["description"].as_str(), Some("Description"));
    assert_eq!(columns["related"].as_str(), Some("Related"));
}

#[test]
fn built_in_packs_define_their_fluent_keys_in_both_locales() {
    for id in PACK_IDS {
        let dir = packs_dir().join(id);
        let report = load(&dir).unwrap();
        let en = fs::read_to_string(dir.join("locales/en/main.ftl")).unwrap();
        let fa = fs::read_to_string(dir.join("locales/fa/main.ftl")).unwrap();
        let en_ids = fluent_ids(&en);
        assert_eq!(en_ids, fluent_ids(&fa), "locale parity for {id}");
        for key in [
            &report.pack.pack.name_key,
            &report.pack.pack.description_key,
        ]
        .into_iter()
        .flatten()
        {
            assert!(
                en_ids.contains(key),
                "pack {id} does not define Fluent id {key}"
            );
        }
    }
}

#[test]
fn declared_templates_exist_inside_their_pack() {
    for id in PACK_IDS {
        let dir = packs_dir().join(id);
        let report = load(&dir).unwrap();
        assert!(
            !report.pack.templates.is_empty(),
            "pack {id} has no templates"
        );
        for template in &report.pack.templates {
            assert!(
                dir.join(&template.path).is_file(),
                "pack {id} is missing {}",
                template.path
            );
        }
    }
}
