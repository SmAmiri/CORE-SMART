//! Read-only project dashboard projection: plan → section → task → point.
//!
//! The dashboard walks the control chain a project already keeps in its own
//! files. Every level comes from a manifest binding with a stable English id;
//! the kernel knows no project, language or file name. Building the view only
//! reads files (ADR-0005, ADR-0006). The rules are recorded in ADR-0029.
//!
//! Binding ids (all optional; a missing one is reported, never invented):
//!
//! | id | kind | meaning |
//! |---|---|---|
//! | `plans` | table | plans the project keeps as valid and trackable |
//! | `current-plan` | field | the plan in force |
//! | `sections` | table | sections of the current plan, `title`/`status` columns |
//! | `current-section` | field | the section in force |
//! | `tasks` | table | tasks of the **current section** |
//! | `current-task` | field | the task in force |
//! | `current-point` | file | where execution of the current task stands |

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::field;
use crate::frontmatter;
use crate::manifest::{Binding, Manifest};
use crate::paths::{resolve_bindings, ResolvedBinding};
use crate::table::{self, ParsedTable};
use crate::unicode::nfc;

pub const PLANS: &str = "plans";
pub const CURRENT_PLAN: &str = "current-plan";
pub const SECTIONS: &str = "sections";
pub const CURRENT_SECTION: &str = "current-section";
pub const TASKS: &str = "tasks";
pub const CURRENT_TASK: &str = "current-task";
pub const CURRENT_POINT: &str = "current-point";

/// Stable state codes, also used as Fluent key suffixes by UI layers.
pub const STATE_VALID: &str = "valid";
pub const STATE_MISSING_BINDING: &str = "missing-binding";
pub const STATE_MISSING_FILE: &str = "missing-file";
pub const STATE_MISSING_FIELD: &str = "missing-field";
pub const STATE_MISSING_TABLE: &str = "missing-table";
pub const STATE_WRONG_KIND: &str = "wrong-kind";
pub const STATE_EMPTY: &str = "empty";

/// Diagnostic codes for the whole view.
pub const AMBIGUOUS_CURRENT: &str = "ambiguous-current";
pub const UNMATCHED_CURRENT: &str = "unmatched-current";
pub const AMBIGUOUS_REFERENCE: &str = "ambiguous-reference";

/// Maximum number of Markdown files scanned to resolve `[[wiki links]]`.
const MAX_SCAN: usize = 5000;

/// One `Label: value` level, such as the current plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldLevel {
    pub binding: String,
    pub relative: String,
    pub value: Option<String>,
    pub date: Option<String>,
    pub state: String,
}

/// One table row in a level list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelRow {
    /// SHA-256 of the exact source row; stable under reordering.
    pub key: String,
    /// Zero-based data row index inside the table.
    pub row: usize,
    /// The mapped `id` cell when the project declares one.
    pub label: String,
    pub title: String,
    pub status: String,
    pub current: bool,
}

/// A table level, such as the sections of the current plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelList {
    pub binding: String,
    pub relative: String,
    pub date: Option<String>,
    pub state: String,
    pub rows: Vec<LevelRow>,
}

/// A file the current context points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatedFile {
    pub relative: String,
    /// `binding` for a file that feeds the dashboard, `reference` for a file
    /// or folder the context documents name.
    pub role: String,
    /// The binding id, or the binding whose text named this reference.
    pub source: String,
    pub is_folder: bool,
}

/// The complete dashboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DashboardView {
    pub plans: LevelList,
    pub current_plan: FieldLevel,
    pub sections: LevelList,
    pub current_section: FieldLevel,
    pub tasks: LevelList,
    /// Key of the section row the task list belongs to (the current section).
    pub tasks_section: Option<String>,
    pub current_task: FieldLevel,
    pub current_point: FieldLevel,
    pub related: Vec<RelatedFile>,
    pub diagnostics: Vec<String>,
}

fn file_date(text: &str) -> Option<String> {
    frontmatter::parse(text)
        .ok()
        .and_then(|front| front.get("date").map(str::to_string))
}

/// Normalise a title or value for comparison: no emphasis, NFC, single spaces.
fn comparable(text: &str) -> String {
    nfc(&field::strip_emphasis(text))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

struct Loaded<'a> {
    resolved: &'a ResolvedBinding,
    binding: &'a Binding,
    text: Option<String>,
}

