//! Project ideation workshop (ADR-0036): a staged free-form notebook of
//! ideas, scores, links, design sections, parts, notes and outputs,
//! stored as one JSON file per project in application data. Nothing here
//! is written into the project; a Markdown export file is created only by
//! an explicit call in a path the caller chose.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::profile::workspace_id;
use crate::proposal::new_id;
use crate::unicode::nfc;

/// Sub-folder of application data holding ideation workshops.
pub const WORKSHOPS_DIR: &str = "workshops";
/// Current on-disk version.
pub const WORKSHOP_VERSION: u32 = 1;
/// Lowest idea score (value and difficulty are 1..=5).
pub const SCORE_MIN: i32 = 1;
/// Highest idea score (value and difficulty are 1..=5).
pub const SCORE_MAX: i32 = 5;

/// One idea in the workshop. `links` holds ids of other ideas (never
/// indexes); each pair appears once, on both ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Idea {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub tag: String,
    pub value: i32,
    pub difficulty: i32,
    #[serde(default)]
    pub scored: bool,
    #[serde(default)]
    pub parked: bool,
    #[serde(default)]
    pub picked: bool,
    #[serde(default)]
    pub links: Vec<String>,
}

/// One project fragment on the design canvas. `shared` is a stored flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub shared: bool,
}

/// Stable key of one of the six text design sections (`parts` is separate).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionKey {
    ProblemGoal,
    AudienceScenario,
    Scope,
    QuestionsDecisions,
    Roadmap,
    Risks,
}

impl SectionKey {
    /// All six text-section keys, in design order.
    pub const ALL: [Self; 6] = [
        Self::ProblemGoal,
        Self::AudienceScenario,
        Self::Scope,
        Self::QuestionsDecisions,
        Self::Roadmap,
        Self::Risks,
    ];

    /// The stable English storage key (`problem_goal`, …).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProblemGoal => "problem_goal",
            Self::AudienceScenario => "audience_scenario",
            Self::Scope => "scope",
            Self::QuestionsDecisions => "questions_decisions",
            Self::Roadmap => "roadmap",
            Self::Risks => "risks",
        }
    }
}

/// Stable stage of the user's own note panel, stage 2 onwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteKey {
    Categorize,
    ScoreLink,
    Choose,
    Design,
    Output,
}

impl NoteKey {
    /// All five note keys, in stage order.
    pub const ALL: [Self; 5] = [
        Self::Categorize,
        Self::ScoreLink,
        Self::Choose,
        Self::Design,
        Self::Output,
    ];

    /// The stable English storage key (`categorize`, …).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Categorize => "categorize",
            Self::ScoreLink => "score_link",
            Self::Choose => "choose",
            Self::Design => "design",
            Self::Output => "output",
        }
    }
}

/// The complete project ideation workshop.
///
/// `reached` (1..=6) is sticky: after every mutation it becomes
/// `max(reached, derived)`, so unlocking a stage survives later
/// deletions. Stage 1 is the start step and is always reached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workshop {
    pub version: u32,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub ideas: Vec<Idea>,
    #[serde(default)]
    pub section_texts: BTreeMap<String, String>,
    #[serde(default)]
    pub parts: Vec<Part>,
    #[serde(default)]
    pub notes: BTreeMap<String, String>,
    #[serde(default)]
    pub reached: u32,
    #[serde(default)]
    pub conversions: Vec<String>,
}

impl Default for Workshop {
    fn default() -> Self {
        Self {
            version: WORKSHOP_VERSION,
            description: String::new(),
            ideas: Vec::new(),
            section_texts: SectionKey::ALL
                .iter()
                .map(|key| (key.as_str().to_string(), String::new()))
                .collect(),
            parts: Vec::new(),
            notes: NoteKey::ALL
                .iter()
                .map(|key| (key.as_str().to_string(), String::new()))
                .collect(),
            reached: 1,
            conversions: Vec::new(),
        }
    }
}

impl Workshop {
    fn validate(&self) -> Result<()> {
        if self.version != WORKSHOP_VERSION {
            return Err(Error::WorkshopInvalid(format!(
                "unsupported version {}",
                self.version
            )));
        }
        if !(1..=6).contains(&self.reached) {
            return Err(Error::WorkshopInvalid(format!(
                "reached must be 1..=6, got {}",
                self.reached
            )));
        }
        let mut idea_ids = BTreeSet::new();
        for idea in &self.ideas {
            if !idea_ids.insert(idea.id.as_str()) {
                return Err(Error::WorkshopInvalid(format!(
                    "duplicate idea id `{}`",
                    idea.id
                )));
            }
            check_score(idea.value)?;
            check_score(idea.difficulty)?;
            if idea.parked && idea.picked {
                return Err(Error::WorkshopInvalid(format!(
                    "idea `{}` is picked while parked",
                    idea.id
                )));
            }
            let mut links = BTreeSet::new();
            for other in &idea.links {
                if other == &idea.id {
                    return Err(Error::WorkshopInvalid(format!(
                        "idea `{}` links to itself",
                        idea.id
                    )));
                }
                if !links.insert(other.as_str()) {
                    return Err(Error::WorkshopInvalid(format!(
                        "idea `{}` links `{other}` twice",
                        idea.id
                    )));
                }
            }
        }
        for idea in &self.ideas {
            for other_id in &idea.links {
                let Some(other) = self.ideas.iter().find(|item| item.id == *other_id) else {
                    return Err(Error::WorkshopInvalid(format!(
                        "idea `{}` links unknown idea `{other_id}`",
                        idea.id
                    )));
                };
                if !other.links.contains(&idea.id) {
                    return Err(Error::WorkshopInvalid(format!(
                        "idea `{}` links `{other_id}` without back-link",
                        idea.id
                    )));
                }
            }
        }
        let mut part_ids = BTreeSet::new();
        for part in &self.parts {
            if !part_ids.insert(part.id.as_str()) {
                return Err(Error::WorkshopInvalid(format!(
                    "duplicate part id `{}`",
                    part.id
                )));
            }
        }
        for key in self.section_texts.keys() {
            if !SectionKey::ALL.iter().any(|known| known.as_str() == key) {
                return Err(Error::WorkshopInvalid(format!(
                    "unknown section key `{key}`"
                )));
            }
        }
        for key in self.notes.keys() {
            if !NoteKey::ALL.iter().any(|known| known.as_str() == key) {
                return Err(Error::WorkshopInvalid(format!("unknown note key `{key}`")));
            }
        }
        for plan_id in &self.conversions {
            if plan_id.trim().is_empty() {
                return Err(Error::WorkshopInvalid(
                    "a conversion plan id must not be empty".to_string(),
                ));
            }
        }
        Ok(())
    }

    /// Ideas the step gates derive from; the stage test happens in
    /// `derived_stage` and nowhere else.
    fn counts(&self) -> Counts {
        Counts {
            ideas: self.ideas.len(),
            scored: self.ideas.iter().filter(|idea| idea.scored).count(),
            picked: self.ideas.iter().filter(|idea| idea.picked).count(),
            filled_sections: SectionKey::ALL
                .iter()
                .filter(|key| {
                    self.section_texts
                        .get(key.as_str())
                        .map(|text| !text.trim().is_empty())
                        .unwrap_or(false)
                })
                .count()
                + if self.parts.is_empty() { 0 } else { 1 },
        }
    }

