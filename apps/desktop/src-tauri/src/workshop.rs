//! Desktop management layer for the project ideation workshop (ADR-0036).
//!
//! Commands resolve a project from the registry, then delegate one explicit
//! action to the core `WorkshopStore`. Nothing is written in the background:
//! reads never create the workshop file, mutations persist only on the
//! caller's explicit command, conversion creates one Design through the
//! design-ideation path and records it in the workshop, and export writes only
//! to the chosen destination.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use coresmart_core::design_ideation::{Design, DesignIdeationStore, DesignStatus, NewDesignInput};
use coresmart_core::outline::{Outline, OutlinePlan, OutlineSection, OutlineStore};
use coresmart_core::workshop::{
    CompareRow, Idea, NextWork, NoteKey, Part, RankedIdea, ReportLabels as KernelReportLabels,
    SectionKey, Workshop, WorkshopStore,
};
use serde::{Deserialize, Serialize};

use crate::projects;

/// Largest text file accepted by `workshop_read_import_file` (1 MiB).
pub const MAX_IMPORT_BYTES: u64 = 1024 * 1024;

/// Caller-supplied report labels; mirrors `coresmart_core::workshop::ReportLabels`
/// on the IPC boundary so the kernel stays free of locale text and serde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportLabels {
    pub title: String,
    pub description: String,
    pub sections: String,
    pub section_titles: [String; 6],
    pub parts: String,
    pub parts_empty: String,
    pub shared_with_plans: String,
    pub exclusive_to_plan: String,
    pub active_ideas: String,
    pub parked_ideas: String,
    pub notes_title: String,
    pub note_titles: [String; 5],
    pub untagged: String,
    pub selected: String,
    pub parked_marker: String,
    pub links_to: String,
    pub unscored: String,
    pub value: String,
    pub difficulty: String,
    pub empty_marker: String,
}

impl From<ReportLabels> for KernelReportLabels {
    fn from(labels: ReportLabels) -> Self {
        Self {
            title: labels.title,
            description: labels.description,
            sections: labels.sections,
            section_titles: labels.section_titles,
            parts: labels.parts,
            parts_empty: labels.parts_empty,
            shared_with_plans: labels.shared_with_plans,
            exclusive_to_plan: labels.exclusive_to_plan,
            active_ideas: labels.active_ideas,
            parked_ideas: labels.parked_ideas,
            notes_title: labels.notes_title,
            note_titles: labels.note_titles,
            untagged: labels.untagged,
            selected: labels.selected,
            parked_marker: labels.parked_marker,
            links_to: labels.links_to,
            unscored: labels.unscored,
            value: labels.value,
            difficulty: labels.difficulty,
            empty_marker: labels.empty_marker,
        }
    }
}

/// Result of converting a workshop into a plan: the created design id (kept
/// as `plan_id` for compatibility), the updated workshop (with the conversion
/// recorded), the created design, its outline-plan projection and the derived
/// outline of the project's designs and parts.
#[derive(Debug, Clone, Serialize)]
pub struct WorkshopConversion {
    pub plan_id: String,
    pub workshop: Workshop,
    pub plan: OutlinePlan,
    pub outline: Outline,
    pub design: Design,
}

/// Structured error of `convert_to_plan` and `record_conversion`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "error", rename_all = "camelCase")]
pub enum WorkshopConvertError {
    /// Any other failure, carried as a message.
    Other { message: String },
    /// Another design in this project already uses the requested name.
    DuplicateName { name: String },
    /// The plan was created but recording it failed.
    RecordConversionFailed { code: &'static str, plan_id: String },
}

impl From<String> for WorkshopConvertError {
    fn from(source: String) -> Self {
        Self::Other { message: source }
    }
}

fn root_for(data_dir: &Path, project_id: &str) -> Result<PathBuf, String> {
    projects::registered_root(data_dir, project_id).map_err(|error| error.code().to_string())
}

fn store_for(data_dir: &Path, project_id: &str) -> Result<WorkshopStore, String> {
    let root = root_for(data_dir, project_id)?;
    WorkshopStore::new(data_dir, &root).map_err(|error| error.to_string())
}

pub fn load(data_dir: &Path, project_id: &str) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store.load().map_err(|error| error.to_string())
}

pub fn next_work(data_dir: &Path, project_id: &str) -> Result<NextWork, String> {
    let mut store = store_for(data_dir, project_id)?;
    store.next_work().map_err(|error| error.to_string())
}

pub fn suggest_pick(data_dir: &Path, project_id: &str) -> Result<Vec<RankedIdea>, String> {
    let mut store = store_for(data_dir, project_id)?;
    store.suggest_pick().map_err(|error| error.to_string())
}

