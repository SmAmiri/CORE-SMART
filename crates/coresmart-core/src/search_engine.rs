//! Local full-text search engine (ADR-0023).
//!
//! All state lives in CORE-SMART's data directory. The opened workspace is
//! read-only: discovery never follows symlinks and never writes a file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::search_extract::{extract_markdown, DocKind, SearchDocument};
use crate::search_query::{SearchQuery, TaskFilter};
use crate::search_text::{levenshtein_with_limit, normalize, tokenize};

/// Largest file considered for indexing. Larger files are skipped, not read.
pub const MAX_INDEX_FILE_BYTES: usize = 2 * 1024 * 1024;
const INDEX_FILE: &str = "fulltext-index.sqlite3";
const EXCLUDED_DIRS: [&str; 7] = [
    "node_modules",
    "target",
    "dist",
    "build",
    "vendor",
    "__pycache__",
    "coverage",
];
const MIN_FUZZY_LEN: usize = 5;
const MIN_EXACT_FOR_FUZZY: usize = 3;

const CREATE_FILES: &str = r#"CREATE TABLE IF NOT EXISTS files (
    relative_path TEXT PRIMARY KEY,
    content_hash TEXT NOT NULL,
    modified_secs INTEGER NOT NULL,
    modified_nanos INTEGER NOT NULL,
    size INTEGER NOT NULL
)"#;

const CREATE_TERMS: &str = r#"CREATE TABLE IF NOT EXISTS terms (
    token TEXT PRIMARY KEY,
    df INTEGER NOT NULL
)"#;

const CREATE_META: &str = r#"CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
)"#;

const CREATE_DOCS: &str = r#"CREATE VIRTUAL TABLE IF NOT EXISTS docs USING fts5(
    file_name, title, headings, task_text, section_name, body, relative_path,
    doc_id UNINDEXED, line_start UNINDEXED, line_end UNINDEXED,
    kind UNINDEXED, task_open UNINDEXED
)"#;

