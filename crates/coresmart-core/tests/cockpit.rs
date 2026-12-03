use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::{
    build_cockpit, CockpitView, Freshness, Manifest, EMPTY_SLOT, MISSING_BINDING, MISSING_FILE,
    SLOTS,
};

const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"

[project]
name = "Synthetic Project"
lang = "fa"

[bindings.current-plan]
kind = "field"
file = "control/current-plan.md"
label = "Current plan"
match = "prefix"

[bindings.current-point]
kind = "file"
file = "control/current-point.md"

[bindings.problems]
kind = "file"
file = "control/problems.md"

[bindings.obstacles]
kind = "file"
file = "control/absent.md"

[bindings.decisions]
kind = "table"
file = "control/decisions.md"

[bindings.tasks]
kind = "file"
file = "control/tasks.md"

[bindings.reports]
kind = "folder"
path = "control/reports"
glob = "*.md"
"#;

fn fixture() -> PathBuf {
    let root = tempfile::tempdir().expect("temp dir").keep();
    fs::create_dir_all(root.join("control/reports")).expect("control dirs");
    fs::write(root.join("coresmart.toml"), MANIFEST).expect("manifest");
    fs::write(
        root.join("control/current-plan.md"),
        "---\ndate: 2026-12-01\n---\nCurrent plan: ship M7\n",
    )
    .expect("current plan");
    fs::write(root.join("control/current-point.md"), "# Now\n").expect("current point");
    fs::write(root.join("control/problems.md"), "  \n").expect("empty problems");
    fs::write(
        root.join("control/decisions.md"),
        "# Decisions\n\n| Date | Decision |\n| --- | --- |\n",
    )
    .expect("decisions");
    fs::write(root.join("control/tasks.md"), "- [ ] task\n").expect("tasks");
    fs::write(
        root.join("control/reports/week-01.md"),
        "---\ndate: 2026-12-02\ntitle: Week 1\n---\nReport\n",
    )
    .expect("report");
    root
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
fn cockpit_lists_seven_slots_in_canonical_order() {
    let root = fixture();
    let manifest = Manifest::load(&root).expect("manifest");
    let view: CockpitView = build_cockpit(&root, &manifest).expect("cockpit");

    let ids: Vec<&str> = view.slots.iter().map(|slot| slot.id.as_str()).collect();
    assert_eq!(ids, SLOTS);
    assert_eq!(view.slots.len(), 7);
}

#[test]
fn cockpit_reports_freshness_and_anomalies_from_files() {
    let root = fixture();
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_cockpit(&root, &manifest).expect("cockpit");

    let plan = view
        .slots
        .iter()
        .find(|slot| slot.id == "current-plan")
        .expect("plan");
    assert_eq!(plan.freshness, Freshness::Fresh);
    assert_eq!(plan.date.as_deref(), Some("2026-12-01"));
    assert_eq!(plan.entries, 1);

    let problems = view
        .slots
        .iter()
        .find(|slot| slot.id == "problems")
        .expect("problems");
    assert_eq!(problems.freshness, Freshness::Stale);
    assert_eq!(problems.anomalies, vec![EMPTY_SLOT]);

    let obstacles = view
        .slots
        .iter()
        .find(|slot| slot.id == "obstacles")
        .expect("obstacles");
    assert_eq!(obstacles.freshness, Freshness::Unknown);
    assert_eq!(obstacles.anomalies, vec![MISSING_FILE]);

    let reports = view
        .slots
        .iter()
        .find(|slot| slot.id == "reports")
        .expect("reports");
    assert_eq!(reports.freshness, Freshness::Fresh);
    assert_eq!(reports.entries, 1);
    assert_eq!(reports.date.as_deref(), Some("2026-12-02"));

    assert_eq!(view.anomalies, vec![EMPTY_SLOT, MISSING_FILE]);
}

#[test]
fn cockpit_reports_unbound_slots_without_hiding_them() {
    let root = tempfile::tempdir().expect("temp dir").keep();
    fs::write(
        root.join("coresmart.toml"),
        r#"schema = "coresmart/workspace@1"

[project]
name = "Empty"
lang = "en"
"#,
    )
    .expect("manifest");
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_cockpit(&root, &manifest).expect("cockpit");

    assert_eq!(view.slots.len(), 7);
    assert!(view.slots.iter().all(|slot| !slot.present));
    assert!(view
        .slots
        .iter()
        .all(|slot| slot.freshness == Freshness::Unknown));
    assert!(view
        .slots
        .iter()
        .all(|slot| slot.anomalies == vec![MISSING_BINDING]));
    assert_eq!(view.anomalies, vec![MISSING_BINDING]);
}

#[test]
fn building_a_cockpit_writes_nothing_into_the_workspace() {
    let root = fixture();
    let before = snapshot(&root);
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_cockpit(&root, &manifest).expect("cockpit");
    assert_eq!(view.slots.len(), 7);
    assert_eq!(snapshot(&root), before);
}

#[test]
fn pack_entity_aliases_map_to_canonical_slots() {
    let root = tempfile::tempdir().expect("temp dir").keep();
    fs::create_dir_all(root.join("control/reports")).expect("reports dir");
    fs::write(
        root.join("coresmart.toml"),
        r#"schema = "coresmart/workspace@1"

[project]
name = "Pack Project"
lang = "en"

[bindings.problem]
kind = "file"
file = "control/problems.md"

[bindings.blocker]
kind = "file"
file = "control/blockers.md"

[bindings.decision]
kind = "table"
file = "control/decisions.md"

[bindings.task]
kind = "file"
file = "control/tasks.md"

[bindings.report]
kind = "folder"
path = "control/reports"
glob = "*.md"
"#,
    )
    .expect("manifest");
    for file in ["problems.md", "blockers.md", "decisions.md", "tasks.md"] {
        fs::write(root.join("control").join(file), "# note\n").expect("entry");
    }
    let manifest = Manifest::load(&root).expect("manifest");
    let view = build_cockpit(&root, &manifest).expect("cockpit");

    let problems = view
        .slots
        .iter()
        .find(|slot| slot.id == "problems")
        .expect("problems");
    assert_eq!(problems.relative, "control/problems.md");
    let obstacles = view
        .slots
        .iter()
        .find(|slot| slot.id == "obstacles")
        .expect("obstacles");
    assert_eq!(obstacles.relative, "control/blockers.md");
    let decisions = view
        .slots
        .iter()
        .find(|slot| slot.id == "decisions")
        .expect("decisions");
    assert_eq!(decisions.relative, "control/decisions.md");
    assert_eq!(decisions.freshness, Freshness::Fresh);
    let tasks = view
        .slots
        .iter()
        .find(|slot| slot.id == "tasks")
        .expect("tasks");
    assert!(tasks.present);
    let reports = view
        .slots
        .iter()
        .find(|slot| slot.id == "reports")
        .expect("reports");
    assert_eq!(reports.freshness, Freshness::Stale);
    assert_eq!(view.anomalies, vec![EMPTY_SLOT, MISSING_BINDING]);
}