pub fn compare_rows(data_dir: &Path, project_id: &str) -> Result<Vec<CompareRow>, String> {
    let mut store = store_for(data_dir, project_id)?;
    store.compare_rows().map_err(|error| error.to_string())
}

pub fn set_description(
    data_dir: &Path,
    project_id: &str,
    text: Option<String>,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .set_description(text)
        .map_err(|error| error.to_string())
}

pub fn add_idea(data_dir: &Path, project_id: &str, text: String) -> Result<Idea, String> {
    let mut store = store_for(data_dir, project_id)?;
    store.add_idea(text).map_err(|error| error.to_string())
}

pub fn rename_idea(
    data_dir: &Path,
    project_id: &str,
    id: &str,
    text: String,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .rename_idea(id, text)
        .map_err(|error| error.to_string())
}

pub fn delete_idea(data_dir: &Path, project_id: &str, id: &str) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store.delete_idea(id).map_err(|error| error.to_string())
}

pub fn set_tag(
    data_dir: &Path,
    project_id: &str,
    id: &str,
    tag: String,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store.set_tag(id, tag).map_err(|error| error.to_string())
}

pub fn set_scores(
    data_dir: &Path,
    project_id: &str,
    id: &str,
    value: i32,
    difficulty: i32,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .set_scores(id, value, difficulty)
        .map_err(|error| error.to_string())
}

pub fn set_parked(
    data_dir: &Path,
    project_id: &str,
    id: &str,
    parked: bool,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .set_parked(id, parked)
        .map_err(|error| error.to_string())
}

pub fn set_picked(
    data_dir: &Path,
    project_id: &str,
    id: &str,
    picked: bool,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .set_picked(id, picked)
        .map_err(|error| error.to_string())
}

pub fn link_ideas(
    data_dir: &Path,
    project_id: &str,
    first: &str,
    second: &str,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .link_ideas(first, second)
        .map_err(|error| error.to_string())
}

pub fn unlink_ideas(
    data_dir: &Path,
    project_id: &str,
    first: &str,
    second: &str,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .unlink_ideas(first, second)
        .map_err(|error| error.to_string())
}

pub fn set_section_text(
    data_dir: &Path,
    project_id: &str,
    key: SectionKey,
    text: Option<String>,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .set_section_text(key, text)
        .map_err(|error| error.to_string())
}

pub fn add_part(
    data_dir: &Path,
    project_id: &str,
    text: String,
    shared: bool,
) -> Result<Part, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .add_part(text, shared)
        .map_err(|error| error.to_string())
}

pub fn rename_part(
    data_dir: &Path,
    project_id: &str,
    id: &str,
    text: String,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .rename_part(id, text)
        .map_err(|error| error.to_string())
}

pub fn set_part_shared(
    data_dir: &Path,
    project_id: &str,
    id: &str,
    shared: bool,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .set_part_shared(id, shared)
        .map_err(|error| error.to_string())
}

pub fn delete_part(data_dir: &Path, project_id: &str, id: &str) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store.delete_part(id).map_err(|error| error.to_string())
}

pub fn set_note(
    data_dir: &Path,
    project_id: &str,
    key: NoteKey,
    text: Option<String>,
) -> Result<Workshop, String> {
    let mut store = store_for(data_dir, project_id)?;
    store.set_note(key, text).map_err(|error| error.to_string())
}

fn plan_from_design(design: &Design) -> OutlinePlan {
    OutlinePlan {
        id: design.id.clone(),
        title: design.name.clone(),
        summary: design.description.clone(),
    }
}

/// Derive the outline projection of the project's current Designs and Parts,
/// keeping the legacy outline's project summary.
fn ideation_outline(
    data_dir: &Path,
    project_id: &str,
    root: &Path,
    ideation: &DesignIdeationStore,
) -> Result<Outline, String> {
    let mut outline_store = OutlineStore::new(data_dir, root).map_err(|e| e.to_string())?;
    let project_summary = outline_store
        .load()
        .map_err(|error| error.to_string())?
        .project_summary;
    let summaries = ideation
        .list_designs(project_id)
        .map_err(|error| error.to_string())?;
    let mut plans = Vec::with_capacity(summaries.len());
    for summary in summaries {
        let design = ideation
            .get_design(&summary.id)
            .map_err(|error| error.to_string())?;
        plans.push(plan_from_design(&design));
    }
    let sections = ideation
        .list_parts(project_id)
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(|part| OutlineSection {
            id: part.id,
            name: part.name,
            plan_ids: part.used_by_design_ids,
        })
        .collect();
    Ok(Outline {
        project_summary,
        plans,
        sections,
        ..Outline::default()
    })
}

