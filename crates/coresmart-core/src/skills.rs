//! Agent Skills loader (ADR-0008, ADR-0017).
//!
//! Skills are declarative Markdown files under CORE-SMART's data directory.
//! Only their instruction text is read; nothing in a skill is executed and no
//! arbitrary path is imported. Listing exposes name and description first;
//! the body is read only when one skill is loaded (progressive disclosure).

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::frontmatter::{self, FrontMatter};
use crate::manifest::is_valid_id;

pub const SKILLS_DIR: &str = "skills";
pub const SKILL_FILE: &str = "SKILL.md";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillSummary {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub instructions: String,
}

impl Skill {
    pub fn summary(&self) -> SkillSummary {
        SkillSummary {
            id: self.id.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
        }
    }
}

pub fn skills_path(data_dir: &Path) -> PathBuf {
    data_dir.join(SKILLS_DIR)
}

pub fn list(data_dir: &Path) -> Result<Vec<SkillSummary>> {
    let root = skills_path(data_dir);
    let entries = match fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(Error::SkillRead(SKILLS_DIR.to_string(), source)),
    };

    let mut ids = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| Error::SkillRead(SKILLS_DIR.to_string(), source))?;
        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        if is_valid_id(&id) {
            ids.push(id);
        }
    }
    ids.sort();

    let mut skills = Vec::new();
    for id in ids {
        if let Some(skill) = load(data_dir, &id)? {
            skills.push(skill.summary());
        }
    }
    Ok(skills)
}

pub fn load(data_dir: &Path, id: &str) -> Result<Option<Skill>> {
    if !is_valid_id(id) {
        return Err(Error::BadSkillId(id.to_string()));
    }
    let path = skills_path(data_dir).join(id).join(SKILL_FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(Error::SkillRead(id.to_string(), source)),
    };

    let front = frontmatter::parse(&text)?;
    let name = required(&front, id, "name")?;
    let description = required(&front, id, "description")?;
    let instructions = body(&text).trim().to_string();
    if instructions.is_empty() {
        return Err(Error::SkillInvalid {
            id: id.to_string(),
            reason: "instruction body must not be empty".to_string(),
        });
    }
    Ok(Some(Skill {
        id: id.to_string(),
        name,
        description,
        instructions,
    }))
}

fn required(front: &FrontMatter, id: &str, key: &str) -> Result<String> {
    front
        .get(key)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| Error::SkillInvalid {
            id: id.to_string(),
            reason: format!("{key} must not be empty"),
        })
}

fn body(text: &str) -> &str {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return text;
    };
    if first.trim() != "---" {
        return text;
    }
    let mut offset = first.len();
    for line in lines {
        let closed = line.trim() == "---" || line.trim() == "...";
        offset += line.len();
        if closed {
            break;
        }
    }
    text.get(offset..).unwrap_or("")
}
