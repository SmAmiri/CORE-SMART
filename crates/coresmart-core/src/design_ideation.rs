//! Project-level design ideation storage (ADR-0038, CONTRACT `0.2.0-proposed`).
//!
//! One JSON document per project lives in application data under
//! `design-ideation/<workspace-hash>.json`. `Design.partIds` is derived from
//! `Part.usedByDesignIds` and is never written to disk. Existing legacy
//! outlines can be migrated explicitly, with a byte-for-byte backup and an id
//! mapping, leaving the source outline untouched.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::outline::{Outline, OUTLINES_DIR};
use crate::profile::workspace_id;
use crate::proposal::new_id;
use crate::unicode::nfc;

/// Sub-folder of application data holding design ideation documents.
pub const DESIGN_IDEATION_DIR: &str = "design-ideation";
/// Current on-disk document version.
pub const DESIGN_IDEATION_VERSION: u32 = 1;
/// Backup folder root for migration snapshots.
pub const BACKUPS_DIR: &str = "backups";
/// Backup sub-folder for design ideation migrations.
pub const DESIGN_IDEATION_BACKUPS_DIR: &str = "design-ideation";

/// Capability status on a design.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CapabilityStatus {
    Required,
    Optional,
    Later,
}

/// One capability of a design.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capability {
    pub id: String,
    pub text: String,
    pub status: CapabilityStatus,
}

/// One variant of a design.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Variant {
    pub id: String,
    pub name: String,
    pub description: String,
}

/// One matrix cell: part x variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantCell {
    pub part_id: String,
    pub variant_id: String,
    pub text: String,
}

/// Design status, preserved when present in data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DesignStatus {
    Ideation,
    Active,
    Archived,
}

/// Optional item kind; absent means "no kind".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    Task,
    Decision,
    Question,
}

impl ItemKind {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "task" => Ok(Self::Task),
            "decision" => Ok(Self::Decision),
            "question" => Ok(Self::Question),
            other => Err(Error::ItemKindInvalid(other.to_string())),
        }
    }
}

/// One task, decision or question on a part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ItemKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<bool>,
}

/// Part status, separate from the items on the part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PartStatus {
    Empty,
    Working,
    Done,
}

/// A project part. `used_by_design_ids` is the sole membership source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub id: String,
    pub project_id: String,
    pub name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub used_by_design_ids: Vec<String>,
    #[serde(default)]
    pub items: Vec<Item>,
    pub status: PartStatus,
    #[serde(default)]
    pub sub_part_ids: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// A design. `part_ids` is derived on read and never stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Design {
    pub id: String,
    pub project_id: String,
    pub name: String,
    #[serde(default)]
    pub product: String,
    #[serde(default)]
    pub need: String,
    #[serde(default)]
    pub form: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<DesignStatus>,
    #[serde(default)]
    pub origin_idea_id: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<Capability>,
    #[serde(default)]
    pub variants: Vec<Variant>,
    /// Derived view of `Part.usedByDesignIds`; always present in command
    /// responses and removed from the stored JSON document.
    #[serde(default)]
    pub part_ids: Vec<String>,
    #[serde(default)]
    pub cells: Vec<VariantCell>,
    #[serde(default)]
    pub notes: BTreeMap<String, String>,
    #[serde(default)]
    pub view: i64,
    #[serde(default)]
    pub show_all: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Summary used for design lists and duplicate-name checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignSummary {
    pub id: String,
    pub name: String,
}

/// Input for creating a design.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewDesignInput {
    pub name: String,
    #[serde(default)]
    pub product: String,
    #[serde(default)]
    pub need: String,
    #[serde(default)]
    pub form: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub status: Option<DesignStatus>,
    #[serde(default)]
    pub origin_idea_id: Option<String>,
}

/// Patch for updating editable design fields. Absent fields stay untouched.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignPatch {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub need: Option<String>,
    #[serde(default)]
    pub form: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub capabilities: Option<Vec<Capability>>,
    #[serde(default)]
    pub variants: Option<Vec<Variant>>,
    #[serde(default)]
    pub cells: Option<Vec<VariantCell>>,
    #[serde(default)]
    pub notes: Option<BTreeMap<String, String>>,
    #[serde(default)]
    pub view: Option<i64>,
    #[serde(default)]
    pub show_all: Option<bool>,
}

/// Input for creating a part.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPartInput {
    pub name: String,
    #[serde(default)]
    pub role: Option<String>,
}

/// Patch for a part's name and role.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartPatch {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
}

/// Input for adding an item.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewItemInput {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub done: Option<bool>,
}

/// Patch for an item. Supplied fields only; hidden fields survive untouched.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemPatch {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub done: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoreDocument {
    schema_version: u32,
    #[serde(default)]
    designs: Vec<Design>,
    #[serde(default)]
    parts: Vec<Part>,
}

impl Default for StoreDocument {
    fn default() -> Self {
        Self {
            schema_version: DESIGN_IDEATION_VERSION,
            designs: Vec::new(),
            parts: Vec::new(),
        }
    }
}

/// Explicit old-id to new-id map stored alongside the migration backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationMapping {
    pub project_id: String,
    pub plans: BTreeMap<String, String>,
    pub sections: BTreeMap<String, String>,
}

/// Result of one migration attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    pub migrated: bool,
    pub backup_dir: Option<String>,
    pub mapping: MigrationMapping,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Read/write owner of one project's design ideation document.
pub struct DesignIdeationStore {
    data_dir: PathBuf,
    hash: String,
    path: PathBuf,
}

