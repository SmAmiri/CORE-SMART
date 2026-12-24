//! Home outline (ADR-0033): project summary, plans and sections in
//! application data. Nothing here is written into the project.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::profile::workspace_id;
use crate::unicode::nfc;

/// Sub-folder of application data holding home outlines.
pub const OUTLINES_DIR: &str = "outlines";
/// Current on-disk version.
pub const OUTLINE_VERSION: u32 = 1;

/// One plan on the home graph. Its title and summary are editable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutlinePlan {
    pub id: String,
    pub title: String,
    pub summary: String,
}

/// One section. `plan_ids` is the whole many-to-many link: one entity with
/// zero or more links, never copied per plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutlineSection {
    pub id: String,
    pub name: String,
    pub plan_ids: Vec<String>,
}

/// The complete home outline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outline {
    pub version: u32,
    pub project_summary: String,
    pub plans: Vec<OutlinePlan>,
    pub sections: Vec<OutlineSection>,
}

impl Default for Outline {
    fn default() -> Self {
        Self {
            version: OUTLINE_VERSION,
            project_summary: String::new(),
            plans: Vec::new(),
            sections: Vec::new(),
        }
    }
}

impl Outline {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.version != OUTLINE_VERSION {
            return Err(Error::OutlineInvalid(format!(
                "unsupported version {}",
                self.version
            )));
        }
        let mut plan_ids = BTreeSet::new();
        for plan in &self.plans {
            if !plan_ids.insert(plan.id.as_str()) {
                return Err(Error::OutlineInvalid(format!(
                    "duplicate plan id `{}`",
                    plan.id
                )));
            }
        }
        let mut section_ids = BTreeSet::new();
        for section in &self.sections {
            if !section_ids.insert(section.id.as_str()) {
                return Err(Error::OutlineInvalid(format!(
                    "duplicate section id `{}`",
                    section.id
                )));
            }
            let mut links = BTreeSet::new();
            for id in &section.plan_ids {
                if !plan_ids.contains(id.as_str()) {
                    return Err(Error::OutlineInvalid(format!(
                        "section `{}` links unknown plan `{id}`",
                        section.id
                    )));
                }
                if !links.insert(id) {
                    return Err(Error::OutlineInvalid(format!(
                        "section `{}` links plan `{id}` twice",
                        section.id
                    )));
                }
            }
        }
        Ok(())
    }

    /// Names of the plans this section is linked to, in plan order. Derived
    /// on demand: sharing is a shape of the links, never stored text.
    pub fn shared_with(&self, section_id: &str) -> Vec<String> {
        let Some(section) = self.sections.iter().find(|item| item.id == section_id) else {
            return Vec::new();
        };
        self.plans
            .iter()
            .filter(|plan| section.plan_ids.contains(&plan.id))
            .map(|plan| plan.title.clone())
            .collect()
    }
}

/// Read/write owner of one project's outline under application data.
pub struct OutlineStore {
    pub hash: String,
    path: PathBuf,
}