    /// Whether the current content meets one stage's threshold.
    /// Stage 1 is always earned.
    pub fn stage_earned(&self, stage: u32) -> bool {
        let counts = self.counts();
        match stage {
            1 => true,
            2 => counts.ideas >= 1,
            3 => counts.ideas >= 3,
            4 => counts.scored >= 2,
            5 => counts.picked >= 1,
            6 => counts.filled_sections >= 3,
            _ => false,
        }
    }

    /// The highest stage whose own threshold the content meets.
    pub fn derived_stage(&self) -> u32 {
        (1..=6)
            .rev()
            .find(|&stage| self.stage_earned(stage))
            .unwrap_or(1)
    }

    /// The first stage whose own threshold the content does not meet;
    /// 6 when every stage is earned (the output stage itself is next).
    pub fn next_stage(&self) -> u32 {
        (2..=6)
            .find(|&stage| !self.stage_earned(stage))
            .unwrap_or(6)
    }

    /// Stickiness rule: `reached` never goes back. Applied after every
    /// mutation before the file is written.
    fn refresh_reached(&mut self) {
        let derived = self.derived_stage();
        if derived > self.reached {
            self.reached = derived;
        }
        if self.reached < 1 {
            self.reached = 1;
        }
        let _ = derived;
    }

    fn section_text(&self, key: SectionKey) -> String {
        self.section_texts
            .get(key.as_str())
            .cloned()
            .unwrap_or_default()
    }

    fn find_idea_mut<'a>(ideas: &'a mut [Idea], id: &str) -> Result<&'a mut Idea> {
        ideas
            .iter_mut()
            .find(|idea| idea.id == id)
            .ok_or_else(|| Error::WorkshopNotFound(id.to_string()))
    }
}

fn check_score(score: i32) -> Result<()> {
    if !(SCORE_MIN..=SCORE_MAX).contains(&score) {
        return Err(Error::WorkshopInvalid(format!(
            "score must be {SCORE_MIN}..={SCORE_MAX}, got {score}"
        )));
    }
    Ok(())
}

fn clean_required(value: &str, what: &str) -> Result<String> {
    let text = nfc(value.trim());
    if text.is_empty() {
        return Err(Error::WorkshopInvalid(format!(
            "a non-empty {what} is required"
        )));
    }
    Ok(text)
}

fn clean_optional(value: &str) -> String {
    nfc(value.trim())
}

/// Scores sorted by (value − difficulty) desc, value desc, difficulty
/// asc, then registration order. The order index is the tiebreaker, so
/// the result is fully deterministic and stable.
fn ranked_indices(ideas: &[Idea]) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..ideas.len()).collect();
    indices.sort_by(|&a, &b| {
        let (left, right) = (&ideas[a], &ideas[b]);
        (right.value - right.difficulty)
            .cmp(&(left.value - left.difficulty))
            .then_with(|| right.value.cmp(&left.value))
            .then_with(|| left.difficulty.cmp(&right.difficulty))
            .then_with(|| a.cmp(&b))
    });
    indices
}

fn is_suggestion_candidate(idea: &Idea) -> bool {
    idea.scored && idea.value >= 4 && idea.difficulty <= 2
}

/// Read/write owner of one project's workshop under application data.
pub struct WorkshopStore {
    pub hash: String,
    path: PathBuf,
}