impl DesignIdeationStore {
    /// `data_dir` is the application data directory; the project identity is
    /// derived exactly like outlines and workshops. No project file is touched.
    pub fn new(data_dir: &Path, root: &Path) -> Result<Self> {
        let hash = workspace_id(root)?;
        let path = data_dir
            .join(DESIGN_IDEATION_DIR)
            .join(format!("{hash}.json"));
        Ok(Self {
            data_dir: data_dir.to_path_buf(),
            hash,
            path,
        })
    }

    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    fn load_document(&self) -> Result<StoreDocument> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok(StoreDocument::default());
            }
            Err(source) => {
                return Err(Error::DesignIdeationIo(
                    self.path.display().to_string(),
                    source,
                ));
            }
        };
        let mut document: StoreDocument = serde_json::from_str(&text)
            .map_err(|error| Error::DesignIdeationDecode(error.to_string()))?;
        for design in &mut document.designs {
            design.part_ids.clear();
        }
        validate_document(&document)?;
        Ok(document)
    }

    fn save_document(&self, document: &StoreDocument) -> Result<()> {
        let mut persisted = document.clone();
        for design in &mut persisted.designs {
            design.part_ids.clear();
        }
        validate_document(&persisted)?;
        let mut value = serde_json::to_value(&persisted)
            .map_err(|error| Error::DesignIdeationEncode(error.to_string()))?;
        if let Some(designs) = value
            .get_mut("designs")
            .and_then(|designs| designs.as_array_mut())
        {
            for design in designs {
                if let Some(object) = design.as_object_mut() {
                    object.remove("partIds");
                }
            }
        }
        let raw = serde_json::to_string_pretty(&value)
            .map_err(|error| Error::DesignIdeationEncode(error.to_string()))?;
        atomic_write(&self.path, raw.as_bytes())
    }

    fn mutate<T>(&mut self, change: impl FnOnce(&mut StoreDocument) -> Result<T>) -> Result<T> {
        let mut document = self.load_document()?;
        let result = change(&mut document)?;
        self.save_document(&document)?;
        Ok(result)
    }

    pub fn list_designs(&self, project_id: &str) -> Result<Vec<DesignSummary>> {
        let document = self.load_document()?;
        Ok(document
            .designs
            .into_iter()
            .filter(|design| design.project_id == project_id)
            .map(|design| DesignSummary {
                id: design.id,
                name: design.name,
            })
            .collect())
    }

    pub fn get_design(&self, design_id: &str) -> Result<Design> {
        let document = self.load_document()?;
        let design = find_design(&document, design_id)?;
        Ok(with_derived(&document, design))
    }

    pub fn create_design(&mut self, project_id: &str, input: NewDesignInput) -> Result<Design> {
        let name = clean_design_name(&input.name)?;
        let mut document = self.load_document()?;
        if name_taken(&document, project_id, &name, None) {
            return Err(Error::DesignNameDuplicate(name));
        }
        let timestamp = now_iso();
        let design = Design {
            id: new_prefixed_id("dsn"),
            project_id: project_id.to_string(),
            name,
            product: input.product,
            need: input.need,
            form: input.form,
            description: input.description,
            status: Some(input.status.unwrap_or(DesignStatus::Ideation)),
            origin_idea_id: input.origin_idea_id,
            capabilities: Vec::new(),
            variants: Vec::new(),
            part_ids: Vec::new(),
            cells: Vec::new(),
            notes: BTreeMap::new(),
            view: 0,
            show_all: false,
            created_at: timestamp.clone(),
            updated_at: timestamp,
        };
        let derived = with_derived(&document, &design);
        document.designs.push(design);
        self.save_document(&document)?;
        Ok(derived)
    }

    pub fn update_design(&mut self, design_id: &str, patch: DesignPatch) -> Result<Design> {
        self.mutate(|document| {
            let index = document
                .designs
                .iter()
                .position(|design| design.id == design_id)
                .ok_or_else(|| Error::DesignNotFound(design_id.to_string()))?;
            let project_id = document.designs[index].project_id.clone();
            if let Some(raw_name) = patch.name {
                let name = clean_design_name(&raw_name)?;
                if name_taken(document, &project_id, &name, Some(design_id)) {
                    return Err(Error::DesignNameDuplicate(name));
                }
                document.designs[index].name = name;
            }
            if let Some(product) = patch.product {
                document.designs[index].product = product;
            }
            if let Some(need) = patch.need {
                document.designs[index].need = need;
            }
            if let Some(form) = patch.form {
                document.designs[index].form = form;
            }
            if let Some(description) = patch.description {
                document.designs[index].description = description;
            }
            if let Some(capabilities) = patch.capabilities {
                document.designs[index].capabilities = capabilities;
            }
            if let Some(variants) = patch.variants {
                document.designs[index].variants = variants;
            }
            if let Some(cells) = patch.cells {
                document.designs[index].cells = cells;
            }
            if let Some(notes) = patch.notes {
                document.designs[index].notes = notes;
            }
            if let Some(view) = patch.view {
                document.designs[index].view = view.clamp(0, 5);
            }
            if let Some(show_all) = patch.show_all {
                document.designs[index].show_all = show_all;
            }
            let attached: HashSet<String> = derive_part_ids(document, index).into_iter().collect();
            let variants: HashSet<String> = document.designs[index]
                .variants
                .iter()
                .map(|variant| variant.id.clone())
                .collect();
            document.designs[index].cells.retain(|cell| {
                variants.contains(&cell.variant_id) && attached.contains(&cell.part_id)
            });
            document.designs[index].updated_at = now_iso();
            Ok(with_derived(document, &document.designs[index]))
        })
    }

    /// Delete one design and remove only its id from every part's membership;
    /// parts are kept, including parts left with no users.
    pub fn delete_design(&mut self, design_id: &str) -> Result<()> {
        self.mutate(|document| {
            let index = document
                .designs
                .iter()
                .position(|design| design.id == design_id)
                .ok_or_else(|| Error::DesignNotFound(design_id.to_string()))?;
            document.designs.remove(index);
            let timestamp = now_iso();
            for part in &mut document.parts {
                let before = part.used_by_design_ids.len();
                part.used_by_design_ids.retain(|id| id != design_id);
                if part.used_by_design_ids.len() != before {
                    part.updated_at = timestamp.clone();
                }
            }
            Ok(())
        })
    }

    pub fn list_parts(&self, project_id: &str) -> Result<Vec<Part>> {
        let document = self.load_document()?;
        Ok(document
            .parts
            .into_iter()
            .filter(|part| part.project_id == project_id)
            .collect())
    }

    pub fn get_part(&self, part_id: &str) -> Result<Part> {
        let document = self.load_document()?;
        Ok(find_part(&document, part_id)?.clone())
    }

    pub fn create_part(&mut self, design_id: &str, input: NewPartInput) -> Result<Part> {
        let name = clean_part_name(&input.name)?;
        self.mutate(|document| {
            let design = find_design(document, design_id)?;
            let timestamp = now_iso();
            let part = Part {
                id: new_prefixed_id("prt"),
                project_id: design.project_id.clone(),
                name,
                role: input.role.unwrap_or_default(),
                used_by_design_ids: vec![design.id.clone()],
                items: Vec::new(),
                status: PartStatus::Empty,
                sub_part_ids: Vec::new(),
                created_at: timestamp.clone(),
                updated_at: timestamp,
            };
            let created = part.clone();
            document.parts.push(part);
            Ok(created)
        })
    }

    pub fn update_part(&mut self, part_id: &str, patch: PartPatch) -> Result<Part> {
        self.mutate(|document| {
            let index = document
                .parts
                .iter()
                .position(|part| part.id == part_id)
                .ok_or_else(|| Error::PartNotFound(part_id.to_string()))?;
            let part = &mut document.parts[index];
            if part.used_by_design_ids.len() > 1 {
                let changes_name = patch
                    .name
                    .as_deref()
                    .is_some_and(|name| name.trim() != part.name);
                let changes_role = patch.role.as_deref().is_some_and(|role| role != part.role);
                if changes_name || changes_role {
                    return Err(Error::PartSharedReadonly);
                }
            }
            if let Some(raw_name) = patch.name {
                part.name = clean_part_name(&raw_name)?;
            }
            if let Some(role) = patch.role {
                part.role = role;
            }
            part.updated_at = now_iso();
            Ok(part.clone())
        })
    }

    pub fn attach_part(&mut self, design_id: &str, part_id: &str) -> Result<Part> {
        self.mutate(|document| {
            let design = find_design(document, design_id)?.clone();
            let index = document
                .parts
                .iter()
                .position(|part| part.id == part_id)
                .ok_or_else(|| Error::PartNotFound(part_id.to_string()))?;
            if document.parts[index].project_id != design.project_id {
                return Err(Error::PartProjectMismatch);
            }
            if !document.parts[index]
                .used_by_design_ids
                .contains(&design.id)
            {
                document.parts[index]
                    .used_by_design_ids
                    .push(design.id.clone());
                document.parts[index].updated_at = now_iso();
            }
            Ok(document.parts[index].clone())
        })
    }

    pub fn detach_part(&mut self, design_id: &str, part_id: &str) -> Result<Part> {
        self.mutate(|document| {
            let design_index = document
                .designs
                .iter()
                .position(|design| design.id == design_id)
                .ok_or_else(|| Error::DesignNotFound(design_id.to_string()))?;
            let part_index = document
                .parts
                .iter()
                .position(|part| part.id == part_id)
                .ok_or_else(|| Error::PartNotFound(part_id.to_string()))?;
            document.parts[part_index]
                .used_by_design_ids
                .retain(|id| id != design_id);
            document.parts[part_index].updated_at = now_iso();
            document.designs[design_index]
                .cells
                .retain(|cell| cell.part_id != part_id);
            document.designs[design_index].updated_at = now_iso();
            Ok(document.parts[part_index].clone())
        })
    }

    /// Delete a part and its matrix cells from every design. Shared parts
    /// are refused; callers detach them from one design instead.
    pub fn delete_part(&mut self, part_id: &str) -> Result<()> {
        self.mutate(|document| {
            let index = document
                .parts
                .iter()
                .position(|part| part.id == part_id)
                .ok_or_else(|| Error::PartNotFound(part_id.to_string()))?;
            if document.parts[index].used_by_design_ids.len() > 1 {
                return Err(Error::PartSharedDetachOnly);
            }
            document.parts.remove(index);
            let timestamp = now_iso();
            for design in &mut document.designs {
                let before = design.cells.len();
                design.cells.retain(|cell| cell.part_id != part_id);
                if design.cells.len() != before {
                    design.updated_at = timestamp.clone();
                }
            }
            Ok(())
        })
    }

    pub fn add_item(&mut self, part_id: &str, input: NewItemInput) -> Result<Part> {
        let name = clean_item_name(&input.name)?;
        let kind = match input.kind.as_deref() {
            Some(raw) => Some(ItemKind::parse(raw)?),
            None => None,
        };
        self.mutate(|document| {
            let index = document
                .parts
                .iter()
                .position(|part| part.id == part_id)
                .ok_or_else(|| Error::PartNotFound(part_id.to_string()))?;
            let part = &mut document.parts[index];
            part.items.push(Item {
                id: new_prefixed_id("itm"),
                name,
                description: input.description,
                kind,
                done: input.done,
            });
            if part.status == PartStatus::Empty {
                part.status = PartStatus::Working;
            }
            part.updated_at = now_iso();
            Ok(part.clone())
        })
    }

    pub fn update_item(&mut self, part_id: &str, item_id: &str, patch: ItemPatch) -> Result<Part> {
        let kind = match patch.kind.as_deref() {
            Some(raw) => Some(ItemKind::parse(raw)?),
            None => None,
        };
        self.mutate(|document| {
            let part_index = document
                .parts
                .iter()
                .position(|part| part.id == part_id)
                .ok_or_else(|| Error::PartNotFound(part_id.to_string()))?;
            let part = &mut document.parts[part_index];
            let item = part
                .items
                .iter_mut()
                .find(|item| item.id == item_id)
                .ok_or_else(|| Error::ItemNotFound(item_id.to_string()))?;
            if let Some(raw_name) = patch.name {
                item.name = clean_item_name(&raw_name)?;
            }
            if let Some(description) = patch.description {
                item.description = description;
            }
            if let Some(kind) = kind {
                item.kind = Some(kind);
            }
            if let Some(done) = patch.done {
                item.done = Some(done);
            }
            part.updated_at = now_iso();
            Ok(part.clone())
        })
    }

    pub fn delete_item(&mut self, part_id: &str, item_id: &str) -> Result<()> {
        self.mutate(|document| {
            let part_index = document
                .parts
                .iter()
                .position(|part| part.id == part_id)
                .ok_or_else(|| Error::PartNotFound(part_id.to_string()))?;
            let part = &mut document.parts[part_index];
            let before = part.items.len();
            part.items.retain(|item| item.id != item_id);
            if part.items.len() == before {
                return Err(Error::ItemNotFound(item_id.to_string()));
            }
            part.updated_at = now_iso();
            Ok(())
        })
    }

    /// Migrate legacy `OutlinePlan`/`OutlineSection` data once. If the
    /// design-ideation file already exists this is a no-op; otherwise the
    /// source outline is backed up byte-for-byte with a mapping before the
    /// new document is written. The source outline stays untouched.
    pub fn migrate_from_outline(&mut self, project_id: &str) -> Result<MigrationReport> {
        let empty_report = |project_id: &str| MigrationReport {
            migrated: false,
            backup_dir: None,
            mapping: MigrationMapping {
                project_id: project_id.to_string(),
                plans: BTreeMap::new(),
                sections: BTreeMap::new(),
            },
            warnings: Vec::new(),
        };
        if self.path.exists() {
            // Validate an existing document, but never overwrite it.
            self.load_document()?;
            return Ok(empty_report(project_id));
        }
        let outline_path = self
            .data_dir
            .join(OUTLINES_DIR)
            .join(format!("{}.json", self.hash));
        let source_bytes = match fs::read(&outline_path) {
            Ok(bytes) => bytes,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok(empty_report(project_id));
            }
            Err(source) => {
                return Err(Error::DesignIdeationIo(
                    outline_path.display().to_string(),
                    source,
                ));
            }
        };
        let outline: Outline = serde_json::from_slice(&source_bytes)
            .map_err(|error| Error::DesignIdeationMigrationSource(error.to_string()))?;
        outline
            .validate()
            .map_err(|error| Error::DesignIdeationMigrationSource(error.to_string()))?;
        if outline.plans.is_empty() && outline.sections.is_empty() {
            return Ok(empty_report(project_id));
        }
        let mut seen_names = HashSet::new();
        for plan in &outline.plans {
            if plan.title.trim().is_empty() {
                return Err(Error::DesignIdeationMigrationConflict(format!(
                    "legacy plan `{}` has an empty title",
                    plan.id
                )));
            }
            if !seen_names.insert(normalized_name(&plan.title)) {
                return Err(Error::DesignIdeationMigrationConflict(format!(
                    "legacy plan title `{}` is duplicated",
                    plan.title
                )));
            }
        }

        let timestamp = now_iso();
        let mut document = StoreDocument::default();
        let mut mapping = MigrationMapping {
            project_id: project_id.to_string(),
            plans: BTreeMap::new(),
            sections: BTreeMap::new(),
        };
        let mut warnings = Vec::new();
        for plan in &outline.plans {
            let design_id = new_prefixed_id("dsn");
            mapping
                .plans
                .insert(plan.id.clone(), design_id.clone());
            warnings.push(format!(
                "originIdeaId unknown for legacy plan `{}` (design {design_id}); stored null",
                plan.id
            ));
            document.designs.push(Design {
                id: design_id,
                project_id: project_id.to_string(),
                name: nfc(plan.title.trim()),
                product: String::new(),
                need: String::new(),
                form: String::new(),
                description: plan.summary.clone(),
                status: Some(DesignStatus::Ideation),
                origin_idea_id: None,
                capabilities: Vec::new(),
                variants: Vec::new(),
                part_ids: Vec::new(),
                cells: Vec::new(),
                notes: BTreeMap::new(),
                view: 0,
                show_all: false,
                created_at: timestamp.clone(),
                updated_at: timestamp.clone(),
            });
        }
        for section in &outline.sections {
            let part_id = new_prefixed_id("prt");
            mapping.sections.insert(section.id.clone(), part_id.clone());
            let mut used_by_design_ids = Vec::new();
            for plan_id in &section.plan_ids {
                let design_id = mapping.plans.get(plan_id).ok_or_else(|| {
                    Error::DesignIdeationMigrationConflict(format!(
                        "legacy section `{}` refers to unknown plan `{plan_id}`",
                        section.id
                    ))
                })?;
                if !used_by_design_ids.contains(design_id) {
                    used_by_design_ids.push(design_id.clone());
                }
            }
            document.parts.push(Part {
                id: part_id,
                project_id: project_id.to_string(),
                name: nfc(section.name.trim()),
                role: String::new(),
                used_by_design_ids,
                items: Vec::new(),
                status: PartStatus::Empty,
                sub_part_ids: Vec::new(),
                created_at: timestamp.clone(),
                updated_at: timestamp.clone(),
            });
        }

        let migration_id = new_id();
        let backup_dir = self
            .data_dir
            .join(BACKUPS_DIR)
            .join(DESIGN_IDEATION_BACKUPS_DIR)
            .join(&self.hash)
            .join(&migration_id);
        write_backup(&backup_dir, &source_bytes, &mapping)?;
        self.save_document(&document)?;
        Ok(MigrationReport {
            migrated: true,
            backup_dir: Some(backup_dir.to_string_lossy().into_owned()),
            mapping,
            warnings,
        })
    }
}