impl OutlineStore {
    /// `data_dir` is the application data directory; the project identity is
    /// derived exactly like profiles (ADR-0026). No project file is touched.
    pub fn new(data_dir: &Path, root: &Path) -> Result<Self> {
        let hash = workspace_id(root)?;
        let path = data_dir.join(OUTLINES_DIR).join(format!("{hash}.json"));
        Ok(Self { hash, path })
    }

    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    pub fn load(&mut self) -> Result<Outline> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Outline::default());
            }
            Err(source) => {
                return Err(Error::OutlineIo(self.path.display().to_string(), source));
            }
        };
        let outline: Outline =
            serde_json::from_str(&text).map_err(|error| Error::OutlineDecode(error.to_string()))?;
        outline.validate()?;
        Ok(outline)
    }

    fn save(&self, outline: &Outline) -> Result<()> {
        outline.validate()?;
        let parent = self
            .path
            .parent()
            .expect("outline path always has a parent");
        fs::create_dir_all(parent)
            .map_err(|source| Error::OutlineIo(parent.display().to_string(), source))?;
        let raw = serde_json::to_string_pretty(outline)
            .map_err(|error| Error::OutlineEncode(error.to_string()))?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, raw)
            .map_err(|source| Error::OutlineIo(tmp.display().to_string(), source))?;
        fs::rename(&tmp, &self.path).map_err(|source| {
            let _ = fs::remove_file(&tmp);
            Error::OutlineIo(self.path.display().to_string(), source)
        })
    }

    /// Apply one mutation to a freshly loaded outline and persist it. A
    /// corrupt file fails before any write.
    fn mutate(&mut self, change: impl FnOnce(&mut Outline) -> Result<()>) -> Result<Outline> {
        let mut outline = self.load()?;
        change(&mut outline)?;
        self.save(&outline)?;
        Ok(outline)
    }

    pub fn add_plan(&mut self, title: String, summary: String) -> Result<OutlinePlan> {
        let title = clean_title(&title)?;
        let plan = OutlinePlan {
            id: crate::proposal::new_id(),
            title,
            summary: summary.trim().to_string(),
        };
        let created = plan.clone();
        self.mutate(|outline| {
            outline.plans.push(plan);
            Ok(())
        })?;
        Ok(created)
    }

    pub fn rename_plan(&mut self, id: &str, title: String, summary: String) -> Result<Outline> {
        let title = title.trim();
        let summary = summary.trim().to_string();
        self.mutate(|outline| {
            let plan = find_plan_mut(outline, id)?;
            if !title.is_empty() {
                plan.title = title.to_string();
            }
            plan.summary = summary;
            Ok(())
        })
    }

    pub fn delete_plan(&mut self, id: &str) -> Result<Outline> {
        self.mutate(|outline| {
            let index = outline
                .plans
                .iter()
                .position(|plan| plan.id == id)
                .ok_or_else(|| Error::OutlineNotFound(id.to_string()))?;
            outline.plans.remove(index);
            // Exclusive sections belong to this plan; shared ones lose only
            // this link. No project file or folder is touched.
            outline.sections.retain(|section| {
                !section.plan_ids.iter().any(|plan| plan == id) || section.plan_ids.len() > 1
            });
            for section in &mut outline.sections {
                section.plan_ids.retain(|plan| plan != id);
            }
            Ok(())
        })
    }

    pub fn add_section(
        &mut self,
        name: String,
        mut plan_ids: Vec<String>,
    ) -> Result<OutlineSection> {
        let name = clean_title(&name)?;
        plan_ids = unique_existing_plans(plan_ids)?;
        let section = OutlineSection {
            id: crate::proposal::new_id(),
            name,
            plan_ids,
        };
        let created = section.clone();
        self.mutate(|outline| {
            ensure_plans_exist(outline, &section.plan_ids)?;
            outline.sections.push(section);
            Ok(())
        })?;
        Ok(created)
    }

    pub fn rename_section(&mut self, id: &str, name: String) -> Result<Outline> {
        let name = clean_title(&name)?;
        self.mutate(|outline| {
            find_section_mut(outline, id)?.name = name;
            Ok(())
        })
    }

    pub fn delete_section(&mut self, id: &str) -> Result<Outline> {
        self.mutate(|outline| {
            let before = outline.sections.len();
            outline.sections.retain(|section| section.id != id);
            if outline.sections.len() == before {
                return Err(Error::OutlineNotFound(id.to_string()));
            }
            Ok(())
        })
    }

    pub fn connect_section(&mut self, id: &str, plan_id: String) -> Result<Outline> {
        self.mutate(|outline| {
            if !outline.plans.iter().any(|plan| plan.id == plan_id) {
                return Err(Error::OutlineNotFound(plan_id));
            }
            let section = find_section_mut(outline, id)?;
            if section.plan_ids.contains(&plan_id) {
                return Err(Error::OutlineInvalid(format!(
                    "section `{id}` already links plan `{plan_id}`"
                )));
            }
            section.plan_ids.push(plan_id);
            Ok(())
        })
    }

    pub fn disconnect_section(&mut self, id: &str, plan_id: &str) -> Result<Outline> {
        self.mutate(|outline| {
            let section = find_section_mut(outline, id)?;
            if !section.plan_ids.iter().any(|plan| plan == plan_id) {
                return Err(Error::OutlineNotFound(plan_id.to_string()));
            }
            if section.plan_ids.len() == 1 {
                return Err(Error::OutlineInvalid(
                    "the last plan of a section cannot be disconnected; delete the section"
                        .to_string(),
                ));
            }
            section.plan_ids.retain(|plan| plan != plan_id);
            Ok(())
        })
    }

    pub fn save_project_summary(&mut self, summary: String) -> Result<Outline> {
        self.mutate(|outline| {
            outline.project_summary = summary.trim().to_string();
            Ok(())
        })
    }

    /// Folders a caller may create for sections, if any. Creating a plan or
    /// section itself never creates a folder; only this explicit list is
    /// consulted when the user asks for it.
    pub fn folder_paths(&self) -> Vec<String> {
        Vec::new()
    }
}