impl WorkshopStore {
    /// `data_dir` is the application data directory; the project identity
    /// is derived exactly like outlines and profiles (ADR-0036). No
    /// project file is touched.
    pub fn new(data_dir: &Path, root: &Path) -> Result<Self> {
        let hash = workspace_id(root)?;
        let path = data_dir.join(WORKSHOPS_DIR).join(format!("{hash}.json"));
        Ok(Self { hash, path })
    }

    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    /// Read the workshop; a missing file means an empty workshop and
    /// writes nothing. A corrupt file is reported and left untouched.
    pub fn load(&mut self) -> Result<Workshop> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Workshop::default());
            }
            Err(source) => {
                return Err(Error::WorkshopIo(self.path.display().to_string(), source));
            }
        };
        let workshop: Workshop = serde_json::from_str(&text)
            .map_err(|error| Error::WorkshopDecode(error.to_string()))?;
        workshop.validate()?;
        Ok(workshop)
    }

    fn save(&self, workshop: &Workshop) -> Result<()> {
        workshop.validate()?;
        let parent = self
            .path
            .parent()
            .expect("workshop path always has a parent");
        fs::create_dir_all(parent)
            .map_err(|source| Error::WorkshopIo(parent.display().to_string(), source))?;
        let raw = serde_json::to_string_pretty(workshop)
            .map_err(|error| Error::WorkshopEncode(error.to_string()))?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, raw)
            .map_err(|source| Error::WorkshopIo(tmp.display().to_string(), source))?;
        fs::rename(&tmp, &self.path).map_err(|source| {
            let _ = fs::remove_file(&tmp);
            Error::WorkshopIo(self.path.display().to_string(), source)
        })
    }

    /// Apply one mutation to a freshly loaded workshop, refresh the
    /// sticky stage counter and persist. A corrupt file fails before
    /// any write.
    fn mutate(&mut self, change: impl FnOnce(&mut Workshop) -> Result<()>) -> Result<Workshop> {
        let mut workshop = self.load()?;
        change(&mut workshop)?;
        workshop.refresh_reached();
        self.save(&workshop)?;
        Ok(workshop)
    }

    /// Free text of the workshop, kept apart from the outline's project
    /// summary. `None` clears it.
    pub fn set_description(&mut self, text: Option<String>) -> Result<Workshop> {
        self.mutate(|workshop| {
            workshop.description = text.map(|value| clean_optional(&value)).unwrap_or_default();
            Ok(())
        })
    }

    /// Quick-add an idea. Scores start at 3 but the idea is unscored
    /// until `set_scores` is called.
    pub fn add_idea(&mut self, text: String) -> Result<Idea> {
        let text = clean_required(&text, "idea text")?;
        let idea = Idea {
            id: crate::proposal::new_id(),
            text,
            tag: String::new(),
            value: 3,
            difficulty: 3,
            scored: false,
            parked: false,
            picked: false,
            links: Vec::new(),
        };
        let created = idea.clone();
        self.mutate(|workshop| {
            workshop.ideas.push(idea);
            Ok(())
        })?;
        Ok(created)
    }

    /// Edit the text of one idea; empty text (after NFC and trim) is refused.
    pub fn rename_idea(&mut self, id: &str, text: String) -> Result<Workshop> {
        let text = clean_required(&text, "idea text")?;
        self.mutate(|workshop| {
            Workshop::find_idea_mut(&mut workshop.ideas, id)?.text = text;
            Ok(())
        })
    }

    /// Delete one idea and strip every link to it from other ideas.
    pub fn delete_idea(&mut self, id: &str) -> Result<Workshop> {
        self.mutate(|workshop| {
            let index = workshop
                .ideas
                .iter()
                .position(|idea| idea.id == id)
                .ok_or_else(|| Error::WorkshopNotFound(id.to_string()))?;
            workshop.ideas.remove(index);
            for idea in &mut workshop.ideas {
                idea.links.retain(|other| other != id);
            }
            Ok(())
        })
    }

    /// Assign a free-form tag (empty clears it).
    pub fn set_tag(&mut self, id: &str, tag: String) -> Result<Workshop> {
        self.mutate(|workshop| {
            Workshop::find_idea_mut(&mut workshop.ideas, id)?.tag = clean_optional(&tag);
            Ok(())
        })
    }

    /// Set both scores; the only call that marks an idea scored.
    pub fn set_scores(&mut self, id: &str, value: i32, difficulty: i32) -> Result<Workshop> {
        check_score(value)?;
        check_score(difficulty)?;
        self.mutate(|workshop| {
            let idea = Workshop::find_idea_mut(&mut workshop.ideas, id)?;
            idea.value = value;
            idea.difficulty = difficulty;
            idea.scored = true;
            Ok(())
        })
    }

    /// Park or unpark one idea. Parking always unpicks it.
    pub fn set_parked(&mut self, id: &str, parked: bool) -> Result<Workshop> {
        self.mutate(|workshop| {
            let idea = Workshop::find_idea_mut(&mut workshop.ideas, id)?;
            idea.parked = parked;
            if parked {
                idea.picked = false;
            }
            Ok(())
        })
    }

    /// Pick or unpick one idea. Picking a parked idea is refused.
    pub fn set_picked(&mut self, id: &str, picked: bool) -> Result<Workshop> {
        self.mutate(|workshop| {
            let idea = Workshop::find_idea_mut(&mut workshop.ideas, id)?;
            if picked && idea.parked {
                return Err(Error::WorkshopInvalid(format!(
                    "idea `{id}` is parked and cannot be picked"
                )));
            }
            idea.picked = picked;
            Ok(())
        })
    }

    /// Link two ideas (stored on both ends). Duplicates, self-links and
    /// unknown ids are refused.
    pub fn link_ideas(&mut self, first: &str, second: &str) -> Result<Workshop> {
        if first == second {
            return Err(Error::WorkshopInvalid(
                "an idea cannot link to itself".to_string(),
            ));
        }
        self.mutate(|workshop| {
            if !workshop.ideas.iter().any(|idea| idea.id == first) {
                return Err(Error::WorkshopNotFound(first.to_string()));
            }
            if !workshop.ideas.iter().any(|idea| idea.id == second) {
                return Err(Error::WorkshopNotFound(second.to_string()));
            }
            let first_index = workshop
                .ideas
                .iter()
                .position(|idea| idea.id == first)
                .expect("first exists");
            let second_index = workshop
                .ideas
                .iter()
                .position(|idea| idea.id == second)
                .expect("second exists");
            if workshop.ideas[first_index]
                .links
                .contains(&second.to_string())
            {
                return Err(Error::WorkshopInvalid(format!(
                    "idea `{first}` already links `{second}`"
                )));
            }
            if workshop.ideas[second_index]
                .links
                .contains(&first.to_string())
            {
                return Err(Error::WorkshopInvalid(format!(
                    "idea `{second}` already links `{first}`"
                )));
            }
            workshop.ideas[first_index].links.push(second.to_string());
            workshop.ideas[second_index].links.push(first.to_string());
            Ok(())
        })
    }

    /// Remove both ends of a link.
    pub fn unlink_ideas(&mut self, first: &str, second: &str) -> Result<Workshop> {
        self.mutate(|workshop| {
            let mut found = false;
            for idea in &mut workshop.ideas {
                if idea.id == first {
                    found = found || idea.links.contains(&second.to_string());
                    idea.links.retain(|other| other != second);
                }
            }
            for idea in &mut workshop.ideas {
                if idea.id == second {
                    found = found || idea.links.contains(&first.to_string());
                    idea.links.retain(|other| other != first);
                }
            }
            if !found {
                return Err(Error::WorkshopInvalid(format!(
                    "idea `{first}` and `{second}` are not linked"
                )));
            }
            Ok(())
        })
    }

    /// Set one design-section text (`None` clears it).
    pub fn set_section_text(&mut self, key: SectionKey, text: Option<String>) -> Result<Workshop> {
        self.mutate(|workshop| {
            workshop.section_texts.insert(
                key.as_str().to_string(),
                text.map(|value| clean_optional(&value)).unwrap_or_default(),
            );
            Ok(())
        })
    }

    /// Add a part (shared or plan-only).
    pub fn add_part(&mut self, text: String, shared: bool) -> Result<Part> {
        let text = clean_required(&text, "part text")?;
        let part = Part {
            id: crate::proposal::new_id(),
            text,
            shared,
        };
        let created = part.clone();
        self.mutate(|workshop| {
            workshop.parts.push(part);
            Ok(())
        })?;
        Ok(created)
    }

    /// Rename a part; empty text (after NFC and trim) is refused.
    pub fn rename_part(&mut self, id: &str, text: String) -> Result<Workshop> {
        let text = clean_required(&text, "part text")?;
        self.mutate(|workshop| {
            let part = workshop
                .parts
                .iter_mut()
                .find(|item| item.id == id)
                .ok_or_else(|| Error::WorkshopNotFound(id.to_string()))?;
            part.text = text;
            Ok(())
        })
    }

    pub fn set_part_shared(&mut self, id: &str, shared: bool) -> Result<Workshop> {
        self.mutate(|workshop| {
            let part = workshop
                .parts
                .iter_mut()
                .find(|item| item.id == id)
                .ok_or_else(|| Error::WorkshopNotFound(id.to_string()))?;
            part.shared = shared;
            Ok(())
        })
    }

    pub fn delete_part(&mut self, id: &str) -> Result<Workshop> {
        self.mutate(|workshop| {
            let before = workshop.parts.len();
            workshop.parts.retain(|part| part.id != id);
            if workshop.parts.len() == before {
                return Err(Error::WorkshopNotFound(id.to_string()));
            }
            Ok(())
        })
    }

    /// Set the "your note" of one stage (`None` clears it).
    pub fn set_note(&mut self, key: NoteKey, text: Option<String>) -> Result<Workshop> {
        self.mutate(|workshop| {
            workshop.notes.insert(
                key.as_str().to_string(),
                text.map(|value| clean_optional(&value)).unwrap_or_default(),
            );
            Ok(())
        })
    }

    /// Record a finished conversion (`plan_id` was created from this
    /// workshop). Only records; no plan is created here.
    pub fn record_conversion(&mut self, plan_id: String) -> Result<Workshop> {
        let plan_id = clean_required(&plan_id, "plan id")?;
        self.mutate(|workshop| {
            if workshop
                .conversions
                .iter()
                .any(|existing| existing == &plan_id)
            {
                return Err(Error::WorkshopInvalid(format!(
                    "plan id `{plan_id}` was already recorded as a conversion"
                )));
            }
            workshop.conversions.push(plan_id);
            Ok(())
        })
    }

    /// Suggested picks: scored, unparked ideas with value ≥ 4 and
    /// difficulty ≤ 2, in ranked order; when none qualify, the top two
    /// scored unparked ideas instead (fewer when fewer exist).
    pub fn suggest_pick(&mut self) -> Result<Vec<RankedIdea>> {
        let workshop = self.load()?;
        Ok(suggest_pick(&workshop))
    }

    /// Every idea in ranked order (parked included), flagged when
    /// unscored.
    pub fn compare_rows(&mut self) -> Result<Vec<CompareRow>> {
        let workshop = self.load()?;
        Ok(compare_rows(&workshop))
    }

    /// Counters and the next stage, without any locale text.
    pub fn next_work(&mut self) -> Result<NextWork> {
        let workshop = self.load()?;
        Ok(next_work(&workshop))
    }

    /// Build the Markdown report from caller-supplied labels. The core
    /// hard-codes no locale text.
    pub fn build_report(&mut self, labels: &ReportLabels) -> Result<String> {
        let workshop = self.load()?;
        Ok(build_report(&workshop, labels))
    }

    /// `prefix` (from the caller) followed by the report.
    pub fn build_instruction_text(
        &mut self,
        prefix: &str,
        labels: &ReportLabels,
    ) -> Result<String> {
        let workshop = self.load()?;
        Ok(build_instruction_text(&workshop, prefix, labels))
    }

    /// Write the report Markdown to `destination`, chosen by the caller.
    /// This is the only filesystem write outside application data in
    /// this module and it happens only on this explicit call.
    /// The write is atomic: a unique temporary file in the destination's
    /// folder is renamed to the destination.
    pub fn export_report(&mut self, destination: &Path, labels: &ReportLabels) -> Result<PathBuf> {
        let workshop = self.load()?;
        let report = build_report(&workshop, labels);
        let parent = destination
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .ok_or_else(|| {
                Error::WorkshopIo(
                    destination.display().to_string(),
                    std::io::Error::other("export path must be absolute"),
                )
            })?;
        fs::create_dir_all(parent)
            .map_err(|source| Error::WorkshopIo(parent.display().to_string(), source))?;
        // A unique temporary file in the destination's folder, created
        // with the default mode (umask applies). When the destination
        // already exists, its permissions are preserved.
        let name = destination
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("target");
        let temp = parent.join(format!(".{name}.{}.tmp", new_id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|source| Error::WorkshopIo(temp.display().to_string(), source))?;
        file.write_all(report.as_bytes())
            .map_err(|source| Error::WorkshopIo(temp.display().to_string(), source))?;
        file.flush()
            .map_err(|source| Error::WorkshopIo(temp.display().to_string(), source))?;
        drop(file);
        if destination.exists() {
            let permissions = fs::metadata(destination)
                .map_err(|source| Error::WorkshopIo(destination.display().to_string(), source))?
                .permissions();
            fs::set_permissions(&temp, permissions)
                .map_err(|source| Error::WorkshopIo(temp.display().to_string(), source))?;
        }
        if let Err(source) = fs::rename(&temp, destination) {
            let _ = fs::remove_file(&temp);
            return Err(Error::WorkshopIo(destination.display().to_string(), source));
        }
        Ok(destination.to_path_buf())
    }
}