fn write_backup(dir: &Path, source_bytes: &[u8], mapping: &MigrationMapping) -> Result<()> {
    fs::create_dir_all(dir)
        .map_err(|source| Error::DesignIdeationBackup(dir.display().to_string(), source))?;
    let source_path = dir.join("outline.json");
    if let Err(source) = fs::write(&source_path, source_bytes) {
        let _ = fs::remove_dir_all(dir);
        return Err(Error::DesignIdeationBackup(
            source_path.display().to_string(),
            source,
        ));
    }
    let mapping_path = dir.join("mapping.json");
    let mapping_json = serde_json::to_string_pretty(mapping)
        .map_err(|error| Error::DesignIdeationEncode(error.to_string()))?;
    if let Err(source) = fs::write(&mapping_path, mapping_json) {
        let _ = fs::remove_dir_all(dir);
        return Err(Error::DesignIdeationBackup(
            mapping_path.display().to_string(),
            source,
        ));
    }
    Ok(())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::DesignIdeationInvalid("path has no parent".to_string()))?;
    fs::create_dir_all(parent)
        .map_err(|source| Error::DesignIdeationIo(parent.display().to_string(), source))?;
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "design-ideation.json".to_string());
    let tmp = parent.join(format!(".{name}.{}.tmp", new_id()));
    fs::write(&tmp, bytes)
        .map_err(|source| Error::DesignIdeationIo(tmp.display().to_string(), source))?;
    fs::rename(&tmp, path).map_err(|source| {
        let _ = fs::remove_file(&tmp);
        Error::DesignIdeationIo(path.display().to_string(), source)
    })
}

