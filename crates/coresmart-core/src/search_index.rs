//! Disposable, binding-driven local search index (ADR-0022).
//!
//! The index lives in CORE-SMART's data directory, never in the opened
//! workspace. It is a rebuildable projection: deleting it changes no project
//! file and it is never treated as evidence (ADR-0005, ADR-0020).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::manifest::Manifest;
use crate::unicode::find_path;

/// Index file name inside the hashed workspace folder of the data directory.
pub const INDEX_FILE: &str = "search-index.sqlite3";
/// Stable code for an index that has not been built yet.
pub const CODE_MISSING_INDEX: &str = "missing-index";
/// Stable code for an index whose fingerprints no longer match the files.
pub const CODE_INDEX_STALE: &str = "index-stale";

const CREATE_FILES: &str = r#"CREATE TABLE IF NOT EXISTS files (
    relative TEXT PRIMARY KEY,
    binding_id TEXT NOT NULL,
    mtime_secs INTEGER NOT NULL,
    mtime_nanos INTEGER NOT NULL,
    size INTEGER NOT NULL
)"#;

const CREATE_DOCS: &str = r#"CREATE VIRTUAL TABLE IF NOT EXISTS docs USING fts5(
    relative UNINDEXED,
    binding_id UNINDEXED,
    line UNINDEXED,
    body
)"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexState {
    Missing,
    Ready,
    Stale,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexSummary {
    pub files: usize,
    pub lines: usize,
    pub skipped: usize,
    pub state: IndexState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexStatus {
    pub state: IndexState,
    pub files: usize,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub relative: String,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone)]
struct Source {
    relative: String,
    binding_id: String,
    target: PathBuf,
}

fn index_error(source: rusqlite::Error) -> Error {
    Error::Index(source.to_string())
}

/// Path of the disposable index for a workspace inside the application data dir.
/// The workspace path is hashed, so no local path appears in a file name.
pub fn index_path(data_dir: &Path, root: &Path) -> PathBuf {
    let canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let hash = crate::proposal::sha256_hex(canonical.as_os_str().as_encoded_bytes());
    data_dir.join(hash).join(INDEX_FILE)
}

fn insert_source(
    found: &mut BTreeMap<String, Source>,
    binding_id: &str,
    relative: &str,
    target: PathBuf,
) {
    let key = relative.replace('\\', "/");
    found.entry(key.clone()).or_insert(Source {
        relative: key,
        binding_id: binding_id.to_string(),
        target,
    });
}

fn collect(root: &Path, manifest: &Manifest) -> Result<Vec<Source>> {
    let mut found: BTreeMap<String, Source> = BTreeMap::new();
    for (id, binding) in &manifest.bindings {
        if let Some(relative) = binding.file.as_deref() {
            let target = find_path(root, relative).unwrap_or_else(|| root.join(relative));
            if target.is_file() {
                insert_source(&mut found, id, relative, target);
            }
            continue;
        }
        if binding.kind != "folder" {
            continue;
        }
        let Some(relative) = binding.path.as_deref() else {
            continue;
        };
        let folder = find_path(root, relative).unwrap_or_else(|| root.join(relative));
        if !folder.is_dir() {
            continue;
        }
        let pattern = binding.glob.as_deref().unwrap_or("*");
        let full = folder.join(pattern).to_string_lossy().into_owned();
        let options = glob::MatchOptions {
            case_sensitive: true,
            require_literal_separator: true,
            require_literal_leading_dot: false,
        };
        let paths = glob::glob_with(&full, options).map_err(|err| Error::InvalidGlob {
            id: id.clone(),
            pattern: pattern.to_string(),
            reason: err.to_string(),
        })?;
        for item in paths {
            let path = item.map_err(|err| Error::GlobWalk {
                id: id.clone(),
                reason: err.to_string(),
            })?;
            if !path.is_file() {
                continue;
            }
            let key = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            insert_source(&mut found, id, &key, path);
        }
    }
    Ok(found.into_values().collect())
}

fn fingerprint(path: &Path) -> Result<(i64, u32, i64)> {
    let meta = fs::metadata(path).map_err(|source| Error::EntryRead {
        path: path.display().to_string(),
        source,
    })?;
    let modified = meta.modified().map_err(|source| Error::EntryRead {
        path: path.display().to_string(),
        source,
    })?;
    let span = modified.duration_since(UNIX_EPOCH).unwrap_or_default();
    Ok((
        span.as_secs() as i64,
        span.subsec_nanos(),
        meta.len() as i64,
    ))
}

fn current_files(root: &Path, manifest: &Manifest) -> Result<BTreeMap<String, (i64, u32, i64)>> {
    let mut out = BTreeMap::new();
    for source in collect(root, manifest)? {
        if fs::read_to_string(&source.target).is_err() {
            continue;
        }
        out.insert(source.relative, fingerprint(&source.target)?);
    }
    Ok(out)
}