fn index_error(source: rusqlite::Error) -> Error {
    Error::Index(source.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchLocation {
    pub relative_path: String,
    pub line: usize,
    pub line_end: usize,
    pub section: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchHit {
    pub location: SearchLocation,
    pub file_name: String,
    pub title: String,
    pub snippet: String,
    pub kind: String,
    pub task_open: bool,
    pub score: f64,
    pub fuzzy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexSummary {
    pub state: String,
    pub scanned: usize,
    pub indexed: usize,
    pub skipped: usize,
    pub errors: usize,
    pub removed: usize,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexStatus {
    pub state: String,
    pub scanned: usize,
    pub indexed: usize,
    pub skipped: usize,
    pub errors: usize,
    pub removed: usize,
    pub diagnostics: Vec<String>,
}

pub trait SearchIndex {
    fn rebuild(&self) -> Result<IndexSummary>;
    fn update(&self) -> Result<IndexSummary>;
    fn status(&self) -> Result<IndexStatus>;
    fn search(&self, query: &SearchQuery, limit: usize) -> Result<Vec<SearchHit>>;
    fn clear(&self) -> Result<()>;
}

#[derive(Debug, Clone)]
struct DiscoveredFile {
    relative: String,
    absolute: PathBuf,
    content_hash: String,
    modified_secs: i64,
    modified_nanos: u32,
    size: i64,
}

#[derive(Debug, Clone)]
struct Discovery {
    files: Vec<DiscoveredFile>,
    scanned: usize,
    skipped: usize,
    diagnostics: Vec<String>,
}

fn is_ignored(relative: &str, patterns: &[String]) -> bool {
    let normalized = relative.replace('\\', "/");
    patterns.iter().any(|pattern| {
        let pattern = pattern.trim().trim_end_matches('/');
        !pattern.is_empty()
            && !pattern.starts_with('!')
            && (normalized == pattern || normalized.starts_with(&format!("{pattern}/")))
    })
}

fn discover(root: &Path, cancelled: &AtomicBool) -> Result<Discovery> {
    let base = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let patterns: Vec<String> = fs::read_to_string(base.join(".gitignore"))
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect();
    let mut files = Vec::new();
    let mut diagnostics = Vec::new();
    let mut scanned = 0usize;
    let mut skipped = 0usize;
    let mut stack = vec![base.clone()];
    while let Some(directory) = stack.pop() {
        if cancelled.load(Ordering::Relaxed) {
            return Err(Error::Index("indexing cancelled".to_string()));
        }
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let metadata = match fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(_) => {
                    skipped += 1;
                    continue;
                }
            };
            if metadata.file_type().is_symlink() {
                skipped += 1;
                continue;
            }
            let relative = match path.strip_prefix(&base) {
                Ok(relative) => relative.to_string_lossy().replace('\\', "/"),
                Err(_) => {
                    skipped += 1;
                    continue;
                }
            };
            if metadata.is_dir() {
                let name = path
                    .file_name()
                    .map(|value| value.to_string_lossy().into_owned())
                    .unwrap_or_default();
                if name.starts_with('.')
                    || EXCLUDED_DIRS.contains(&name.as_str())
                    || is_ignored(&relative, &patterns)
                {
                    skipped += 1;
                    continue;
                }
                stack.push(path);
                continue;
            }
            if !metadata.is_file() {
                skipped += 1;
                continue;
            }
            scanned += 1;
            let extension = path
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or("")
                .to_lowercase();
            if extension != "md" && extension != "markdown" {
                skipped += 1;
                continue;
            }
            if metadata.len() > MAX_INDEX_FILE_BYTES as u64 {
                skipped += 1;
                diagnostics.push(format!("oversized file skipped: {relative}"));
                continue;
            }
            if is_ignored(&relative, &patterns) {
                skipped += 1;
                continue;
            }
            let text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(_) => {
                    skipped += 1;
                    diagnostics.push(format!("unreadable encoding skipped: {relative}"));
                    continue;
                }
            };
            let content_hash = crate::proposal::sha256_hex(text.as_bytes());
            let modified = metadata
                .modified()
                .unwrap_or(UNIX_EPOCH)
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            files.push(DiscoveredFile {
                relative,
                absolute: path,
                content_hash,
                modified_secs: modified.as_secs() as i64,
                modified_nanos: modified.subsec_nanos(),
                size: metadata.len() as i64,
            });
        }
    }
    files.sort_by(|left, right| left.relative.cmp(&right.relative));
    Ok(Discovery {
        files,
        scanned,
        skipped,
        diagnostics,
    })
}

fn set_meta(connection: &Connection, key: &str, value: &str) -> Result<()> {
    connection
        .execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
            params![key, value],
        )
        .map_err(index_error)?;
    Ok(())
}

fn create_schema(connection: &Connection) -> Result<()> {
    connection
        .execute_batch(CREATE_FILES)
        .map_err(index_error)?;
    connection
        .execute_batch(CREATE_TERMS)
        .map_err(index_error)?;
    connection.execute_batch(CREATE_META).map_err(index_error)?;
    connection.execute_batch(CREATE_DOCS).map_err(index_error)?;
    Ok(())
}

fn insert_documents(connection: &Connection, documents: &[SearchDocument]) -> Result<()> {
    let mut statement = connection
        .prepare("INSERT INTO docs (file_name, title, headings, task_text, section_name, body, relative_path, doc_id, line_start, line_end, kind, task_open) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)")
        .map_err(index_error)?;
    for (document_id, document) in documents.iter().enumerate() {
        statement
            .execute(params![
                normalize(&document.file_name),
                normalize(&document.title),
                normalize(&document.headings.join(" ")),
                normalize(&document.task_text),
                normalize(&document.section_name),
                normalize(&document.body),
                normalize(&document.relative_path),
                document_id as i64,
                document.line_start as i64,
                document.line_end as i64,
                match document.kind {
                    DocKind::Text => "text",
                    DocKind::Task => "task",
                },
                i64::from(document.task_open),
            ])
            .map_err(index_error)?;
    }
    Ok(())
}

fn rebuild_terms(connection: &Connection, documents: &[SearchDocument]) -> Result<()> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for document in documents {
        let mut fields = document.title.clone();
        fields.push(' ');
        fields.push_str(&document.file_name);
        fields.push(' ');
        fields.push_str(&document.headings.join(" "));
        fields.push(' ');
        fields.push_str(&document.task_text);
        fields.push(' ');
        fields.push_str(&document.section_name);
        fields.push(' ');
        fields.push_str(&document.body);
        for token in tokenize(&fields) {
            *counts.entry(token).or_default() += 1;
        }
    }
    connection
        .execute("DELETE FROM terms", [])
        .map_err(index_error)?;
    let mut statement = connection
        .prepare("INSERT INTO terms (token, df) VALUES (?1, ?2)")
        .map_err(index_error)?;
    for (token, count) in counts {
        statement
            .execute(params![token, count as i64])
            .map_err(index_error)?;
    }
    Ok(())
}

