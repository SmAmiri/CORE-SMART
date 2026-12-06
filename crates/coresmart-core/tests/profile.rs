//! Kernel tests: external saved-manifest profiles for manifest-free folders.

use std::fs;
use std::path::{Path, PathBuf};

use coresmart_core::profile::{
    delete, disable, load_saved, manifest_from_frontmatter_selection, manifest_from_selection,
    merge_saved, profile_path, save, to_text, try_resolve, workspace_id, BoardProfileSelection,
    FingerprintState, FrontMatterFingerprint, FrontMatterProfileSelection, ProfileState,
    TableFingerprint, WorkspaceSource,
};
use coresmart_core::proposal::{workspace_dir, Origin, Proposal, Status, Store};
use coresmart_core::{AuditLog, Error, Event, EventKind, MANIFEST_FILE};
use tempfile::tempdir;

const TABLE: &str = "| Task | Status |\n| --- | --- |\n| Alpha | open |\n| Beta | done |\n";

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
    data: PathBuf,
}

fn fixture(text: &str, name: &str) -> Fixture {
    let dir = tempdir().unwrap();
    let root = dir.path().join("plain-folder");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join(name), text).unwrap();
    let data = dir.path().join("CORE-SMART Data");
    Fixture {
        _dir: dir,
        root,
        data,
    }
}

fn selection(name: &str, line: usize) -> BoardProfileSelection {
    BoardProfileSelection {
        relative: name.to_string(),
        line,
        status_header: "Status".to_string(),
        title_header: "Task".to_string(),
        id_header: None,
    }
}

fn save_selection(f: &Fixture, selection: BoardProfileSelection) {
    let manifest = manifest_from_selection(&f.root, &selection).unwrap();
    save(&f.root, &f.data, &to_text(&manifest).unwrap()).unwrap();
}

fn frontmatter_files(f: &Fixture) -> Vec<String> {
    let mut out = Vec::new();
    for text in [
        "---\nstatus: open\n---\n",
        "---\nstatus: doing\n---\n",
        "---\nstatus: done\n---\n",
    ] {
        let name = format!("notes/{}.md", out.len() + 1);
        fs::create_dir_all(f.root.join("notes")).unwrap();
        fs::write(f.root.join(&name), text).unwrap();
        out.push(name);
    }
    out
}

fn frontmatter_selection() -> FrontMatterProfileSelection {
    FrontMatterProfileSelection {
        key: "status".to_string(),
        glob: Some("notes/*.md".to_string()),
        title_key: None,
    }
}

fn before(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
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

#[test]
fn a_two_table_file_selects_only_the_chosen_ordinal() {
    let text = "| Task | Status |\n| --- | --- |\n| Alpha | open |\n\n| Task | Status |\n| --- | --- |\n| Beta | done |\n";
    let f = fixture(text, "tasks.md");
    save_selection(&f, selection("tasks.md", 5));

    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.manifest.bindings["board"].index, Some(1));
    let binding = &load_saved(&f.root, &f.data).unwrap().unwrap().bindings["board"];
    assert_eq!(
        TableFingerprint::from_binding(binding)
            .unwrap()
            .check(&f.root)
            .unwrap(),
        FingerprintState::Valid
    );
}

#[test]
fn duplicate_headers_are_ambiguous_before_a_profile_is_saved() {
    let f = fixture(
        "| Task | Status | Status |\n| --- | --- | --- |\n| Alpha | open | done |\n",
        "tasks.md",
    );
    let error = manifest_from_selection(&f.root, &selection("tasks.md", 1)).unwrap_err();
    assert!(matches!(error, Error::AmbiguousStatusMapping { .. }));
}

#[test]
fn persian_headers_values_and_file_names_are_supported() {
    let text = "| وظیفه | وضعیت |\n| --- | --- |\n| آلفا | پیشرو |\n";
    let f = fixture(text, "وظایف.md");
    let mut choice = selection("وظایف.md", 1);
    choice.status_header = "وضعیت".to_string();
    choice.title_header = "وظیفه".to_string();
    save_selection(&f, choice);

    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.state, ProfileState::Active);
    assert_eq!(
        resolution.manifest.bindings["board"]
            .columns
            .as_ref()
            .unwrap()["status"],
        "وضعیت"
    );
}

#[test]
fn a_moved_file_makes_the_profile_stale() {
    let f = fixture(TABLE, "tasks.md");
    save_selection(&f, selection("tasks.md", 1));
    fs::rename(f.root.join("tasks.md"), f.root.join("moved.md")).unwrap();

    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.state, ProfileState::Stale);
    assert!(resolution.writable().is_err());
}

#[test]
fn a_header_change_makes_the_profile_stale() {
    let f = fixture(TABLE, "tasks.md");
    save_selection(&f, selection("tasks.md", 1));
    fs::write(f.root.join("tasks.md"), TABLE.replace("Status", "State")).unwrap();

    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.state, ProfileState::Stale);
}