fn clean_title(value: &str) -> Result<String> {
    let title = nfc(value.trim());
    if title.is_empty() {
        return Err(Error::OutlineInvalid("a name is required".to_string()));
    }
    Ok(title)
}

fn unique_existing_plans(plan_ids: Vec<String>) -> Result<Vec<String>> {
    let mut seen = BTreeSet::new();
    let out: Vec<String> = plan_ids
        .into_iter()
        .filter(|id| seen.insert(id.clone()))
        .collect();
    if out.is_empty() {
        return Err(Error::OutlineInvalid(
            "a section needs at least one plan".to_string(),
        ));
    }
    Ok(out)
}

fn find_plan_mut<'a>(outline: &'a mut Outline, id: &str) -> Result<&'a mut OutlinePlan> {
    outline
        .plans
        .iter_mut()
        .find(|plan| plan.id == id)
        .ok_or_else(|| Error::OutlineNotFound(id.to_string()))
}

fn find_section_mut<'a>(outline: &'a mut Outline, id: &str) -> Result<&'a mut OutlineSection> {
    outline
        .sections
        .iter_mut()
        .find(|section| section.id == id)
        .ok_or_else(|| Error::OutlineNotFound(id.to_string()))
}

fn ensure_plans_exist(outline: &Outline, plan_ids: &[String]) -> Result<()> {
    for id in plan_ids {
        if !outline.plans.iter().any(|plan| plan.id == *id) {
            return Err(Error::OutlineNotFound(id.clone()));
        }
    }
    Ok(())
}

/// Copy an outline when a project's folder moved. The destination is never
/// overwritten, and the source stays untouched.
pub fn copy_for_move(data_dir: &Path, old_hash: &str, new_hash: &str) -> Result<()> {
    if old_hash == new_hash {
        return Ok(());
    }
    let dir = data_dir.join(OUTLINES_DIR);
    let from = dir.join(format!("{old_hash}.json"));
    let to = dir.join(format!("{new_hash}.json"));
    if from.is_file() && !to.exists() {
        fs::create_dir_all(&dir)
            .map_err(|source| Error::OutlineIo(dir.display().to_string(), source))?;
        copy_file_atomic(&from, &to)?;
    }
    Ok(())
}

