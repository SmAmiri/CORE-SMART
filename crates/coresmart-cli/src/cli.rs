//! CLI implementation: `coresmart inspect`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

use coresmart_core::SearchIndex;
use coresmart_core::{
    resolve_bindings, Error, FolderEntry, IndexState, Manifest, Origin, APP_NAME,
};

use crate::workflow;

/// CORE-SMART command line interface.
#[derive(Debug, Parser)]
#[command(
    name = "coresmart",
    version,
    about = "CORE-SMART command line interface"
)]
pub struct Cli {
    /// Application data directory; overrides the default per-user location.
    #[arg(long, global = true)]
    pub data_dir: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Validate a workspace and report every declared binding.
    Inspect {
        /// Project folder that may contain a `coresmart.toml` manifest.
        #[arg(default_value = ".")]
        root: PathBuf,
        /// Print the report as JSON instead of aligned text.
        #[arg(long)]
        json: bool,
    },
    /// Discover candidate Markdown tables and binding gaps without writing.
    Onboard {
        /// Project folder to inspect read-only.
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Build a read-only board from a folder binding and pack views.
    FolderBoard {
        /// Project folder to inspect read-only.
        #[arg(default_value = ".")]
        root: PathBuf,
        /// Folder holding method packs; defaults to the repository packs folder.
        #[arg(long)]
        packs_dir: Option<PathBuf>,
    },
    /// Show guided-session steps and decision memory without writing.
    Thinking {
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Manage the disposable, binding-driven FTS5 search index.
    Index {
        #[command(subcommand)]
        command: IndexCommand,
    },
    /// Search project files locally; no network and no workspace writes.
    Search {
        /// Query string, for example: task:open path:docs authentication
        query: String,
        /// Project folder to search.
        #[arg(default_value = ".")]
        root: PathBuf,
        /// Emit the same result as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Explicitly build or refresh the local full-text index.
    SearchBuild {
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Create a proposal against the exact bytes of a binding file.
    Propose {
        #[arg(default_value = ".")]
        root: PathBuf,
        /// Writable binding id (`field` or `table`).
        #[arg(long)]
        binding: String,
        /// File holding the proposed new value or table row.
        #[arg(long)]
        content_file: PathBuf,
        /// Author of the proposal: `ai` or `human`.
        #[arg(long, default_value = "ai")]
        origin: String,
    },
    /// Apply an approved proposal by id.
    Apply {
        id: String,
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// List stored proposals, oldest first.
    List {
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Inspect method packs.
    Pack {
        #[command(subcommand)]
        command: PackCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum PackCommand {
    /// Validate a method pack folder.
    Validate {
        /// Folder containing `pack.toml`.
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
pub enum IndexCommand {
    /// Explicitly rebuild the index in the application data directory.
    Rebuild {
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Report index state and diagnostics without building anything.
    Status {
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Search an existing index; a missing index yields no hits.
    Search {
        #[arg(default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        query: String,
        #[arg(long, default_value = "20")]
        limit: usize,
    },
}

fn state_name(state: IndexState) -> &'static str {
    match state {
        IndexState::Missing => "missing",
        IndexState::Ready => "ready",
        IndexState::Stale => "stale",
    }
}

/// Run one local search and render relative paths only.
pub fn search_report(
    root: &Path,
    data_dir: &Path,
    query_text: &str,
    limit: usize,
    json: bool,
) -> coresmart_core::Result<String> {
    if !root.is_dir() {
        return Err(Error::ProjectNotFound);
    }
    let query = coresmart_core::parse_search(query_text)
        .map_err(|error| Error::InvalidSearchQuery(error.to_string()))?;
    let index = coresmart_core::LocalSearchIndex::new(root, data_dir);
    let state = index.status()?.state;
    let hits = index.search(&query, limit)?;
    if json {
        let values: Vec<serde_json::Value> = hits
            .iter()
            .map(|hit| {
                serde_json::json!({
                    "relative_path": hit.location.relative_path,
                    "line": hit.location.line,
                    "line_end": hit.location.line_end,
                    "section": hit.location.section,
                    "file_name": hit.file_name,
                    "title": hit.title,
                    "snippet": hit.snippet,
                    "kind": hit.kind,
                    "task_open": hit.task_open,
                    "fuzzy": hit.fuzzy,
                    "score": hit.score,
                })
            })
            .collect();
        return Ok(serde_json::to_string(&serde_json::json!({
            "state": state,
            "hits": values,
        }))
        .unwrap_or_else(|_| serde_json::json!({"hits": []}).to_string()));
    }
    let fuzzy = hits.iter().filter(|hit| hit.fuzzy).count();
    let mut out = format!(
        "search: hits={} state={} fuzzy={}",
        hits.len(),
        state,
        fuzzy
    );
    for hit in hits {
        out.push(char::from(10u8));
        out.push_str(&format!(
            "hit: {} line={} section={} kind={} fuzzy={} text={}",
            hit.location.relative_path,
            hit.location.line,
            hit.location.section,
            hit.kind,
            hit.fuzzy,
            hit.snippet
        ));
    }
    Ok(out)
}

/// Build the disposable full-text index; never writes into the project.
pub fn search_build_report(root: &Path, data_dir: &Path) -> coresmart_core::Result<String> {
    if !root.is_dir() {
        return Err(Error::ProjectNotFound);
    }
    let summary = coresmart_core::LocalSearchIndex::new(root, data_dir).rebuild()?;
    Ok(format!(
        "index: state={} indexed={} skipped={} errors={}",
        summary.state, summary.indexed, summary.skipped, summary.errors
    ))
}

/// Rebuild the disposable index and return a compact read-only report.
pub fn index_rebuild_report(root: &Path, data_dir: &Path) -> coresmart_core::Result<String> {
    let Some(manifest) = coresmart_core::Manifest::try_load(root)? else {
        return Ok(String::from("index: state=missing-binding"));
    };
    let summary = coresmart_core::rebuild_index(root, &manifest, data_dir)?;
    Ok(format!(
        "index: state={} files={} lines={} skipped={}",
        state_name(summary.state),
        summary.files,
        summary.lines,
        summary.skipped
    ))
}

/// Report index state without creating or refreshing the index.
pub fn index_status_report(root: &Path, data_dir: &Path) -> coresmart_core::Result<String> {
    let status = coresmart_core::index_status(root, data_dir)?;
    let diagnostics = if status.diagnostics.is_empty() {
        String::from("none")
    } else {
        status.diagnostics.join(",")
    };
    Ok(format!(
        "index: state={} files={} diagnostics={}",
        state_name(status.state),
        status.files,
        diagnostics
    ))
}

/// Search an existing index and return relative paths, lines and text only.
pub fn index_search_report(
    root: &Path,
    data_dir: &Path,
    query: &str,
    limit: usize,
) -> coresmart_core::Result<String> {
    let hits = coresmart_core::search_index(root, data_dir, query, limit)?;
    let mut out = format!("search: hits={}", hits.len());
    for hit in hits {
        out.push(char::from(10u8));
        out.push_str(&format!(
            "hit: {} line={} text={}",
            hit.relative, hit.line, hit.text
        ));
    }
    Ok(out)
}

fn parse_origin(value: &str) -> coresmart_core::Result<Origin> {
    match value {
        "ai" => Ok(Origin::Ai),
        "human" => Ok(Origin::Human),
        other => Err(Error::BadOrigin(other.to_string())),
    }
}

fn report<T>(result: coresmart_core::Result<T>, render: impl FnOnce(T) -> String) -> i32 {
    match result {
        Ok(value) => {
            println!("{}", render(value));
            0
        }
        Err(err) => {
            eprintln!("{APP_NAME}: error: {err}");
            1
        }
    }
}

/// Validate a method pack folder and build its read-only text report.
pub fn validate_pack(dir: &Path) -> coresmart_core::Result<String> {
    let report = coresmart_core::pack::load(dir)?;
    let mut out = format!(
        "pack: {} {}\nschema: {}\nentities: {}, templates: {}, views: {}, gates: {}\n",
        report.pack.pack.id,
        report.pack.pack.version,
        report.pack.schema,
        report.pack.entities.len(),
        report.pack.templates.len(),
        report.pack.views.len(),
        report.pack.gates.len(),
    );
    if !report.warnings.is_empty() {
        out.push_str("\ndiagnostics:\n");
        for warning in &report.warnings {
            out.push_str(&format!("  - {warning}\n"));
        }
    }
    Ok(out)
}

/// Build a read-only onboarding summary with paths and lines, never cell text.
pub fn onboard_report(root: &Path) -> coresmart_core::Result<String> {
    let report = coresmart_core::onboard_scan(root)?;
    let mut out = format!(
        "onboard: files={} candidates={} truncated={}\n",
        report.scanned_files,
        report.candidates.len(),
        report.truncated
    );
    for candidate in &report.candidates {
        out.push_str(&format!(
            "table: {} line={} rows={} status={} bound={}\n",
            candidate.relative,
            candidate.line,
            candidate.rows,
            candidate.status_hint.as_deref().unwrap_or("-"),
            candidate.bound
        ));
    }
    for diagnostic in &report.diagnostics {
        out.push_str(&format!(
            "diagnostic: {} relative={} line={}\n",
            diagnostic.code, diagnostic.relative, diagnostic.line
        ));
    }
    Ok(out)
}

/// Build a read-only folder-board summary with no cell content.
pub fn folder_board_report(root: &Path, packs_dir: &Path) -> coresmart_core::Result<String> {
    let Some(manifest) = coresmart_core::Manifest::try_load(root)? else {
        let mut out = String::from("folder-board: state=missing-binding");
        out.push(char::from(10u8));
        return Ok(out);
    };
    let mut packs = Vec::new();
    if packs_dir.join("pack.toml").is_file() {
        if let Ok(report) = coresmart_core::pack::load(packs_dir) {
            packs.push(report.pack);
        }
    }
    if let Ok(entries) = fs::read_dir(packs_dir) {
        for entry in entries.flatten() {
            if entry.path().join("pack.toml").is_file() {
                if let Ok(report) = coresmart_core::pack::load(&entry.path()) {
                    packs.push(report.pack);
                }
            }
        }
    }
    let view = coresmart_core::build_folder_board(root, &manifest, &packs)?;
    let mut out = format!(
        "folder-board: state={} binding={} total={}",
        view.state.as_str(),
        view.binding,
        view.total
    );
    out.push(char::from(10u8));
    for column in &view.columns {
        out.push_str(&format!(
            "column: {} cards={}",
            column.status,
            column.cards.len()
        ));
        out.push(char::from(10u8));
    }
    for diagnostic in &view.diagnostics {
        out.push_str(&format!("diagnostic: {}", diagnostic));
        out.push(char::from(10u8));
    }
    Ok(out)
}

/// Run a parsed command; returns the process exit code.
pub fn thinking_report(root: &Path) -> coresmart_core::Result<String> {
    let Some(manifest) = coresmart_core::Manifest::try_load(root)? else {
        let mut out = String::from("thinking: state=missing-binding");
        out.push(char::from(10u8));
        return Ok(out);
    };
    let cockpit = coresmart_core::build_cockpit(root, &manifest)?;
    let steps = coresmart_core::build_session(&cockpit);
    let memory = coresmart_core::build_decision_memory(root, &manifest)?;
    let mut out = format!(
        "thinking: steps={} decisions={}",
        steps.len(),
        memory.records.len()
    );
    out.push(char::from(10u8));
    for step in steps {
        out.push_str(&format!(
            "step: {} focus={}",
            step.id,
            step.focus_slot.unwrap_or_else(|| "-".to_string())
        ));
        out.push(char::from(10u8));
    }
    for record in memory.records {
        out.push_str(&format!("decision: {} line={}", record.title, record.line));
        out.push(char::from(10u8));
    }
    Ok(out)
}

/// Run a parsed command; returns the process exit code.
///
/// Exit codes: `0` ok (or no manifest), `1` error, `2` missing targets.
pub fn run(cli: Cli) -> i32 {
    let data_dir = cli.data_dir.unwrap_or_else(workflow::default_data_dir);
    match cli.command {
        Command::Inspect { root, json } => match inspect(&root, json) {
            Ok(outcome) => {
                println!("{}", outcome.report);
                outcome.code
            }
            Err(err) => {
                eprintln!("{APP_NAME}: error: {err}");
                1
            }
        },
        Command::Onboard { root } => report(onboard_report(&root), |text| text),
        Command::FolderBoard { root, packs_dir } => {
            let dir = packs_dir
                .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs"));
            report(folder_board_report(&root, &dir), |text| text)
        }
        Command::Thinking { root } => report(thinking_report(&root), |text| text),
        Command::Search { query, root, json } => {
            report(search_report(&root, &data_dir, &query, 20, json), |text| {
                text
            })
        }
        Command::SearchBuild { root } => report(search_build_report(&root, &data_dir), |text| text),
        Command::Index { command } => match command {
            IndexCommand::Rebuild { root } => {
                report(index_rebuild_report(&root, &data_dir), |text| text)
            }
            IndexCommand::Status { root } => {
                report(index_status_report(&root, &data_dir), |text| text)
            }
            IndexCommand::Search { root, query, limit } => report(
                index_search_report(&root, &data_dir, &query, limit),
                |text| text,
            ),
        },
        Command::Propose {
            root,
            binding,
            content_file,
            origin,
        } => {
            let content = fs::read_to_string(&content_file)
                .map_err(|source| Error::WriteIo(content_file.display().to_string(), source));
            let prepared =
                content.and_then(|text| parse_origin(&origin).map(|origin| (text, origin)));
            match prepared {
                Ok((text, origin)) => report(
                    workflow::propose(&root, &data_dir, &binding, &text, origin),
                    |proposal| proposal.id,
                ),
                Err(err) => {
                    eprintln!("{APP_NAME}: error: {err}");
                    1
                }
            }
        }
        Command::Apply { id, root } => report(workflow::apply(&root, &data_dir, &id), |proposal| {
            format!("applied {}", proposal.id)
        }),
        Command::List { root } => report(workflow::list(&root, &data_dir), |proposals| {
            proposals
                .iter()
                .map(|proposal| {
                    format!(
                        "{}  {}  {:?}",
                        proposal.id, proposal.binding, proposal.status
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        }),
        Command::Pack { command } => match command {
            PackCommand::Validate { dir } => report(validate_pack(&dir), |text| text),
        },
    }
}

/// Result of `inspect`: the report text plus the process exit code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub report: String,
    pub code: i32,
}

/// Build the inspect report for `root` (read-only; never writes).
pub fn inspect(root: &Path, json: bool) -> coresmart_core::Result<Outcome> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let manifest = Manifest::try_load(&root)?;

    let mut diagnostics: Vec<String> = Vec::new();
    let mut code = 0;

    if let Some(manifest) = &manifest {
        let resolved = resolve_bindings(&root, manifest)?;
        let folders = coresmart_core::list_folders(&root, manifest)?;
        let missing = resolved.iter().filter(|b| !b.exists).count();
        code = if missing == 0 { 0 } else { 2 };

        diagnostics.extend(
            manifest
                .unknown_keys()
                .iter()
                .map(|key| format!("unchecked top-level key: {key}")),
        );
        for binding in &resolved {
            diagnostics.extend(binding.warnings.iter().cloned());
        }

        let report = if json {
            render_json(&root, manifest, &resolved, &folders, &diagnostics)
        } else {
            render_text(&root, manifest, &resolved, &folders, &diagnostics)
        };
        return Ok(Outcome { report, code });
    }

    let report = if json {
        serde_json::json!({
            "manifest": null,
            "root": root.display().to_string(),
            "diagnostics": [],
            "note": "no coresmart.toml found; the folder was not modified",
        })
        .to_string()
    } else {
        format!(
            "{APP_NAME}\nroot: {}\n\nno coresmart.toml found — the folder was not modified.\n\
             See docs/WORKSPACE-SPEC.md to describe this project.\n",
            root.display()
        )
    };
    Ok(Outcome { report, code })
}

fn render_text(
    root: &Path,
    manifest: &Manifest,
    resolved: &[coresmart_core::ResolvedBinding],
    folders: &BTreeMap<String, Vec<FolderEntry>>,
    diagnostics: &[String],
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "{APP_NAME} workspace: {}\n",
        manifest.project.name
    ));
    out.push_str(&format!(
        "manifest: {}\n",
        root.join(coresmart_core::MANIFEST_FILE).display()
    ));
    out.push_str(&format!("schema:   {}\n", manifest.schema));
    if let Some(id) = &manifest.project.id {
        out.push_str(&format!(
            "project:  {id} (lang: {})\n",
            manifest.project.lang
        ));
    }
    out.push_str("\nbindings:\n");
    for binding in resolved {
        let status = if binding.exists { "ok     " } else { "missing" };
        out.push_str(&format!(
            "  {status}  {:<14} {:<9} {}\n",
            binding.id, binding.kind, binding.relative
        ));
        if let Some(entries) = folders.get(&binding.id) {
            for entry in entries {
                let title = entry.title.as_deref().unwrap_or("");
                out.push_str(&format!("      - {}  {}\n", entry.file, title));
            }
        }
    }
    if !diagnostics.is_empty() {
        out.push_str("\ndiagnostics:\n");
        for diagnostic in diagnostics {
            out.push_str(&format!("  - {diagnostic}\n"));
        }
    }
    let missing = resolved.iter().filter(|b| !b.exists).count();
    out.push_str(&format!(
        "\n{} binding(s), {missing} missing\n",
        resolved.len()
    ));
    out
}

fn render_json(
    root: &Path,
    manifest: &Manifest,
    resolved: &[coresmart_core::ResolvedBinding],
    folders: &BTreeMap<String, Vec<FolderEntry>>,
    diagnostics: &[String],
) -> String {
    let bindings: Vec<serde_json::Value> = resolved
        .iter()
        .map(|b| {
            let mut value = serde_json::json!({
                "id": b.id,
                "kind": b.kind,
                "path": b.relative,
                "exists": b.exists,
            });
            if let Some(entries) = folders.get(&b.id) {
                let rendered: Vec<serde_json::Value> = entries
                    .iter()
                    .map(|entry| {
                        serde_json::json!({
                            "file": entry.file,
                            "title": entry.title,
                            "date": entry.date,
                        })
                    })
                    .collect();
                value["entries"] = serde_json::Value::Array(rendered);
            }
            value
        })
        .collect();
    let missing = resolved.iter().filter(|b| !b.exists).count();
    serde_json::json!({
        "project": {
            "id": manifest.project.id,
            "name": manifest.project.name,
            "lang": manifest.project.lang,
        },
        "manifest": root.join(coresmart_core::MANIFEST_FILE).display().to_string(),
        "schema": manifest.schema,
        "bindings": bindings,
        "diagnostics": diagnostics,
        "summary": { "total": resolved.len(), "missing": missing },
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    const MANIFEST: &str = r#"
schema = "coresmart/workspace@1"

[project]
id    = "atlas"
name  = "Atlas"
lang  = "en"

[bindings.current-plan]
kind = "field"
file = "control/current-plan.md"

[bindings.reports]
kind = "folder"
path = "control/reports"
glob = "*.md"
"#;

    fn fixture() -> (tempfile::TempDir, PathBuf) {
        let dir = tempdir().unwrap();
        let root = dir.path().join("atlas");
        fs::create_dir_all(root.join("control")).unwrap();
        fs::write(root.join("control/current-plan.md"), "# Current plan\n").unwrap();
        fs::write(root.join("coresmart.toml"), MANIFEST).unwrap();
        (dir, root)
    }

    #[test]
    fn reports_missing_targets_with_exit_code_2() {
        let (_dir, root) = fixture();
        let outcome = inspect(&root, false).unwrap();
        assert_eq!(outcome.code, 2);
        assert!(outcome.report.contains("Atlas"));
        assert!(outcome.report.contains("missing  reports"));
        assert!(outcome.report.contains("2 binding(s), 1 missing"));
    }

    #[test]
    fn all_present_exits_zero() {
        let (_dir, root) = fixture();
        fs::create_dir_all(root.join("control/reports")).unwrap();
        let outcome = inspect(&root, false).unwrap();
        assert_eq!(outcome.code, 0);
    }

    #[test]
    fn json_report_parses() {
        let (_dir, root) = fixture();
        let outcome = inspect(&root, true).unwrap();
        let value: serde_json::Value = serde_json::from_str(&outcome.report).unwrap();
        assert_eq!(value["project"]["name"], "Atlas");
        assert_eq!(value["summary"]["total"], 2);
        assert_eq!(value["summary"]["missing"], 1);
    }

    #[test]
    fn no_manifest_leaves_the_folder_untouched() {
        let dir = tempdir().unwrap();
        let outcome = inspect(dir.path(), false).unwrap();
        assert_eq!(outcome.code, 0);
        assert!(outcome.report.contains("was not modified"));
    }

    #[test]
    fn invalid_manifest_is_an_error() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("coresmart.toml"),
            "schema = \"coresmart/workspace@2\"\n",
        )
        .unwrap();
        assert!(inspect(dir.path(), false).is_err());
    }

    #[test]
    fn folder_entries_appear_in_the_text_report() {
        let (_dir, root) = fixture();
        fs::create_dir_all(root.join("control/reports")).unwrap();
        fs::write(
            root.join("control/reports/a.md"),
            "---\ntitle: Alpha\n---\n",
        )
        .unwrap();
        let outcome = inspect(&root, false).unwrap();
        assert_eq!(outcome.code, 0);
        assert!(outcome.report.contains("Alpha"));
        assert!(outcome.report.contains("control/reports/a.md"));
    }

    #[test]
    fn json_report_exposes_folder_entries() {
        let (_dir, root) = fixture();
        fs::create_dir_all(root.join("control/reports")).unwrap();
        fs::write(
            root.join("control/reports/b.md"),
            "---\ndate: 2026-12-02\n---\n",
        )
        .unwrap();
        let outcome = inspect(&root, true).unwrap();
        let value: serde_json::Value = serde_json::from_str(&outcome.report).unwrap();
        let bindings = value["bindings"].as_array().unwrap();
        let reports = bindings
            .iter()
            .find(|binding| binding["id"] == "reports")
            .unwrap();
        assert_eq!(reports["entries"][0]["date"], "2026-12-02");
    }
}