#[cfg(unix)]
#[test]
fn a_symlink_outside_the_root_is_stale() {
    use std::os::unix::fs::symlink;

    let f = fixture(TABLE, "tasks.md");
    let outside = f.root.parent().unwrap().join("outside.md");
    fs::write(&outside, TABLE).unwrap();
    fs::remove_file(f.root.join("tasks.md")).unwrap();
    symlink(&outside, f.root.join("tasks.md")).unwrap();
    save_selection(&f, selection("tasks.md", 1));

    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.state, ProfileState::Stale);
}

#[test]
fn an_in_project_manifest_wins_and_the_profile_is_shadowed() {
    let f = fixture(TABLE, "tasks.md");
    save_selection(&f, selection("tasks.md", 1));
    fs::write(
        f.root.join(MANIFEST_FILE),
        "schema = \"coresmart/workspace@1\"\n[project]\nname = \"Project\"\n[bindings.board]\nkind = \"table\"\nfile = \"tasks.md\"\ncolumns = { status = \"Status\", title = \"Task\" }\n",
    )
    .unwrap();

    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.source, WorkspaceSource::Project);
    assert_eq!(resolution.state, ProfileState::Shadowed);
    assert_eq!(resolution.manifest.project.name, "Project");
}

#[test]
fn an_old_saved_manifest_without_a_fingerprint_still_loads() {
    let f = fixture(TABLE, "tasks.md");
    let old = "schema = \"coresmart/workspace@1\"\n[project]\nname = \"Profile\"\n[bindings.board]\nkind = \"table\"\nfile = \"tasks.md\"\ncolumns = { status = \"Status\", title = \"Task\" }\n";
    save(&f.root, &f.data, old).unwrap();

    let loaded = load_saved(&f.root, &f.data).unwrap().unwrap();
    assert!(TableFingerprint::from_binding(&loaded.bindings["board"]).is_none());
    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.state, ProfileState::Active);
    assert!(resolution.writable().is_ok());
}

#[test]
fn deletion_and_disable_keep_proposals_and_audit() {
    let f = fixture(TABLE, "tasks.md");
    save_selection(&f, selection("tasks.md", 1));
    let workspace = workspace_dir(&f.data, &f.root).unwrap();
    let store = Store::new(workspace.clone());
    let proposal = Proposal::new(Origin::Human, "board", "done", "base");
    store.create(&proposal).unwrap();
    let audit = AuditLog::new(workspace.clone());
    audit
        .append(&Event::new(
            EventKind::Proposed,
            proposal.id.clone(),
            Origin::Human,
            "board",
            None,
        ))
        .unwrap();

    disable(&f.root, &f.data).unwrap();
    assert!(try_resolve(&f.root, &f.data).unwrap().is_none());
    delete(&f.root, &f.data).unwrap();

    assert_eq!(
        store.get(&proposal.id).unwrap().unwrap().status,
        Status::Pending
    );
    assert_eq!(audit.read_all().unwrap().len(), 1);
}

#[test]
fn profile_lifecycle_writes_nothing_into_the_project() {
    let f = fixture(TABLE, "tasks.md");
    let snapshot_before = before(&f.root);
    save_selection(&f, selection("tasks.md", 1));
    assert_eq!(before(&f.root), snapshot_before);
    delete(&f.root, &f.data).unwrap();
    assert_eq!(before(&f.root), snapshot_before);
}

#[test]
fn profile_and_artifact_identity_use_one_hash() {
    let f = fixture(TABLE, "tasks.md");
    let id = workspace_id(&f.root).unwrap();
    assert_eq!(
        profile_path(&f.data, &f.root)
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy(),
        format!("{id}.toml")
    );
    assert_eq!(
        workspace_dir(&f.data, &f.root)
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy(),
        id
    );
    let manifest = manifest_from_selection(&f.root, &selection("tasks.md", 1)).unwrap();
    let text = to_text(&manifest).unwrap();
    assert!(!text.contains(f.root.to_string_lossy().as_ref()));
}

#[test]
fn a_fingerprint_round_trips_through_save_and_load() {
    let f = fixture(
        "| Task | Status |\n| --- | --- |\n| Alpha | open |\n",
        "tasks.md",
    );
    let manifest = manifest_from_selection(&f.root, &selection("tasks.md", 1)).unwrap();
    let written = to_text(&manifest).unwrap();
    save(&f.root, &f.data, &written).unwrap();

    let loaded = load_saved(&f.root, &f.data).unwrap().unwrap();
    let fingerprint = TableFingerprint::from_binding(&loaded.bindings["board"]).unwrap();

    assert_eq!(fingerprint.relative, "tasks.md");
    assert_eq!(fingerprint.ordinal, 0);
    assert_eq!(
        fingerprint.headers,
        vec!["Task".to_string(), "Status".to_string()]
    );
    assert_eq!(fingerprint.check(&f.root).unwrap(), FingerprintState::Valid);
}

#[test]
fn a_zero_or_multiple_table_match_is_never_guessed() {
    let f = fixture(TABLE, "tasks.md");
    let fingerprint = TableFingerprint {
        relative: "tasks.md".to_string(),
        ordinal: 9,
        headers: vec!["Task".into(), "Status".into()],
    };
    assert_eq!(fingerprint.check(&f.root).unwrap(), FingerprintState::Stale);
}