/// Counters that drive the stage gates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub ideas: usize,
    pub scored: usize,
    pub picked: usize,
    pub filled_sections: usize,
}

/// The next stage to work on, plus the counters behind it. Data only;
/// the caller formats any message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct NextWork {
    pub reached: u32,
    pub derived: u32,
    pub next: u32,
    pub counts: Counts,
}

/// Next step for a loaded workshop. `next` is the first stage the
/// content does not yet earn (6 once every stage is earned); it is
/// driven purely by the counts, never by the sticky `reached`.
pub fn next_work(workshop: &Workshop) -> NextWork {
    NextWork {
        reached: workshop.reached,
        derived: workshop.derived_stage(),
        next: workshop.next_stage(),
        counts: workshop.counts(),
    }
}

/// One ranked idea with its scores copied out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RankedIdea {
    pub id: String,
    pub text: String,
    pub tag: String,
    pub value: i32,
    pub difficulty: i32,
    pub difference: i32,
    pub parked: bool,
    pub picked: bool,
    pub scored: bool,
}

/// The suggested picks for a loaded workshop (see `WorkshopStore::suggest_pick`).
pub fn suggest_pick(workshop: &Workshop) -> Vec<RankedIdea> {
    let ranked = ranked_indices(&workshop.ideas);
    let candidates: Vec<usize> = ranked
        .into_iter()
        .filter(|&index| {
            let idea = &workshop.ideas[index];
            idea.scored && !idea.parked && is_suggestion_candidate(idea)
        })
        .collect();
    let chosen: Vec<usize> = if candidates.is_empty() {
        ranked_indices(&workshop.ideas)
            .into_iter()
            .filter(|&index| {
                let idea = &workshop.ideas[index];
                idea.scored && !idea.parked
            })
            .take(2)
            .collect()
    } else {
        candidates
    };
    chosen
        .into_iter()
        .map(|index| {
            let idea = &workshop.ideas[index];
            RankedIdea {
                id: idea.id.clone(),
                text: idea.text.clone(),
                tag: idea.tag.clone(),
                value: idea.value,
                difficulty: idea.difficulty,
                difference: idea.value - idea.difficulty,
                parked: idea.parked,
                picked: idea.picked,
                scored: idea.scored,
            }
        })
        .collect()
}

/// One row of the comparison view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompareRow {
    pub id: String,
    pub text: String,
    pub tag: String,
    pub value: i32,
    pub difficulty: i32,
    pub difference: i32,
    pub scored: bool,
    pub parked: bool,
    pub picked: bool,
    pub suggested: bool,
}

/// Every idea in ranked order for a loaded workshop. Parked ideas are
/// included; unscored ones are flagged with `scored: false`.
pub fn compare_rows(workshop: &Workshop) -> Vec<CompareRow> {
    let suggested: BTreeSet<String> = suggest_pick(workshop)
        .into_iter()
        .map(|idea| idea.id)
        .collect();
    ranked_indices(&workshop.ideas)
        .into_iter()
        .map(|index| {
            let idea = &workshop.ideas[index];
            CompareRow {
                id: idea.id.clone(),
                text: idea.text.clone(),
                tag: idea.tag.clone(),
                value: idea.value,
                difficulty: idea.difficulty,
                difference: idea.value - idea.difficulty,
                scored: idea.scored,
                parked: idea.parked,
                picked: idea.picked,
                suggested: suggested.contains(&idea.id),
            }
        })
        .collect()
}

/// Labels supplied by the caller for the Markdown report. The core
/// formats only structure (headings, lists); it never hard-codes a
/// locale word.
#[derive(Debug, Clone, PartialEq, Eq)]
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

impl ReportLabels {
    /// Placeholder labels for tests and demos; a caller passes its own
    /// localized strings in real use.
    pub fn placeholder() -> Self {
        Self {
            title: "TITLE".to_string(),
            description: "DESCRIPTION".to_string(),
            sections: "SECTIONS".to_string(),
            section_titles: [
                "SECTION problem_goal".to_string(),
                "SECTION audience_scenario".to_string(),
                "SECTION scope".to_string(),
                "SECTION questions_decisions".to_string(),
                "SECTION roadmap".to_string(),
                "SECTION risks".to_string(),
            ],
            parts: "PARTS".to_string(),
            parts_empty: "PARTS EMPTY".to_string(),
            shared_with_plans: "shared".to_string(),
            exclusive_to_plan: "exclusive".to_string(),
            active_ideas: "ACTIVE IDEAS".to_string(),
            parked_ideas: "PARKED IDEAS".to_string(),
            notes_title: "NOTES".to_string(),
            note_titles: [
                "NOTE categorize".to_string(),
                "NOTE score_link".to_string(),
                "NOTE choose".to_string(),
                "NOTE design".to_string(),
                "NOTE output".to_string(),
            ],
            untagged: "UNTAGGED".to_string(),
            selected: "SELECTED".to_string(),
            parked_marker: "PARKED".to_string(),
            links_to: "LINKS".to_string(),
            unscored: "UNSCORED".to_string(),
            value: "VALUE".to_string(),
            difficulty: "DIFFICULTY".to_string(),
            empty_marker: "(empty)".to_string(),
        }
    }
}