fn load<'a>(
    by_id: &BTreeMap<&str, &'a ResolvedBinding>,
    manifest: &'a Manifest,
    id: &str,
) -> Option<Loaded<'a>> {
    let resolved = *by_id.get(id)?;
    let binding = manifest.bindings.get(id)?;
    let text = if resolved.exists && !resolved.is_folder {
        fs::read_to_string(&resolved.target).ok()
    } else {
        None
    };
    Some(Loaded {
        resolved,
        binding,
        text,
    })
}

fn missing_field(id: &str) -> FieldLevel {
    FieldLevel {
        binding: id.to_string(),
        relative: String::new(),
        value: None,
        date: None,
        state: STATE_MISSING_BINDING.to_string(),
    }
}

fn read_field(loaded: Option<&Loaded>, id: &str) -> FieldLevel {
    let Some(loaded) = loaded else {
        return missing_field(id);
    };
    let mut level = FieldLevel {
        binding: id.to_string(),
        relative: loaded.resolved.relative.clone(),
        value: None,
        date: None,
        state: STATE_VALID.to_string(),
    };
    let Some(text) = loaded.text.as_deref() else {
        level.state = STATE_MISSING_FILE.to_string();
        return level;
    };
    level.date = file_date(text);
    match loaded.binding.kind.as_str() {
        "field" => {
            let label = loaded.binding.label.clone().unwrap_or_default();
            let prefix = loaded.binding.match_.as_deref() == Some("prefix");
            match field::read(text, &label, prefix) {
                Some(value) if !value.is_empty() => level.value = Some(value),
                _ => level.state = STATE_MISSING_FIELD.to_string(),
            }
        }
        "file" => {
            if text.trim().is_empty() {
                level.state = STATE_EMPTY.to_string();
            }
        }
        _ => level.state = STATE_WRONG_KIND.to_string(),
    }
    level
}

fn select_table(tables: Vec<ParsedTable>, binding: &Binding) -> Option<ParsedTable> {
    if let Some(index) = binding.index {
        return tables.into_iter().nth(index);
    }
    let wanted: Vec<String> = binding
        .columns
        .as_ref()
        .map(|columns| columns.values().map(|value| nfc(value.trim())).collect())
        .unwrap_or_default();
    if wanted.is_empty() {
        return tables.into_iter().next();
    }
    tables.into_iter().find(|table| {
        let header: BTreeSet<String> = table
            .header
            .iter()
            .map(|cell| nfc(&field::strip_emphasis(cell)))
            .collect();
        wanted.iter().all(|name| header.contains(name))
    })
}

fn column(table: &ParsedTable, binding: &Binding, field_id: &str) -> Option<usize> {
    let header = binding.columns.as_ref()?.get(field_id)?;
    let wanted = nfc(header.trim());
    table
        .header
        .iter()
        .position(|cell| nfc(&field::strip_emphasis(cell)) == wanted)
}

fn read_list(loaded: Option<&Loaded>, id: &str) -> LevelList {
    let mut list = LevelList {
        binding: id.to_string(),
        relative: String::new(),
        date: None,
        state: STATE_MISSING_BINDING.to_string(),
        rows: Vec::new(),
    };
    let Some(loaded) = loaded else {
        return list;
    };
    list.relative = loaded.resolved.relative.clone();
    if loaded.binding.kind != "table" {
        list.state = STATE_WRONG_KIND.to_string();
        return list;
    }
    let Some(text) = loaded.text.as_deref() else {
        list.state = STATE_MISSING_FILE.to_string();
        return list;
    };
    list.date = file_date(text);
    let Some(parsed) = select_table(table::parse_all(text), loaded.binding) else {
        list.state = STATE_MISSING_TABLE.to_string();
        return list;
    };
    let title = column(&parsed, loaded.binding, "title");
    let status = column(&parsed, loaded.binding, "status");
    let label = column(&parsed, loaded.binding, "id");
    let Some(title) = title else {
        list.state = STATE_MISSING_TABLE.to_string();
        return list;
    };
    // Raw lines of the data rows, for stable row keys.
    let lines: Vec<&str> = text.lines().collect();
    let first_row_line = parsed.line + 1; // zero-based index of the first data row
    for (row, cells) in parsed.rows.iter().enumerate() {
        let cell = |index: Option<usize>| {
            index
                .and_then(|value| cells.get(value))
                .map(|value| field::strip_emphasis(value))
                .unwrap_or_default()
        };
        let raw = lines.get(first_row_line + row).copied().unwrap_or_default();
        list.rows.push(LevelRow {
            key: table::row_hash(raw),
            row,
            label: cell(label),
            title: cell(Some(title)),
            status: cell(status),
            current: false,
        });
    }
    list.state = if list.rows.is_empty() {
        STATE_EMPTY.to_string()
    } else {
        STATE_VALID.to_string()
    };
    list
}

