//! Read-only workspace onboarding and binding diagnostics.
//!
//! Discovery lists candidate Markdown tables with relative paths and line
//! numbers. It never writes into the workspace, never follows symlinks and
//! never interprets free text as task data (ADR-0005, ADR-0006, ADR-0020).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::board::STATUS_FIELD;
use crate::error::Result;
use crate::manifest::{Binding, Manifest};
use crate::table::parse_all;
use crate::unicode::{find_path, nfc};

pub const CODE_MISSING_BINDING: &str = "missing-binding";
pub const CODE_MISSING_FILE: &str = "missing-file";
pub const CODE_AMBIGUOUS_HEADER: &str = "ambiguous-header";
pub const CODE_UNREADABLE_TABLE: &str = "unreadable-table";
pub const CODE_UNICODE_MISMATCH: &str = "unicode-mismatch";

pub const DEFAULT_MAX_FILES: usize = 2000;
pub const DEFAULT_MAX_BYTES: u64 = 2 * 1024 * 1024;
pub const DEFAULT_MAX_DEPTH: usize = 8;

const SKIP_DIRS: [&str; 3] = [".git", "node_modules", "target"];

/// Explicit ceilings for a bounded, read-only walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanLimits {
    pub max_files: usize,
    pub max_bytes: u64,
    pub max_depth: usize,
}

impl Default for ScanLimits {
    fn default() -> Self {
        Self {
            max_files: DEFAULT_MAX_FILES,
            max_bytes: DEFAULT_MAX_BYTES,
            max_depth: DEFAULT_MAX_DEPTH,
        }
    }
}

/// A stable diagnostic. Details are fixed tokens, never project content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub relative: String,
    pub line: usize,
    pub detail: &'static str,
}

/// One discovered Markdown table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableCandidate {
    pub relative: String,
    pub line: usize,
    pub ordinal: usize,
    pub headers: Vec<String>,
    pub rows: usize,
    pub bound: bool,
    pub status_hint: Option<String>,
    pub usable: bool,
    pub reasons: Vec<&'static str>,
    /// Advisory only; never preselects a table or a column.
    pub hints: CandidateHints,
}

/// One front-matter key discovered across the scanned Markdown files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontMatterCandidate {
    pub key: String,
    /// Number of files whose opening block carries this top-level key.
    pub files: usize,
    /// Advisory only; a status-like key sorts first and is never preselected.
    pub hinted: bool,
}

/// The complete read-only discovery report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardReport {
    pub has_manifest: bool,
    pub candidates: Vec<TableCandidate>,
    pub frontmatter: Vec<FrontMatterCandidate>,
    pub diagnostics: Vec<Diagnostic>,
    pub scanned_files: usize,
    pub truncated: bool,
}

fn collect_files(
    root: &Path,
    dir: &Path,
    limits: &ScanLimits,
    depth: usize,
    out: &mut Vec<(String, PathBuf)>,
    truncated: &mut bool,
    budget: &mut usize,
) -> Result<()> {
    if depth > limits.max_depth {
        *truncated = true;
        return Ok(());
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if file_type.is_dir() {
            if SKIP_DIRS.contains(&name.as_str()) || name.starts_with('.') {
                continue;
            }
            collect_files(root, &path, limits, depth + 1, out, truncated, budget)?;
            continue;
        }
        if !file_type.is_file() || *budget == 0 {
            if file_type.is_file() {
                *truncated = true;
            }
            continue;
        }
        *budget -= 1;
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if extension != "md" && extension != "markdown" {
            continue;
        }
        if fs::metadata(&path)
            .map(|metadata| metadata.len() > limits.max_bytes)
            .unwrap_or(true)
        {
            *truncated = true;
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace(char::from(92u8), "/");
        out.push((relative, path));
    }
    Ok(())
}

/// Advisory header vocabularies. English first, with common Persian words.
/// They only hint; they never select a table or a column (ADR-0026 clause 5).
pub const STATUS_WORDS: [&str; 11] = [
    "status",
    "state",
    "stage",
    "phase",
    "progress",
    "done",
    "وضعیت",
    "حالت",
    "مرحله",
    "پیشرفت",
    "وضع",
];
pub const TITLE_WORDS: [&str; 10] = [
    "title",
    "task",
    "name",
    "subject",
    "item",
    "عنوان",
    "کار",
    "وظیفه",
    "نام",
    "موضوع",
];
pub const ID_WORDS: [&str; 7] = ["id", "key", "code", "identifier", "شناسه", "کد", "شماره"];

fn normalized_word(header: &str) -> String {
    // NFC first, then drop combining marks so Persian ezafe forms such as
    // `مرحلهٔ` compare equal to `مرحله`.
    nfc(header)
        .trim()
        .to_lowercase()
        .chars()
        .filter(|value| {
            !matches!(
                value,
                '\u{64f}' | '\u{654}' | '\u{64e}' | '\u{651}' | '\u{652}'
            )
        })
        .collect()
}

fn matches_word(header: &str, words: &[&str]) -> bool {
    let value = normalized_word(header);
    let segments = value.split(|char: char| !char.is_alphanumeric());
    segments
        .filter(|segment| !segment.is_empty())
        .any(|segment| words.contains(&segment))
}

fn unique_match(headers: &[String], words: &[&str]) -> Option<String> {
    let matches: Vec<&String> = headers
        .iter()
        .filter(|header| matches_word(header, words))
        .collect();
    (matches.len() == 1).then(|| matches[0].clone())
}

/// Advisory hints for one table; empty fields mean "no suggestion".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CandidateHints {
    pub status: Option<String>,
    pub title: Option<String>,
    pub id: Option<String>,
}