fn insert_file(connection: &Connection, file: &DiscoveredFile) -> Result<()> {
    connection
        .execute(
            "INSERT OR REPLACE INTO files (relative_path, content_hash, modified_secs, modified_nanos, size) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![file.relative, file.content_hash, file.modified_secs, file.modified_nanos, file.size],
        )
        .map_err(index_error)?;
    Ok(())
}

fn write_summary(connection: &Connection, summary: &IndexSummary) -> Result<()> {
    set_meta(connection, "state", &summary.state)?;
    set_meta(connection, "scanned", &summary.scanned.to_string())?;
    set_meta(connection, "indexed", &summary.indexed.to_string())?;
    set_meta(connection, "skipped", &summary.skipped.to_string())?;
    set_meta(connection, "errors", &summary.errors.to_string())?;
    set_meta(connection, "removed", &summary.removed.to_string())?;
    Ok(())
}

fn read_meta(connection: &Connection, key: &str) -> String {
    connection
        .query_row(
            "SELECT value FROM meta WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .unwrap_or_default()
}

fn meta_number(connection: &Connection, key: &str) -> usize {
    read_meta(connection, key).parse().unwrap_or(0)
}

fn escape_term(term: &str) -> String {
    let mut out = String::new();
    out.push(char::from(34u8));
    for ch in normalize(term).chars() {
        if ch == char::from(34u8) {
            out.push(char::from(34u8));
        }
        out.push(ch);
    }
    out.push(char::from(34u8));
    out
}

fn build_match(query: &SearchQuery, terms: &[String]) -> String {
    let mut clauses: Vec<String> = Vec::new();
    let mut positive: Vec<String> = terms.iter().map(|term| escape_term(term)).collect();
    positive.extend(query.or_terms.iter().map(|term| escape_term(term)));
    if !positive.is_empty() {
        if positive.len() == 1 {
            clauses.push(positive[0].clone());
        } else {
            clauses.push(format!("({})", positive.join(" OR ")));
        }
    }
    for phrase in &query.phrases {
        clauses.push(escape_term(phrase));
    }
    for term in &query.exclude_terms {
        clauses.push(format!("-{}", escape_term(term)));
    }
    for phrase in &query.exclude_phrases {
        clauses.push(format!("-{}", escape_term(phrase)));
    }
    clauses.join(" AND ")
}

fn snippet_for(document: &SearchHit) -> String {
    let collapsed: String = document
        .snippet
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    collapsed.chars().take(160).collect()
}

pub struct LocalSearchIndex {
    root: PathBuf,
    data_dir: PathBuf,
    cancelled: Arc<AtomicBool>,
}

impl LocalSearchIndex {
    pub fn new(root: &Path, data_dir: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            data_dir: data_dir.to_path_buf(),
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn request_cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn index_path(&self) -> PathBuf {
        let canonical = self
            .root
            .canonicalize()
            .unwrap_or_else(|_| self.root.clone());
        let hash = crate::proposal::sha256_hex(canonical.as_os_str().as_encoded_bytes());
        self.data_dir.join(hash).join(INDEX_FILE)
    }

    fn temporary_path(&self) -> PathBuf {
        let mut path = self.index_path();
        let name = format!(
            "{}.tmp",
            path.file_name()
                .map(|value| value.to_string_lossy())
                .unwrap_or_default()
        );
        path.set_file_name(name);
        path
    }

    fn documents_for(&self, files: &[DiscoveredFile]) -> Result<(Vec<SearchDocument>, usize)> {
        let mut documents = Vec::new();
        let mut errors = 0usize;
        for file in files {
            if self.cancelled.load(Ordering::Relaxed) {
                return Err(Error::Index("indexing cancelled".to_string()));
            }
            let text = match fs::read_to_string(&file.absolute) {
                Ok(text) => text,
                Err(_) => {
                    errors += 1;
                    continue;
                }
            };
            documents.extend(extract_markdown(&text, &file.relative)?);
        }
        Ok((documents, errors))
    }

    fn publish(&self, connection: Connection, summary: &IndexSummary) -> Result<IndexSummary> {
        write_summary(&connection, summary)?;
        drop(connection);
        let target = self.index_path();
        let temporary = self.temporary_path();
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|source| {
                Error::Index(format!("cannot create data directory: {source}"))
            })?;
        }
        fs::rename(&temporary, &target)
            .map_err(|source| Error::Index(format!("cannot publish index: {source}")))?;
        Ok(summary.clone())
    }

    fn select_hits(
        &self,
        connection: &Connection,
        match_expression: &str,
        query: &SearchQuery,
        limit: usize,
        fuzzy: bool,
    ) -> Result<Vec<SearchHit>> {
        let mut conditions: Vec<String> = Vec::new();
        if !match_expression.is_empty() {
            conditions.push("docs MATCH ?1".to_string());
        }
        if let Some(_path) = &query.path {
            conditions.push("lower(relative_path) LIKE ?".to_string());
        }
        if let Some(_section) = &query.section {
            conditions.push("(lower(section_name) LIKE ? OR lower(headings) LIKE ?)".to_string());
        }
        match query.task {
            Some(TaskFilter::Any) => conditions.push("kind = 'task'".to_string()),
            Some(TaskFilter::Open) => {
                conditions.push("kind = 'task' AND task_open = 1".to_string())
            }
            Some(TaskFilter::Done) => {
                conditions.push("kind = 'task' AND task_open = 0".to_string())
            }
            None => {}
        }
        for _ in &query.exclude_path {
            conditions.push("lower(relative_path) NOT LIKE ?".to_string());
        }
        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };
        let mut parameters: Vec<rusqlite::types::Value> = Vec::new();
        if !match_expression.is_empty() {
            parameters.push(match_expression.to_string().into());
        }
        if let Some(path) = &query.path {
            parameters.push(format!("%{}%", normalize(path)).into());
        }
        if let Some(section) = &query.section {
            let value: rusqlite::types::Value = format!("%{}%", normalize(section)).into();
            parameters.push(value.clone());
            parameters.push(value);
        }
        for path in &query.exclude_path {
            parameters.push(format!("%{}%", normalize(path)).into());
        }
        parameters.push(rusqlite::types::Value::Integer(limit.clamp(1, 100) as i64));
        let sql = format!(
            "SELECT relative_path, file_name, title, section_name, body, task_text, line_start, line_end, kind, task_open, -bm25(docs, 12.0, 12.0, 7.0, 5.0, 4.0, 1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0) AS rank FROM docs {} ORDER BY rank, relative_path, line_start LIMIT ?{}",
            where_clause,
            parameters.len()
        );
        let mut statement = connection.prepare(&sql).map_err(index_error)?;
        let rows = statement
            .query_map(rusqlite::params_from_iter(parameters), |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, i64>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, i64>(9)?,
                    row.get::<_, f64>(10)?,
                ))
            })
            .map_err(index_error)?;
        let mut out = Vec::new();
        for row in rows {
            let row = row.map_err(index_error)?;
            let snippet = if row.8 == "task" { row.5 } else { row.4 };
            let mut hit = SearchHit {
                location: SearchLocation {
                    relative_path: row.0,
                    line: row.6 as usize,
                    line_end: row.7 as usize,
                    section: row.3,
                },
                file_name: row.1,
                title: row.2,
                snippet,
                kind: row.8,
                task_open: row.9 == 1,
                score: row.10,
                fuzzy,
            };
            hit.snippet = snippet_for(&hit);
            out.push(hit);
        }
        Ok(out)
    }

    fn fuzzy_terms(&self, connection: &Connection, terms: &[String]) -> Result<Vec<String>> {
        let mut replacements = Vec::new();
        for term in terms {
            let normalized = normalize(term);
            if normalized.chars().count() < MIN_FUZZY_LEN {
                continue;
            }
            let limit = if normalized.chars().count() >= 8 {
                2
            } else {
                1
            };
            let first = normalized
                .chars()
                .next()
                .map(String::from)
                .unwrap_or_default();
            let mut statement = connection
                .prepare("SELECT token FROM terms WHERE substr(token, 1, 1) = ?1")
                .map_err(index_error)?;
            let rows = statement
                .query_map(params![first], |row| row.get::<_, String>(0))
                .map_err(index_error)?;
            let mut candidates = Vec::new();
            for row in rows {
                let candidate = row.map_err(index_error)?;
                if candidate == normalized {
                    continue;
                }
                if levenshtein_with_limit(&normalized, &candidate, limit) <= limit {
                    candidates.push(candidate);
                }
            }
            replacements.extend(candidates);
        }
        replacements.sort();
        replacements.dedup();
        Ok(replacements)
    }
}