pub fn convert_to_plan(
    data_dir: &Path,
    project_id: &str,
    title: &str,
    summary: &str,
) -> Result<WorkshopConversion, WorkshopConvertError> {
    let root = root_for(data_dir, project_id)?;
    let mut workshop_store = WorkshopStore::new(data_dir, &root).map_err(|e| e.to_string())?;
    // Load before any write so a corrupt workshop fails without creating a design.
    workshop_store.load().map_err(|error| error.to_string())?;
    let mut ideation = DesignIdeationStore::new(data_dir, &root).map_err(|e| e.to_string())?;
    // Preserve legacy outline plans/sections in the design store before the
    // first conversion creates its document; this is a no-op once it exists.
    ideation
        .migrate_from_outline(project_id)
        .map_err(|error| error.to_string())?;
    // Always create one fresh Design; never match an existing design by name.
    // A failed recording is retried explicitly by `plan_id`.
    let design = ideation
        .create_design(
            project_id,
            NewDesignInput {
                name: title.to_string(),
                description: summary.trim().to_string(),
                status: Some(DesignStatus::Ideation),
                origin_idea_id: None,
                ..NewDesignInput::default()
            },
        )
        .map_err(|error| match error {
            coresmart_core::Error::DesignNameDuplicate(name) => {
                WorkshopConvertError::DuplicateName { name }
            }
            other => WorkshopConvertError::Other {
                message: other.to_string(),
            },
        })?;
    let workshop = workshop_store
        .record_conversion(design.id.clone())
        .map_err(|_error| WorkshopConvertError::RecordConversionFailed {
            code: "record-conversion-failed",
            plan_id: design.id.clone(),
        })?;
    let outline = ideation_outline(data_dir, project_id, &root, &ideation)?;
    let plan = plan_from_design(&design);
    Ok(WorkshopConversion {
        plan_id: design.id.clone(),
        workshop,
        plan,
        outline,
        design,
    })
}

/// Retry recording a design created by a conversion whose recording failed:
/// records only that existing, unrecorded design and never creates a design.
pub fn record_conversion(
    data_dir: &Path,
    project_id: &str,
    plan_id: &str,
) -> Result<WorkshopConversion, WorkshopConvertError> {
    let root = root_for(data_dir, project_id)?;
    let mut workshop_store = WorkshopStore::new(data_dir, &root).map_err(|e| e.to_string())?;
    let workshop = workshop_store.load().map_err(|error| error.to_string())?;
    if workshop
        .conversions
        .iter()
        .any(|existing| existing == plan_id)
    {
        return Err(format!("plan `{plan_id}` is already recorded as a conversion").into());
    }
    let ideation = DesignIdeationStore::new(data_dir, &root).map_err(|e| e.to_string())?;
    let design = ideation
        .get_design(plan_id)
        .map_err(|_| format!("plan `{plan_id}` does not exist"))?;
    let workshop = workshop_store
        .record_conversion(design.id.clone())
        .map_err(|_error| WorkshopConvertError::RecordConversionFailed {
            code: "record-conversion-failed",
            plan_id: design.id.clone(),
        })?;
    let outline = ideation_outline(data_dir, project_id, &root, &ideation)?;
    let plan = plan_from_design(&design);
    Ok(WorkshopConversion {
        plan_id: design.id.clone(),
        workshop,
        plan,
        outline,
        design,
    })
}

pub fn read_import_file(path: &str) -> Result<String, String> {
    let path = Path::new(path);
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if !(extension.eq_ignore_ascii_case("txt") || extension.eq_ignore_ascii_case("md")) {
        return Err("import file must have a .txt or .md extension".to_string());
    }
    // Open the file and read through the same handle, capped at
    // MAX_IMPORT_BYTES + 1, so a larger file is never fully read.
    let file = fs::File::open(path)
        .map_err(|error| format!("cannot open import file {}: {}", path.display(), error))?;
    let metadata = file
        .metadata()
        .map_err(|error| format!("cannot read import file {}: {}", path.display(), error))?;
    if !metadata.is_file() {
        return Err("import path must be a regular file".to_string());
    }
    if metadata.len() > MAX_IMPORT_BYTES {
        return Err("import file is larger than 1 MiB".to_string());
    }
    let mut bytes = Vec::new();
    file.take(MAX_IMPORT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read import file {}: {}", path.display(), error))?;
    if bytes.len() as u64 > MAX_IMPORT_BYTES {
        return Err("import file is larger than 1 MiB".to_string());
    }
    let bytes = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        &bytes[3..]
    } else {
        &bytes[..]
    };
    let text = std::str::from_utf8(bytes)
        .map_err(|error| format!("import file is not valid UTF-8: {error}"))?;
    Ok(text.to_string())
}

