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
pub const DESIGN_IDEATION_VERSION: u32 = 2;
/// Previous on-disk version migrated automatically on load.
pub const LEGACY_DESIGN_IDEATION_VERSION: u32 = 1;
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

/// Part/subpart status, separate from the items and tasks on it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PartStatus {
    #[default]
    Empty,
    Working,
    Done,
}

/// Verdict of a task after closing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Pass,
    More,
    Stop,
}

impl Verdict {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "pass" => Ok(Self::Pass),
            "more" => Ok(Self::More),
            "stop" => Ok(Self::Stop),
            other => Err(Error::VerdictInvalid(other.to_string())),
        }
    }
}

/// Role of a document link. Links are stored as text and never read as files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkRole {
    Reference,
    Work,
    Evidence,
    Archive,
}

impl LinkRole {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "reference" => Ok(Self::Reference),
            "work" => Ok(Self::Work),
            "evidence" => Ok(Self::Evidence),
            "archive" => Ok(Self::Archive),
            other => Err(Error::LinkRoleInvalid(other.to_string())),
        }
    }
}

/// One ordered task of a part or subpart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub current: bool,
    #[serde(default)]
    pub current_point: String,
    #[serde(default)]
    pub result: String,
    #[serde(default)]
    pub evidence: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<Verdict>,
    #[serde(default)]
    pub done: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// One decision (or open question) recorded on a part or subpart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Decision {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub answer: String,
    #[serde(default)]
    pub done: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// One problem recorded on a part or subpart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub answer: String,
    #[serde(default)]
    pub done: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// One document link. `target` is only stored as text; files are never read,
/// copied or modified.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocLink {
    pub id: String,
    pub role: LinkRole,
    pub name: String,
    #[serde(default)]
    pub target: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Optional one-level subpart with the same structure as a part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubPart {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub decisions: Vec<Decision>,
    #[serde(default)]
    pub problems: Vec<Problem>,
    #[serde(default)]
    pub links: Vec<DocLink>,
    pub status: PartStatus,
    pub created_at: String,
    pub updated_at: String,
}

impl SubPart {
    /// Status of this subpart alone. With no tasks the manual status wins;
    /// otherwise every task, decision and problem must be closed.
    pub fn effective_status(&self) -> PartStatus {
        effective_status(
            self.status,
            self.tasks.iter(),
            self.decisions.iter(),
            self.problems.iter(),
        )
    }
}

fn effective_status<'a>(
    manual: PartStatus,
    mut tasks: impl Iterator<Item = &'a Task>,
    decisions: impl Iterator<Item = &'a Decision>,
    problems: impl Iterator<Item = &'a Problem>,
) -> PartStatus {
    let mut any_task = false;
    let mut all_closed = true;
    for task in &mut tasks {
        any_task = true;
        all_closed &= task.done;
    }
    if !any_task {
        return manual;
    }
    for decision in decisions {
        all_closed &= decision.done;
    }
    for problem in problems {
        all_closed &= problem.done;
    }
    if all_closed {
        PartStatus::Done
    } else {
        PartStatus::Working
    }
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
    #[serde(default)]
    pub sub_parts: Vec<SubPart>,
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub decisions: Vec<Decision>,
    #[serde(default)]
    pub problems: Vec<Problem>,
    #[serde(default)]
    pub links: Vec<DocLink>,
    pub created_at: String,
    pub updated_at: String,
}

impl Part {
    /// Status of the part including all its subparts. With no tasks anywhere
    /// the manual status wins; otherwise every task, decision and problem in
    /// the part and its subparts must be closed.
    pub fn effective_status(&self) -> PartStatus {
        effective_status(
            self.status,
            self.tasks
                .iter()
                .chain(self.sub_parts.iter().flat_map(|sub| sub.tasks.iter())),
            self.decisions
                .iter()
                .chain(self.sub_parts.iter().flat_map(|sub| sub.decisions.iter())),
            self.problems
                .iter()
                .chain(self.sub_parts.iter().flat_map(|sub| sub.problems.iter())),
        )
    }

    pub fn has_tasks_in_scope(&self, sub_part_id: Option<&str>) -> bool {
        match sub_part_id {
            Some(id) => self
                .sub_parts
                .iter()
                .find(|sub| sub.id == id)
                .is_some_and(|sub| !sub.tasks.is_empty()),
            None => {
                !self.tasks.is_empty() || self.sub_parts.iter().any(|sub| !sub.tasks.is_empty())
            }
        }
    }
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

/// Input for creating a subpart under a part.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSubPartInput {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

/// Patch for a subpart's free name and description.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubPartPatch {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

/// Input for adding a task to a part or subpart.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewTaskInput {
    pub name: String,
}

/// Patch for editable task fields; closing uses its own input.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskPatch {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub current_point: Option<String>,
}

/// Input for closing a task with a verdict, result and evidence.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseTaskInput {
    pub verdict: String,
    #[serde(default)]
    pub result: String,
    #[serde(default)]
    pub evidence: String,
}

/// Input for adding a decision.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewDecisionInput {
    pub text: String,
    #[serde(default)]
    pub answer: String,
}

/// Patch for a decision.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionPatch {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub answer: Option<String>,
    #[serde(default)]
    pub done: Option<bool>,
}

/// Input for adding a problem.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProblemInput {
    pub text: String,
    #[serde(default)]
    pub answer: String,
}

/// Patch for a problem.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemPatch {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub answer: Option<String>,
    #[serde(default)]
    pub done: Option<bool>,
}

/// Input for adding a document link.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewLinkInput {
    pub role: String,
    pub name: String,
    #[serde(default)]
    pub target: String,
}