impl SearchIndex for LocalSearchIndex {
    fn rebuild(&self) -> Result<IndexSummary> {
        let temporary = self.temporary_path();
        if let Some(parent) = temporary.parent() {
            fs::create_dir_all(parent).map_err(|source| {
                Error::Index(format!("cannot create data directory: {source}"))
            })?;
        }
        if temporary.exists() {
            fs::remove_file(&temporary).map_err(|source| {
                Error::Index(format!("cannot clear temporary index: {source}"))
            })?;
        }
        let discovery = discover(&self.root, &self.cancelled)?;
        let (documents, errors) = self.documents_for(&discovery.files)?;
        let connection = Connection::open(&temporary).map_err(index_error)?;
        create_schema(&connection)?;
        let transaction = connection.unchecked_transaction().map_err(index_error)?;
        transaction
            .execute("DELETE FROM docs", [])
            .map_err(index_error)?;
        insert_documents(&transaction, &documents)?;
        rebuild_terms(&transaction, &documents)?;
        for file in &discovery.files {
            insert_file(&transaction, file)?;
        }
        let summary = IndexSummary {
            state: "ready".to_string(),
            scanned: discovery.scanned,
            indexed: discovery.files.len(),
            skipped: discovery.skipped,
            errors,
            removed: 0,
            diagnostics: discovery.diagnostics,
        };
        write_summary(&transaction, &summary)?;
        transaction.commit().map_err(index_error)?;
        self.publish(connection, &summary)
    }