/// Mark the one row whose title matches the current value. Zero or several
/// matches leave every row unmarked and report a diagnostic, never a guess.
fn mark_current(
    list: &mut LevelList,
    current: &FieldLevel,
    diagnostics: &mut Vec<String>,
) -> Option<String> {
    let value = comparable(current.value.as_deref()?);
    if value.is_empty() || list.rows.is_empty() {
        return None;
    }
    let exact: Vec<usize> = list
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| comparable(&row.title) == value)
        .map(|(index, _)| index)
        .collect();
    let matches = if exact.is_empty() {
        list.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                let title = comparable(&row.title);
                !title.is_empty() && (value.contains(&title) || title.contains(&value))
            })
            .map(|(index, _)| index)
            .collect()
    } else {
        exact
    };
    match matches.as_slice() {
        [one] => {
            list.rows[*one].current = true;
            Some(list.rows[*one].key.clone())
        }
        [] => {
            diagnostics.push(format!("{UNMATCHED_CURRENT}:{}", list.binding));
            None
        }
        _ => {
            diagnostics.push(format!("{AMBIGUOUS_CURRENT}:{}", list.binding));
            None
        }
    }
}

/// Inline code spans (`` `path` ``) and `[[wiki links]]` in a text.
fn references(text: &str) -> (Vec<String>, Vec<String>) {
    let mut code = Vec::new();
    let mut wiki = Vec::new();
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find('`') {
            let after = &rest[start + 1..];
            let Some(end) = after.find('`') else { break };
            code.push(after[..end].trim().to_string());
            rest = &after[end + 1..];
        }
        let mut rest = line;
        while let Some(start) = rest.find("[[") {
            let after = &rest[start + 2..];
            let Some(end) = after.find("]]") else { break };
            let target = after[..end].split(['|', '#']).next().unwrap_or("").trim();
            if !target.is_empty() {
                wiki.push(target.to_string());
            }
            rest = &after[end + 2..];
        }
    }
    (code, wiki)
}

fn looks_like_path(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('/')
        && !value.contains('\\')
        && !value.contains("..")
        && !value.contains("://")
        && (value.contains('/') || value.ends_with(".md"))
}

/// Resolve a relative reference inside the root, never following it outside.
fn inside(root: &Path, canonical_root: &Path, relative: &str) -> Option<PathBuf> {
    let trimmed = relative.trim_end_matches('/');
    let found = crate::unicode::find_path(root, trimmed)?;
    let canonical = found.canonicalize().ok()?;
    canonical.starts_with(canonical_root).then_some(found)
}

fn relative_of(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .map(|value| value.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default()
}

/// Markdown files by NFC stem, for `[[wiki link]]` resolution. Hidden
/// directories (`.git`, editor settings) are skipped.
fn markdown_by_stem(root: &Path) -> BTreeMap<String, Vec<PathBuf>> {
    let mut out: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    let mut seen = 0usize;
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file() && name.ends_with(".md") {
                seen += 1;
                if seen > MAX_SCAN {
                    return out;
                }
                let stem = nfc(name.trim_end_matches(".md"));
                out.entry(stem).or_default().push(path);
            }
        }
    }
    out
}