fn find_design<'a>(document: &'a StoreDocument, design_id: &str) -> Result<&'a Design> {
    document
        .designs
        .iter()
        .find(|design| design.id == design_id)
        .ok_or_else(|| Error::DesignNotFound(design_id.to_string()))
}

fn find_part<'a>(document: &'a StoreDocument, part_id: &str) -> Result<&'a Part> {
    document
        .parts
        .iter()
        .find(|part| part.id == part_id)
        .ok_or_else(|| Error::PartNotFound(part_id.to_string()))
}

fn derive_part_ids(document: &StoreDocument, design_index: usize) -> Vec<String> {
    let design = &document.designs[design_index];
    document
        .parts
        .iter()
        .filter(|part| {
            part.project_id == design.project_id && part.used_by_design_ids.contains(&design.id)
        })
        .map(|part| part.id.clone())
        .collect()
}

fn with_derived(document: &StoreDocument, design: &Design) -> Design {
    let mut out = design.clone();
    out.part_ids = document
        .parts
        .iter()
        .filter(|part| {
            part.project_id == design.project_id && part.used_by_design_ids.contains(&design.id)
        })
        .map(|part| part.id.clone())
        .collect();
    out
}

fn clean_design_name(value: &str) -> Result<String> {
    let name = nfc(value.trim());
    if name.is_empty() {
        return Err(Error::DesignNameEmpty);
    }
    Ok(name)
}