impl CandidateHints {
    fn from_headers(headers: &[String]) -> Self {
        Self {
            status: unique_match(headers, &STATUS_WORDS),
            title: unique_match(headers, &TITLE_WORDS),
            id: unique_match(headers, &ID_WORDS),
        }
    }

    /// Higher ranks sort first; zero means no hint at all.
    pub fn rank(&self) -> u8 {
        let mut rank = 0;
        if self.status.is_some() {
            rank += 4;
        }
        if self.title.is_some() {
            rank += 2;
        }
        if self.id.is_some() {
            rank += 1;
        }
        rank
    }
}

fn canonical_status(header: &str) -> bool {
    header.eq_ignore_ascii_case(STATUS_FIELD)
}

fn duplicate_header(header: &[String]) -> bool {
    header.iter().enumerate().any(|(index, value)| {
        header
            .iter()
            .skip(index + 1)
            .any(|other| nfc(other) == nfc(value))
    })
}

fn bound_table(manifest: &Option<Manifest>, relative: &str, ordinal: usize) -> bool {
    let Some(manifest) = manifest else {
        return false;
    };
    manifest.bindings.values().any(|binding| {
        binding.kind == "table"
            && binding.columns.is_some()
            && binding.index.unwrap_or(0) == ordinal
            && binding
                .file
                .as_deref()
                .is_some_and(|file| nfc(file) == nfc(relative))
    })
}

fn declared_binding_diagnostics(
    manifest: &Option<Manifest>,
    root: &Path,
    out: &mut Vec<Diagnostic>,
) {
    let Some(manifest) = manifest else {
        out.push(Diagnostic {
            code: CODE_MISSING_BINDING,
            relative: String::new(),
            line: 0,
            detail: "manifest-absent",
        });
        return;
    };
    let tables: Vec<&Binding> = manifest
        .bindings
        .values()
        .filter(|binding| binding.kind == "table")
        .collect();
    if tables.is_empty() {
        out.push(Diagnostic {
            code: CODE_MISSING_BINDING,
            relative: String::new(),
            line: 0,
            detail: "no-table-binding",
        });
    }
    for binding in tables {
        let Some(declared) = binding.file.as_deref() else {
            continue;
        };
        if crate::paths::ensure_entity_path("onboard", declared).is_err() {
            continue;
        }
        match find_path(root, declared) {
            Some(found) if found.is_file() => {
                if !root.join(declared).is_file() {
                    out.push(Diagnostic {
                        code: CODE_UNICODE_MISMATCH,
                        relative: declared.to_string(),
                        line: 0,
                        detail: "nfc-path-differs",
                    });
                }
            }
            _ => out.push(Diagnostic {
                code: CODE_MISSING_FILE,
                relative: declared.to_string(),
                line: 0,
                detail: "declared-file-absent",
            }),
        }
    }
}

/// Discover candidate tables and binding gaps with explicit read limits.
pub fn scan_with(root: &Path, limits: &ScanLimits) -> Result<OnboardReport> {
    let manifest = Manifest::try_load(root)?;
    scan_with_manifest(root, limits, manifest)
}

