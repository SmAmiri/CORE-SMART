//! Read-only onboarding command models: discovery and temporary human mapping.

use std::path::Path;

use coresmart_core::{
    board_distinct_statuses, build_board_selection, onboard_scan, Result,
    TableSelection as KernelSelection,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::board::{self, BoardView};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct OnboardDiagnostic {
    pub code: String,
    pub relative: String,
    pub line: usize,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct TableCandidate {
    pub relative: String,
    pub ordinal: usize,
    pub line: usize,
    pub headers: Vec<String>,
    pub rows: usize,
    pub bound: bool,
    pub status_hint: Option<String>,
    pub usable: bool,
    pub reasons: Vec<String>,
    /// Advisory hints only; they never preselect.
    pub hint_status: Option<String>,
    pub hint_title: Option<String>,
    pub hint_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct FrontMatterCandidate {
    pub key: String,
    pub files: usize,
    pub hinted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct OnboardReport {
    pub has_manifest: bool,
    pub candidates: Vec<TableCandidate>,
    pub frontmatter: Vec<FrontMatterCandidate>,
    pub diagnostics: Vec<OnboardDiagnostic>,
    pub scanned_files: usize,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct StatusPreview {
    pub distinct: usize,
    pub rows: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct ProfileSetupView {
    pub hash: String,
    pub binding: String,
    pub relative: String,
    pub ordinal: usize,
    pub state: String,
    /// Set for a front-matter profile.
    pub key: Option<String>,
    /// Number of matched front-matter files; zero for a table profile.
    pub files: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct BoardProfileMapping {
    /// Table selection fields.
    pub relative: Option<String>,
    pub line: Option<usize>,
    pub status_header: Option<String>,
    pub title_header: Option<String>,
    pub id_header: Option<String>,
    /// Front-matter selection fields.
    pub key: Option<String>,
    pub glob: Option<String>,
    pub title_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct TableSelection {
    pub relative: String,
    pub line: usize,
    pub status_header: String,
    pub title_header: Option<String>,
}

impl From<TableSelection> for KernelSelection {
    fn from(value: TableSelection) -> Self {
        Self {
            relative: value.relative,
            line: value.line,
            status_header: value.status_header,
            title_header: value.title_header,
        }
    }
}

/// Discover candidate tables and stable binding-gap diagnostics.
pub fn scan(root: &Path) -> Result<OnboardReport> {
    let report = onboard_scan(root)?;
    Ok(OnboardReport {
        has_manifest: report.has_manifest,
        candidates: report
            .candidates
            .into_iter()
            .map(|candidate| TableCandidate {
                relative: candidate.relative,
                ordinal: candidate.ordinal,
                line: candidate.line,
                headers: candidate.headers,
                rows: candidate.rows,
                bound: candidate.bound,
                status_hint: candidate.status_hint,
                usable: candidate.usable,
                reasons: candidate.reasons.into_iter().map(str::to_string).collect(),
                hint_status: candidate.hints.status,
                hint_title: candidate.hints.title,
                hint_id: candidate.hints.id,
            })
            .collect(),
        frontmatter: report
            .frontmatter
            .into_iter()
            .map(|candidate| FrontMatterCandidate {
                key: candidate.key,
                files: candidate.files,
                hinted: candidate.hinted,
            })
            .collect(),
        diagnostics: report
            .diagnostics
            .into_iter()
            .map(|diagnostic| OnboardDiagnostic {
                code: diagnostic.code.to_string(),
                relative: diagnostic.relative,
                line: diagnostic.line,
                detail: diagnostic.detail.to_string(),
            })
            .collect(),
        scanned_files: report.scanned_files,
        truncated: report.truncated,
    })
}

/// Discover candidates against the manifest or saved profile in force.
pub fn scan_with_profile(root: &Path, data_dir: &std::path::Path) -> Result<OnboardReport> {
    let Some(resolution) = coresmart_core::profile::try_resolve(root, data_dir)? else {
        return scan(root);
    };
    let report = coresmart_core::onboard_scan_with_manifest(
        root,
        &coresmart_core::onboard::ScanLimits::default(),
        Some(resolution.manifest),
    )?;
    Ok(from_kernel(report))
}

fn from_kernel(report: coresmart_core::OnboardReport) -> OnboardReport {
    OnboardReport {
        has_manifest: report.has_manifest,
        candidates: report
            .candidates
            .into_iter()
            .map(|candidate| TableCandidate {
                relative: candidate.relative,
                ordinal: candidate.ordinal,
                line: candidate.line,
                headers: candidate.headers,
                rows: candidate.rows,
                bound: candidate.bound,
                status_hint: candidate.status_hint,
                usable: candidate.usable,
                reasons: candidate.reasons.into_iter().map(str::to_string).collect(),
                hint_status: candidate.hints.status,
                hint_title: candidate.hints.title,
                hint_id: candidate.hints.id,
            })
            .collect(),
        frontmatter: report
            .frontmatter
            .into_iter()
            .map(|candidate| FrontMatterCandidate {
                key: candidate.key,
                files: candidate.files,
                hinted: candidate.hinted,
            })
            .collect(),
        diagnostics: report
            .diagnostics
            .into_iter()
            .map(|diagnostic| OnboardDiagnostic {
                code: diagnostic.code.to_string(),
                relative: diagnostic.relative,
                line: diagnostic.line,
                detail: diagnostic.detail.to_string(),
            })
            .collect(),
        scanned_files: report.scanned_files,
        truncated: report.truncated,
    }
}

/// Persist a human mapping in application data; never writes into the project.
pub fn save_profile(
    root: &Path,
    data_dir: &std::path::Path,
    mapping: BoardProfileMapping,
) -> Result<ProfileSetupView> {
    let (manifest, binding_id, relative, ordinal, key, files) = if let Some(key) = mapping.key {
        let selection = coresmart_core::FrontMatterProfileSelection {
            key: key.clone(),
            glob: mapping.glob.clone(),
            title_key: mapping.title_key,
        };
        let addition =
            coresmart_core::profile::manifest_from_frontmatter_selection(root, &selection)?;
        let glob = addition.bindings["board-frontmatter"]
            .glob
            .clone()
            .unwrap_or_default();
        let files = coresmart_core::profile::expand_glob(root, &glob)?.len();
        (
            coresmart_core::profile::merge_saved(root, data_dir, addition)?,
            "board-frontmatter".to_string(),
            glob,
            0,
            Some(key),
            files,
        )
    } else {
        let relative = mapping
            .relative
            .ok_or_else(|| coresmart_core::Error::TargetRegionNotFound("table file".to_string()))?;
        let line = mapping
            .line
            .ok_or_else(|| coresmart_core::Error::TargetRegionNotFound("table line".to_string()))?;
        let status_header = mapping.status_header.ok_or_else(|| {
            coresmart_core::Error::TargetRegionNotFound("status header".to_string())
        })?;
        let title_header = mapping.title_header.ok_or_else(|| {
            coresmart_core::Error::TargetRegionNotFound("title header".to_string())
        })?;
        let selection = coresmart_core::BoardProfileSelection {
            relative: relative.clone(),
            line,
            status_header,
            title_header,
            id_header: mapping.id_header,
        };
        let addition = coresmart_core::profile::manifest_from_selection(root, &selection)?;
        let ordinal = addition.bindings["board"].index.unwrap_or(0);
        (
            coresmart_core::profile::merge_saved(root, data_dir, addition)?,
            "board".to_string(),
            relative,
            ordinal,
            None,
            0,
        )
    };
    let text = coresmart_core::profile::to_text(&manifest)?;
    coresmart_core::profile::save(root, data_dir, &text)?;
    let state = coresmart_core::profile::try_resolve(root, data_dir)?
        .map(|resolution| match resolution.state {
            coresmart_core::ProfileState::Active => "active",
            coresmart_core::ProfileState::Stale => "stale",
            coresmart_core::ProfileState::Ambiguous => "ambiguous",
            coresmart_core::ProfileState::Shadowed => "shadowed",
            coresmart_core::ProfileState::None => "none",
        })
        .unwrap_or("none")
        .to_string();
    Ok(ProfileSetupView {
        hash: coresmart_core::workspace_id(root)?,
        binding: binding_id,
        relative,
        ordinal,
        state,
        key,
        files,
    })
}

/// Count distinct status values before a board is rendered.
pub fn distinct(root: &Path, selection: TableSelection) -> Result<StatusPreview> {
    let preview = board_distinct_statuses(root, &selection.into())?;
    Ok(StatusPreview {
        distinct: preview.distinct,
        rows: preview.rows,
    })
}

/// Render the selected table through the existing board projection.
pub fn preview(root: &Path, selection: TableSelection) -> Result<BoardView> {
    let view = build_board_selection(root, &selection.into())?;
    Ok(board::from_kernel(view, false, "table"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{save_profile, scan_with_profile, BoardProfileMapping};

    const TABLE: &str = "| Task | Status |\n| --- | --- |\n| Alpha | open |\n";

    struct Fixture {
        _dir: tempfile::TempDir,
        root: PathBuf,
        data: PathBuf,
    }

    fn fixture(text: &str) -> Fixture {
        let dir = tempfile::tempdir().expect("temp dir");
        let root = dir.path().join("plain-folder");
        fs::create_dir_all(&root).expect("root");
        fs::write(root.join("tasks.md"), text).expect("table");
        let data = dir.path().join("CORE-SMART Data");
        Fixture {
            _dir: dir,
            root,
            data,
        }
    }

    fn mapping(status: &str) -> BoardProfileMapping {
        BoardProfileMapping {
            relative: Some("tasks.md".to_string()),
            line: Some(1),
            status_header: Some(status.to_string()),
            title_header: Some("Task".to_string()),
            id_header: None,
            key: None,
            glob: None,
            title_key: None,
        }
    }

    fn snapshot(root: &Path) -> BTreeSet<String> {
        fn walk(base: &Path, dir: &Path, out: &mut BTreeSet<String>) {
            for entry in fs::read_dir(dir).expect("read dir") {
                let path = entry.expect("entry").path();
                let relative = path
                    .strip_prefix(base)
                    .expect("relative")
                    .to_string_lossy()
                    .to_string();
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
    fn discovery_lists_candidates_from_a_manifest_free_folder() {
        let f = fixture(TABLE);
        let report = scan_with_profile(&f.root, &f.data).expect("candidates");
        assert_eq!(report.candidates.len(), 1);
        assert_eq!(report.candidates[0].ordinal, 0);
        assert_eq!(report.candidates[0].headers, vec!["Task", "Status"]);
        assert!(!report.candidates[0].bound);
        assert_eq!(snapshot(&f.root).len(), 1);
    }

    #[test]
    fn saving_a_profile_stores_only_application_data() {
        let f = fixture(TABLE);
        let before = snapshot(&f.root);
        let view = save_profile(&f.root, &f.data, mapping("Status")).expect("save");
        assert_eq!(view.binding, "board");
        assert_eq!(view.state, "active");
        assert_eq!(view.key, None);
        assert_eq!(view.files, 0);
        assert_eq!(snapshot(&f.root), before);
        assert!(f.data.join("manifests").exists());
        assert!(!fs::read_to_string(f.root.join("tasks.md"))
            .unwrap()
            .contains("fingerprint"));
    }

    #[test]
    fn a_frontmatter_selection_stores_a_profile_outside_the_project() {
        let f = fixture(TABLE);
        fs::create_dir_all(f.root.join("notes")).expect("notes");
        fs::write(f.root.join("notes/a.md"), "---\nstatus: open\n---\n").expect("a");
        fs::write(f.root.join("notes/b.md"), "---\nstatus: done\n---\n").expect("b");
        let before = snapshot(&f.root);

        let view = save_profile(
            &f.root,
            &f.data,
            BoardProfileMapping {
                relative: None,
                line: None,
                status_header: None,
                title_header: None,
                id_header: None,
                key: Some("status".to_string()),
                glob: Some("notes/*.md".to_string()),
                title_key: None,
            },
        )
        .expect("save");

        assert_eq!(view.binding, "board-frontmatter");
        assert_eq!(view.key.as_deref(), Some("status"));
        assert_eq!(view.files, 2);
        assert_eq!(snapshot(&f.root), before);
        let report = scan_with_profile(&f.root, &f.data).expect("scan");
        assert!(report
            .frontmatter
            .iter()
            .any(|candidate| candidate.key == "status"
                && candidate.files == 2
                && candidate.hinted));
    }

    #[test]
    fn validation_rejects_a_missing_or_duplicate_status_column() {
        let f = fixture(TABLE);
        assert!(save_profile(&f.root, &f.data, mapping("Absent")).is_err());
        let duplicate =
            fixture("| Task | Status | Status |\n| --- | --- | --- |\n| Alpha | open | done |\n");
        assert!(save_profile(&duplicate.root, &duplicate.data, mapping("Status")).is_err());
    }

    #[test]
    fn stale_and_shadowed_views_have_no_absolute_paths() {
        let f = fixture(TABLE);
        save_profile(&f.root, &f.data, mapping("Status")).expect("save");
        fs::write(f.root.join("tasks.md"), TABLE.replace("Status", "State"))
            .expect("header change");
        let stale = crate::board::view_in(&f.root, &f.data).expect("stale view");
        assert_eq!(stale.state, "stale-profile");
        let raw = serde_json::to_string(&stale).expect("json");
        assert!(!raw.contains(f.root.to_string_lossy().as_ref()));

        let shadow_fixture = fixture(TABLE);
        save_profile(
            &shadow_fixture.root,
            &shadow_fixture.data,
            mapping("Status"),
        )
        .expect("save");
        fs::write(
            shadow_fixture.root.join("coresmart.toml"),
            "schema = \"coresmart/workspace@1\"\n[project]\nname = \"Project\"\n[bindings.board]\nkind = \"table\"\nfile = \"tasks.md\"\ncolumns = { status = \"Status\", title = \"Task\" }\n",
        )
        .expect("manifest");
        let shadowed =
            crate::board::view_in(&shadow_fixture.root, &shadow_fixture.data).expect("view");
        assert!(shadowed
            .diagnostics
            .iter()
            .any(|item| item.contains("shadowed")));
        let raw = serde_json::to_string(&shadowed).expect("json");
        assert!(!raw.contains(shadow_fixture.root.to_string_lossy().as_ref()));
    }
}
