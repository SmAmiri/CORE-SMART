//! Kernel tests: Agent Skills are instruction text from the data directory.

use std::fs;
use std::path::Path;

use coresmart_core::skills::{list, load, SkillSummary, SKILLS_DIR, SKILL_FILE};
use coresmart_core::Error;
use tempfile::tempdir;

fn meta(name: &str, description: &str) -> String {
    format!("name: {name}\ndescription: {description}")
}

fn write_skill(data_dir: &Path, id: &str, front: &str, body: &str) {
    let dir = data_dir.join(SKILLS_DIR).join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(SKILL_FILE), format!("---\n{front}\n---\n{body}\n")).unwrap();
}

#[test]
fn missing_skills_directory_is_empty_and_never_created() {
    let dir = tempdir().unwrap();

    assert!(list(dir.path()).unwrap().is_empty());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn list_returns_sorted_summaries_without_instruction_bodies() {
    let dir = tempdir().unwrap();
    write_skill(
        dir.path(),
        "beta",
        &meta("Beta", "second"),
        "BODY-BETA-DO-NOT-EXPOSE",
    );
    write_skill(
        dir.path(),
        "alpha",
        &meta("Alpha", "first"),
        "BODY-ALPHA-DO-NOT-EXPOSE",
    );

    let summaries = list(dir.path()).unwrap();

    assert_eq!(
        summaries,
        vec![
            SkillSummary {
                id: "alpha".to_string(),
                name: "Alpha".to_string(),
                description: "first".to_string(),
            },
            SkillSummary {
                id: "beta".to_string(),
                name: "Beta".to_string(),
                description: "second".to_string(),
            },
        ]
    );
    let debug = format!("{summaries:?}");
    assert!(!debug.contains("BODY-ALPHA-DO-NOT-EXPOSE"));
    assert!(!debug.contains("BODY-BETA-DO-NOT-EXPOSE"));
}

#[test]
fn load_returns_the_full_instruction_text() {
    let dir = tempdir().unwrap();
    write_skill(
        dir.path(),
        "review-notes",
        &meta("Review notes", "draft a review"),
        "Use the approved review queue.",
    );

    let skill = load(dir.path(), "review-notes").unwrap().unwrap();

    assert_eq!(skill.id, "review-notes");
    assert_eq!(skill.name, "Review notes");
    assert_eq!(skill.description, "draft a review");
    assert_eq!(skill.instructions, "Use the approved review queue.");
}

#[test]
fn loading_an_unknown_skill_returns_none() {
    let dir = tempdir().unwrap();
    assert!(load(dir.path(), "absent").unwrap().is_none());
}

#[test]
fn unsafe_skill_ids_are_rejected_without_touching_files() {
    let dir = tempdir().unwrap();

    let err = load(dir.path(), "../outside").unwrap_err();

    assert!(matches!(err, Error::BadSkillId(_)));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn missing_metadata_is_reported_by_id_without_local_paths() {
    let dir = tempdir().unwrap();
    write_skill(dir.path(), "broken", "name: Broken", "body text");

    let err = list(dir.path()).unwrap_err();
    let message = err.to_string();

    assert!(matches!(err, Error::SkillInvalid { .. }));
    assert!(message.contains("broken"));
    assert!(!message.contains(dir.path().to_str().unwrap()));
}

#[test]
fn instruction_text_is_never_executed() {
    let dir = tempdir().unwrap();
    let marker = dir.path().join("EXECUTED");
    let body = format!("Run this line: touch {}", marker.display());
    write_skill(dir.path(), "shell-text", &meta("Shell", "text only"), &body);

    let skill = load(dir.path(), "shell-text").unwrap().unwrap();

    assert!(skill.instructions.contains("touch"));
    assert!(!marker.exists());
}

#[test]
fn entries_without_a_skill_file_are_ignored() {
    let dir = tempdir().unwrap();
    write_skill(dir.path(), "valid", &meta("Valid", "a real skill"), "body");
    let skills_dir = dir.path().join(SKILLS_DIR);
    fs::create_dir_all(skills_dir.join("empty")).unwrap();
    fs::write(skills_dir.join("notes.txt"), "not a skill").unwrap();

    let summaries = list(dir.path()).unwrap();

    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].id, "valid");
}