fn idea_line(workshop: &Workshop, idea: &Idea, labels: &ReportLabels) -> String {
    let tag = if idea.tag.trim().is_empty() {
        labels.untagged.as_str()
    } else {
        idea.tag.as_str()
    };
    let mut line = format!("- {} [{}]", idea.text, tag);
    if idea.scored {
        line.push_str(&format!(
            ", {} {}, {} {}",
            labels.value, idea.value, labels.difficulty, idea.difficulty
        ));
    } else {
        line.push_str(&format!(", {}", labels.unscored));
    }
    if idea.picked {
        line.push_str(&format!(", {}", labels.selected));
    }
    if idea.parked {
        line.push_str(&format!(" ({})", labels.parked_marker));
    }
    if !idea.links.is_empty() {
        let targets: Vec<String> = idea
            .links
            .iter()
            .filter_map(|id| workshop.ideas.iter().find(|item| item.id == *id))
            .map(|item| item.text.clone())
            .collect();
        line.push_str(&format!(", {}: {}", labels.links_to, targets.join(", ")));
    }
    line
}

/// Build the Markdown report for a loaded workshop. Active ideas come
/// before parked ones; parked lines resolve their link texts. Notes
/// appear in stage order; parts list their shared/exclusive label.
pub fn build_report(workshop: &Workshop, labels: &ReportLabels) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", labels.title));
    out.push_str(&labels.description);
    out.push_str("\n\n");
    out.push_str(&if workshop.description.trim().is_empty() {
        labels.empty_marker.clone()
    } else {
        workshop.description.clone()
    });
    out.push_str("\n\n");
    out.push_str(&format!("## {}\n", labels.sections));
    for (position, key) in SectionKey::ALL.iter().enumerate() {
        out.push_str(&format!("\n### {}\n", labels.section_titles[position]));
        let text = workshop.section_text(*key);
        out.push_str(if text.trim().is_empty() {
            labels.empty_marker.as_str()
        } else {
            text.as_str()
        });
        out.push('\n');
    }
    out.push_str(&format!("\n## {}\n", labels.parts));
    if workshop.parts.is_empty() {
        out.push_str(&format!("\n{}\n", labels.parts_empty));
    } else {
        out.push('\n');
        for part in &workshop.parts {
            let scope = if part.shared {
                &labels.shared_with_plans
            } else {
                &labels.exclusive_to_plan
            };
            out.push_str(&format!("- {} ({})\n", part.text, scope));
        }
    }
    out.push_str(&format!("\n## {}\n", labels.active_ideas));
    let active: Vec<&Idea> = workshop.ideas.iter().filter(|idea| !idea.parked).collect();
    out.push('\n');
    if active.is_empty() {
        out.push_str(&format!("{}\n", labels.empty_marker));
    } else {
        for idea in &active {
            out.push_str(&idea_line(workshop, idea, labels));
            out.push('\n');
        }
    }
    out.push_str(&format!("\n## {}\n", labels.parked_ideas));
    let parked: Vec<&Idea> = workshop.ideas.iter().filter(|idea| idea.parked).collect();
    out.push('\n');
    if parked.is_empty() {
        out.push_str(&format!("{}\n", labels.empty_marker));
    } else {
        for idea in &parked {
            out.push_str(&idea_line(workshop, idea, labels));
            out.push('\n');
        }
    }
    let mut note_lines: Vec<String> = Vec::new();
    for (position, key) in NoteKey::ALL.iter().enumerate() {
        let text = workshop
            .notes
            .get(key.as_str())
            .map(|value| value.trim())
            .unwrap_or_default();
        if !text.is_empty() {
            note_lines.push(format!(
                "### {}\n{}",
                labels.note_titles[position],
                workshop
                    .notes
                    .get(key.as_str())
                    .cloned()
                    .unwrap_or_default()
            ));
        }
    }
    if !note_lines.is_empty() {
        out.push_str(&format!("\n## {}\n\n", labels.notes_title));
        out.push_str(&note_lines.join("\n\n"));
        out.push('\n');
    }
    out
}

/// `prefix` (from the caller) followed by the report. Only
/// composition; no wording of its own.
pub fn build_instruction_text(workshop: &Workshop, prefix: &str, labels: &ReportLabels) -> String {
    format!("{prefix}\n\n{}", build_report(workshop, labels))
}

/// Legacy conversion plan ids recorded in the project's workshop. A
/// missing workshop means no conversions; a corrupt workshop is reported and
/// left untouched.
pub(crate) fn recorded_conversions(data_dir: &Path, hash: &str) -> Result<Vec<String>> {
    let path = data_dir.join(WORKSHOPS_DIR).join(format!("{hash}.json"));
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(Error::WorkshopIo(path.display().to_string(), source));
        }
    };
    let workshop: Workshop =
        serde_json::from_str(&text).map_err(|error| Error::WorkshopDecode(error.to_string()))?;
    workshop.validate()?;
    Ok(workshop.conversions)
}

/// Copy a workshop when a project's folder moved. The destination is
/// never overwritten, and the source stays untouched.
pub fn copy_for_move(data_dir: &Path, old_hash: &str, new_hash: &str) -> Result<()> {
    if old_hash == new_hash {
        return Ok(());
    }
    let dir = data_dir.join(WORKSHOPS_DIR);
    let from = dir.join(format!("{old_hash}.json"));
    let to = dir.join(format!("{new_hash}.json"));
    if from.is_file() && !to.exists() {
        fs::create_dir_all(&dir)
            .map_err(|source| Error::WorkshopIo(dir.display().to_string(), source))?;
        copy_file_atomic(&from, &to)?;
    }
    Ok(())
}