/// Explicitly rebuild the disposable index. Never writes into the workspace.
pub fn rebuild(root: &Path, manifest: &Manifest, data_dir: &Path) -> Result<IndexSummary> {
    let path = index_path(data_dir, root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| {
            Error::Index(format!("cannot create {}: {}", parent.display(), source))
        })?;
    }
    let mut connection = Connection::open(&path)
        .map_err(|source| Error::Index(format!("cannot open {}: {}", path.display(), source)))?;
    connection
        .execute_batch(CREATE_FILES)
        .map_err(index_error)?;
    connection.execute_batch(CREATE_DOCS).map_err(index_error)?;

    let transaction = connection.transaction().map_err(index_error)?;
    transaction
        .execute("DELETE FROM files", [])
        .map_err(index_error)?;
    transaction
        .execute("DELETE FROM docs", [])
        .map_err(index_error)?;
    let mut insert_doc = transaction
        .prepare("INSERT INTO docs (relative, binding_id, line, body) VALUES (?1, ?2, ?3, ?4)")
        .map_err(index_error)?;
    let mut insert_file = transaction
        .prepare(
            "INSERT INTO files (relative, binding_id, mtime_secs, mtime_nanos, size) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .map_err(index_error)?;

    let mut files = 0usize;
    let mut lines = 0usize;
    let mut skipped = 0usize;
    for source in collect(root, manifest)? {
        let text = match fs::read_to_string(&source.target) {
            Ok(text) => text,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        let (secs, nanos, size) = fingerprint(&source.target)?;
        insert_file
            .execute(params![
                source.relative,
                source.binding_id,
                secs,
                nanos,
                size
            ])
            .map_err(index_error)?;
        for (number, line) in text.lines().enumerate() {
            insert_doc
                .execute(params![
                    source.relative,
                    source.binding_id,
                    (number + 1).to_string(),
                    line
                ])
                .map_err(index_error)?;
            lines += 1;
        }
        files += 1;
    }
    drop(insert_doc);
    drop(insert_file);
    transaction.commit().map_err(index_error)?;
    Ok(IndexSummary {
        files,
        lines,
        skipped,
        state: IndexState::Ready,
    })
}

/// Read-only status. Never creates or updates the index.
pub fn status(root: &Path, data_dir: &Path) -> Result<IndexStatus> {
    let missing = || IndexStatus {
        state: IndexState::Missing,
        files: 0,
        diagnostics: vec![CODE_MISSING_INDEX.to_string()],
    };
    let path = index_path(data_dir, root);
    if !path.is_file() {
        return Ok(missing());
    }
    let Some(manifest) = Manifest::try_load(root)? else {
        return Ok(missing());
    };
    let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(index_error)?;
    let mut statement = connection
        .prepare("SELECT relative, mtime_secs, mtime_nanos, size FROM files")
        .map_err(index_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, u32>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })
        .map_err(index_error)?;
    let mut stored = BTreeMap::new();
    for row in rows {
        let (relative, secs, nanos, size) = row.map_err(index_error)?;
        stored.insert(relative, (secs, nanos, size));
    }
    let files = stored.len();
    let stale = stored != current_files(root, &manifest)?;
    Ok(IndexStatus {
        state: if stale {
            IndexState::Stale
        } else {
            IndexState::Ready
        },
        files,
        diagnostics: if stale {
            vec![CODE_INDEX_STALE.to_string()]
        } else {
            Vec::new()
        },
    })
}

fn fts_expression(query: &str) -> String {
    let terms: Vec<String> = query
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(|token| {
            let mut term = String::new();
            term.push('"');
            term.push_str(token);
            term.push('"');
            term
        })
        .collect();
    terms.join(" AND ")
}

/// Read-only search over an existing index. A missing index yields no hits.
pub fn search(root: &Path, data_dir: &Path, query: &str, limit: usize) -> Result<Vec<SearchHit>> {
    let expression = fts_expression(query);
    if expression.is_empty() {
        return Ok(Vec::new());
    }
    let path = index_path(data_dir, root);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(index_error)?;
    let mut statement = connection
        .prepare(
            "SELECT relative, line, body FROM docs WHERE docs MATCH ?1 ORDER BY relative, line LIMIT ?2",
        )
        .map_err(index_error)?;
    let rows = statement
        .query_map(params![expression, limit.clamp(1, 100) as i64], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(index_error)?;
    let mut out = Vec::new();
    for row in rows {
        let (relative, line, body) = row.map_err(index_error)?;
        out.push(SearchHit {
            relative,
            line: line.parse().unwrap_or(0),
            text: body.trim().chars().take(240).collect(),
        });
    }
    Ok(out)
}