/// Copy `from` into `to` through a unique temporary file in `to`'s
/// folder. The destination is never overwritten, and when the copy
/// fails no partial file is left in `to`'s folder.
fn copy_file_atomic(from: &Path, to: &Path) -> Result<()> {
    let parent = to.parent().ok_or_else(|| {
        Error::OutlineIo(
            to.display().to_string(),
            std::io::Error::other("target has no parent"),
        )
    })?;
    let file = tempfile::NamedTempFile::new_in(parent)
        .map_err(|source| Error::OutlineIo(parent.display().to_string(), source))?;
    if let Err(source) = fs::copy(from, file.path()) {
        return Err(Error::OutlineIo(from.display().to_string(), source));
    }
    if to.exists() {
        // The destination appeared; never overwrite it.
        let temp_path = file.into_temp_path();
        let _ = fs::remove_file(&temp_path);
        return Ok(());
    }
    let temp_path = file.into_temp_path();
    if let Err(source) = fs::rename(&temp_path, to) {
        let _ = fs::remove_file(&temp_path);
        return Err(Error::OutlineIo(to.display().to_string(), source));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::*;

    fn temp() -> PathBuf {
        tempfile::tempdir().expect("temp").keep()
    }

    fn root_with_file() -> PathBuf {
        let root = temp();
        fs::write(root.join("note.md"), "hello\n").expect("note");
        root
    }

    fn store_in(data: &Path, root: &Path) -> OutlineStore {
        OutlineStore::new(data, root).expect("store")
    }

    fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
        let mut out = Vec::new();
        for entry in fs::read_dir(root).expect("read dir") {
            let entry = entry.expect("entry");
            let path = entry.path();
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .to_string();
            if path.is_dir() {
                continue;
            }
            out.push((name, fs::read(&path).expect("read")));
        }
        out.sort();
        out
    }

    fn plan(store: &mut OutlineStore, title: &str, summary: &str) -> OutlinePlan {
        store
            .add_plan(title.to_string(), summary.to_string())
            .expect("add plan")
    }

    #[test]
    fn a_missing_file_is_an_empty_outline_and_reading_writes_nothing() {
        let data = temp();
        let root = root_with_file();
        let before = snapshot(&root);
        let mut store = store_in(&data, &root);
        let outline = store.load().expect("load");
        assert_eq!(outline, Outline::default());
        assert!(outline.plans.is_empty());
        assert!(outline.sections.is_empty());
        // Reading the home page must not create anything: not in the project
        // and not even the outline file in application data.
        assert_eq!(snapshot(&root), before);
        assert!(!store.path().exists());
        let _ = store.load();
        assert!(!store.path().exists());
    }

    #[test]
    fn the_first_explicit_action_creates_the_file_in_application_data_only() {
        let data = temp();
        let root = root_with_file();
        let before = snapshot(&root);
        let mut store = store_in(&data, &root);
        let added = plan(&mut store, "طرح ۱", "خلاصه");
        assert!(!added.id.is_empty());
        assert_eq!(added.title, "طرح ۱");
        assert_eq!(added.summary, "خلاصه");
        assert!(store.path().starts_with(data.join(OUTLINES_DIR)));
        assert!(store.path().is_file());
        assert_eq!(snapshot(&root), before);
        assert_eq!(store.load().expect("reload").plans, vec![added]);
    }

    #[test]
    fn add_plan_requires_a_name_and_stores_a_user_provided_one() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        assert!(store.add_plan("   ".to_string(), String::new()).is_err());
        assert_eq!(store.load().expect("load").plans.len(), 0);
        let added = plan(&mut store, "  نهال  ", "");
        assert_eq!(added.title, "نهال");
    }

    #[test]
    fn project_summary_is_saved_and_empty_titles_are_rejected() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let mut outline = store
            .save_project_summary("هدف پروژه".to_string())
            .expect("summary");
        assert_eq!(outline.project_summary, "هدف پروژه");
        let created = plan(&mut store, "طرح", "");
        outline = store
            .rename_plan(&created.id, "  ".to_string(), "x".to_string())
            .expect("rename");
        assert_eq!(outline.plans[0].title, "طرح"); // empty title keeps the old one
        assert_eq!(outline.plans[0].summary, "x");
        assert_eq!(store.load().expect("load"), outline);
    }

    #[test]
    fn plans_and_sections_keep_their_ids_and_order_after_reload() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let first = plan(&mut store, "یک", "");
        let second = plan(&mut store, "دو", "");
        let exclusive = store
            .add_section("اختصاصی".to_string(), vec![first.id.clone()])
            .expect("section");
        let shared = store
            .add_section(
                "مشترک".to_string(),
                vec![first.id.clone(), second.id.clone()],
            )
            .expect("shared");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.plans, vec![first.clone(), second.clone()]);
        assert_eq!(loaded.sections, vec![exclusive, shared]);
        assert!(store.path().is_file());
    }

    #[test]
    fn section_links_are_unique_and_must_point_to_existing_plans() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let first = plan(&mut store, "یک", "");
        let err = store.add_section("بد".to_string(), vec!["missing".to_string()]);
        assert!(err.is_err());
        let section = store
            .add_section(
                "بدون تکرار".to_string(),
                vec![first.id.clone(), first.id.clone()],
            )
            .expect("dedupes");
        assert_eq!(section.plan_ids, vec![first.id.clone()]);
        assert!(store
            .connect_section(&section.id, "missing".to_string())
            .is_err());
        assert!(store.connect_section(&section.id, first.id).is_err());
    }

    #[test]
    fn a_section_can_be_created_with_plus_beside_its_name_before_any_folder_exists() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let plan = plan(&mut store, "طرح", "");
        // The name is stored now; the folder is only a later explicit action.
        let section = store
            .add_section("  بخش تازه  ".to_string(), vec![plan.id.clone()])
            .expect("section");
        assert_eq!(section.name, "بخش تازه");
        assert_eq!(store.folder_paths(), Vec::<String>::new());
    }

    #[test]
    fn connecting_and_disconnecting_changes_derived_shared_labels_not_copies() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let one = plan(&mut store, "طرح ۱", "");
        let two = plan(&mut store, "طرح ۲", "");
        let section = store
            .add_section("مشترک".to_string(), vec![one.id.clone()])
            .expect("section");
        assert_eq!(
            store.load().expect("load").shared_with(&section.id),
            vec!["طرح ۱".to_string()]
        );
        store
            .connect_section(&section.id, two.id.clone())
            .expect("connect");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.sections.len(), 1); // one entity, never a copy
        assert_eq!(
            loaded.shared_with(&section.id),
            vec!["طرح ۱".to_string(), "طرح ۲".to_string()]
        );
        store
            .disconnect_section(&section.id, &two.id)
            .expect("disconnect");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.shared_with(&section.id), vec!["طرح ۱".to_string()]);
        assert_eq!(loaded.sections[0].plan_ids.len(), 1);
        assert!(store.disconnect_section(&section.id, &one.id).is_err()); // last link is not silently dropped
        assert!(store.load().expect("load").sections[0].plan_ids.len() == 1);
    }

    #[test]
    fn renaming_is_per_entity_and_does_not_touch_the_project_or_its_folders() {
        let data = temp();
        let root = root_with_file();
        let before = snapshot(&root);
        let mut store = store_in(&data, &root);
        let one = plan(&mut store, "طرح ۱", "");
        let two = plan(&mut store, "طرح ۲", "");
        let section = store
            .add_section("بخش".to_string(), vec![one.id.clone(), two.id.clone()])
            .expect("section");
        let outline = store
            .rename_section(&section.id, "  بخش تازه  ".to_string())
            .expect("rename section");
        assert_eq!(outline.sections[0].name, "بخش تازه");
        let outline = store
            .rename_plan(&one.id, "  طرح تازه  ".to_string(), "توضیح".to_string())
            .expect("rename plan");
        assert_eq!(outline.plans[0].title, "طرح تازه");
        assert_eq!(outline.plans[1].title, "طرح ۲");
        assert_eq!(outline.plans[0].summary, "توضیح");
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn deleting_a_plan_removes_its_exclusive_sections_and_only_unlinks_shared_ones() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let one = plan(&mut store, "یک", "");
        let two = plan(&mut store, "دو", "");
        store
            .add_section("اختصاصی".to_string(), vec![one.id.clone()])
            .expect("exclusive");
        let shared = store
            .add_section("مشترک".to_string(), vec![one.id.clone(), two.id.clone()])
            .expect("shared");
        let other = store
            .add_section("مال دو".to_string(), vec![two.id.clone()])
            .expect("other");
        let outline = store.delete_plan(&one.id).expect("delete");
        assert_eq!(outline.plans, vec![two]);
        assert_eq!(outline.sections.len(), 2);
        assert_eq!(outline.sections[0].id, shared.id);
        assert_eq!(
            outline.sections[0].plan_ids,
            vec![outline.plans[0].id.clone()]
        );
        assert_eq!(outline.sections[1].id, other.id);
        assert!(store.delete_plan("missing").is_err());
    }

    #[test]
    fn deleting_a_section_removes_only_its_record() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let plan = plan(&mut store, "طرح", "");
        let section = store
            .add_section("بخش".to_string(), vec![plan.id.clone()])
            .expect("section");
        let outline = store.delete_section(&section.id).expect("delete");
        assert!(outline.sections.is_empty());
        assert_eq!(outline.plans.len(), 1);
        assert!(store.delete_section(&section.id).is_err());
    }

    #[test]
    fn a_corrupt_file_is_reported_and_never_overwritten_by_a_read_or_mutation() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        plan(&mut store, "طرح", "");
        let path = store.path();
        fs::write(&path, "{ not json").expect("corrupt");
        assert!(store.load().is_err());
        assert!(store.add_plan("دیگر".to_string(), String::new()).is_err());
        assert_eq!(fs::read_to_string(&path).expect("read"), "{ not json");
    }

    #[test]
    fn a_missing_version_is_rejected_as_unknown() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let path = store.path();
        fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        fs::write(
            &path,
            serde_json::to_string(
                &serde_json::json!({"project_summary":"","plans":[],"sections":[]}),
            )
            .expect("json"),
        )
        .expect("write");
        assert!(store.load().is_err());
    }

    #[test]
    fn moving_a_project_copies_the_outline_when_the_target_has_none() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let added = plan(&mut store, "طرح", "");
        let elsewhere = root_with_file();
        let new_hash = crate::profile::workspace_id(&elsewhere).expect("hash");
        crate::outline::copy_for_move(&data, &store.hash, &new_hash).expect("copy");
        let moved = store_in(&data, &elsewhere).load().expect("load");
        assert_eq!(moved.plans, vec![added]);
        let mut source = store_in(&data, &root);
        assert_eq!(source.load().expect("load").plans.len(), 1); // old kept
                                                                 // Never overwrite an existing outline at the destination.
        let mut destination = store_in(&data, &elsewhere);
        destination
            .add_plan("دیگر".to_string(), String::new())
            .expect("other");
        crate::outline::copy_for_move(&data, &store.hash, &new_hash).expect("copy again");
        assert_eq!(destination.load().expect("load").plans.len(), 2);
    }

    #[test]
    fn copy_for_move_leaves_no_partial_file_when_the_copy_fails() {
        use std::os::unix::fs::PermissionsExt;
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        plan(&mut store, "طرح", "");
        let elsewhere = root_with_file();
        let new_hash = crate::profile::workspace_id(&elsewhere).expect("hash");
        let outlines_dir = data.join(OUTLINES_DIR);
        fs::set_permissions(&outlines_dir, fs::Permissions::from_mode(0o555)).expect("read-only");
        let result = crate::outline::copy_for_move(&data, &store.hash, &new_hash);
        fs::set_permissions(&outlines_dir, fs::Permissions::from_mode(0o755)).expect("restore");
        assert!(result.is_err());
        // No partial file in the destination folder.
        let entries: Vec<String> = fs::read_dir(&outlines_dir)
            .expect("dir")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        assert!(
            entries.iter().all(|name| !name.contains(".tmp")),
            "unexpected temp files: {entries:?}"
        );
    }

    #[test]
    fn no_project_folder_is_ever_touched_by_any_outline_operation() {
        let data = temp();
        let root = root_with_file();
        fs::create_dir(root.join("sub")).expect("sub");
        fs::write(root.join("sub/keep.md"), "keep").expect("keep");
        let before = snapshot(&root);
        let mut store = store_in(&data, &root);
        let one = plan(&mut store, "یک", "");
        let two = plan(&mut store, "دو", "");
        let section = store
            .add_section("بخش".to_string(), vec![one.id.clone()])
            .expect("section");
        store
            .connect_section(&section.id, two.id.clone())
            .expect("connect");
        store
            .disconnect_section(&section.id, &one.id)
            .expect("disconnect");
        store
            .rename_plan(&one.id, "یک!".to_string(), String::new())
            .expect("rename");
        store
            .rename_section(&section.id, "بخش!".to_string())
            .expect("rename");
        store
            .save_project_summary("خلاصه".to_string())
            .expect("summary");
        store.delete_section(&section.id).expect("delete section");
        let outline = store.delete_plan(&two.id).expect("delete unlinked plan");
        assert_eq!(outline.plans.len(), 1);
        assert_eq!(outline.plans[0].title, "یک!");
        let outline = store.delete_plan(&one.id).expect("delete plan");
        assert!(outline.plans.is_empty());
        assert_eq!(snapshot(&root), before);
    }
}