#[test]
fn a_frontmatter_selection_saves_a_valid_fingerprint() {
    let f = fixture("unused", "readme.md");
    let files = frontmatter_files(&f);
    let snapshot = before(&f.root);

    let manifest = manifest_from_frontmatter_selection(&f.root, &frontmatter_selection()).unwrap();
    save(&f.root, &f.data, &to_text(&manifest).unwrap()).unwrap();

    assert_eq!(before(&f.root), snapshot);
    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.state, ProfileState::Active);
    let binding = &resolution.manifest.bindings["board-frontmatter"];
    assert_eq!(binding.kind, "frontmatter");
    assert_eq!(
        binding.columns.as_ref().unwrap()["status"],
        "status".to_string()
    );
    let saved = load_saved(&f.root, &f.data).unwrap().unwrap();
    let fingerprint =
        FrontMatterFingerprint::from_binding(&saved.bindings["board-frontmatter"]).unwrap();
    assert_eq!(fingerprint.files, files);
    assert_eq!(fingerprint.check(&f.root).unwrap(), FingerprintState::Valid);
}

#[test]
fn a_new_matching_file_makes_the_frontmatter_profile_stale() {
    let f = fixture("unused", "readme.md");
    frontmatter_files(&f);
    let manifest = manifest_from_frontmatter_selection(&f.root, &frontmatter_selection()).unwrap();
    save(&f.root, &f.data, &to_text(&manifest).unwrap()).unwrap();

    fs::write(f.root.join("notes/4.md"), "---\nstatus: open\n---\n").unwrap();

    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.state, ProfileState::Stale);
}

#[test]
fn a_missing_or_duplicate_frontmatter_key_is_never_guessed() {
    let f = fixture("unused", "readme.md");
    frontmatter_files(&f);
    let manifest = manifest_from_frontmatter_selection(&f.root, &frontmatter_selection()).unwrap();
    save(&f.root, &f.data, &to_text(&manifest).unwrap()).unwrap();
    let saved = load_saved(&f.root, &f.data).unwrap().unwrap();
    let fingerprint =
        FrontMatterFingerprint::from_binding(&saved.bindings["board-frontmatter"]).unwrap();

    fs::write(f.root.join("notes/2.md"), "---\ntitle: no status\n---\n").unwrap();
    assert_eq!(fingerprint.check(&f.root).unwrap(), FingerprintState::Stale);

    fs::write(
        f.root.join("notes/2.md"),
        "---\nstatus: open\nstatus: done\n---\n",
    )
    .unwrap();
    assert_eq!(
        fingerprint.check(&f.root).unwrap(),
        FingerprintState::Ambiguous
    );
}

#[test]
fn table_and_frontmatter_profiles_coexist_in_one_saved_manifest() {
    let f = fixture(TABLE, "tasks.md");
    save_selection(&f, selection("tasks.md", 1));
    frontmatter_files(&f);
    let addition = manifest_from_frontmatter_selection(&f.root, &frontmatter_selection()).unwrap();
    let merged = merge_saved(&f.root, &f.data, addition).unwrap();
    save(&f.root, &f.data, &to_text(&merged).unwrap()).unwrap();

    let saved = load_saved(&f.root, &f.data).unwrap().unwrap();
    assert!(saved.bindings.contains_key("board"));
    assert!(saved.bindings.contains_key("board-frontmatter"));
    assert_eq!(
        TableFingerprint::from_binding(&saved.bindings["board"])
            .unwrap()
            .check(&f.root)
            .unwrap(),
        FingerprintState::Valid
    );
    assert_eq!(
        FrontMatterFingerprint::from_binding(&saved.bindings["board-frontmatter"])
            .unwrap()
            .check(&f.root)
            .unwrap(),
        FingerprintState::Valid
    );
    assert_eq!(
        try_resolve(&f.root, &f.data).unwrap().unwrap().state,
        ProfileState::Active
    );
}

#[test]
fn a_glob_scope_ignores_files_without_the_key() {
    let f = fixture("unused", "readme.md");
    fs::create_dir_all(f.root.join("notes")).unwrap();
    fs::write(f.root.join("notes/a.md"), "---\nstatus: open\n---\n").unwrap();
    fs::write(f.root.join("notes/b.md"), "---\ntitle: no status\n---\n").unwrap();
    let selection = FrontMatterProfileSelection {
        key: "status".to_string(),
        glob: Some("notes/*.md".to_string()),
        title_key: None,
    };
    let manifest = manifest_from_frontmatter_selection(&f.root, &selection).unwrap();
    save(&f.root, &f.data, &to_text(&manifest).unwrap()).unwrap();

    let resolution = try_resolve(&f.root, &f.data).unwrap().unwrap();
    assert_eq!(resolution.state, ProfileState::Active);
    let saved = load_saved(&f.root, &f.data).unwrap().unwrap();
    let fingerprint =
        FrontMatterFingerprint::from_binding(&saved.bindings["board-frontmatter"]).unwrap();
    assert_eq!(fingerprint.files, vec!["notes/a.md".to_string()]);
}