pub fn export_report(
    data_dir: &Path,
    project_id: &str,
    path: &str,
    labels: ReportLabels,
) -> Result<String, String> {
    let destination = PathBuf::from(path);
    if !destination.is_absolute() {
        return Err("export path must be absolute".to_string());
    }
    // A symlink destination is rejected even when it is broken.
    if fs::symlink_metadata(&destination)
        .map(|metadata| metadata.file_type().is_symlink())
        .unwrap_or(false)
    {
        return Err("export path must not be a symlink".to_string());
    }
    if path.ends_with('/') || destination.exists() && !destination.is_file() {
        return Err("export path must name a file, not a folder".to_string());
    }
    let extension = destination
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if !extension.eq_ignore_ascii_case("md") {
        return Err("export path must have a .md extension".to_string());
    }
    let parent = destination
        .parent()
        .ok_or_else(|| "export path must name a file with a parent folder".to_string())?;
    if !parent.is_dir() {
        return Err(format!(
            "export parent folder does not exist: {}",
            parent.display()
        ));
    }
    // The destination must stay outside the application data directory.
    let data_dir = data_dir
        .canonicalize()
        .map_err(|error| format!("cannot resolve the data directory: {error}"))?;
    let parent = parent
        .canonicalize()
        .map_err(|error| format!("cannot resolve the export parent folder: {error}"))?;
    if parent.starts_with(&data_dir) {
        return Err("export path must be outside the data directory".to_string());
    }
    let mut store = store_for(&data_dir, project_id)?;
    let written = store
        .export_report(&destination, &labels.into())
        .map_err(|error| error.to_string())?;
    Ok(written.display().to_string())
}

pub fn report(data_dir: &Path, project_id: &str, labels: ReportLabels) -> Result<String, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .build_report(&labels.into())
        .map_err(|error| error.to_string())
}