/// Discover candidates against the manifest actually in force, which may be a
/// saved external profile. Read-only; never writes into the project.
pub fn scan_with_manifest(
    root: &Path,
    limits: &ScanLimits,
    manifest: Option<Manifest>,
) -> Result<OnboardReport> {
    let mut files = Vec::new();
    let mut truncated = false;
    let mut budget = limits.max_files;
    collect_files(
        root,
        root,
        limits,
        0,
        &mut files,
        &mut truncated,
        &mut budget,
    )?;
    files.sort_by(|left, right| left.0.cmp(&right.0));

    let mut diagnostics = Vec::new();
    let mut candidates = Vec::new();
    let mut front_keys: BTreeMap<String, usize> = BTreeMap::new();
    for (relative, path) in &files {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(_) => {
                diagnostics.push(Diagnostic {
                    code: CODE_UNREADABLE_TABLE,
                    relative: relative.clone(),
                    line: 0,
                    detail: "not-utf8",
                });
                continue;
            }
        };
        // Discovery only: an unclosed block is reported by the board, and a
        // file is counted once per distinct key.
        if let Ok(keys) = crate::frontmatter::keys(&text) {
            for key in keys.into_iter().collect::<BTreeSet<_>>() {
                *front_keys.entry(key).or_insert(0) += 1;
            }
        }
        for (ordinal, table) in parse_all(&text).into_iter().enumerate() {
            let ambiguous = duplicate_header(&table.header);
            let status_matches: Vec<&String> = table
                .header
                .iter()
                .filter(|header| canonical_status(header))
                .collect();
            let status_hint =
                (!ambiguous && status_matches.len() == 1).then(|| status_matches[0].clone());
            let bound = bound_table(&manifest, relative, ordinal);
            let mut reasons = Vec::new();
            if ambiguous {
                reasons.push("ambiguous-header");
                diagnostics.push(Diagnostic {
                    code: CODE_AMBIGUOUS_HEADER,
                    relative: relative.clone(),
                    line: table.line,
                    detail: "duplicate-header",
                });
            }
            if status_hint.is_some() {
                reasons.push("status-exact");
            } else if !ambiguous {
                reasons.push("status-absent");
            }
            if table.rows.is_empty() {
                reasons.push("empty");
            }
            reasons.push(if bound { "bound" } else { "unbound" });
            let usable = !ambiguous && !table.rows.is_empty();
            let hints = if ambiguous {
                CandidateHints::default()
            } else {
                CandidateHints::from_headers(&table.header)
            };
            candidates.push(TableCandidate {
                relative: relative.clone(),
                line: table.line,
                ordinal,
                headers: table.header,
                rows: table.rows.len(),
                bound,
                status_hint,
                usable,
                reasons,
                hints,
            });
        }
    }
    let mut frontmatter: Vec<FrontMatterCandidate> = front_keys
        .into_iter()
        .map(|(key, files)| FrontMatterCandidate {
            hinted: matches_word(&key, &STATUS_WORDS),
            key,
            files,
        })
        .collect();
    // Status-like keys first; every key stays visible and none is selected.
    frontmatter.sort_by(|left, right| {
        right
            .hinted
            .cmp(&left.hinted)
            .then_with(|| right.files.cmp(&left.files))
            .then_with(|| left.key.cmp(&right.key))
    });
    declared_binding_diagnostics(&manifest, root, &mut diagnostics);
    diagnostics.sort_by(|left, right| {
        (left.code, left.relative.as_str(), left.line, left.detail).cmp(&(
            right.code,
            right.relative.as_str(),
            right.line,
            right.detail,
        ))
    });
    // Hinted candidates first; every candidate stays visible and none is selected.
    candidates.sort_by(|left, right| {
        right.hints.rank().cmp(&left.hints.rank()).then_with(|| {
            (left.relative.as_str(), left.line).cmp(&(right.relative.as_str(), right.line))
        })
    });
    Ok(OnboardReport {
        has_manifest: manifest.is_some(),
        candidates,
        frontmatter,
        diagnostics,
        scanned_files: files.len(),
        truncated,
    })
}

/// Discover candidate tables with the default ceilings.
pub fn scan(root: &Path) -> Result<OnboardReport> {
    scan_with(root, &ScanLimits::default())
}