/// Build the dashboard from a manifest and the files it points at.
pub fn build(root: &Path, manifest: &Manifest) -> Result<DashboardView> {
    let resolved = resolve_bindings(root, manifest)?;
    let by_id: BTreeMap<&str, &ResolvedBinding> = resolved
        .iter()
        .map(|binding| (binding.id.as_str(), binding))
        .collect();
    let get = |id: &str| load(&by_id, manifest, id);

    let plans_loaded = get(PLANS);
    let plan_loaded = get(CURRENT_PLAN);
    let sections_loaded = get(SECTIONS);
    let section_loaded = get(CURRENT_SECTION);
    let tasks_loaded = get(TASKS);
    let task_loaded = get(CURRENT_TASK);
    let point_loaded = get(CURRENT_POINT);

    let mut diagnostics = Vec::new();

    let current_plan = read_field(plan_loaded.as_ref(), CURRENT_PLAN);
    let mut plans = read_list(plans_loaded.as_ref(), PLANS);
    // The plan in force may or may not be listed among the other valid plans;
    // only an existing match is marked and no diagnostic is raised otherwise.
    let mut ignored = Vec::new();
    mark_current(&mut plans, &current_plan, &mut ignored);

    let current_section = read_field(section_loaded.as_ref(), CURRENT_SECTION);
    let mut sections = read_list(sections_loaded.as_ref(), SECTIONS);
    let section_key = mark_current(&mut sections, &current_section, &mut diagnostics);

    let current_task = read_field(task_loaded.as_ref(), CURRENT_TASK);
    let mut tasks = read_list(tasks_loaded.as_ref(), TASKS);
    mark_current(&mut tasks, &current_task, &mut diagnostics);

    let current_point = read_field(point_loaded.as_ref(), CURRENT_POINT);

    // Related files: every file that feeds the dashboard, then the files and
    // folders the task and point documents name.
    let canonical_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut related: Vec<RelatedFile> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for loaded in [
        &plans_loaded,
        &plan_loaded,
        &sections_loaded,
        &section_loaded,
        &tasks_loaded,
        &task_loaded,
        &point_loaded,
    ]
    .into_iter()
    .flatten()
    {
        if loaded.resolved.exists && seen.insert(nfc(&loaded.resolved.relative)) {
            related.push(RelatedFile {
                relative: loaded.resolved.relative.clone(),
                role: "binding".to_string(),
                source: loaded.resolved.id.clone(),
                is_folder: loaded.resolved.is_folder,
            });
        }
    }

    let mut stems: Option<BTreeMap<String, Vec<PathBuf>>> = None;
    for loaded in [&tasks_loaded, &task_loaded, &point_loaded]
        .into_iter()
        .flatten()
    {
        let Some(text) = loaded.text.as_deref() else {
            continue;
        };
        let (code, wiki) = references(text);
        for value in code.into_iter().filter(|value| looks_like_path(value)) {
            let Some(found) = inside(root, &canonical_root, &value) else {
                continue;
            };
            let relative = relative_of(root, &found);
            if relative.is_empty() || !seen.insert(nfc(&relative)) {
                continue;
            }
            related.push(RelatedFile {
                relative,
                role: "reference".to_string(),
                source: loaded.resolved.id.clone(),
                is_folder: found.is_dir(),
            });
        }
        for name in wiki {
            let index = stems.get_or_insert_with(|| markdown_by_stem(root));
            let stem = nfc(name
                .rsplit('/')
                .next()
                .unwrap_or(&name)
                .trim_end_matches(".md"));
            match index.get(&stem).map(Vec::as_slice) {
                Some([one]) => {
                    let canonical = one.canonicalize().unwrap_or_else(|_| one.clone());
                    if !canonical.starts_with(&canonical_root) {
                        continue;
                    }
                    let relative = relative_of(root, one);
                    if seen.insert(nfc(&relative)) {
                        related.push(RelatedFile {
                            relative,
                            role: "reference".to_string(),
                            source: loaded.resolved.id.clone(),
                            is_folder: false,
                        });
                    }
                }
                Some(many) if many.len() > 1 => {
                    let code = format!("{AMBIGUOUS_REFERENCE}:{stem}");
                    if !diagnostics.contains(&code) {
                        diagnostics.push(code);
                    }
                }
                _ => {}
            }
        }
    }

    Ok(DashboardView {
        plans,
        current_plan,
        sections,
        current_section,
        tasks,
        tasks_section: section_key,
        current_task,
        current_point,
        related,
        diagnostics,
    })
}