fn clean_part_name(value: &str) -> Result<String> {
    let name = nfc(value.trim());
    if name.is_empty() {
        return Err(Error::PartNameEmpty);
    }
    Ok(name)
}

fn clean_item_name(value: &str) -> Result<String> {
    let name = nfc(value.trim());
    if name.is_empty() {
        return Err(Error::ItemNameEmpty);
    }
    Ok(name)
}

fn normalized_name(name: &str) -> String {
    nfc(name.trim()).to_lowercase()
}

fn name_taken(
    document: &StoreDocument,
    project_id: &str,
    name: &str,
    except_id: Option<&str>,
) -> bool {
    let target = normalized_name(name);
    document.designs.iter().any(|design| {
        design.project_id == project_id
            && Some(design.id.as_str()) != except_id
            && normalized_name(&design.name) == target
    })
}

fn new_prefixed_id(prefix: &str) -> String {
    format!("{prefix}_{}", new_id())
}

fn is_prefixed_ulid(value: &str, prefix: &str) -> bool {
    let Some(rest) = value.strip_prefix(prefix) else {
        return false;
    };
    rest.len() == 26
        && rest.bytes().all(|byte| {
            matches!(
                byte,
                b'0'..=b'9' | b'A'..=b'H' | b'J' | b'K' | b'M' | b'N' | b'P'..=b'T' | b'V'..=b'Z'
            )
        })
}

fn validate_document(document: &StoreDocument) -> Result<()> {
    if document.schema_version != DESIGN_IDEATION_VERSION {
        return Err(Error::DesignIdeationInvalid(format!(
            "unsupported schemaVersion {}",
            document.schema_version
        )));
    }
    let mut all_ids = HashSet::new();
    let mut design_projects: HashMap<&str, &str> = HashMap::new();
    let mut design_variants: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut project_names: HashSet<(String, String)> = HashSet::new();

    for design in &document.designs {
        if !is_prefixed_ulid(&design.id, "dsn_") {
            return Err(Error::DesignIdeationInvalid(format!(
                "bad design id `{}`",
                design.id
            )));
        }
        if !all_ids.insert(design.id.as_str()) {
            return Err(Error::DesignIdeationInvalid(format!(
                "duplicate id `{}`",
                design.id
            )));
        }
        if design.project_id.trim().is_empty() {
            return Err(Error::DesignIdeationInvalid(format!(
                "design `{}` has an empty projectId",
                design.id
            )));
        }
        if design.name.trim().is_empty() {
            return Err(Error::DesignIdeationInvalid(format!(
                "design `{}` has an empty name",
                design.id
            )));
        }
        if !project_names.insert((
            design.project_id.clone(),
            normalized_name(&design.name),
        )) {
            return Err(Error::DesignIdeationInvalid(format!(
                "duplicate design name `{}` in project",
                design.name
            )));
        }
        if !(0..=5).contains(&design.view) {
            return Err(Error::DesignIdeationInvalid(format!(
                "design `{}` has view {} outside 0..=5",
                design.id, design.view
            )));
        }
        design_projects.insert(design.id.as_str(), design.project_id.as_str());
        let mut variants = HashSet::new();
        for capability in &design.capabilities {
            if !is_prefixed_ulid(&capability.id, "cap_") {
                return Err(Error::DesignIdeationInvalid(format!(
                    "bad capability id `{}`",
                    capability.id
                )));
            }
            if !all_ids.insert(capability.id.as_str()) {
                return Err(Error::DesignIdeationInvalid(format!(
                    "duplicate id `{}`",
                    capability.id
                )));
            }
        }
        for variant in &design.variants {
            if !is_prefixed_ulid(&variant.id, "var_") {
                return Err(Error::DesignIdeationInvalid(format!(
                    "bad variant id `{}`",
                    variant.id
                )));
            }
            if !all_ids.insert(variant.id.as_str()) {
                return Err(Error::DesignIdeationInvalid(format!(
                    "duplicate id `{}`",
                    variant.id
                )));
            }
            variants.insert(variant.id.as_str());
        }
        design_variants.insert(design.id.as_str(), variants);
    }

    let mut part_membership: HashMap<&str, (&str, HashSet<&str>)> = HashMap::new();
    for part in &document.parts {
        if !is_prefixed_ulid(&part.id, "prt_") {
            return Err(Error::DesignIdeationInvalid(format!(
                "bad part id `{}`",
                part.id
            )));
        }
        if !all_ids.insert(part.id.as_str()) {
            return Err(Error::DesignIdeationInvalid(format!(
                "duplicate id `{}`",
                part.id
            )));
        }
        if part.project_id.trim().is_empty() {
            return Err(Error::DesignIdeationInvalid(format!(
                "part `{}` has an empty projectId",
                part.id
            )));
        }
        if part.name.trim().is_empty() {
            return Err(Error::DesignIdeationInvalid(format!(
                "part `{}` has an empty name",
                part.id
            )));
        }
        let mut users = HashSet::new();
        for design_id in &part.used_by_design_ids {
            if !users.insert(design_id.as_str()) {
                return Err(Error::DesignIdeationInvalid(format!(
                    "part `{}` lists design `{design_id}` twice",
                    part.id
                )));
            }
            let Some(project_id) = design_projects.get(design_id.as_str()) else {
                return Err(Error::DesignIdeationInvalid(format!(
                    "part `{}` refers to unknown design `{design_id}`",
                    part.id
                )));
            };
            if *project_id != part.project_id {
                return Err(Error::DesignIdeationInvalid(format!(
                    "part `{}` and design `{design_id}` are in different projects",
                    part.id
                )));
            }
        }
        let mut sub_parts = HashSet::new();
        for sub_part_id in &part.sub_part_ids {
            if !sub_parts.insert(sub_part_id.as_str()) {
                return Err(Error::DesignIdeationInvalid(format!(
                    "part `{}` lists subpart `{sub_part_id}` twice",
                    part.id
                )));
            }
        }
        for item in &part.items {
            if !is_prefixed_ulid(&item.id, "itm_") {
                return Err(Error::DesignIdeationInvalid(format!(
                    "bad item id `{}`",
                    item.id
                )));
            }
            if !all_ids.insert(item.id.as_str()) {
                return Err(Error::DesignIdeationInvalid(format!(
                    "duplicate id `{}`",
                    item.id
                )));
            }
            if item.name.trim().is_empty() {
                return Err(Error::DesignIdeationInvalid(format!(
                    "item `{}` has an empty name",
                    item.id
                )));
            }
        }
        part_membership.insert(part.id.as_str(), (part.project_id.as_str(), users));
    }

    for design in &document.designs {
        let variants = design_variants
            .get(design.id.as_str())
            .expect("design variants inserted");
        for cell in &design.cells {
            if !variants.contains(cell.variant_id.as_str()) {
                return Err(Error::DesignIdeationInvalid(format!(
                    "design `{}` has a cell for unknown variant `{}`",
                    design.id, cell.variant_id
                )));
            }
            let Some((part_project, users)) = part_membership.get(cell.part_id.as_str()) else {
                return Err(Error::DesignIdeationInvalid(format!(
                    "design `{}` has a cell for unknown part `{}`",
                    design.id, cell.part_id
                )));
            };
            if *part_project != design.project_id || !users.contains(design.id.as_str()) {
                return Err(Error::DesignIdeationInvalid(format!(
                    "design `{}` has a cell for part `{}` it does not use",
                    design.id, cell.part_id
                )));
            }
        }
    }
    Ok(())
}