/// Patch for a document link.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkPatch {
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub target: Option<String>,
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
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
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
        let text = String::from_utf8(bytes.clone()).map_err(|error| {
            Error::DesignIdeationDecode(format!("document is not UTF-8: {error}"))
        })?;
        let mut document: StoreDocument = serde_json::from_str(&text)
            .map_err(|error| Error::DesignIdeationDecode(error.to_string()))?;
        if document.schema_version == LEGACY_DESIGN_IDEATION_VERSION {
            self.migrate_v1_document(&bytes, &mut document)?;
            self.save_document(&document)?;
        } else if document.schema_version != DESIGN_IDEATION_VERSION {
            return Err(Error::DesignIdeationInvalid(format!(
                "unsupported schemaVersion {}",
                document.schema_version
            )));
        }
        for design in &mut document.designs {
            design.part_ids.clear();
        }
        validate_document(&document)?;
        Ok(document)
    }

    /// Version 1 had no subparts, tasks, decisions, problems or links. Back
    /// up the original bytes before writing the upgraded document; a failed
    /// backup leaves the original file untouched.
    fn migrate_v1_document(&self, source_bytes: &[u8], document: &mut StoreDocument) -> Result<()> {
        let backup_dir = self
            .data_dir
            .join(BACKUPS_DIR)
            .join(DESIGN_IDEATION_BACKUPS_DIR)
            .join(&self.hash)
            .join(new_id());
        fs::create_dir_all(&backup_dir).map_err(|source| {
            Error::DesignIdeationBackup(backup_dir.display().to_string(), source)
        })?;
        let backup_path = backup_dir.join("design-ideation.json");
        if let Err(source) = fs::write(&backup_path, source_bytes) {
            let _ = fs::remove_dir_all(&backup_dir);
            return Err(Error::DesignIdeationBackup(
                backup_path.display().to_string(),
                source,
            ));
        }
        document.schema_version = DESIGN_IDEATION_VERSION;
        for part in &mut document.parts {
            // v1 reserved subPartIds without defining subparts; clear the
            // unused placeholders so the v2 invariant (ids match subParts) holds.
            part.sub_part_ids.clear();
            part.sub_parts.clear();
            part.tasks.clear();
            part.decisions.clear();
            part.problems.clear();
            part.links.clear();
        }
        Ok(())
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
                sub_parts: Vec::new(),
                tasks: Vec::new(),
                decisions: Vec::new(),
                problems: Vec::new(),
                links: Vec::new(),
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
        self.add_item_at(part_id, input, None)
    }

    pub fn add_item_at(
        &mut self,
        part_id: &str,
        input: NewItemInput,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let name = clean_item_name(&input.name)?;
        let kind = match input.kind.as_deref() {
            Some(raw) => Some(ItemKind::parse(raw)?),
            None => None,
        };
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            let item = Item {
                id: new_prefixed_id("itm"),
                name,
                description: input.description,
                kind,
                done: input.done,
            };
            if let Some(sub_id) = sub_part_id {
                let sub = find_sub_part_mut(part, sub_id)?;
                sub.items.push(item);
                if sub.status == PartStatus::Empty {
                    sub.status = PartStatus::Working;
                }
                sub.updated_at = timestamp.clone();
            } else {
                part.items.push(item);
                if part.status == PartStatus::Empty {
                    part.status = PartStatus::Working;
                }
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn update_item(&mut self, part_id: &str, item_id: &str, patch: ItemPatch) -> Result<Part> {
        self.update_item_at(part_id, item_id, patch, None)
    }

    pub fn update_item_at(
        &mut self,
        part_id: &str,
        item_id: &str,
        patch: ItemPatch,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let kind = match patch.kind.as_deref() {
            Some(raw) => Some(ItemKind::parse(raw)?),
            None => None,
        };
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let items = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.items,
                    None => &mut part.items,
                };
                let item = items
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
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn delete_item(&mut self, part_id: &str, item_id: &str) -> Result<()> {
        self.delete_item_at(part_id, item_id, None)
    }

    pub fn delete_item_at(
        &mut self,
        part_id: &str,
        item_id: &str,
        sub_part_id: Option<&str>,
    ) -> Result<()> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let items = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.items,
                    None => &mut part.items,
                };
                let before = items.len();
                items.retain(|item| item.id != item_id);
                if items.len() == before {
                    return Err(Error::ItemNotFound(item_id.to_string()));
                }
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(())
        })
    }

    pub fn add_sub_part(&mut self, part_id: &str, input: NewSubPartInput) -> Result<Part> {
        let name = clean_sub_part_name(&input.name)?;
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            let sub = SubPart {
                id: new_prefixed_id("sub"),
                name,
                description: input.description,
                items: Vec::new(),
                tasks: Vec::new(),
                decisions: Vec::new(),
                problems: Vec::new(),
                links: Vec::new(),
                status: PartStatus::Empty,
                created_at: timestamp.clone(),
                updated_at: timestamp.clone(),
            };
            part.sub_part_ids.push(sub.id.clone());
            part.sub_parts.push(sub);
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn update_sub_part(
        &mut self,
        part_id: &str,
        sub_part_id: &str,
        patch: SubPartPatch,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            let sub = find_sub_part_mut(part, sub_part_id)?;
            if let Some(raw_name) = patch.name {
                sub.name = clean_sub_part_name(&raw_name)?;
            }
            if let Some(description) = patch.description {
                sub.description = description;
            }
            sub.updated_at = timestamp.clone();
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn delete_sub_part(&mut self, part_id: &str, sub_part_id: &str) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let before = part.sub_parts.len();
            part.sub_parts.retain(|sub| sub.id != sub_part_id);
            if part.sub_parts.len() == before {
                return Err(Error::SubPartNotFound(sub_part_id.to_string()));
            }
            part.sub_part_ids.retain(|id| id != sub_part_id);
            part.updated_at = now_iso();
            Ok(part.clone())
        })
    }

    /// Set manual status. With tasks in scope the status is computed and a
    /// manual change is rejected.
    pub fn set_status(
        &mut self,
        part_id: &str,
        sub_part_id: Option<&str>,
        status: PartStatus,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            if part.has_tasks_in_scope(sub_part_id) {
                return Err(Error::StatusComputed);
            }
            let timestamp = now_iso();
            if let Some(sub_id) = sub_part_id {
                let sub = find_sub_part_mut(part, sub_id)?;
                sub.status = status;
                sub.updated_at = timestamp.clone();
            } else {
                part.status = status;
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn add_task(
        &mut self,
        part_id: &str,
        input: NewTaskInput,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let name = clean_task_name(&input.name)?;
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            let task = Task {
                id: new_prefixed_id("tsk"),
                name,
                current: false,
                current_point: String::new(),
                result: String::new(),
                evidence: String::new(),
                verdict: None,
                done: false,
                created_at: timestamp.clone(),
                updated_at: timestamp.clone(),
            };
            {
                let tasks = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.tasks,
                    None => &mut part.tasks,
                };
                tasks.push(task);
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn update_task(
        &mut self,
        part_id: &str,
        task_id: &str,
        patch: TaskPatch,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let tasks = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.tasks,
                    None => &mut part.tasks,
                };
                let task = tasks
                    .iter_mut()
                    .find(|task| task.id == task_id)
                    .ok_or_else(|| Error::TaskNotFound(task_id.to_string()))?;
                if let Some(raw_name) = patch.name {
                    task.name = clean_task_name(&raw_name)?;
                }
                if let Some(point) = patch.current_point {
                    task.current_point = point;
                }
                task.updated_at = timestamp.clone();
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn delete_task(
        &mut self,
        part_id: &str,
        task_id: &str,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let tasks = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.tasks,
                    None => &mut part.tasks,
                };
                let before = tasks.len();
                tasks.retain(|task| task.id != task_id);
                if tasks.len() == before {
                    return Err(Error::TaskNotFound(task_id.to_string()));
                }
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    /// Reorder the tasks of the target by supplying every task id once.
    pub fn reorder_tasks(
        &mut self,
        part_id: &str,
        ordered_ids: Vec<String>,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let tasks = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.tasks,
                    None => &mut part.tasks,
                };
                let mut seen = HashSet::new();
                if ordered_ids.len() != tasks.len()
                    || !ordered_ids.iter().all(|id| seen.insert(id.clone()))
                    || !tasks.iter().all(|task| seen.contains(&task.id))
                {
                    return Err(Error::ReorderInvalid(
                        "ordered ids must list every task exactly once".to_string(),
                    ));
                }
                let mut by_id: HashMap<String, Task> = tasks
                    .drain(..)
                    .map(|task| (task.id.clone(), task))
                    .collect();
                for id in &ordered_ids {
                    let mut task = by_id
                        .remove(id)
                        .ok_or_else(|| Error::ReorderInvalid("unknown task id".to_string()))?;
                    task.updated_at = timestamp.clone();
                    tasks.push(task);
                }
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    /// Make one task current across the whole part (including subparts),
    /// clearing every other current flag. A finished task cannot be current.
    pub fn set_current_task(
        &mut self,
        part_id: &str,
        task_id: &str,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let sub_index = match sub_part_id {
                Some(id) => Some(
                    part.sub_parts
                        .iter()
                        .position(|sub| sub.id == id)
                        .ok_or_else(|| Error::SubPartNotFound(id.to_string()))?,
                ),
                None => None,
            };
            let task_index = match sub_index {
                Some(index) => part.sub_parts[index]
                    .tasks
                    .iter()
                    .position(|task| task.id == task_id)
                    .ok_or_else(|| Error::TaskNotFound(task_id.to_string()))?,
                None => part
                    .tasks
                    .iter()
                    .position(|task| task.id == task_id)
                    .ok_or_else(|| Error::TaskNotFound(task_id.to_string()))?,
            };
            let done = match sub_index {
                Some(index) => part.sub_parts[index].tasks[task_index].done,
                None => part.tasks[task_index].done,
            };
            if done {
                return Err(Error::TaskDoneCurrent);
            }
            let timestamp = now_iso();
            for task in &mut part.tasks {
                task.current = false;
            }
            for sub in &mut part.sub_parts {
                for task in &mut sub.tasks {
                    task.current = false;
                }
            }
            match sub_index {
                Some(index) => {
                    let sub = &mut part.sub_parts[index];
                    let task = &mut sub.tasks[task_index];
                    task.current = true;
                    task.updated_at = timestamp.clone();
                    sub.updated_at = timestamp.clone();
                }
                None => {
                    let task = &mut part.tasks[task_index];
                    task.current = true;
                    task.updated_at = timestamp.clone();
                }
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    /// Close a task with a verdict. `pass` requires both result and evidence.
    pub fn close_task(
        &mut self,
        part_id: &str,
        task_id: &str,
        input: CloseTaskInput,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let verdict = Verdict::parse(&input.verdict)?;
        let result = input.result.trim().to_string();
        let evidence = input.evidence.trim().to_string();
        if verdict == Verdict::Pass && (result.is_empty() || evidence.is_empty()) {
            return Err(Error::PassRequiresResultEvidence);
        }
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let tasks = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.tasks,
                    None => &mut part.tasks,
                };
                let task = tasks
                    .iter_mut()
                    .find(|task| task.id == task_id)
                    .ok_or_else(|| Error::TaskNotFound(task_id.to_string()))?;
                task.result = result;
                task.evidence = evidence;
                task.verdict = Some(verdict);
                task.done = verdict == Verdict::Pass;
                if task.done {
                    task.current = false;
                }
                task.updated_at = timestamp.clone();
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    /// Reopen a closed task: clear its verdict and done flag, keeping the
    /// result, evidence, current point and current flag.
    pub fn reopen_task(
        &mut self,
        part_id: &str,
        task_id: &str,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let tasks = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.tasks,
                    None => &mut part.tasks,
                };
                let task = tasks
                    .iter_mut()
                    .find(|task| task.id == task_id)
                    .ok_or_else(|| Error::TaskNotFound(task_id.to_string()))?;
                task.done = false;
                task.verdict = None;
                task.updated_at = timestamp.clone();
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn add_decision(
        &mut self,
        part_id: &str,
        input: NewDecisionInput,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let text = clean_decision_text(&input.text)?;
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            let decision = Decision {
                id: new_prefixed_id("dec"),
                text,
                answer: input.answer,
                done: false,
                created_at: timestamp.clone(),
                updated_at: timestamp.clone(),
            };
            {
                let decisions = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.decisions,
                    None => &mut part.decisions,
                };
                decisions.push(decision);
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn update_decision(
        &mut self,
        part_id: &str,
        decision_id: &str,
        patch: DecisionPatch,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let clean_text = match patch.text.as_deref() {
            Some(raw) => Some(clean_decision_text(raw)?),
            None => None,
        };
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let decisions = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.decisions,
                    None => &mut part.decisions,
                };
                let decision = decisions
                    .iter_mut()
                    .find(|decision| decision.id == decision_id)
                    .ok_or_else(|| Error::DecisionNotFound(decision_id.to_string()))?;
                if let Some(text) = clean_text {
                    decision.text = text;
                }
                if let Some(answer) = patch.answer {
                    decision.answer = answer;
                }
                if let Some(done) = patch.done {
                    decision.done = done;
                }
                decision.updated_at = timestamp.clone();
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn delete_decision(
        &mut self,
        part_id: &str,
        decision_id: &str,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let decisions = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.decisions,
                    None => &mut part.decisions,
                };
                let before = decisions.len();
                decisions.retain(|decision| decision.id != decision_id);
                if decisions.len() == before {
                    return Err(Error::DecisionNotFound(decision_id.to_string()));
                }
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn add_problem(
        &mut self,
        part_id: &str,
        input: NewProblemInput,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let text = clean_problem_text(&input.text)?;
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            let problem = Problem {
                id: new_prefixed_id("prb"),
                text,
                answer: input.answer,
                done: false,
                created_at: timestamp.clone(),
                updated_at: timestamp.clone(),
            };
            {
                let problems = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.problems,
                    None => &mut part.problems,
                };
                problems.push(problem);
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn update_problem(
        &mut self,
        part_id: &str,
        problem_id: &str,
        patch: ProblemPatch,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let clean_text = match patch.text.as_deref() {
            Some(raw) => Some(clean_problem_text(raw)?),
            None => None,
        };
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let problems = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.problems,
                    None => &mut part.problems,
                };
                let problem = problems
                    .iter_mut()
                    .find(|problem| problem.id == problem_id)
                    .ok_or_else(|| Error::ProblemNotFound(problem_id.to_string()))?;
                if let Some(text) = clean_text {
                    problem.text = text;
                }
                if let Some(answer) = patch.answer {
                    problem.answer = answer;
                }
                if let Some(done) = patch.done {
                    problem.done = done;
                }
                problem.updated_at = timestamp.clone();
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn delete_problem(
        &mut self,
        part_id: &str,
        problem_id: &str,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let problems = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.problems,
                    None => &mut part.problems,
                };
                let before = problems.len();
                problems.retain(|problem| problem.id != problem_id);
                if problems.len() == before {
                    return Err(Error::ProblemNotFound(problem_id.to_string()));
                }
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    /// Store a document link as text only. Files at `target` are never read,
    /// copied or modified.
    pub fn add_link(
        &mut self,
        part_id: &str,
        input: NewLinkInput,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let role = LinkRole::parse(&input.role)?;
        let name = clean_link_name(&input.name)?;
        let target = input.target.trim().to_string();
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            let link = DocLink {
                id: new_prefixed_id("lnk"),
                role,
                name,
                target,
                created_at: timestamp.clone(),
                updated_at: timestamp.clone(),
            };
            {
                let links = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.links,
                    None => &mut part.links,
                };
                links.push(link);
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn update_link(
        &mut self,
        part_id: &str,
        link_id: &str,
        patch: LinkPatch,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        let role = match patch.role.as_deref() {
            Some(raw) => Some(LinkRole::parse(raw)?),
            None => None,
        };
        let clean_name = match patch.name.as_deref() {
            Some(raw) => Some(clean_link_name(raw)?),
            None => None,
        };
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let links = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.links,
                    None => &mut part.links,
                };
                let link = links
                    .iter_mut()
                    .find(|link| link.id == link_id)
                    .ok_or_else(|| Error::LinkNotFound(link_id.to_string()))?;
                if let Some(role) = role {
                    link.role = role;
                }
                if let Some(name) = clean_name {
                    link.name = name;
                }
                if let Some(target) = patch.target {
                    link.target = target.trim().to_string();
                }
                link.updated_at = timestamp.clone();
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    pub fn delete_link(
        &mut self,
        part_id: &str,
        link_id: &str,
        sub_part_id: Option<&str>,
    ) -> Result<Part> {
        self.mutate(|document| {
            let part = find_part_mut(document, part_id)?;
            let timestamp = now_iso();
            {
                let links = match sub_part_id {
                    Some(sub_id) => &mut find_sub_part_mut(part, sub_id)?.links,
                    None => &mut part.links,
                };
                let before = links.len();
                links.retain(|link| link.id != link_id);
                if links.len() == before {
                    return Err(Error::LinkNotFound(link_id.to_string()));
                }
            }
            if let Some(sub_id) = sub_part_id {
                find_sub_part_mut(part, sub_id)?.updated_at = timestamp.clone();
            }
            part.updated_at = timestamp;
            Ok(part.clone())
        })
    }

    /// Migrate legacy `OutlinePlan`/`OutlineSection` data once. When the
    /// design-ideation file already exists, only old conversion-only plans
    /// recorded in the workshop are recovered if they are not already a
    /// design or in a previous migration mapping; otherwise the source
    /// outline is backed up byte-for-byte with a mapping before the new
    /// document is written. The source outline stays untouched.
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
            // Validate an existing document, then recover only the legacy
            // conversion-only plans the workshop recorded and no migration
            // has already moved (or that the user later deleted).
            let document = self.load_document()?;
            return self.recover_legacy_conversions(project_id, document, &empty_report);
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
        for plan in &outline.plans {
            if plan.title.trim().is_empty() {
                return Err(Error::DesignIdeationMigrationConflict(format!(
                    "legacy plan `{}` has an empty title",
                    plan.id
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
        let mut used_names = HashSet::new();
        let reserved_names: HashSet<String> = outline
            .plans
            .iter()
            .map(|plan| normalized_name(&plan.title))
            .collect();
        for plan in &outline.plans {
            let design_id = new_prefixed_id("dsn");
            mapping.plans.insert(plan.id.clone(), design_id.clone());
            let original_name = nfc(plan.title.trim());
            let design_name =
                unique_legacy_design_name(&original_name, &mut used_names, &reserved_names);
            if design_name != original_name {
                warnings.push(format!(
                    "legacy plan `{}` title `{original_name}` was duplicated; renamed to `{design_name}`",
                    plan.id
                ));
            }
            warnings.push(format!(
                "originIdeaId unknown for legacy plan `{}` (design {design_id}); stored null",
                plan.id
            ));
            document.designs.push(Design {
                id: design_id,
                project_id: project_id.to_string(),
                name: design_name,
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
                sub_parts: Vec::new(),
                tasks: Vec::new(),
                decisions: Vec::new(),
                problems: Vec::new(),
                links: Vec::new(),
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

    /// Recover only legacy plans recorded in the workshop's `conversions`
    /// that are still absent from the current designs and from every prior
    /// migration mapping. A backup of the current design document, the
    /// legacy outline and the old-to-new mapping is written before saving.
    fn recover_legacy_conversions(
        &self,
        project_id: &str,
        mut document: StoreDocument,
        empty_report: &impl Fn(&str) -> MigrationReport,
    ) -> Result<MigrationReport> {
        let conversions = crate::workshop::recorded_conversions(&self.data_dir, &self.hash)?;
        if conversions.is_empty() {
            return Ok(empty_report(project_id));
        }

        let (mapped_plans, mapped_designs) = self.prior_migration_ids(project_id)?;
        let existing_ids: HashSet<&str> = document
            .designs
            .iter()
            .map(|design| design.id.as_str())
            .collect();
        let mut candidates = Vec::new();
        let mut seen = HashSet::new();
        for conversion_id in &conversions {
            if existing_ids.contains(conversion_id.as_str())
                || mapped_plans.contains(conversion_id)
                || mapped_designs.contains(conversion_id)
                || !seen.insert(conversion_id.clone())
            {
                continue;
            }
            candidates.push(conversion_id.clone());
        }
        if candidates.is_empty() {
            return Ok(empty_report(project_id));
        }

        let outline_path = self
            .data_dir
            .join(OUTLINES_DIR)
            .join(format!("{}.json", self.hash));
        let outline_source = match fs::read(&outline_path) {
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
        let outline: Outline = serde_json::from_slice(&outline_source)
            .map_err(|error| Error::DesignIdeationMigrationSource(error.to_string()))?;
        outline
            .validate()
            .map_err(|error| Error::DesignIdeationMigrationSource(error.to_string()))?;

        let mut used_names: HashSet<String> = document
            .designs
            .iter()
            .filter(|design| design.project_id == project_id)
            .map(|design| normalized_name(&design.name))
            .collect();
        let reserved_names: HashSet<String> = outline
            .plans
            .iter()
            .map(|plan| normalized_name(&plan.title))
            .collect();
        let timestamp = now_iso();
        let mut mapping = MigrationMapping {
            project_id: project_id.to_string(),
            plans: BTreeMap::new(),
            sections: BTreeMap::new(),
        };
        let mut warnings = Vec::new();
        let mut recovered = Vec::new();
        for conversion_id in &candidates {
            let Some(plan) = outline.plans.iter().find(|plan| plan.id == *conversion_id) else {
                // No legacy plan with that id exists any more (or the id is a
                // new design id); there is nothing to recover.
                continue;
            };
            let original_name = nfc(plan.title.trim());
            if original_name.is_empty() {
                return Err(Error::DesignIdeationMigrationConflict(format!(
                    "legacy plan `{}` has an empty title",
                    plan.id
                )));
            }
            let design_id = new_prefixed_id("dsn");
            mapping.plans.insert(plan.id.clone(), design_id.clone());
            let design_name =
                unique_legacy_design_name(&original_name, &mut used_names, &reserved_names);
            if design_name != original_name {
                warnings.push(format!(
                    "legacy plan `{}` title `{original_name}` was duplicated; renamed to `{design_name}`",
                    plan.id
                ));
            }
            warnings.push(format!(
                "originIdeaId unknown for legacy conversion `{}` (design {design_id}); stored null",
                plan.id
            ));
            recovered.push(Design {
                id: design_id,
                project_id: project_id.to_string(),
                name: design_name,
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
        if recovered.is_empty() {
            return Ok(empty_report(project_id));
        }

        let existing_document_bytes = fs::read(&self.path)
            .map_err(|source| Error::DesignIdeationIo(self.path.display().to_string(), source))?;
        let backup_dir = self
            .data_dir
            .join(BACKUPS_DIR)
            .join(DESIGN_IDEATION_BACKUPS_DIR)
            .join(&self.hash)
            .join(new_id());
        write_recovery_backup(
            &backup_dir,
            &existing_document_bytes,
            &outline_source,
            &mapping,
        )?;
        document.designs.extend(recovered);
        if let Err(error) = self.save_document(&document) {
            // Do not leave a mapping that would skip this recovery on retry.
            let _ = fs::remove_dir_all(&backup_dir);
            return Err(error);
        }
        Ok(MigrationReport {
            migrated: true,
            backup_dir: Some(backup_dir.to_string_lossy().into_owned()),
            mapping,
            warnings,
        })
    }

    /// Old plan ids and mapped design ids from every previous migration
    /// mapping of this workspace. Missing backup folders mean none.
    fn prior_migration_ids(&self, project_id: &str) -> Result<(HashSet<String>, HashSet<String>)> {
        let root = self
            .data_dir
            .join(BACKUPS_DIR)
            .join(DESIGN_IDEATION_BACKUPS_DIR)
            .join(&self.hash);
        let entries = match fs::read_dir(&root) {
            Ok(entries) => entries,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok((HashSet::new(), HashSet::new()));
            }
            Err(source) => {
                return Err(Error::DesignIdeationIo(root.display().to_string(), source));
            }
        };
        let mut plans = HashSet::new();
        let mut designs = HashSet::new();
        for entry in entries {
            let entry = entry
                .map_err(|source| Error::DesignIdeationIo(root.display().to_string(), source))?;
            let mapping_path = entry.path().join("mapping.json");
            if !mapping_path.is_file() {
                continue;
            }
            let text = fs::read_to_string(&mapping_path).map_err(|source| {
                Error::DesignIdeationIo(mapping_path.display().to_string(), source)
            })?;
            let mapping: MigrationMapping = serde_json::from_str(&text).map_err(|error| {
                Error::DesignIdeationDecode(format!("{}: {error}", mapping_path.display()))
            })?;
            if mapping.project_id != project_id {
                continue;
            }
            for (old_id, design_id) in mapping.plans {
                plans.insert(old_id);
                designs.insert(design_id);
            }
        }
        Ok((plans, designs))
    }
}

fn write_recovery_backup(
    dir: &Path,
    design_document: &[u8],
    outline_source: &[u8],
    mapping: &MigrationMapping,
) -> Result<()> {
    fs::create_dir_all(dir)
        .map_err(|source| Error::DesignIdeationBackup(dir.display().to_string(), source))?;
    for (name, bytes) in [
        ("design-ideation.json", design_document),
        ("outline.json", outline_source),
    ] {
        let path = dir.join(name);
        if let Err(source) = fs::write(&path, bytes) {
            let _ = fs::remove_dir_all(dir);
            return Err(Error::DesignIdeationBackup(
                path.display().to_string(),
                source,
            ));
        }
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

fn find_part_mut<'a>(document: &'a mut StoreDocument, part_id: &str) -> Result<&'a mut Part> {
    document
        .parts
        .iter_mut()
        .find(|part| part.id == part_id)
        .ok_or_else(|| Error::PartNotFound(part_id.to_string()))
}

fn find_sub_part_mut<'a>(part: &'a mut Part, sub_part_id: &str) -> Result<&'a mut SubPart> {
    part.sub_parts
        .iter_mut()
        .find(|sub| sub.id == sub_part_id)
        .ok_or_else(|| Error::SubPartNotFound(sub_part_id.to_string()))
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

fn clean_sub_part_name(value: &str) -> Result<String> {
    let name = nfc(value.trim());
    if name.is_empty() {
        return Err(Error::SubPartNameEmpty);
    }
    Ok(name)
}

fn clean_task_name(value: &str) -> Result<String> {
    let name = nfc(value.trim());
    if name.is_empty() {
        return Err(Error::TaskNameEmpty);
    }
    Ok(name)
}

fn clean_decision_text(value: &str) -> Result<String> {
    let text = nfc(value.trim());
    if text.is_empty() {
        return Err(Error::DecisionTextEmpty);
    }
    Ok(text)
}

fn clean_problem_text(value: &str) -> Result<String> {
    let text = nfc(value.trim());
    if text.is_empty() {
        return Err(Error::ProblemTextEmpty);
    }
    Ok(text)
}

fn clean_link_name(value: &str) -> Result<String> {
    let name = nfc(value.trim());
    if name.is_empty() {
        return Err(Error::LinkNameEmpty);
    }
    Ok(name)
}

fn normalized_name(name: &str) -> String {
    nfc(name.trim()).to_lowercase()
}

fn persian_number(value: u32) -> String {
    const DIGITS: [char; 10] = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];
    value
        .to_string()
        .chars()
        .map(|digit| DIGITS[digit.to_digit(10).expect("ascii digit") as usize])
        .collect()
}

/// Legacy outlines allowed duplicate plan titles while design names are
/// unique per project. Keep every plan and give later duplicates a numbered
/// suffix, skipping titles already present in the source outline.
fn unique_legacy_design_name(
    base: &str,
    used_names: &mut HashSet<String>,
    reserved_names: &HashSet<String>,
) -> String {
    let mut candidate = base.to_string();
    let mut suffix = 2u32;
    while used_names.contains(&normalized_name(&candidate))
        || (candidate != base && reserved_names.contains(&normalized_name(&candidate)))
    {
        candidate = format!("{base} {}", persian_number(suffix));
        suffix += 1;
    }
    used_names.insert(normalized_name(&candidate));
    candidate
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

fn check_id<'a>(
    all_ids: &mut HashSet<&'a str>,
    id: &'a str,
    prefix: &str,
    kind: &str,
) -> Result<()> {
    if !is_prefixed_ulid(id, prefix) {
        return Err(Error::DesignIdeationInvalid(format!(
            "bad {kind} id `{id}`"
        )));
    }
    if !all_ids.insert(id) {
        return Err(Error::DesignIdeationInvalid(format!("duplicate id `{id}`")));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_entries<'a>(
    all_ids: &mut HashSet<&'a str>,
    items: &'a [Item],
    tasks: &'a [Task],
    decisions: &'a [Decision],
    problems: &'a [Problem],
    links: &'a [DocLink],
    current_count: &mut usize,
    context: &str,
) -> Result<()> {
    for item in items {
        check_id(all_ids, &item.id, "itm_", "item")?;
        if item.name.trim().is_empty() {
            return Err(Error::DesignIdeationInvalid(format!(
                "item `{}` in {context} has an empty name",
                item.id
            )));
        }
    }
    for task in tasks {
        check_id(all_ids, &task.id, "tsk_", "task")?;
        if task.name.trim().is_empty() {
            return Err(Error::DesignIdeationInvalid(format!(
                "task `{}` in {context} has an empty name",
                task.id
            )));
        }
        if task.current {
            if task.done {
                return Err(Error::DesignIdeationInvalid(format!(
                    "task `{}` is both done and current",
                    task.id
                )));
            }
            *current_count += 1;
            if *current_count > 1 {
                return Err(Error::DesignIdeationInvalid(format!(
                    "more than one current task in {context} and its subparts"
                )));
            }
        }
        match task.verdict {
            Some(Verdict::Pass) => {
                if !task.done || task.result.trim().is_empty() || task.evidence.trim().is_empty() {
                    return Err(Error::DesignIdeationInvalid(format!(
                        "task `{}` has an invalid pass verdict",
                        task.id
                    )));
                }
            }
            Some(Verdict::More) | Some(Verdict::Stop) => {
                if task.done {
                    return Err(Error::DesignIdeationInvalid(format!(
                        "task `{}` is done without a pass verdict",
                        task.id
                    )));
                }
            }
            None => {
                if task.done {
                    return Err(Error::DesignIdeationInvalid(format!(
                        "task `{}` is done without a verdict",
                        task.id
                    )));
                }
            }
        }
    }
    for decision in decisions {
        check_id(all_ids, &decision.id, "dec_", "decision")?;
        if decision.text.trim().is_empty() {
            return Err(Error::DesignIdeationInvalid(format!(
                "decision `{}` in {context} has empty text",
                decision.id
            )));
        }
    }
    for problem in problems {
        check_id(all_ids, &problem.id, "prb_", "problem")?;
        if problem.text.trim().is_empty() {
            return Err(Error::DesignIdeationInvalid(format!(
                "problem `{}` in {context} has empty text",
                problem.id
            )));
        }
    }
    for link in links {
        check_id(all_ids, &link.id, "lnk_", "link")?;
        if link.name.trim().is_empty() {
            return Err(Error::DesignIdeationInvalid(format!(
                "link `{}` in {context} has an empty name",
                link.id
            )));
        }
    }
    Ok(())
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
        if !project_names.insert((design.project_id.clone(), normalized_name(&design.name))) {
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
        check_id(&mut all_ids, &part.id, "prt_", "part")?;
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
        if part.sub_part_ids.len() != part.sub_parts.len()
            || part
                .sub_part_ids
                .iter()
                .zip(part.sub_parts.iter())
                .any(|(id, sub)| id != &sub.id)
        {
            return Err(Error::DesignIdeationInvalid(format!(
                "part `{}` subPartIds must match its subParts in order",
                part.id
            )));
        }
        let mut current_count = 0usize;
        validate_entries(
            &mut all_ids,
            &part.items,
            &part.tasks,
            &part.decisions,
            &part.problems,
            &part.links,
            &mut current_count,
            &format!("part `{}`", part.id),
        )?;
        for sub in &part.sub_parts {
            check_id(&mut all_ids, &sub.id, "sub_", "subpart")?;
            if sub.name.trim().is_empty() {
                return Err(Error::DesignIdeationInvalid(format!(
                    "subpart `{}` has an empty name",
                    sub.id
                )));
            }
            validate_entries(
                &mut all_ids,
                &sub.items,
                &sub.tasks,
                &sub.decisions,
                &sub.problems,
                &sub.links,
                &mut current_count,
                &format!("subpart `{}`", sub.id),
            )?;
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
        Error::SubPartNotFound(_) => "subpart-not-found",
        Error::SubPartNameEmpty => "subpart-name-empty",
        Error::TaskNotFound(_) => "task-not-found",
        Error::TaskNameEmpty => "task-name-empty",
        Error::VerdictInvalid(_) => "verdict-invalid",
        Error::PassRequiresResultEvidence => "pass-requires-result-evidence",
        Error::TaskDoneCurrent => "task-done-current",
        Error::DecisionNotFound(_) => "decision-not-found",
        Error::DecisionTextEmpty => "decision-text-empty",
        Error::ProblemNotFound(_) => "problem-not-found",
        Error::ProblemTextEmpty => "problem-text-empty",
        Error::LinkNotFound(_) => "link-not-found",
        Error::LinkNameEmpty => "link-name-empty",
        Error::LinkRoleInvalid(_) => "link-role-invalid",
        Error::StatusComputed => "status-computed",
        Error::ReorderInvalid(_) => "reorder-invalid",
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
    use crate::workshop::WorkshopStore;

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
        assert_eq!(value["schemaVersion"], 2);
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
        assert!(store
            .get_design(&design.id)
            .expect("design")
            .cells
            .is_empty());
    }

    #[test]
    fn recovers_conversion_only_legacy_plans_with_backup_and_is_idempotent() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let existing = new_design(&mut store, "prj_1", "طرح موجود");
        let document_before = fs::read(store.path()).expect("document before");

        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        let converted_plan = outline_store
            .add_plan("تبدیل جامانده".to_string(), "خلاصهٔ تبدیل".to_string())
            .expect("converted legacy plan");
        let _other_plan = outline_store
            .add_plan("طرح بی‌تبدیل".to_string(), "خلاصهٔ دیگر".to_string())
            .expect("unconverted legacy plan");
        let outline_before = fs::read(outline_store.path()).expect("outline before");

        let mut workshop = WorkshopStore::new(&data, &root).expect("workshop");
        workshop
            .record_conversion(converted_plan.id.clone())
            .expect("record conversion");
        // A conversion id that already exists as a design must be skipped.
        workshop
            .record_conversion(existing.id.clone())
            .expect("record existing design conversion");

        let report = store.migrate_from_outline("prj_1").expect("recover");
        assert!(report.migrated);
        let backup_dir = PathBuf::from(report.backup_dir.clone().expect("backup dir"));
        assert_eq!(
            fs::read(backup_dir.join("design-ideation.json")).expect("document backup"),
            document_before
        );
        assert_eq!(
            fs::read(backup_dir.join("outline.json")).expect("outline backup"),
            outline_before
        );
        let mapping_text = fs::read_to_string(backup_dir.join("mapping.json")).expect("mapping");
        let mapping: MigrationMapping = serde_json::from_str(&mapping_text).expect("mapping json");
        assert_eq!(mapping, report.mapping);
        assert_eq!(mapping.plans.len(), 1);
        let recovered_id = mapping
            .plans
            .get(&converted_plan.id)
            .expect("converted plan mapped")
            .clone();

        let summaries = store.list_designs("prj_1").expect("designs");
        assert_eq!(summaries.len(), 2);
        assert_eq!(
            summaries
                .iter()
                .map(|summary| summary.name.as_str())
                .collect::<Vec<_>>(),
            vec!["طرح موجود", "تبدیل جامانده"]
        );
        let recovered = store.get_design(&recovered_id).expect("recovered design");
        assert_eq!(recovered.description, "خلاصهٔ تبدیل");
        assert_eq!(recovered.status, Some(DesignStatus::Ideation));
        assert_eq!(recovered.origin_idea_id, None);
        assert!(report
            .warnings
            .iter()
            .any(|warning| warning.contains("originIdeaId")));

        // Running again is a no-op: no duplicate, no new backup.
        let again = store.migrate_from_outline("prj_1").expect("again");
        assert!(!again.migrated);
        assert_eq!(again.backup_dir, None);
        assert!(again.mapping.plans.is_empty());
        assert_eq!(store.list_designs("prj_1").expect("designs").len(), 2);
        let backup_root = data
            .join(BACKUPS_DIR)
            .join(DESIGN_IDEATION_BACKUPS_DIR)
            .join(workspace_id(&root).expect("hash"));
        assert_eq!(fs::read_dir(&backup_root).expect("backups").count(), 1);

        // If the user deletes the recovered plan, a later run never
        // resurrects it because its legacy id is in the mapping.
        store
            .delete_design(&recovered_id)
            .expect("delete recovered");
        let after_delete = store.migrate_from_outline("prj_1").expect("after delete");
        assert!(!after_delete.migrated);
        let remaining = store.list_designs("prj_1").expect("designs");
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, existing.id);
        assert_eq!(fs::read_dir(&backup_root).expect("backups").count(), 1);
    }

    #[test]
    fn recovered_conversion_is_not_resurrected_after_the_user_deletes_it() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        let legacy_plan = outline_store
            .add_plan("تبدیل جامانده".to_string(), "خلاصه".to_string())
            .expect("legacy converted plan");
        let mut workshop = WorkshopStore::new(&data, &root).expect("workshop");
        workshop
            .record_conversion(legacy_plan.id.clone())
            .expect("record conversion");

        let report = store.migrate_from_outline("prj_1").expect("recover");
        assert!(report.migrated);
        let backup_dir = PathBuf::from(report.backup_dir.clone().expect("backup dir"));
        let recovered_id = report
            .mapping
            .plans
            .get(&legacy_plan.id)
            .expect("legacy plan mapped")
            .clone();
        assert!(backup_dir.join("mapping.json").is_file());
        assert!(store.get_design(&recovered_id).is_ok());

        // The user deletes the recovered plan, then migration runs again on a
        // freshly opened store (as after an app restart).
        store.delete_design(&recovered_id).expect("delete design");
        let mut reopened = store_in(&data, &root);
        let again = reopened
            .migrate_from_outline("prj_1")
            .expect("migrate after delete");
        assert!(!again.migrated);
        assert_eq!(again.backup_dir, None);
        assert!(again.mapping.plans.is_empty());
        assert!(reopened.list_designs("prj_1").expect("designs").is_empty());
        let backup_root = data
            .join(BACKUPS_DIR)
            .join(DESIGN_IDEATION_BACKUPS_DIR)
            .join(workspace_id(&root).expect("hash"));
        assert_eq!(fs::read_dir(&backup_root).expect("backups").count(), 1);
    }

    #[test]
    fn recovery_renames_name_conflicts_and_never_resurrects_migrated_plans() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        new_design(&mut store, "prj_1", "طرح");
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        let conflict = outline_store
            .add_plan("طرح".to_string(), "خلاصهٔ تبدیل".to_string())
            .expect("legacy conversion plan");
        let mut workshop = WorkshopStore::new(&data, &root).expect("workshop");
        workshop
            .record_conversion(conflict.id.clone())
            .expect("record conversion");

        let report = store.migrate_from_outline("prj_1").expect("recover");
        assert!(report.migrated);
        let names: Vec<String> = store
            .list_designs("prj_1")
            .expect("designs")
            .into_iter()
            .map(|summary| summary.name)
            .collect();
        assert_eq!(names, vec!["طرح".to_string(), "طرح ۲".to_string()]);
        assert!(report
            .warnings
            .iter()
            .any(|warning| warning.contains("was duplicated; renamed")));

        // A plan migrated while no design document existed is recorded in
        // its mapping; deleting the resulting design must not resurrect it.
        let data2 = temp();
        let root2 = root_with_file();
        let mut outline2 = OutlineStore::new(&data2, &root2).expect("outline");
        let migrated_plan = outline2
            .add_plan("طرح قدیمی".to_string(), "خلاصه".to_string())
            .expect("plan");
        let mut workshop2 = WorkshopStore::new(&data2, &root2).expect("workshop");
        workshop2
            .record_conversion(migrated_plan.id.clone())
            .expect("record");
        let mut store2 = store_in(&data2, &root2);
        let first = store2.migrate_from_outline("prj_1").expect("migrate");
        assert!(first.migrated);
        let design_id = first
            .mapping
            .plans
            .get(&migrated_plan.id)
            .expect("mapped")
            .clone();
        store2.delete_design(&design_id).expect("delete");
        let again = store2.migrate_from_outline("prj_1").expect("migrate again");
        assert!(!again.migrated);
        assert!(store2.list_designs("prj_1").expect("designs").is_empty());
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
            .join(format!("{}.json", workspace_id(&root).expect("hash")));
        let source_before = fs::read(&source_path).expect("source");

        let mut store = store_in(&data, &root);
        let report = store.migrate_from_outline("prj_1").expect("migrate");
        assert!(report.migrated);
        assert_eq!(report.warnings.len(), 2);
        let backup_dir = PathBuf::from(report.backup_dir.clone().expect("backup dir"));
        assert!(backup_dir.starts_with(data.join(BACKUPS_DIR).join(DESIGN_IDEATION_BACKUPS_DIR)));
        assert_eq!(
            fs::read(backup_dir.join("outline.json")).expect("backup outline"),
            source_before
        );
        let mapping_text = fs::read_to_string(backup_dir.join("mapping.json")).expect("mapping");
        let mapping: MigrationMapping = serde_json::from_str(&mapping_text).expect("mapping json");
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
        assert_eq!(mapping.plans.get(&first_plan.id), Some(&first_design.id));
        assert_eq!(mapping.plans.get(&second_plan.id), Some(&second_design.id));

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
    fn migrates_three_untitled_plans_without_losing_any_design() {
        let data = temp();
        let root = root_with_file();
        let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
        let first_plan = outline_store
            .add_plan("طرح بی‌نام".to_string(), "خلاصهٔ اول".to_string())
            .expect("first plan");
        let second_plan = outline_store
            .add_plan("طرح بی‌نام".to_string(), "خلاصهٔ دوم".to_string())
            .expect("second plan");
        let third_plan = outline_store
            .add_plan("طرح بی‌نام".to_string(), "خلاصهٔ سوم".to_string())
            .expect("third plan");
        outline_store
            .add_section(
                "بخش مشترک".to_string(),
                vec![
                    first_plan.id.clone(),
                    second_plan.id.clone(),
                    third_plan.id.clone(),
                ],
            )
            .expect("shared section");
        let source_path = data
            .join(OUTLINES_DIR)
            .join(format!("{}.json", workspace_id(&root).expect("hash")));
        let source_before = fs::read(&source_path).expect("source before");

        let mut store = store_in(&data, &root);
        let report = store.migrate_from_outline("prj_1").expect("migrate");
        assert!(report.migrated);

        // The legacy outline stays byte-for-byte intact and is backed up.
        assert_eq!(fs::read(&source_path).expect("source after"), source_before);
        let backup_dir = PathBuf::from(report.backup_dir.clone().expect("backup dir"));
        assert_eq!(
            fs::read(backup_dir.join("outline.json")).expect("backup outline"),
            source_before
        );

        let designs = store.list_designs("prj_1").expect("designs");
        assert_eq!(designs.len(), 3);
        assert_eq!(
            designs
                .iter()
                .map(|design| design.name.as_str())
                .collect::<Vec<_>>(),
            vec!["طرح بی‌نام", "طرح بی‌نام ۲", "طرح بی‌نام ۳"]
        );
        assert_eq!(
            report.mapping.plans.get(&first_plan.id),
            Some(&designs[0].id)
        );
        assert_eq!(
            report.mapping.plans.get(&second_plan.id),
            Some(&designs[1].id)
        );
        assert_eq!(
            report.mapping.plans.get(&third_plan.id),
            Some(&designs[2].id)
        );
        let descriptions: Vec<_> = designs
            .iter()
            .map(|summary| store.get_design(&summary.id).expect("design").description)
            .collect();
        assert_eq!(descriptions, vec!["خلاصهٔ اول", "خلاصهٔ دوم", "خلاصهٔ سوم"]);
        let parts = store.list_parts("prj_1").expect("parts");
        assert_eq!(parts.len(), 1);
        assert_eq!(
            parts[0].used_by_design_ids,
            vec![
                designs[0].id.clone(),
                designs[1].id.clone(),
                designs[2].id.clone()
            ]
        );
    }

    #[test]
    fn migrates_untitled_plans_around_an_existing_numbered_title_without_duplicates() {
        for titles in [
            ["طرح بی‌نام", "طرح بی‌نام", "طرح بی‌نام ۲"],
            ["طرح بی‌نام ۲", "طرح بی‌نام", "طرح بی‌نام"],
        ] {
            let data = temp();
            let root = root_with_file();
            let mut outline_store = OutlineStore::new(&data, &root).expect("outline");
            let descriptions = ["خلاصهٔ اول", "خلاصهٔ دوم", "خلاصهٔ سوم"];
            for (index, title) in titles.iter().enumerate() {
                outline_store
                    .add_plan((*title).to_string(), descriptions[index].to_string())
                    .expect("plan");
            }
            let mut store = store_in(&data, &root);
            let report = store.migrate_from_outline("prj_1").expect("migrate");
            assert!(report.migrated);

            let designs = store.list_designs("prj_1").expect("designs");
            assert_eq!(designs.len(), 3);
            let names: HashSet<String> = designs
                .iter()
                .map(|design| normalized_name(&design.name))
                .collect();
            assert_eq!(names.len(), 3);
            assert_eq!(
                names,
                ["طرح بی‌نام", "طرح بی‌نام ۲", "طرح بی‌نام ۳"]
                    .into_iter()
                    .map(normalized_name)
                    .collect()
            );
            let saved_descriptions: Vec<_> = designs
                .iter()
                .map(|summary| store.get_design(&summary.id).expect("design").description)
                .collect();
            assert_eq!(saved_descriptions, descriptions);
        }
    }

    #[test]
    fn migration_conflicts_and_corrupt_sources_fail_without_writing() {
        let data = temp();
        let root = root_with_file();
        let hash = workspace_id(&root).expect("hash");
        let outlines_dir = data.join(OUTLINES_DIR);
        fs::create_dir_all(&outlines_dir).expect("outlines");
        fs::write(
            outlines_dir.join(format!("{hash}.json")),
            serde_json::json!({
                "version": 1,
                "project_summary": "",
                "plans": [{"id": "plan-1", "title": "   ", "summary": ""}],
                "sections": []
            })
            .to_string(),
        )
        .expect("empty title outline");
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
        let destination = data.join(DESIGN_IDEATION_DIR).join("new_hash.json");
        assert_eq!(fs::read(&destination).expect("dest"), source_bytes);
        assert_eq!(fs::read(store.path()).expect("source kept"), source_bytes);

        fs::write(&destination, b"existing").expect("existing");
        copy_for_move(&data, &old_hash, "new_hash").expect("copy again");
        assert_eq!(fs::read(&destination).expect("dest"), b"existing");
        assert_eq!(store.get_design(&design.id).expect("design").name, "طرح");

        let missing = data.join(DESIGN_IDEATION_DIR).join("never_hash.json");
        copy_for_move(&data, "never_hash", "other_hash").expect("missing source");
        assert!(!missing.exists());
    }
    #[test]
    fn migrates_v1_document_with_byte_backup_and_preserves_existing_data() {
        let data = temp();
        let root = root_with_file();
        let store = store_in(&data, &root);
        let design_id = "dsn_01HZ0000000000000000000000";
        let part_id = "prt_01HZ0000000000000000000001";
        let item_id = "itm_01HZ0000000000000000000002";
        let v1 = format!(
            r#"{{
  "schemaVersion": 1,
  "designs": [
    {{
      "id": "{design_id}",
      "projectId": "prj_1",
      "name": "طرح قدیمی",
      "status": "ideation",
      "originIdeaId": null,
      "partIds": ["{part_id}"],
      "createdAt": "2026-01-01T00:00:00.000Z",
      "updatedAt": "2026-01-01T00:00:00.000Z"
    }}
  ],
  "parts": [
    {{
      "id": "{part_id}",
      "projectId": "prj_1",
      "name": "بخش قدیمی",
      "role": "نقش",
      "usedByDesignIds": ["{design_id}"],
      "items": [
        {{
          "id": "{item_id}",
          "name": "مورد قدیمی",
          "description": "توضیح",
          "kind": "task",
          "done": false
        }}
      ],
      "status": "working",
      "subPartIds": ["sub_01HZ0000000000000000000009"],
      "createdAt": "2026-01-01T00:00:00.000Z",
      "updatedAt": "2026-01-01T00:00:00.000Z"
    }}
  ]
}}"#
        );
        fs::create_dir_all(store.path().parent().expect("parent")).expect("dir");
        fs::write(store.path(), v1.as_bytes()).expect("write v1");

        let design = store.get_design(design_id).expect("design");
        assert_eq!(design.name, "طرح قدیمی");
        assert_eq!(design.part_ids, vec![part_id.to_string()]);
        let part = store.get_part(part_id).expect("part");
        assert_eq!(part.name, "بخش قدیمی");
        assert_eq!(part.items.len(), 1);
        assert_eq!(part.items[0].name, "مورد قدیمی");
        assert_eq!(part.status, PartStatus::Working);
        assert!(part.sub_parts.is_empty());
        assert!(part.sub_part_ids.is_empty());
        assert!(part.tasks.is_empty());
        assert!(part.decisions.is_empty());
        assert!(part.problems.is_empty());
        assert!(part.links.is_empty());

        let saved: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(store.path()).expect("saved"))
                .expect("saved json");
        assert_eq!(saved["schemaVersion"], 2);
        assert!(saved["parts"][0].get("subParts").is_some());

        let backup_root = data
            .join(BACKUPS_DIR)
            .join(DESIGN_IDEATION_BACKUPS_DIR)
            .join(&store.hash);
        let entries: Vec<_> = fs::read_dir(&backup_root)
            .expect("backup root")
            .collect::<std::result::Result<_, _>>()
            .expect("entries");
        assert_eq!(entries.len(), 1);
        let backup = entries[0].path().join("design-ideation.json");
        assert_eq!(fs::read(&backup).expect("backup bytes"), v1.as_bytes());

        // Reading again does not create another backup or change the document.
        store.list_parts("prj_1").expect("list again");
        assert_eq!(fs::read_dir(&backup_root).expect("root").count(), 1);
    }

    #[test]
    fn subparts_tasks_status_verdict_current_and_reorder_rules() {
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

        // Manual status works with no tasks, including on a subpart.
        let manual = store
            .set_status(&part.id, None, PartStatus::Working)
            .expect("manual status");
        assert_eq!(manual.status, PartStatus::Working);
        let with_sub = store
            .add_sub_part(
                &part.id,
                NewSubPartInput {
                    name: "سخت‌افزار".to_string(),
                    description: "کار این قسمت".to_string(),
                },
            )
            .expect("subpart");
        let sub_id = with_sub.sub_parts[0].id.clone();
        assert_eq!(with_sub.sub_part_ids, vec![sub_id.clone()]);
        let sub_manual = store
            .set_status(&part.id, Some(&sub_id), PartStatus::Working)
            .expect("sub manual");
        assert_eq!(sub_manual.sub_parts[0].status, PartStatus::Working);

        // Items target the selected subpart and move its empty status to working.
        let with_item = store
            .add_item_at(
                &part.id,
                NewItemInput {
                    name: "برد".to_string(),
                    description: "کنترل".to_string(),
                    kind: None,
                    done: None,
                },
                Some(&sub_id),
            )
            .expect("sub item");
        assert_eq!(with_item.sub_parts[0].items.len(), 1);
        assert!(with_item.items.is_empty());
        assert_eq!(with_item.sub_parts[0].status, PartStatus::Working);

        let first_task = store
            .add_task(
                &part.id,
                NewTaskInput {
                    name: "کار اول".to_string(),
                },
                None,
            )
            .expect("task1");
        let task_a = first_task.tasks[0].id.clone();
        let second_task = store
            .add_task(
                &part.id,
                NewTaskInput {
                    name: "کار دوم".to_string(),
                },
                None,
            )
            .expect("task2");
        let task_b = second_task.tasks[1].id.clone();
        let sub_task = store
            .add_task(
                &part.id,
                NewTaskInput {
                    name: "کار قسمت".to_string(),
                },
                Some(&sub_id),
            )
            .expect("sub task");
        let task_c = sub_task.sub_parts[0].tasks[0].id.clone();

        // Manual status is rejected once tasks exist in scope.
        assert!(matches!(
            store.set_status(&part.id, None, PartStatus::Done),
            Err(Error::StatusComputed)
        ));
        assert!(matches!(
            store.set_status(&part.id, Some(&sub_id), PartStatus::Done),
            Err(Error::StatusComputed)
        ));

        // Only one current task across the part and all its subparts.
        let current_a = store
            .set_current_task(&part.id, &task_a, None)
            .expect("current a");
        assert!(current_a.tasks[0].current);
        let current_c = store
            .set_current_task(&part.id, &task_c, Some(&sub_id))
            .expect("current c");
        assert!(!current_c.tasks[0].current);
        assert!(current_c.sub_parts[0].tasks[0].current);
        let point = store
            .update_task(
                &part.id,
                &task_c,
                TaskPatch {
                    name: Some("کار قسمت ویرایش".to_string()),
                    current_point: Some("نیمهٔ راه".to_string()),
                },
                Some(&sub_id),
            )
            .expect("point");
        assert_eq!(point.sub_parts[0].tasks[0].current_point, "نیمهٔ راه");

        // Pass requires result and evidence, and status stays working until
        // tasks, decisions and problems are all closed.
        assert!(matches!(
            store.close_task(
                &part.id,
                &task_c,
                CloseTaskInput {
                    verdict: "pass".to_string(),
                    result: "انجام شد".to_string(),
                    evidence: String::new(),
                },
                Some(&sub_id),
            ),
            Err(Error::PassRequiresResultEvidence)
        ));
        assert!(matches!(
            store.close_task(
                &part.id,
                &task_c,
                CloseTaskInput {
                    verdict: "unknown".to_string(),
                    ..CloseTaskInput::default()
                },
                Some(&sub_id),
            ),
            Err(Error::VerdictInvalid(_))
        ));
        let closed_c = store
            .close_task(
                &part.id,
                &task_c,
                CloseTaskInput {
                    verdict: "pass".to_string(),
                    result: "انجام شد".to_string(),
                    evidence: "گزارش آزمون".to_string(),
                },
                Some(&sub_id),
            )
            .expect("close pass");
        assert!(closed_c.sub_parts[0].tasks[0].done);
        assert!(!closed_c.sub_parts[0].tasks[0].current);
        assert_eq!(closed_c.sub_parts[0].tasks[0].verdict, Some(Verdict::Pass));
        assert_eq!(closed_c.effective_status(), PartStatus::Working);
        assert!(matches!(
            store.set_current_task(&part.id, &task_c, Some(&sub_id)),
            Err(Error::TaskDoneCurrent)
        ));

        let with_decision = store
            .add_decision(
                &part.id,
                NewDecisionInput {
                    text: "تصمیم".to_string(),
                    answer: String::new(),
                },
                None,
            )
            .expect("decision");
        let decision_id = with_decision.decisions[0].id.clone();
        let with_problem = store
            .add_problem(
                &part.id,
                NewProblemInput {
                    text: "مشکل".to_string(),
                    answer: String::new(),
                },
                Some(&sub_id),
            )
            .expect("problem");
        let problem_id = with_problem.sub_parts[0].problems[0].id.clone();

        let more = store
            .close_task(
                &part.id,
                &task_a,
                CloseTaskInput {
                    verdict: "more".to_string(),
                    result: "ناقص".to_string(),
                    evidence: String::new(),
                },
                None,
            )
            .expect("more");
        assert!(!more.tasks[0].done);
        assert_eq!(more.tasks[0].verdict, Some(Verdict::More));
        let stop = store
            .close_task(
                &part.id,
                &task_b,
                CloseTaskInput {
                    verdict: "stop".to_string(),
                    result: "متوقف".to_string(),
                    evidence: String::new(),
                },
                None,
            )
            .expect("stop");
        assert!(!stop.tasks[1].done);
        assert_eq!(stop.tasks[1].verdict, Some(Verdict::Stop));
        assert_eq!(stop.effective_status(), PartStatus::Working);

        let decision_done = store
            .update_decision(
                &part.id,
                &decision_id,
                DecisionPatch {
                    done: Some(true),
                    ..DecisionPatch::default()
                },
                None,
            )
            .expect("decision done");
        assert_eq!(decision_done.effective_status(), PartStatus::Working);
        let problem_done = store
            .update_problem(
                &part.id,
                &problem_id,
                ProblemPatch {
                    answer: Some("راه‌حل".to_string()),
                    done: Some(true),
                    ..ProblemPatch::default()
                },
                Some(&sub_id),
            )
            .expect("problem done");
        assert_eq!(problem_done.effective_status(), PartStatus::Working);

        // Closing the remaining tasks makes the whole part done.
        let pass_a = store
            .close_task(
                &part.id,
                &task_a,
                CloseTaskInput {
                    verdict: "pass".to_string(),
                    result: "نتیجه".to_string(),
                    evidence: "شاهد".to_string(),
                },
                None,
            )
            .expect("pass a");
        assert_eq!(pass_a.effective_status(), PartStatus::Working);
        let all_done = store
            .close_task(
                &part.id,
                &task_b,
                CloseTaskInput {
                    verdict: "pass".to_string(),
                    result: "نتیجه".to_string(),
                    evidence: "شاهد".to_string(),
                },
                None,
            )
            .expect("pass b");
        assert_eq!(all_done.effective_status(), PartStatus::Done);

        // Reopening clears the verdict and done flag, keeping result/evidence.
        let reopened = store
            .reopen_task(&part.id, &task_c, Some(&sub_id))
            .expect("reopen");
        let reopened_task = &reopened.sub_parts[0].tasks[0];
        assert!(!reopened_task.done);
        assert_eq!(reopened_task.verdict, None);
        assert_eq!(reopened_task.result, "انجام شد");
        assert_eq!(reopened_task.evidence, "گزارش آزمون");
        assert_eq!(reopened_task.current_point, "نیمهٔ راه");
        assert_eq!(reopened.effective_status(), PartStatus::Working);

        // Reorder accepts every task id exactly once.
        assert!(matches!(
            store.reorder_tasks(&part.id, vec![task_a.clone(), task_a.clone()], None,),
            Err(Error::ReorderInvalid(_))
        ));
        let reordered = store
            .reorder_tasks(&part.id, vec![task_b.clone(), task_a.clone()], None)
            .expect("reorder");
        assert_eq!(reordered.tasks[0].id, task_b);
        assert_eq!(reordered.tasks[1].id, task_a);

        let deleted_sub = store
            .delete_sub_part(&part.id, &sub_id)
            .expect("delete subpart");
        assert!(deleted_sub.sub_parts.is_empty());
        assert!(deleted_sub.sub_part_ids.is_empty());
        assert_eq!(deleted_sub.effective_status(), PartStatus::Done);
    }

    #[test]
    fn links_are_text_only_and_never_touch_files() {
        let data = temp();
        let root = root_with_file();
        let before_note = fs::read(root.join("note.md")).expect("note before");
        let before_entries: Vec<_> = fs::read_dir(&root)
            .expect("root dir")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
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

        let linked = store
            .add_link(
                &part.id,
                NewLinkInput {
                    role: "work".to_string(),
                    name: "فایل کار".to_string(),
                    target: "note.md".to_string(),
                },
                None,
            )
            .expect("link");
        assert_eq!(linked.links.len(), 1);
        assert_eq!(linked.links[0].role, LinkRole::Work);
        assert_eq!(linked.links[0].target, "note.md");
        assert_eq!(
            fs::read(root.join("note.md")).expect("note after"),
            before_note
        );
        let after_entries: Vec<_> = fs::read_dir(&root)
            .expect("root dir")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(after_entries.len(), before_entries.len());

        assert!(matches!(
            store.add_link(
                &part.id,
                NewLinkInput {
                    role: "bad".to_string(),
                    name: "سند".to_string(),
                    target: String::new(),
                },
                None,
            ),
            Err(Error::LinkRoleInvalid(_))
        ));
        assert!(matches!(
            store.add_link(
                &part.id,
                NewLinkInput {
                    role: "reference".to_string(),
                    name: "  ".to_string(),
                    target: String::new(),
                },
                None,
            ),
            Err(Error::LinkNameEmpty)
        ));

        let link_id = linked.links[0].id.clone();
        let updated = store
            .update_link(
                &part.id,
                &link_id,
                LinkPatch {
                    role: Some("evidence".to_string()),
                    name: Some("شاهد".to_string()),
                    target: Some("https://example.invalid/report".to_string()),
                },
                None,
            )
            .expect("update link");
        assert_eq!(updated.links[0].role, LinkRole::Evidence);
        assert_eq!(updated.links[0].name, "شاهد");
        let deleted = store
            .delete_link(&part.id, &link_id, None)
            .expect("delete link");
        assert!(deleted.links.is_empty());
        assert_eq!(
            fs::read(root.join("note.md")).expect("note final"),
            before_note
        );
    }
}
