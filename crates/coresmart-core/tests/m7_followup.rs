use std::fs;
use std::path::PathBuf;

use coresmart_core::{build_cockpit, build_decision_memory, build_session, Manifest};

fn root() -> PathBuf {
    tempfile::tempdir().expect("temp dir").keep()
}

fn manifest() -> String {
    "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"en\"\n\n[bindings.current-point]\nkind = \"field\"\nfile = \"control/point.md\"\nlabel = \"Point\"\nmatch = \"prefix\"\n\n[bindings.decisions]\nkind = \"table\"\nfile = \"control/decisions.md\"\ncolumns = { decision = \"Decision\" }\n"
        .to_string()
}

#[test]
fn guided_session_focuses_the_first_anomaly() {
    let dir = root();
    fs::write(dir.join("coresmart.toml"), manifest()).expect("manifest");
    fs::create_dir_all(dir.join("control")).expect("dir");
    fs::write(dir.join("control/point.md"), "Point: ship\n").expect("point");
    let parsed = Manifest::load(&dir).expect("manifest");
    let cockpit = build_cockpit(&dir, &parsed).expect("cockpit");

    let steps = build_session(&cockpit);

    assert_eq!(steps.len(), 4);
    assert_eq!(steps[0].id, "observe");
    assert_eq!(steps[1].id, "orient");
    assert_eq!(steps[1].focus_slot.as_deref(), Some("current-plan"));
    assert_eq!(steps[3].id, "verify");
}

#[test]
fn decision_memory_reads_table_rows_with_relative_paths_and_lines() {
    let dir = root();
    fs::write(dir.join("coresmart.toml"), manifest()).expect("manifest");
    fs::create_dir_all(dir.join("control")).expect("dir");
    fs::write(dir.join("control/point.md"), "Point: ship\n").expect("point");
    fs::write(
        dir.join("control/decisions.md"),
        "| Decision | Date |\n| --- | --- |\n| ship M7 | 2026-12-04 |\n",
    )
    .expect("decisions");
    let parsed = Manifest::load(&dir).expect("manifest");

    let memory = build_decision_memory(&dir, &parsed).expect("memory");

    assert_eq!(memory.state, "valid");
    assert_eq!(memory.records.len(), 1);
    assert_eq!(memory.records[0].title, "ship M7");
    assert_eq!(memory.records[0].relative, "control/decisions.md");
    assert_eq!(memory.records[0].line, 3);
}

#[test]
fn decision_memory_reports_an_unbound_slot_without_inventing_records() {
    let dir = root();
    let text =
        "schema = \"coresmart/workspace@1\"\n\n[project]\nname = \"Synthetic\"\nlang = \"en\"\n";
    fs::write(dir.join("coresmart.toml"), text).expect("manifest");
    let parsed = Manifest::load(&dir).expect("manifest");

    let memory = build_decision_memory(&dir, &parsed).expect("memory");

    assert_eq!(memory.state, "missing-binding");
    assert!(memory.records.is_empty());
}