/// Stable kebab-case error code consumed by the UI error mapper.
pub fn design_ideation_error_code(error: &Error) -> &'static str {
    match error {
        Error::DesignIdeationIo(..) => "io",
        Error::DesignIdeationDecode(_) | Error::DesignIdeationInvalid(_) => {
            "design-ideation-invalid"
        }
        Error::DesignIdeationEncode(_) => "design-ideation-encode",
        Error::DesignNotFound(_) => "design-not-found",
        Error::DesignNameEmpty => "design-name-empty",
        Error::DesignNameDuplicate(_) => "design-name-duplicate",
        Error::PartNotFound(_) => "part-not-found",
        Error::PartNameEmpty => "part-name-empty",
        Error::PartSharedReadonly => "part-shared-readonly",
        Error::PartSharedDetachOnly => "part-shared-detach-only",
        Error::PartProjectMismatch => "part-project-mismatch",
        Error::ItemNotFound(_) => "item-not-found",
        Error::ItemNameEmpty => "item-name-empty",
        Error::ItemKindInvalid(_) => "item-kind-invalid",
        Error::DesignIdeationMigrationSource(_) => "migration-source-invalid",
        Error::DesignIdeationMigrationConflict(_) => "migration-conflict",
        Error::DesignIdeationBackup(..) => "backup-failed",
        _ => "design-ideation-error",
    }
}

fn now_iso() -> String {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = duration.as_secs();
    let millis = duration.subsec_millis();
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    let hour = rest / 3_600;
    let minute = (rest % 3_600) / 60;
    let second = rest % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    (year + i64::from(month <= 2), month, day)
}

/// Copy a design-ideation document when a project's folder moved. The
/// destination is never overwritten and the source stays untouched.
pub fn copy_for_move(data_dir: &Path, old_hash: &str, new_hash: &str) -> Result<()> {
    if old_hash == new_hash {
        return Ok(());
    }
    let dir = data_dir.join(DESIGN_IDEATION_DIR);
    let from = dir.join(format!("{old_hash}.json"));
    let to = dir.join(format!("{new_hash}.json"));
    if from.is_file() && !to.exists() {
        fs::create_dir_all(&dir)
            .map_err(|source| Error::DesignIdeationIo(dir.display().to_string(), source))?;
        copy_file_atomic(&from, &to)?;
    }
    Ok(())
}

fn copy_file_atomic(from: &Path, to: &Path) -> Result<()> {
    let parent = to.parent().ok_or_else(|| {
        Error::DesignIdeationIo(
            to.display().to_string(),
            std::io::Error::other("target has no parent"),
        )
    })?;
    let file = tempfile::NamedTempFile::new_in(parent)
        .map_err(|source| Error::DesignIdeationIo(parent.display().to_string(), source))?;
    if let Err(source) = fs::copy(from, file.path()) {
        return Err(Error::DesignIdeationIo(from.display().to_string(), source));
    }
    if to.exists() {
        let temp_path = file.into_temp_path();
        let _ = fs::remove_file(&temp_path);
        return Ok(());
    }
    let temp_path = file.into_temp_path();
    if let Err(source) = fs::rename(&temp_path, to) {
        let _ = fs::remove_file(&temp_path);
        return Err(Error::DesignIdeationIo(to.display().to_string(), source));
    }
    Ok(())
}



