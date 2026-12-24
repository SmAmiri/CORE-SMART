//! Desktop management layer for project design ideation storage (ADR-0038).
//!
//! Commands resolve a registered project, then delegate explicit reads and
//! mutations to `coresmart_core::design_ideation::DesignIdeationStore`.
//! Errors carry stable kebab-case codes mapped to localized text in the UI.

use std::path::{Path, PathBuf};

use coresmart_core::design_ideation::{
    design_ideation_error_code, Design, DesignIdeationStore, DesignPatch, DesignSummary, ItemPatch,
    MigrationReport, NewDesignInput, NewItemInput, NewPartInput, Part, PartPatch,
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
    input: NewItemInput,
) -> Result<Part, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .add_item(part_id, input)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn update_item(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    item_id: &str,
    patch: ItemPatch,
) -> Result<Part, IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .update_item(part_id, item_id, patch)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}

pub fn delete_item(
    data_dir: &Path,
    project_id: &str,
    part_id: &str,
    item_id: &str,
) -> Result<(), IdeationError> {
    let mut store = store_for(data_dir, project_id)?;
    store
        .delete_item(part_id, item_id)
        .map_err(|error| IdeationError::new(design_ideation_error_code(&error), error.to_string()))
}