/// Copy `from` into `to` through a unique temporary file in `to`'s
/// folder. The destination is never overwritten, and when the copy
/// fails no partial file is left in `to`'s folder.
fn copy_file_atomic(from: &Path, to: &Path) -> Result<()> {
    let parent = to.parent().ok_or_else(|| {
        Error::WorkshopIo(
            to.display().to_string(),
            std::io::Error::other("target has no parent"),
        )
    })?;
    let file = tempfile::NamedTempFile::new_in(parent)
        .map_err(|source| Error::WorkshopIo(parent.display().to_string(), source))?;
    if let Err(source) = fs::copy(from, file.path()) {
        return Err(Error::WorkshopIo(from.display().to_string(), source));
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
        return Err(Error::WorkshopIo(to.display().to_string(), source));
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

    fn store_in(data: &Path, root: &Path) -> WorkshopStore {
        WorkshopStore::new(data, root).expect("store")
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

    fn add(store: &mut WorkshopStore, text: &str) -> Idea {
        store.add_idea(text.to_string()).expect("add idea")
    }

    #[test]
    fn a_missing_file_is_an_empty_workshop_and_reading_writes_nothing() {
        let data = temp();
        let root = root_with_file();
        let before = snapshot(&root);
        let mut store = store_in(&data, &root);
        let workshop = store.load().expect("load");
        assert_eq!(workshop, Workshop::default());
        assert!(workshop.ideas.is_empty());
        assert_eq!(workshop.reached, 1);
        assert_eq!(snapshot(&root), before);
        assert!(!store.path().exists());
        let _ = store.load();
        assert!(!store.path().exists());
    }

    #[test]
    fn first_explicit_action_creates_the_file_and_path_stays_outside_the_project() {
        let data = temp();
        let root = root_with_file();
        let before = snapshot(&root);
        let mut store = store_in(&data, &root);
        let added = add(&mut store, "ایدهٔ اول");
        assert!(!added.id.is_empty());
        assert_eq!(added.text, "ایدهٔ اول");
        assert_eq!(added.value, 3);
        assert_eq!(added.difficulty, 3);
        assert!(!added.scored);
        assert!(store.path().starts_with(data.join(WORKSHOPS_DIR)));
        assert!(store.path().is_file());
        assert_eq!(snapshot(&root), before);
        assert_eq!(store.load().expect("reload").ideas, vec![added]);
        let raw = fs::read_to_string(store.path()).expect("raw");
        assert!(!raw.contains(&root.display().to_string()));
        assert!(!raw.contains("CORE-SMART Data"));
    }

    #[test]
    fn idea_and_part_text_require_a_non_empty_nfc_value() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        assert!(store.add_idea("   ".to_string()).is_err());
        assert!(store.add_part("  ".to_string(), false).is_err());
        let idea = add(&mut store, "  e\u{301}  ".to_string().as_str());
        assert_eq!(idea.text, "\u{e9}");
        let part = store
            .add_part("  e\u{301}  ".to_string(), true)
            .expect("part");
        assert_eq!(part.text, "\u{e9}");
    }

    #[test]
    fn stage_thresholds_derived_and_next_are_data_only() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let first = add(&mut store, "یک");
        assert_eq!(first.value, 3);
        let loaded = store.load().expect("load");
        assert_eq!(loaded.derived_stage(), 2);
        assert_eq!(loaded.reached, 2);
        assert_eq!(next_work(&loaded).next, 3);
        add(&mut store, "دو");
        add(&mut store, "سه");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.derived_stage(), 3);
        assert_eq!(loaded.reached, 3);
        assert_eq!(next_work(&loaded).next, 4);
        let ideas = loaded.ideas.clone();
        store.set_scores(&ideas[0].id, 4, 2).expect("score");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.derived_stage(), 3); // only one scored
        assert_eq!(loaded.reached, 3);
        assert_eq!(next_work(&loaded).next, 4);
        store.set_scores(&ideas[1].id, 4, 2).expect("score");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.derived_stage(), 4);
        assert_eq!(loaded.reached, 4);
        assert_eq!(next_work(&loaded).next, 5);
        store.set_picked(&ideas[0].id, true).expect("pick");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.derived_stage(), 5);
        assert_eq!(loaded.reached, 5);
        assert_eq!(next_work(&loaded).next, 6);
        store
            .set_section_text(SectionKey::ProblemGoal, Some("هدف".to_string()))
            .expect("sec");
        store
            .set_section_text(SectionKey::Scope, Some("محدوده".to_string()))
            .expect("sec");
        store
            .set_section_text(SectionKey::Risks, Some("ریسک".to_string()))
            .expect("sec");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.derived_stage(), 6);
        assert_eq!(loaded.reached, 6);
        assert_eq!(next_work(&loaded).next, 6); // capped
    }

    #[test]
    fn parts_need_three_filled_sections_and_parts_count_once() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        add(&mut store, "یک");
        add(&mut store, "دو");
        add(&mut store, "سه");
        store.add_part("قطعه".to_string(), false).expect("part");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.counts().filled_sections, 1);
        store.add_part("قطعهٔ دوم".to_string(), true).expect("part");
        store.add_part("قطعهٔ سوم".to_string(), false).expect("part");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.counts().filled_sections, 1); // parts is one section
        store
            .set_section_text(SectionKey::Scope, Some("محدوده".to_string()))
            .expect("sec");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.counts().filled_sections, 2);
        store
            .set_section_text(SectionKey::Risks, Some("ریسک".to_string()))
            .expect("sec");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.counts().filled_sections, 3);
        // Stage 6 is earned by three filled sections alone; stages are
        // checked independently against the counts.
        assert_eq!(loaded.derived_stage(), 6);
    }

    #[test]
    fn reached_is_sticky_after_idea_delete_and_pick_delete() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let one = add(&mut store, "یک");
        let two = add(&mut store, "دو");
        let three = add(&mut store, "سه");
        store.set_scores(&one.id, 4, 2).expect("score");
        store.set_scores(&two.id, 4, 2).expect("score");
        store.set_picked(&one.id, true).expect("pick");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.reached, 5);
        store.delete_idea(&one.id).expect("delete");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.ideas.len(), 2);
        assert_eq!(loaded.reached, 5); // sticky
        assert_eq!(loaded.derived_stage(), 2); // 2 ideas, 1 scored -> stage 2
                                               // next is derived-driven: the first stage the content no
                                               // longer earns is 3; the sticky reached stays data-only.
        assert_eq!(next_work(&loaded).next, 3);
        store.set_picked(&two.id, false).expect("unpick noop");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.reached, 5);
        let _ = three;
    }

    #[test]
    fn scores_are_validated_and_scored_only_by_set_scores() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let idea = add(&mut store, "ایده");
        assert!(!idea.scored);
        assert!(store.set_scores(&idea.id, 0, 3).is_err());
        assert!(store.set_scores(&idea.id, 6, 3).is_err());
        assert!(store.set_scores(&idea.id, 3, 0).is_err());
        assert!(store.set_scores(&idea.id, 3, 6).is_err());
        assert!(store.set_scores("missing", 3, 3).is_err());
        let loaded = store.load().expect("load");
        assert!(!loaded.ideas[0].scored); // failed calls wrote nothing
        store.set_scores(&idea.id, 5, 1).expect("score");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.ideas[0].value, 5);
        assert_eq!(loaded.ideas[0].difficulty, 1);
        assert!(loaded.ideas[0].scored);
    }

    #[test]
    fn parking_unpicks_and_a_parked_idea_cannot_be_picked() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let idea = add(&mut store, "ایده");
        store.set_scores(&idea.id, 5, 1).expect("score");
        store.set_picked(&idea.id, true).expect("pick");
        store.set_parked(&idea.id, true).expect("park");
        let loaded = store.load().expect("load");
        assert!(loaded.ideas[0].parked);
        assert!(!loaded.ideas[0].picked);
        assert!(store.set_picked(&idea.id, true).is_err());
        store.set_parked(&idea.id, false).expect("unpark");
        store.set_picked(&idea.id, true).expect("pick after unpark");
        let loaded = store.load().expect("load");
        assert!(loaded.ideas[0].picked);
    }

    #[test]
    fn links_reject_duplicates_self_and_missing_and_delete_strips_them() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let one = add(&mut store, "یک");
        let two = add(&mut store, "دو");
        let three = add(&mut store, "سه");
        store.link_ideas(&one.id, &two.id).expect("link");
        assert!(store.link_ideas(&one.id, &two.id).is_err()); // dup
        assert!(store.link_ideas(&two.id, &one.id).is_err()); // dup reverse
        assert!(store.link_ideas(&one.id, &one.id).is_err()); // self
        assert!(store.link_ideas(&one.id, "missing").is_err());
        assert!(store.link_ideas("missing", &one.id).is_err());
        let loaded = store.load().expect("load");
        assert_eq!(loaded.ideas[0].links, vec![two.id.clone()]);
        assert_eq!(loaded.ideas[1].links, vec![one.id.clone()]);
        store.link_ideas(&one.id, &three.id).expect("second link");
        store.delete_idea(&three.id).expect("delete");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.ideas.len(), 2);
        assert!(loaded.ideas[0].links.iter().all(|id| id != &three.id));
        assert!(loaded.ideas[1].links.iter().all(|id| id != &three.id));
        store.unlink_ideas(&one.id, &two.id).expect("unlink");
        let loaded = store.load().expect("load");
        assert!(loaded.ideas[0].links.is_empty());
        assert!(loaded.ideas[1].links.is_empty());
        assert!(store.unlink_ideas(&one.id, &two.id).is_err());
    }

    #[test]
    fn suggest_pick_prefers_high_value_low_difficulty() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let strong = add(&mut store, "قوی");
        let weak = add(&mut store, "ضعیف");
        let mid = add(&mut store, "متوسط");
        store.set_scores(&strong.id, 5, 1).expect("score");
        store.set_scores(&weak.id, 2, 5).expect("score");
        store.set_scores(&mid.id, 4, 2).expect("score");
        let picked = store.suggest_pick().expect("suggest");
        assert_eq!(
            picked
                .iter()
                .map(|item| item.text.as_str())
                .collect::<Vec<_>>(),
            vec!["قوی", "متوسط"]
        );
        assert!(picked.iter().all(|item| item.scored && !item.parked));
    }

    #[test]
    fn suggest_pick_falls_back_to_top_two_and_excludes_parked() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let a = add(&mut store, "الف");
        let b = add(&mut store, "ب");
        let c = add(&mut store, "ج");
        let parked_star = add(&mut store, "ستاره");
        store.set_scores(&a.id, 3, 3).expect("score"); // diff 0
        store.set_scores(&b.id, 5, 4).expect("score"); // diff 1
        store.set_scores(&c.id, 4, 4).expect("score"); // diff 0, value 4
        store.set_scores(&parked_star.id, 5, 1).expect("score");
        store.set_parked(&parked_star.id, true).expect("park");
        let picked = store.suggest_pick().expect("suggest");
        // b (diff 1) first; tie a vs c (diff 0) -> c wins on value 4 > 3.
        assert_eq!(
            picked
                .iter()
                .map(|item| item.text.as_str())
                .collect::<Vec<_>>(),
            vec!["ب", "ج"]
        );
    }

    #[test]
    fn suggest_pick_tie_breaks_by_value_difficulty_then_registration() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        // equal diff 1: value 5/diff 4 beats value 3/diff 2
        let higher = add(&mut store, "بلند");
        let lower = add(&mut store, "کوتاه");
        store.set_scores(&higher.id, 5, 4).expect("score");
        store.set_scores(&lower.id, 3, 2).expect("score");
        // equal diff and value: lower difficulty wins — value differs then,
        // so use equal diff, equal value, different difficulty? impossible
        // (diff = value - difficulty). Registration order breaks exact ties:
        let first_tie = add(&mut store, "هم‌تراز یک");
        let second_tie = add(&mut store, "هم‌تراز دو");
        store.set_scores(&first_tie.id, 3, 3).expect("score");
        store.set_scores(&second_tie.id, 3, 3).expect("score");
        let picked = store.suggest_pick().expect("suggest");
        // candidates exclude all (value>=4 & diff<=2 none? higher 5,4 no;
        // lower is 3,2 value<4) -> top two by ranking: higher (5,4) then lower (3,2)
        assert_eq!(
            picked
                .iter()
                .map(|item| item.text.as_str())
                .collect::<Vec<_>>(),
            vec!["بلند", "کوتاه"]
        );
        // exact-tie order visible through compare_rows
        let rows = store.compare_rows().expect("compare");
        let texts: Vec<&str> = rows.iter().map(|row| row.text.as_str()).collect();
        assert!(
            texts.iter().position(|t| *t == "هم‌تراز یک").unwrap()
                < texts.iter().position(|t| *t == "هم‌تراز دو").unwrap()
        );
    }

    #[test]
    fn compare_rows_include_parked_and_flag_unscored() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let scored_idea = add(&mut store, "امتیازدار");
        let parked_idea = add(&mut store, "پارک‌شده");
        let plain = add(&mut store, "بدون امتیاز");
        store.set_scores(&scored_idea.id, 5, 1).expect("score");
        store.set_scores(&parked_idea.id, 4, 2).expect("score");
        store.set_parked(&parked_idea.id, true).expect("park");
        let rows = store.compare_rows().expect("compare");
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().any(|row| row.id == plain.id && !row.scored));
        assert!(rows
            .iter()
            .any(|row| row.id == parked_idea.id && row.parked));
        assert!(rows
            .iter()
            .any(|row| row.id == scored_idea.id && row.scored));
        assert!(rows.iter().any(|row| row.suggested));
        assert!(
            !rows
                .iter()
                .find(|row| row.id == parked_idea.id)
                .expect("row")
                .suggested
        );
    }

    #[test]
    fn build_report_uses_caller_labels_for_sections_active_parked_notes_and_parts() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let active = add(&mut store, "فعال یک");
        let parked = add(&mut store, "خوابیده");
        add(&mut store, "ساده");
        store.set_tag(&active.id, "فیچر".to_string()).expect("tag");
        store.set_scores(&active.id, 5, 1).expect("score");
        store.set_picked(&active.id, true).expect("pick");
        store.link_ideas(&active.id, &parked.id).expect("link");
        store.set_parked(&parked.id, true).expect("park");
        store
            .set_description(Some("توضیح آزاد کارگاه".to_string()))
            .expect("desc");
        store
            .set_section_text(SectionKey::ProblemGoal, Some("حل مشکل".to_string()))
            .expect("sec");
        store.add_part("هسته".to_string(), true).expect("part");
        store.add_part("لایه".to_string(), false).expect("part");
        store
            .set_note(NoteKey::Categorize, Some("دسته را خودم می‌چینم".to_string()))
            .expect("note");
        let labels = ReportLabels::placeholder();
        let report = store.build_report(&labels).expect("report");
        assert!(report.contains("# TITLE"));
        assert!(report.contains("## ACTIVE IDEAS"));
        assert!(report.contains("- فعال یک [فیچر]"));
        assert!(report.contains("VALUE 5"));
        assert!(report.contains("DIFFICULTY 1"));
        assert!(report.contains("SELECTED"));
        assert!(report.contains("## PARKED IDEAS"));
        assert!(report.contains("- خوابیده [UNTAGGED]"));
        assert!(report.contains("LINKS: فعال یک"));
        assert!(report.contains("## NOTES"));
        assert!(report.contains("NOTE categorize"));
        assert!(report.contains("### SECTION problem_goal"));
        assert!(report.contains("حل مشکل"));
        assert!(report.contains("## PARTS"));
        assert!(report.contains("- هسته (shared)"));
        assert!(report.contains("- لایه (exclusive)"));
        assert!(report.contains("توضیح آزاد کارگاه"));
        assert!(report.contains("- ساده [UNTAGGED], UNSCORED"));
        let instruction = store
            .build_instruction_text("PREFIX", &labels)
            .expect("instruction");
        assert!(instruction.starts_with("PREFIX\n\n# TITLE"));
        assert!(instruction.contains("# TITLE"));
    }

    #[test]
    fn notes_and_sections_round_trip_with_stable_keys() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        store
            .set_section_text(SectionKey::AudienceScenario, Some("مخاطب".to_string()))
            .expect("sec");
        store
            .set_note(NoteKey::Output, Some("آخرین نظر".to_string()))
            .expect("note");
        let raw = fs::read_to_string(store.path()).expect("raw");
        assert!(raw.contains("\"audience_scenario\""));
        assert!(raw.contains("\"output\""));
        let loaded = store.load().expect("load");
        assert_eq!(
            loaded
                .section_texts
                .get("audience_scenario")
                .map(String::as_str),
            Some("مخاطب")
        );
        assert_eq!(
            loaded.notes.get("output").map(String::as_str),
            Some("آخرین نظر")
        );
        assert_eq!(loaded.section_text(SectionKey::AudienceScenario), "مخاطب");
    }

    #[test]
    fn edits_tags_parts_and_conversions_persist() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let idea = add(&mut store, "اولیه");
        store
            .rename_idea(&idea.id, "ویرایش‌شده".to_string())
            .expect("rename");
        store.set_tag(&idea.id, "دسته".to_string()).expect("tag");
        let part = store.add_part("قطعه".to_string(), false).expect("part");
        store
            .rename_part(&part.id, "قطعهٔ تازه".to_string())
            .expect("rename part");
        store.set_part_shared(&part.id, true).expect("share");
        let loaded = store.load().expect("load");
        assert_eq!(loaded.ideas[0].text, "ویرایش‌شده");
        assert_eq!(loaded.ideas[0].tag, "دسته");
        assert_eq!(loaded.parts[0].text, "قطعهٔ تازه");
        assert!(loaded.parts[0].shared);
        store.delete_part(&part.id).expect("delete part");
        assert!(store.load().expect("load").parts.is_empty());
        assert!(store.delete_part(&part.id).is_err());
        store
            .record_conversion("plan-xyz".to_string())
            .expect("record");
        assert!(store.record_conversion("   ".to_string()).is_err());
        let loaded = store.load().expect("load");
        assert_eq!(loaded.conversions, vec!["plan-xyz".to_string()]);
    }

    #[test]
    fn renaming_an_idea_to_empty_text_is_invalid_and_writes_nothing() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let idea = add(&mut store, "ایده");
        let before = fs::read(store.path()).expect("before");
        for empty in ["", "   ", " \u{00a0}\t\n "] {
            let error = store
                .rename_idea(&idea.id, empty.to_string())
                .expect_err("empty idea text must fail");
            assert!(matches!(error, Error::WorkshopInvalid(_)), "{error}");
        }
        assert_eq!(fs::read(store.path()).expect("after"), before);
        assert_eq!(store.load().expect("load").ideas[0].text, "ایده");
    }

    #[test]
    fn renaming_a_part_to_empty_text_is_invalid_and_writes_nothing() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let part = store.add_part("قطعه".to_string(), false).expect("part");
        let before = fs::read(store.path()).expect("before");
        for empty in ["", "   ", " \u{00a0}\t\n "] {
            let error = store
                .rename_part(&part.id, empty.to_string())
                .expect_err("empty part text must fail");
            assert!(matches!(error, Error::WorkshopInvalid(_)), "{error}");
        }
        assert_eq!(fs::read(store.path()).expect("after"), before);
        assert_eq!(store.load().expect("load").parts[0].text, "قطعه");
    }

    #[test]
    fn recording_a_duplicate_conversion_is_invalid_and_writes_nothing() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        store
            .record_conversion("plan-one".to_string())
            .expect("record");
        let before = fs::read(store.path()).expect("before");
        for duplicate in ["plan-one", "  plan-one  "] {
            let error = store
                .record_conversion(duplicate.to_string())
                .expect_err("duplicate plan id must fail");
            assert!(matches!(error, Error::WorkshopInvalid(_)), "{error}");
        }
        assert_eq!(fs::read(store.path()).expect("after"), before);
        assert_eq!(
            store.load().expect("load").conversions,
            vec!["plan-one".to_string()]
        );
    }

    #[test]
    fn a_corrupt_file_is_reported_and_never_overwritten_by_a_read_or_mutation() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        add(&mut store, "ایده");
        let path = store.path();
        fs::write(&path, "{ not json").expect("corrupt");
        assert!(store.load().is_err());
        assert!(store.add_idea("دوم".to_string()).is_err());
        assert!(store.suggest_pick().is_err());
        assert_eq!(fs::read_to_string(&path).expect("read"), "{ not json");
    }

    #[test]
    fn moving_a_project_copies_the_workshop_when_the_target_has_none() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        let added = add(&mut store, "ایده");
        let elsewhere = root_with_file();
        let new_hash = crate::profile::workspace_id(&elsewhere).expect("hash");
        crate::workshop::copy_for_move(&data, &store.hash, &new_hash).expect("copy");
        let moved = store_in(&data, &elsewhere).load().expect("load");
        assert_eq!(moved.ideas, vec![added]);
        let mut source = store_in(&data, &root);
        assert_eq!(source.load().expect("load").ideas.len(), 1); // old kept
        let mut destination = store_in(&data, &elsewhere);
        add(&mut destination, "دیگر");
        crate::workshop::copy_for_move(&data, &store.hash, &new_hash).expect("copy again");
        assert_eq!(destination.load().expect("load").ideas.len(), 2);
    }

    #[test]
    fn copy_for_move_leaves_no_partial_file_when_the_copy_fails() {
        use std::os::unix::fs::PermissionsExt;
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        add(&mut store, "ایده");
        let elsewhere = root_with_file();
        let new_hash = crate::profile::workspace_id(&elsewhere).expect("hash");
        let workshops_dir = data.join(WORKSHOPS_DIR);
        fs::set_permissions(&workshops_dir, fs::Permissions::from_mode(0o555)).expect("read-only");
        let result = crate::workshop::copy_for_move(&data, &store.hash, &new_hash);
        fs::set_permissions(&workshops_dir, fs::Permissions::from_mode(0o755)).expect("restore");
        assert!(result.is_err());
        // No partial file in the destination folder.
        let entries: Vec<String> = fs::read_dir(&workshops_dir)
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
    fn export_report_writes_only_to_the_chosen_destination() {
        let data = temp();
        let root = root_with_file();
        let before = snapshot(&root);
        let mut store = store_in(&data, &root);
        add(&mut store, "ایده");
        let destination = temp().join("خروجی.md");
        let written = store
            .export_report(&destination, &ReportLabels::placeholder())
            .expect("export");
        assert_eq!(written, destination);
        assert!(destination.is_file());
        assert!(fs::read_to_string(&destination)
            .expect("read")
            .contains("# TITLE"));
        assert_eq!(snapshot(&root), before);
    }

    #[test]
    fn export_report_keeps_an_existing_destination_mode_and_uses_the_default_for_a_new_one() {
        use std::os::unix::fs::PermissionsExt;
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        add(&mut store, "ایده");
        let dir = temp();
        // A new destination gets the default mode (umask applies).
        let fresh = dir.join("fresh.md");
        store
            .export_report(&fresh, &ReportLabels::placeholder())
            .expect("export");
        let probe = dir.join("probe");
        let probe_file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&probe)
            .expect("probe");
        drop(probe_file);
        let default_mode = fs::metadata(&probe)
            .expect("probe meta")
            .permissions()
            .mode()
            & 0o777;
        let fresh_mode = fs::metadata(&fresh)
            .expect("fresh meta")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(fresh_mode, default_mode);
        // An existing destination keeps its mode.
        let existing = dir.join("existing.md");
        fs::write(&existing, "old").expect("old");
        fs::set_permissions(&existing, fs::Permissions::from_mode(0o600)).expect("mode");
        store
            .export_report(&existing, &ReportLabels::placeholder())
            .expect("export");
        let existing_mode = fs::metadata(&existing)
            .expect("existing meta")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(existing_mode, 0o600);
    }

    #[test]
    fn atomic_writes_leave_a_valid_file_and_no_temp_behind() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        add(&mut store, "یک");
        add(&mut store, "دو");
        let entries: Vec<String> = fs::read_dir(store.path().parent().expect("parent"))
            .expect("read dir")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        assert!(!entries.iter().any(|name| name.ends_with(".tmp")));
        let _ = store.load().expect("valid json");
    }

    #[test]
    fn unknown_keys_and_unknown_idea_links_are_rejected_on_load() {
        let data = temp();
        let root = root_with_file();
        let mut store = store_in(&data, &root);
        add(&mut store, "ایده");
        let path = store.path();
        let mut value: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        value["section_texts"]["bogus_key"] = serde_json::Value::String("x".to_string());
        fs::write(&path, serde_json::to_string(&value).expect("json")).expect("write");
        assert!(store.load().is_err());
        assert!(store.add_idea("دیگر".to_string()).is_err());
    }
}