#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::outline::OutlineStore;

    fn temp() -> PathBuf {
        tempfile::tempdir().expect("temp").keep()
    }

    fn root_with_file() -> PathBuf {
        let root = temp();
        fs::write(root.join("note.md"), "hello\n").expect("note");
        root
    }

    fn store_in(data: &Path, root: &Path) -> DesignIdeationStore {
        DesignIdeationStore::new(data, root).expect("store")
    }

    fn new_design(store: &mut DesignIdeationStore, project_id: &str, name: &str) -> Design {
        store
            .create_design(
                project_id,
                NewDesignInput {
                    name: name.to_string(),
                    ..NewDesignInput::default()
                },
            )
            .expect("create design")
    }

    #[test]
    fn creates_designs_derives_part_ids_and_never_stores_them() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);

        let design = new_design(&mut store, "prj_1", "  طرح آزمون  ");
        assert_eq!(design.name, "طرح آزمون");
        assert!(design.id.starts_with("dsn_"));
        assert_eq!(design.id.len(), 4 + 26);
        assert_eq!(design.project_id, "prj_1");
        assert_eq!(design.status, Some(DesignStatus::Ideation));
        assert_eq!(design.origin_idea_id, None);
        assert!(design.part_ids.is_empty());
        assert!(design.created_at.ends_with('Z'));
        assert!(design.created_at.contains('T'));

        let part = store
            .create_part(
                &design.id,
                NewPartInput {
                    name: "بخش یک".to_string(),
                    role: Some("نقش".to_string()),
                },
            )
            .expect("part");
        assert!(part.id.starts_with("prt_"));
        assert_eq!(part.used_by_design_ids, vec![design.id.clone()]);
        assert_eq!(part.status, PartStatus::Empty);

        let loaded = store.get_design(&design.id).expect("load");
        assert_eq!(loaded.part_ids, vec![part.id.clone()]);
        let command_json = serde_json::to_value(&loaded).expect("command json");
        assert_eq!(command_json["partIds"][0], part.id);

        let raw = fs::read_to_string(store.path()).expect("file");
        let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(value["designs"][0]["name"], "طرح آزمون");
        assert!(value["designs"][0].get("partIds").is_none());
        assert_eq!(value["parts"][0]["usedByDesignIds"][0], design.id);
        assert!(store.path().starts_with(data.join(DESIGN_IDEATION_DIR)));

        let duplicate = store.create_design(
            "prj_1",
            NewDesignInput {
                name: "طرح آزمون".to_string(),
                ..NewDesignInput::default()
            },
        );
        assert!(matches!(duplicate, Err(Error::DesignNameDuplicate(_))));
        let empty = store.create_design(
            "prj_1",
            NewDesignInput {
                name: "   ".to_string(),
                ..NewDesignInput::default()
            },
        );
        assert!(matches!(empty, Err(Error::DesignNameEmpty)));
    }

    #[test]
    fn enforces_shared_parts_cells_items_and_unused_part_rules() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let first = new_design(&mut store, "prj_1", "طرح یک");
        let second = new_design(&mut store, "prj_1", "طرح دو");
        let part = store
            .create_part(
                &first.id,
                NewPartInput {
                    name: "بخش مشترک".to_string(),
                    role: Some("نقش".to_string()),
                },
            )
            .expect("part");

        let with_variant = store
            .update_design(
                &first.id,
                DesignPatch {
                    variants: Some(vec![Variant {
                        id: new_prefixed_id("var"),
                        name: "کوچک".to_string(),
                        description: String::new(),
                    }]),
                    ..DesignPatch::default()
                },
            )
            .expect("variant");
        let variant_id = with_variant.variants[0].id.clone();
        let celled = store
            .update_design(
                &first.id,
                DesignPatch {
                    cells: Some(vec![
                        VariantCell {
                            part_id: part.id.clone(),
                            variant_id: variant_id.clone(),
                            text: "شیشه".to_string(),
                        },
                        VariantCell {
                            part_id: "prt_01HZ0000000000000000000000".to_string(),
                            variant_id: variant_id.clone(),
                            text: "ناشناخته".to_string(),
                        },
                    ]),
                    ..DesignPatch::default()
                },
            )
            .expect("cells");
        assert_eq!(celled.cells.len(), 1);
        assert_eq!(celled.cells[0].text, "شیشه");

        let attached = store.attach_part(&second.id, &part.id).expect("attach");
        assert_eq!(attached.used_by_design_ids.len(), 2);
        assert!(matches!(
            store.update_part(
                &part.id,
                PartPatch {
                    name: Some("نام دیگر".to_string()),
                    role: None,
                }
            ),
            Err(Error::PartSharedReadonly)
        ));
        assert!(matches!(
            store.delete_part(&part.id),
            Err(Error::PartSharedDetachOnly)
        ));

        let detached = store.detach_part(&second.id, &part.id).expect("detach");
        assert_eq!(detached.used_by_design_ids, vec![first.id.clone()]);
        let refreshed = store.get_design(&first.id).expect("first");
        assert_eq!(refreshed.cells.len(), 1);

        // Adding the first item to an empty part moves it to working, and a
        // partial patch preserves hidden kind/done fields untouched.
        let added = store
            .add_item(
                &part.id,
                NewItemInput {
                    name: "مورد اول".to_string(),
                    description: "توضیح".to_string(),
                    kind: Some("decision".to_string()),
                    done: None,
                },
            )
            .expect("item");
        assert_eq!(added.status, PartStatus::Working);
        let item_id = added.items[0].id.clone();
        assert_eq!(added.items[0].kind, Some(ItemKind::Decision));
        let hidden = store
            .update_item(
                &part.id,
                &item_id,
                ItemPatch {
                    name: Some("نام تازه".to_string()),
                    ..ItemPatch::default()
                },
            )
            .expect("hidden");
        assert_eq!(hidden.items[0].kind, Some(ItemKind::Decision));
        assert_eq!(hidden.items[0].description, "توضیح");
        assert_eq!(hidden.items[0].done, None);
        assert!(matches!(
            store.add_item(
                &part.id,
                NewItemInput {
                    name: "بد".to_string(),
                    kind: Some("other".to_string()),
                    ..NewItemInput::default()
                }
            ),
            Err(Error::ItemKindInvalid(_))
        ));

        // Deleting a design removes only its id from parts and keeps the
        // part, even when no design uses it any more.
        store.delete_design(&first.id).expect("delete design");
        let remaining = store.list_parts("prj_1").expect("parts");
        assert_eq!(remaining.len(), 1);
        assert!(remaining[0].used_by_design_ids.is_empty());
        assert!(store.get_design(&first.id).is_err());

        store.delete_part(&part.id).expect("delete unused part");
        assert!(store.list_parts("prj_1").expect("parts").is_empty());
    }

    #[test]
    fn deletes_variant_and_part_cells_and_clamps_view() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let design = new_design(&mut store, "prj_1", "طرح");
        let part = store
            .create_part(
                &design.id,
                NewPartInput {
                    name: "بخش".to_string(),
                    role: None,
                },
            )
            .expect("part");
        let variant_a = new_prefixed_id("var");
        let variant_b = new_prefixed_id("var");
        let updated = store
            .update_design(
                &design.id,
                DesignPatch {
                    variants: Some(vec![
                        Variant {
                            id: variant_a.clone(),
                            name: "اول".to_string(),
                            description: String::new(),
                        },
                        Variant {
                            id: variant_b.clone(),
                            name: "دوم".to_string(),
                            description: String::new(),
                        },
                    ]),
                    cells: Some(vec![
                        VariantCell {
                            part_id: part.id.clone(),
                            variant_id: variant_a.clone(),
                            text: "الف".to_string(),
                        },
                        VariantCell {
                            part_id: part.id.clone(),
                            variant_id: variant_b.clone(),
                            text: "ب".to_string(),
                        },
                    ]),
                    view: Some(99),
                    ..DesignPatch::default()
                },
            )
            .expect("update");
        assert_eq!(updated.view, 5);
        assert_eq!(updated.cells.len(), 2);

        let reduced = store
            .update_design(
                &design.id,
                DesignPatch {
                    variants: Some(vec![Variant {
                        id: variant_b.clone(),
                        name: "دوم".to_string(),
                        description: String::new(),
                    }]),
                    ..DesignPatch::default()
                },
            )
            .expect("variant removed");
        assert_eq!(reduced.cells.len(), 1);
        assert_eq!(reduced.cells[0].variant_id, variant_b);

        store.delete_part(&part.id).expect("delete part");
        assert!(store.get_design(&design.id).expect("design").cells.is_empty());
    }

    #[test]
    fn migrates_outline_with_backup_mapping_and_is_idempotent() {
        let data = temp();
        let root = root_with_file();
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        let first_plan = outline_store
            .add_plan("طرح اول".to_string(), "خلاصهٔ اول".to_string())
            .expect("plan");
        let second_plan = outline_store
            .add_plan("طرح دوم".to_string(), "خلاصهٔ دوم".to_string())
            .expect("plan");
        outline_store
            .add_section(
                "بخش مشترک".to_string(),
                vec![first_plan.id.clone(), second_plan.id.clone()],
            )
            .expect("section");
        outline_store
            .add_section("بخش دوم".to_string(), vec![second_plan.id.clone()])
            .expect("section");
        let source_path = data
            .join(OUTLINES_DIR)
            .join(format!(
                "{}.json",
                workspace_id(&root).expect("hash")
            ));
        let source_before = fs::read(&source_path).expect("source");

        let mut store = store_in(&data, &root);
        let report = store.migrate_from_outline("prj_1").expect("migrate");
        assert!(report.migrated);
        assert_eq!(report.warnings.len(), 2);
        let backup_dir = PathBuf::from(report.backup_dir.clone().expect("backup dir"));
        assert!(backup_dir.starts_with(
            data.join(BACKUPS_DIR)
                .join(DESIGN_IDEATION_BACKUPS_DIR)
        ));
        assert_eq!(
            fs::read(backup_dir.join("outline.json")).expect("backup outline"),
            source_before
        );
        let mapping_text =
            fs::read_to_string(backup_dir.join("mapping.json")).expect("mapping");
        let mapping: MigrationMapping =
            serde_json::from_str(&mapping_text).expect("mapping json");
        assert_eq!(mapping, report.mapping);
        assert_eq!(mapping.plans.len(), 2);
        assert_eq!(mapping.sections.len(), 2);
        assert_eq!(fs::read(&source_path).expect("source"), source_before);

        let designs = store.list_designs("prj_1").expect("designs");
        assert_eq!(designs.len(), 2);
        assert_eq!(designs[0].name, "طرح اول");
        assert_eq!(designs[1].name, "طرح دوم");
        let first_design = store.get_design(&designs[0].id).expect("design");
        let second_design = store.get_design(&designs[1].id).expect("design");
        assert_eq!(first_design.description, "خلاصهٔ اول");
        assert_eq!(first_design.status, Some(DesignStatus::Ideation));
        assert_eq!(first_design.origin_idea_id, None);
        assert_eq!(
            mapping.plans.get(&first_plan.id),
            Some(&first_design.id)
        );
        assert_eq!(
            mapping.plans.get(&second_plan.id),
            Some(&second_design.id)
        );

        let parts = store.list_parts("prj_1").expect("parts");
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].name, "بخش مشترک");
        assert_eq!(
            parts[0].used_by_design_ids,
            vec![first_design.id.clone(), second_design.id.clone()]
        );
        assert_eq!(parts[1].name, "بخش دوم");
        assert_eq!(parts[1].used_by_design_ids, vec![second_design.id.clone()]);
        assert_eq!(first_design.part_ids, vec![parts[0].id.clone()]);
        assert_eq!(
            second_design.part_ids,
            vec![parts[0].id.clone(), parts[1].id.clone()]
        );

        // Running migration again is a no-op and writes no new backup.
        let again = store.migrate_from_outline("prj_1").expect("again");
        assert!(!again.migrated);
        assert_eq!(again.backup_dir, None);
        assert!(again.mapping.plans.is_empty());
        let backup_count = fs::read_dir(
            data.join(BACKUPS_DIR)
                .join(DESIGN_IDEATION_BACKUPS_DIR)
                .join(workspace_id(&root).expect("hash")),
        )
        .expect("backup root")
        .count();
        assert_eq!(backup_count, 1);
    }

    #[test]
    fn migration_conflicts_and_corrupt_sources_fail_without_writing() {
        let data = temp();
        let root = root_with_file();
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        outline_store
            .add_plan("تکراری".to_string(), String::new())
            .expect("plan");
        outline_store
            .add_plan("تکراری".to_string(), String::new())
            .expect("plan");
        let mut store = store_in(&data, &root);
        assert!(matches!(
            store.migrate_from_outline("prj_1"),
            Err(Error::DesignIdeationMigrationConflict(_))
        ));
        assert!(!store.path().exists());

        let corrupt_root = root_with_file();
        let hash = workspace_id(&corrupt_root).expect("hash");
        let outlines_dir = data.join(OUTLINES_DIR);
        fs::create_dir_all(&outlines_dir).expect("outlines");
        fs::write(outlines_dir.join(format!("{hash}.json")), b"{broken").expect("write");
        let mut corrupt_store = store_in(&data, &corrupt_root);
        assert!(matches!(
            corrupt_store.migrate_from_outline("prj_1"),
            Err(Error::DesignIdeationMigrationSource(_))
        ));
        assert!(!corrupt_store.path().exists());

        // A corrupt existing document is reported and never overwritten.
        let data2 = temp();
        let root2 = root_with_file();
        let mut store2 = store_in(&data2, &root2);
        fs::create_dir_all(store2.path().parent().expect("parent")).expect("dir");
        fs::write(store2.path(), b"not json").expect("corrupt store");
        assert!(store2.list_designs("prj_1").is_err());
        assert!(store2
            .create_design(
                "prj_1",
                NewDesignInput {
                    name: "طرح".to_string(),
                    ..NewDesignInput::default()
                }
            )
            .is_err());
        assert_eq!(fs::read(store2.path()).expect("kept"), b"not json");
    }

    #[test]
    fn copy_for_move_copies_only_when_destination_is_missing() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let design = new_design(&mut store, "prj_1", "طرح");
        let source_bytes = fs::read(store.path()).expect("source");
        let old_hash = store.hash.clone();

        copy_for_move(&data, &old_hash, "new_hash").expect("copy");
        let destination = data
            .join(DESIGN_IDEATION_DIR)
            .join("new_hash.json");
        assert_eq!(fs::read(&destination).expect("dest"), source_bytes);
        assert_eq!(fs::read(store.path()).expect("source kept"), source_bytes);

        fs::write(&destination, b"existing").expect("existing");
        copy_for_move(&data, &old_hash, "new_hash").expect("copy again");
        assert_eq!(fs::read(&destination).expect("dest"), b"existing");
        assert_eq!(store.get_design(&design.id).expect("design").name, "طرح");

        let missing = data
            .join(DESIGN_IDEATION_DIR)
            .join("never_hash.json");
        copy_for_move(&data, "never_hash", "other_hash").expect("missing source");
        assert!(!missing.exists());
    }
}
