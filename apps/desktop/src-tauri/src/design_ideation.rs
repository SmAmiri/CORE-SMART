//! Desktop management layer for project design ideation storage (ADR-0038).
//!
//! Commands resolve a registered project, then delegate explicit reads and
//! mutations to `coresmart_core::design_ideation::DesignIdeationStore`.
//! Errors carry stable kebab-case codes mapped to localized text in the UI.

use std::path::{Path, PathBuf};

use coresmart_core::design_ideation::{
    design_ideation_error_code, CloseTaskInput, DecisionPatch, Design, DesignIdeationStore,
    DesignPatch, DesignSummary, ItemPatch, LinkPatch, MigrationReport, NewDecisionInput,
    NewDesignInput, NewItemInput, NewLinkInput, NewPartInput, NewProblemInput, NewSubPartInput,
    NewTaskInput, Part, PartPatch, PartStatus, ProblemPatch, SubPartPatch, TaskPatch,
};
use serde::Serialize;

use crate::projects;

/// Structured command error with a stable code and a diagnostic message.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdeationError {
    pub code: String,
    pub message: String,
}

impl IdeationError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

fn root_for(data_dir: &Path, project_id: &str) -> Result<PathBuf, IdeationError> {
    projects::registered_root(data_dir, project_id)
        .map_err(|error| IdeationError::new(error.code(), error.to_string()))
}

fn store_for(
    data_dir: &Path,
    project_id: &str,
) -> Result<DesignIdeationStore, IdeationError> {
    let root = root_for(data_dir, project_id)?;
    DesignIdeationStore::new(data_dir, &root)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn migrate(data_dir: &Path, project_id: &str) -> Result<MigrationReport, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .migrate_from_outline(project_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn list_designs(
    data_dir: &Path,
    project_id: &str,
) -> Result<Vec<DesignSummary>, IdeationError> {
    let store = store_for(data_dir, project_id)?;
    store
        .list_designs(project_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn get_design(
    data_dir: &Path,
    project_id: &str,
    design_id: &str,
) -> Result<Design, IdeationError> {
    let store = store_for(data_dir, project_id)?;
    store
        .get_design(design_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn create_design(
    data_dir: &Path,
    project_id: &str,
    input: NewDesignInput,
) -> Result<Design, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .create_design(project_id, input)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn update_design(
    data_dir: &Path,
    project_id: &str,
    design_id: &str,
    patch: DesignPatch,
) -> Result<Design, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .update_design(design_id, patch)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn delete_design(
    data_dir: &Path,
    project_id: &str,
    design_id: &str,
) -> Result<(), IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .delete_design(design_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn list_parts(data_dir: &Path, project_id: &str) -> Result<Vec<Part>, IdeationError> {
    let store = store_for(data_dir, project_id)?;
    store
        .list_parts(project_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn get_part(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
) -> Result<Part, IdeationError> {
    let store = store_for(data_dir, project_id)?;
    store
        .get_part(part_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn create_part(
    data_dir: &Path,
    project_id: &str,
    design_id: &str,
    input: NewPartInput,
) -> Result<Part, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .create_part(design_id, input)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn update_part(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    patch: PartPatch,
) -> Result<Part, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .update_part(part_id, patch)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn attach_part(
    data_dir: &Path,
    project_id: &str,
    design_id: &str,
    part_id: &str,
) -> Result<Part, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .attach_part(design_id, part_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn detach_part(
    data_dir: &Path,
    project_id: &str,
    design_id: &str,
    part_id: &str,
) -> Result<Part, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .detach_part(design_id, part_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn delete_part(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
) -> Result<(), IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .delete_part(part_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn add_item(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    input: NewItemInput,
) -> Result<Part, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .add_item_at(part_id, input, sub_part_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn update_item(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    item_id: &str,
    patch: ItemPatch,
) -> Result<Part, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .update_item_at(part_id, item_id, patch, sub_part_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn delete_item(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    item_id: &str,
) -> Result<(), IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .delete_item_at(part_id, item_id, sub_part_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

fn with_store<T>(
    data_dir: &Path,
    project_id: &str,
    change: impl FnOnce(&mut DesignIdeationStore) -> coresmart_core::Result<T>,
) -> Result<T, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    change(&mut store)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn add_sub_part(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    input: NewSubPartInput,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| store.add_sub_part(part_id, input))
}

pub fn update_sub_part(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: &str,
    patch: SubPartPatch,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.update_sub_part(part_id, sub_part_id, patch)
    })
}

pub fn delete_sub_part(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: &str,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.delete_sub_part(part_id, sub_part_id)
    })
}

pub fn set_status(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    status: PartStatus,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.set_status(part_id, sub_part_id, status)
    })
}

pub fn add_task(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    input: NewTaskInput,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.add_task(part_id, input, sub_part_id)
    })
}

pub fn update_task(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    task_id: &str,
    patch: TaskPatch,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.update_task(part_id, task_id, patch, sub_part_id)
    })
}

pub fn delete_task(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    task_id: &str,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.delete_task(part_id, task_id, sub_part_id)
    })
}

pub fn reorder_tasks(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    ordered_ids: Vec<String>,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.reorder_tasks(part_id, ordered_ids, sub_part_id)
    })
}

pub fn set_current_task(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    task_id: &str,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.set_current_task(part_id, task_id, sub_part_id)
    })
}

pub fn close_task(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    task_id: &str,
    input: CloseTaskInput,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.close_task(part_id, task_id, input, sub_part_id)
    })
}

pub fn reopen_task(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    task_id: &str,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.reopen_task(part_id, task_id, sub_part_id)
    })
}

pub fn add_decision(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    input: NewDecisionInput,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.add_decision(part_id, input, sub_part_id)
    })
}

pub fn update_decision(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    decision_id: &str,
    patch: DecisionPatch,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.update_decision(part_id, decision_id, patch, sub_part_id)
    })
}

pub fn delete_decision(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    decision_id: &str,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.delete_decision(part_id, decision_id, sub_part_id)
    })
}

pub fn add_problem(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    input: NewProblemInput,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.add_problem(part_id, input, sub_part_id)
    })
}

pub fn update_problem(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    problem_id: &str,
    patch: ProblemPatch,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.update_problem(part_id, problem_id, patch, sub_part_id)
    })
}

pub fn delete_problem(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    problem_id: &str,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.delete_problem(part_id, problem_id, sub_part_id)
    })
}

pub fn add_link(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    input: NewLinkInput,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.add_link(part_id, input, sub_part_id)
    })
}

pub fn update_link(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    link_id: &str,
    patch: LinkPatch,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.update_link(part_id, link_id, patch, sub_part_id)
    })
}

pub fn delete_link(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    sub_part_id: Option<&str>,
    link_id: &str,
) -> Result<Part, IdeationError> {
    with_store(data_dir, project_id, |store| {
        store.delete_link(part_id, link_id, sub_part_id)
    })
}