    fn update(&self) -> Result<IndexSummary> {
        let target = self.index_path();
        let temporary = self.temporary_path();
        if !target.is_file() {
            return self.rebuild();
        }
        fs::copy(&target, &temporary)
            .map_err(|source| Error::Index(format!("cannot copy index: {source}")))?;
        let discovery = discover(&self.root, &self.cancelled)?;
        let connection = Connection::open(&temporary).map_err(index_error)?;
        create_schema(&connection)?;
        let transaction = connection.unchecked_transaction().map_err(index_error)?;
        let mut stored: BTreeMap<String, String> = BTreeMap::new();
        let mut statement = transaction
            .prepare("SELECT relative_path, content_hash FROM files")
            .map_err(index_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(index_error)?;
        for row in rows {
            let (path, hash) = row.map_err(index_error)?;
            stored.insert(path, hash);
        }
        drop(statement);
        let current: BTreeSet<String> = discovery
            .files
            .iter()
            .map(|file| file.relative.clone())
            .collect();
        let mut removed = 0usize;
        for path in stored.keys() {
            if !current.contains(path) {
                transaction
                    .execute("DELETE FROM docs WHERE relative_path = ?1", params![path])
                    .map_err(index_error)?;
                transaction
                    .execute("DELETE FROM files WHERE relative_path = ?1", params![path])
                    .map_err(index_error)?;
                removed += 1;
            }
        }
        let mut changed = Vec::new();
        for file in &discovery.files {
            if stored.get(&file.relative).map(String::as_str) != Some(file.content_hash.as_str()) {
                changed.push(file.clone());
            }
        }
        let (documents, errors) = self.documents_for(&changed)?;
        for file in &changed {
            transaction
                .execute(
                    "DELETE FROM docs WHERE relative_path = ?1",
                    params![file.relative],
                )
                .map_err(index_error)?;
            insert_file(&transaction, file)?;
        }
        insert_documents(&transaction, &documents)?;
        let mut all_documents = Vec::new();
        let mut statement = transaction
            .prepare("SELECT file_name, title, headings, task_text, section_name, body, relative_path, line_start, line_end, kind, task_open FROM docs")
            .map_err(index_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(SearchDocument {
                    file_name: row.get(0)?,
                    title: row.get(1)?,
                    headings: row
                        .get::<_, String>(2)?
                        .split_whitespace()
                        .map(String::from)
                        .collect(),
                    task_text: row.get(3)?,
                    section_name: row.get(4)?,
                    body: row.get(5)?,
                    relative_path: row.get(6)?,
                    line_start: row.get::<_, i64>(7)? as usize,
                    line_end: row.get::<_, i64>(8)? as usize,
                    content_hash: String::new(),
                    kind: if row.get::<_, String>(9)? == "task" {
                        DocKind::Task
                    } else {
                        DocKind::Text
                    },
                    task_open: row.get::<_, i64>(10)? == 1,
                })
            })
            .map_err(index_error)?;
        for row in rows {
            all_documents.push(row.map_err(index_error)?);
        }
        drop(statement);
        rebuild_terms(&transaction, &all_documents)?;
        let summary = IndexSummary {
            state: "ready".to_string(),
            scanned: discovery.scanned,
            indexed: changed.len(),
            skipped: discovery.skipped,
            errors,
            removed,
            diagnostics: discovery.diagnostics,
        };
        write_summary(&transaction, &summary)?;
        transaction.commit().map_err(index_error)?;
        self.publish(connection, &summary)
    }