pub fn instruction_text(
    data_dir: &Path,
    project_id: &str,
    prefix: &str,
    labels: ReportLabels,
) -> Result<String, String> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .build_instruction_text(prefix, &labels.into())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::projects;

    fn temp() -> PathBuf {
        tempfile::tempdir().expect("temp").keep()
    }

    fn project(data: &Path) -> (PathBuf, String) {
        let root = temp().join("Alpha");
        fs::create_dir_all(&root).expect("root");
        let opened = projects::add_existing(data, &root, true).expect("register");
        (root, opened.project.id)
    }

    fn labels() -> ReportLabels {
        let kernel = KernelReportLabels::placeholder();
        ReportLabels {
            title: kernel.title,
            description: kernel.description,
            sections: kernel.sections,
            section_titles: kernel.section_titles,
            parts: kernel.parts,
            parts_empty: kernel.parts_empty,
            shared_with_plans: kernel.shared_with_plans,
            exclusive_to_plan: kernel.exclusive_to_plan,
            active_ideas: kernel.active_ideas,
            parked_ideas: kernel.parked_ideas,
            notes_title: kernel.notes_title,
            note_titles: kernel.note_titles,
            untagged: kernel.untagged,
            selected: kernel.selected,
            parked_marker: kernel.parked_marker,
            links_to: kernel.links_to,
            unscored: kernel.unscored,
            value: kernel.value,
            difficulty: kernel.difficulty,
            empty_marker: kernel.empty_marker,
        }
    }

    #[test]
    fn reads_write_nothing_and_unknown_projects_have_a_clear_error() {
        let data = temp();
        let (root, id) = project(&data);
        let workshop = load(&data, &id).expect("load");
        assert_eq!(workshop, Workshop::default());
        assert_eq!(next_work(&data, &id).expect("next").next, 2);
        assert!(suggest_pick(&data, &id).expect("suggest").is_empty());
        assert!(compare_rows(&data, &id).expect("compare").is_empty());
        let store = WorkshopStore::new(&data, &root).expect("store");
        assert!(!store.path().exists());
        assert!(load(&data, "missing")
            .unwrap_err()
            .contains("project-not-found"));
    }

    #[test]
    fn mutations_return_updated_data_and_persist() {
        let data = temp();
        let (root, id) = project(&data);
        let first = add_idea(&data, &id, "ایدهٔ اول".to_string()).expect("idea");
        let second = add_idea(&data, &id, "ایدهٔ دوم".to_string()).expect("idea");
        let updated = set_description(&data, &id, Some("توضیح".to_string())).expect("desc");
        assert_eq!(updated.description, "توضیح");
        let updated = set_tag(&data, &id, &first.id, "دسته".to_string()).expect("tag");
        assert_eq!(updated.ideas[0].tag, "دسته");
        set_scores(&data, &id, &first.id, 5, 1).expect("score");
        set_picked(&data, &id, &first.id, true).expect("pick");
        let linked = link_ideas(&data, &id, &first.id, &second.id).expect("link");
        assert_eq!(linked.ideas[0].links, vec![second.id.clone()]);
        let part = add_part(&data, &id, "قطعه".to_string(), true).expect("part");
        let updated = rename_part(&data, &id, &part.id, "قطعهٔ نو".to_string()).expect("rename");
        assert_eq!(updated.parts[0].text, "قطعهٔ نو");
        assert!(rename_idea(&data, &id, &first.id, "  ".to_string()).is_err());
        let loaded = load(&data, &id).expect("load");
        assert_eq!(loaded.ideas.len(), 2);
        assert_eq!(loaded.ideas[0].text, "ایدهٔ اول");
        assert_eq!(loaded.parts.len(), 1);
        let store = WorkshopStore::new(&data, &root).expect("store");
        assert!(store.path().is_file());
    }

    #[test]
    fn a_corrupt_workshop_rejects_reads_mutations_and_conversion() {
        let data = temp();
        let (root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        let store = WorkshopStore::new(&data, &root).expect("store");
        let path = store.path();
        fs::write(&path, "{ broken").expect("corrupt");
        assert!(load(&data, &id).is_err());
        assert!(next_work(&data, &id).is_err());
        assert!(suggest_pick(&data, &id).is_err());
        assert!(compare_rows(&data, &id).is_err());
        assert!(add_idea(&data, &id, "دوم".to_string()).is_err());
        assert!(set_description(&data, &id, Some("x".to_string())).is_err());
        assert!(convert_to_plan(&data, &id, "طرح", "").is_err());
        assert_eq!(fs::read_to_string(&path).expect("raw"), "{ broken");
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        assert!(outline_store.load().expect("load outline").plans.is_empty());
        assert!(crate::design_ideation::list_designs(&data, &id)
            .expect("designs")
            .is_empty());
    }

    #[test]
    fn conversion_creates_one_fresh_design_and_records_it_without_sections() {
        let data = temp();
        let (root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        let first = convert_to_plan(&data, &id, "طرح نو", "  خلاصهٔ نو  ").expect("convert");
        assert_eq!(first.plan_id, first.design.id);
        assert_eq!(first.design.id, first.plan.id);
        assert_eq!(first.design.name, "طرح نو");
        assert_eq!(first.design.description, "خلاصهٔ نو");
        assert_eq!(first.design.status, Some(DesignStatus::Ideation));
        assert_eq!(first.design.origin_idea_id, None);
        assert_eq!(first.plan.title, "طرح نو");
        assert_eq!(first.plan.summary, "خلاصهٔ نو");
        assert!(first.outline.sections.is_empty());
        assert_eq!(first.outline.plans, vec![first.plan.clone()]);
        assert_eq!(first.workshop.conversions, vec![first.plan_id.clone()]);
        let second = convert_to_plan(&data, &id, "طرح دوم", "").expect("convert again");
        assert_ne!(second.plan_id, first.plan_id);
        assert_eq!(second.outline.plans.len(), 2);
        assert_eq!(second.outline.plans[0], first.plan);
        assert_eq!(second.outline.plans[1], second.plan);
        let loaded = load(&data, &id).expect("load");
        assert_eq!(loaded.conversions, vec![first.plan_id, second.plan_id]);
        assert!(convert_to_plan(&data, &id, "  ", "").is_err());
        let summaries = crate::design_ideation::list_designs(&data, &id).expect("designs");
        assert_eq!(
            summaries
                .iter()
                .map(|design| design.name.as_str())
                .collect::<Vec<_>>(),
            vec!["طرح نو", "طرح دوم"]
        );
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        assert!(outline_store.load().expect("outline").plans.is_empty());
    }
    #[test]
    fn conversion_record_failure_keeps_the_created_design_and_reports_its_id() {
        use std::os::unix::fs::PermissionsExt;
        let data = temp();
        let (_root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        let workshops_dir = data.join(coresmart_core::WORKSHOPS_DIR);
        fs::set_permissions(&workshops_dir, fs::Permissions::from_mode(0o555)).expect("read-only");
        let result = convert_to_plan(&data, &id, "طرح", "خلاصه");
        fs::set_permissions(&workshops_dir, fs::Permissions::from_mode(0o755)).expect("restore");
        let error = result.expect_err("recording must fail");
        let summaries = crate::design_ideation::list_designs(&data, &id).expect("designs");
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].name, "طرح");
        match error {
            WorkshopConvertError::RecordConversionFailed { code, plan_id } => {
                assert_eq!(code, "record-conversion-failed");
                assert_eq!(plan_id, summaries[0].id);
            }
            other => panic!("expected RecordConversionFailed, got {other:?}"),
        }
        assert_eq!(load(&data, &id).expect("load").conversions.len(), 0);
    }
    #[test]
    fn conversion_after_an_existing_design_appears_on_the_home_list() {
        let data = temp();
        let (root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        let existing = crate::design_ideation::create_design(
            &data,
            &id,
            NewDesignInput {
                name: "طرح موجود".to_string(),
                ..NewDesignInput::default()
            },
        )
        .expect("existing design");
        let converted = convert_to_plan(&data, &id, "طرح تبدیل", "خلاصه").expect("convert");
        let summaries = crate::design_ideation::list_designs(&data, &id).expect("designs");
        assert_eq!(
            summaries
                .iter()
                .map(|design| design.id.clone())
                .collect::<Vec<_>>(),
            vec![existing.id.clone(), converted.design.id.clone()]
        );
        assert_eq!(
            summaries
                .iter()
                .map(|design| design.name.as_str())
                .collect::<Vec<_>>(),
            vec!["طرح موجود", "طرح تبدیل"]
        );
        assert_eq!(converted.outline.plans.len(), 2);
        assert_eq!(converted.outline.plans[0].id, existing.id);
        assert_eq!(converted.outline.plans[1].id, converted.design.id);
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        assert!(outline_store.load().expect("outline").plans.is_empty());
    }

    #[test]
    fn conversion_preserves_legacy_outline_plans_by_migrating_before_creating_design() {
        let data = temp();
        let (root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        let legacy = outline_store
            .add_plan("طرح قدیمی".to_string(), "خلاصهٔ قدیمی".to_string())
            .expect("legacy plan");
        let converted = convert_to_plan(&data, &id, "طرح نو", "خلاصهٔ نو").expect("convert");
        let summaries = crate::design_ideation::list_designs(&data, &id).expect("designs");
        assert_eq!(
            summaries
                .iter()
                .map(|design| design.name.as_str())
                .collect::<Vec<_>>(),
            vec!["طرح قدیمی", "طرح نو"]
        );
        let migrated = summaries
            .iter()
            .find(|design| design.name == "طرح قدیمی")
            .expect("migrated design");
        assert_eq!(migrated.id, converted.outline.plans[0].id);
        assert_eq!(converted.outline.plans[1].id, converted.design.id);
        // The legacy source outline stays untouched.
        assert_eq!(outline_store.load().expect("outline").plans, vec![legacy]);
    }

    #[test]
    fn home_migration_recovers_a_legacy_conversion_when_the_design_document_exists() {
        let data = temp();
        let (root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        crate::design_ideation::create_design(
            &data,
            &id,
            NewDesignInput {
                name: "طرح موجود".to_string(),
                ..NewDesignInput::default()
            },
        )
        .expect("existing design");
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        let legacy = outline_store
            .add_plan("تبدیل قدیمی".to_string(), "خلاصهٔ قدیمی".to_string())
            .expect("legacy conversion plan");
        let mut workshop_store = WorkshopStore::new(&data, &root).expect("workshop");
        workshop_store
            .record_conversion(legacy.id.clone())
            .expect("record legacy conversion");

        let report = crate::design_ideation::migrate(&data, &id).expect("home migrate");
        assert!(report.migrated);
        let summaries = crate::design_ideation::list_designs(&data, &id).expect("designs");
        assert_eq!(
            summaries
                .iter()
                .map(|design| design.name.as_str())
                .collect::<Vec<_>>(),
            vec!["طرح موجود", "تبدیل قدیمی"]
        );
        let migrated = summaries
            .iter()
            .find(|design| design.name == "تبدیل قدیمی")
            .expect("recovered design");
        assert_eq!(report.mapping.plans.get(&legacy.id), Some(&migrated.id));
        let design = crate::design_ideation::get_design(&data, &id, &migrated.id)
            .expect("recovered design detail");
        assert_eq!(design.description, "خلاصهٔ قدیمی");

        let again = crate::design_ideation::migrate(&data, &id).expect("home migrate again");
        assert!(!again.migrated);
        assert_eq!(
            crate::design_ideation::list_designs(&data, &id)
                .expect("designs")
                .len(),
            2
        );
    }

    #[test]
    fn conversion_refuses_a_duplicate_design_name_without_recording() {
        let data = temp();
        let (_root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        crate::design_ideation::create_design(
            &data,
            &id,
            NewDesignInput {
                name: "طرح".to_string(),
                ..NewDesignInput::default()
            },
        )
        .expect("existing design");
        let error = convert_to_plan(&data, &id, "طرح", "خلاصه").expect_err("duplicate");
        match error {
            WorkshopConvertError::DuplicateName { name } => assert_eq!(name, "طرح"),
            other => panic!("expected DuplicateName, got {other:?}"),
        }
        let summaries = crate::design_ideation::list_designs(&data, &id).expect("designs");
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].name, "طرح");
        assert!(load(&data, &id).expect("load").conversions.is_empty());
        // After the user renames the title, the same conversion succeeds.
        let converted = convert_to_plan(&data, &id, "طرح دیگر", "خلاصه").expect("renamed convert");
        assert_eq!(converted.design.name, "طرح دیگر");
    }
    #[test]
    fn convert_errors_serialize_all_variants_with_a_tag() {
        let other = serde_json::to_value(WorkshopConvertError::Other {
            message: "boom".to_string(),
        })
        .expect("serialize other");
        assert_eq!(
            other,
            serde_json::json!({"error": "other", "message": "boom"})
        );
        let failed = serde_json::to_value(WorkshopConvertError::RecordConversionFailed {
            code: "record-conversion-failed",
            plan_id: "plan-1".to_string(),
        })
        .expect("serialize record failure");
        assert_eq!(
            failed,
            serde_json::json!({
                "error": "recordConversionFailed",
                "code": "record-conversion-failed",
                "plan_id": "plan-1"
            })
        );
        let duplicate = serde_json::to_value(WorkshopConvertError::DuplicateName {
            name: "طرح".to_string(),
        })
        .expect("serialize duplicate");
        assert_eq!(
            duplicate,
            serde_json::json!({"error": "duplicateName", "name": "طرح"})
        );
    }

    #[test]
    fn conversion_retry_after_record_failure_records_only_the_created_design() {
        use std::os::unix::fs::PermissionsExt;
        let data = temp();
        let (_root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        let workshops_dir = data.join(coresmart_core::WORKSHOPS_DIR);
        fs::set_permissions(&workshops_dir, fs::Permissions::from_mode(0o555)).expect("read-only");
        let failed = convert_to_plan(&data, &id, "طرح", "خلاصه").expect_err("recording must fail");
        fs::set_permissions(&workshops_dir, fs::Permissions::from_mode(0o755)).expect("restore");
        let plan_id = match failed {
            WorkshopConvertError::RecordConversionFailed { plan_id, .. } => {
                let summaries = crate::design_ideation::list_designs(&data, &id).expect("designs");
                assert_eq!(summaries.len(), 1);
                assert_eq!(plan_id, summaries[0].id);
                plan_id
            }
            other => panic!("expected RecordConversionFailed, got {other:?}"),
        };
        // The explicit retry records only that existing design; no new design.
        let converted = record_conversion(&data, &id, &plan_id).expect("record after retry");
        assert_eq!(converted.plan_id, plan_id);
        assert_eq!(converted.design.id, plan_id);
        assert_eq!(converted.plan.id, plan_id);
        assert_eq!(converted.outline.plans.len(), 1);
        assert_eq!(
            converted.workshop.conversions,
            vec![converted.plan_id.clone()]
        );
        let loaded = load(&data, &id).expect("load");
        assert_eq!(loaded.conversions, vec![converted.plan_id.clone()]);
        // Already recorded and unknown plan ids are refused and write nothing.
        assert!(record_conversion(&data, &id, &plan_id).is_err());
        assert!(record_conversion(&data, &id, "missing-plan").is_err());
        assert_eq!(
            crate::design_ideation::list_designs(&data, &id)
                .expect("designs")
                .len(),
            1
        );
        assert_eq!(load(&data, &id).expect("load").conversions.len(), 1);
    }
    #[test]
    fn import_validation_accepts_txt_and_md_and_rejects_bad_inputs() {
        let dir = temp();
        let boms = dir.join("bom.md");
        fs::write(&boms, b"\xEF\xBB\xBFhello\n").expect("bom");
        assert_eq!(
            read_import_file(&boms.display().to_string()).expect("read"),
            "hello\n"
        );
        let upper = dir.join("NOTE.TXT");
        fs::write(&upper, "text").expect("txt");
        assert_eq!(
            read_import_file(&upper.display().to_string()).expect("read"),
            "text"
        );
        let other = dir.join("note.rs");
        fs::write(&other, "x").expect("other");
        assert!(read_import_file(&other.display().to_string()).is_err());
        let folder = dir.join("folder.txt");
        fs::create_dir(&folder).expect("folder");
        assert!(read_import_file(&folder.display().to_string()).is_err());
        let invalid = dir.join("bad.txt");
        fs::write(&invalid, [0xff, 0xfe, 0xfd]).expect("invalid utf8");
        let error = read_import_file(&invalid.display().to_string()).expect_err("utf8");
        assert!(error.to_lowercase().contains("utf-8"));
        let huge = dir.join("huge.txt");
        fs::write(&huge, vec![b'a'; (MAX_IMPORT_BYTES + 1) as usize]).expect("huge");
        assert!(read_import_file(&huge.display().to_string()).is_err());
        let exact = dir.join("exact.txt");
        fs::write(&exact, vec![b'a'; MAX_IMPORT_BYTES as usize]).expect("exact");
        assert_eq!(
            read_import_file(&exact.display().to_string())
                .expect("1 MiB allowed")
                .len() as u64,
            MAX_IMPORT_BYTES
        );
        #[cfg(unix)]
        {
            let link_to_file = dir.join("link.txt");
            std::os::unix::fs::symlink(&upper, &link_to_file).expect("symlink");
            assert_eq!(
                read_import_file(&link_to_file.display().to_string()).expect("link"),
                "text"
            );
            let link_to_dir = dir.join("linkdir.txt");
            std::os::unix::fs::symlink(&folder, &link_to_dir).expect("symlink dir");
            assert!(read_import_file(&link_to_dir.display().to_string()).is_err());
        }
    }

    #[test]
    fn report_instruction_and_export_use_the_core_and_only_the_chosen_file() {
        let data = temp();
        let (root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        let text = report(&data, &id, labels()).expect("report");
        assert!(text.contains("# TITLE"));
        let instruction = instruction_text(&data, &id, "PREFIX", labels()).expect("instruction");
        assert!(instruction.starts_with("PREFIX\n\n# TITLE"));
        let before: Vec<_> = fs::read_dir(&root).expect("root").collect();
        let export_dir = temp();
        let target = export_dir.join("report.md");
        let written =
            export_report(&data, &id, target.to_str().expect("utf8"), labels()).expect("export");
        assert_eq!(written, target.display().to_string());
        assert!(fs::read_to_string(&target)
            .expect("written")
            .contains("# TITLE"));
        let after: Vec<_> = fs::read_dir(&root).expect("root").collect();
        assert_eq!(before.len(), after.len());
        assert!(export_report(&data, &id, "relative.md", labels()).is_err());
        assert!(export_report(
            &data,
            &id,
            export_dir.join("missing/report.md").to_str().expect("utf8"),
            labels()
        )
        .is_err());
        assert!(export_report(&data, &id, export_dir.to_str().expect("utf8"), labels()).is_err());
    }

    #[test]
    fn export_rejects_non_md_paths_symlinks_folders_and_paths_inside_data_dir() {
        let data = temp();
        let (_root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        let export_dir = temp();
        // Wrong extension.
        let txt = export_dir.join("report.txt");
        assert!(export_report(&data, &id, txt.to_str().expect("utf8"), labels()).is_err());
        assert!(!txt.exists());
        // A path inside the data directory.
        let inside = data.join("report.md");
        assert!(export_report(&data, &id, inside.to_str().expect("utf8"), labels()).is_err());
        assert!(!inside.exists());
        // A folder path.
        assert!(export_report(&data, &id, export_dir.to_str().expect("utf8"), labels()).is_err());
        // A relative path.
        assert!(export_report(&data, &id, "relative.md", labels()).is_err());
        // A symlink destination is rejected even when the link is broken.
        let target = export_dir.join("target.md");
        fs::write(&target, "old").expect("old");
        let link = export_dir.join("link.md");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &link).expect("symlink");
        assert!(export_report(&data, &id, link.to_str().expect("utf8"), labels()).is_err());
        assert_eq!(fs::read_to_string(&target).expect("target"), "old");
        // Nothing else was created in the export folder.
        let mut names: Vec<String> = fs::read_dir(&export_dir)
            .expect("dir")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        names.sort();
        assert_eq!(names, vec!["link.md".to_string(), "target.md".to_string()]);
    }

    #[test]
    fn export_writes_atomically_and_leaves_no_temp_file() {
        let data = temp();
        let (_root, id) = project(&data);
        add_idea(&data, &id, "ایده".to_string()).expect("idea");
        let export_dir = temp();
        let target = export_dir.join("report.md");
        let written =
            export_report(&data, &id, target.to_str().expect("utf8"), labels()).expect("export");
        assert_eq!(written, target.display().to_string());
        assert!(target.is_file());
        assert!(fs::read_to_string(&target)
            .expect("read")
            .contains("# TITLE"));
        let mut names: Vec<String> = fs::read_dir(&export_dir)
            .expect("dir")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        names.sort();
        assert_eq!(names, vec!["report.md".to_string()]);
    }

    #[test]
    fn import_rejects_a_missing_file() {
        let missing = temp();
        let path = missing.join("missing.txt");
        assert!(read_import_file(&path.display().to_string()).is_err());
    }
}