    fn status(&self) -> Result<IndexStatus> {
        let path = self.index_path();
        if !path.is_file() {
            return Ok(IndexStatus {
                state: "missing".to_string(),
                scanned: 0,
                indexed: 0,
                skipped: 0,
                errors: 0,
                removed: 0,
                diagnostics: Vec::new(),
            });
        }
        let connection = match Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        {
            Ok(connection) => connection,
            Err(_) => {
                return Ok(IndexStatus {
                    state: "failed".to_string(),
                    scanned: 0,
                    indexed: 0,
                    skipped: 0,
                    errors: 1,
                    removed: 0,
                    diagnostics: vec!["index unreadable".to_string()],
                })
            }
        };
        let mut stale = false;
        let mut statement = match connection
            .prepare("SELECT relative_path, modified_secs, modified_nanos, size FROM files")
        {
            Ok(statement) => statement,
            Err(_) => {
                return Ok(IndexStatus {
                    state: "failed".to_string(),
                    scanned: 0,
                    indexed: 0,
                    skipped: 0,
                    errors: 1,
                    removed: 0,
                    diagnostics: vec!["index schema mismatch".to_string()],
                })
            }
        };
        let rows = match statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, u32>(2)?,
                row.get::<_, i64>(3)?,
            ))
        }) {
            Ok(rows) => rows,
            Err(_) => {
                return Ok(IndexStatus {
                    state: "failed".to_string(),
                    scanned: 0,
                    indexed: 0,
                    skipped: 0,
                    errors: 1,
                    removed: 0,
                    diagnostics: vec!["index schema mismatch".to_string()],
                })
            }
        };
        let base = self
            .root
            .canonicalize()
            .unwrap_or_else(|_| self.root.clone());
        for row in rows.flatten() {
            let path = base.join(row.0);
            match fs::metadata(&path) {
                Ok(metadata) => {
                    let modified = metadata
                        .modified()
                        .unwrap_or(UNIX_EPOCH)
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default();
                    if modified.as_secs() as i64 != row.1
                        || modified.subsec_nanos() != row.2
                        || metadata.len() as i64 != row.3
                    {
                        stale = true;
                    }
                }
                Err(_) => stale = true,
            }
        }
        let state = if stale {
            "stale".to_string()
        } else {
            read_meta(&connection, "state")
        };
        Ok(IndexStatus {
            state,
            scanned: meta_number(&connection, "scanned"),
            indexed: meta_number(&connection, "indexed"),
            skipped: meta_number(&connection, "skipped"),
            errors: meta_number(&connection, "errors"),
            removed: meta_number(&connection, "removed"),
            diagnostics: Vec::new(),
        })
    }

    fn search(&self, query: &SearchQuery, limit: usize) -> Result<Vec<SearchHit>> {
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let path = self.index_path();
        if !path.is_file() {
            return Ok(Vec::new());
        }
        let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(index_error)?;
        let exact_terms = query.terms.clone();
        let expression = build_match(query, &exact_terms);
        let mut hits = self.select_hits(&connection, &expression, query, limit, false)?;
        if hits.len() < MIN_EXACT_FOR_FUZZY {
            let candidates = self.fuzzy_terms(&connection, &exact_terms)?;
            for candidate in candidates {
                let mut fuzzy_query = query.clone();
                fuzzy_query.terms = vec![candidate.clone()];
                fuzzy_query.or_terms.clear();
                let fuzzy_expression = build_match(&fuzzy_query, &[candidate]);
                let extras =
                    self.select_hits(&connection, &fuzzy_expression, &fuzzy_query, limit, true)?;
                let known: BTreeSet<(String, usize)> = hits
                    .iter()
                    .map(|hit| (hit.location.relative_path.clone(), hit.location.line))
                    .collect();
                for mut hit in extras {
                    if known.contains(&(hit.location.relative_path.clone(), hit.location.line)) {
                        continue;
                    }
                    hit.fuzzy = true;
                    hit.score -= 1.0;
                    hits.push(hit);
                }
            }
        }
        hits.sort_by(|left, right| {
            right
                .score
                .partial_cmp(&left.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        hits.truncate(limit.clamp(1, 100));
        Ok(hits)
    }

    fn clear(&self) -> Result<()> {
        let path = self.index_path();
        if path.is_file() {
            fs::remove_file(&path)
                .map_err(|source| Error::Index(format!("cannot remove index: {source}")))?;
        }
        Ok(())
    }
}
