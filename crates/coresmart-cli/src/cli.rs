//! CLI implementation: `coresmart inspect`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

use coresmart_core::SearchIndex;
use coresmart_core::{resolve_bindings, Error, FolderEntry, Manifest, Origin, APP_NAME};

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
    /// Propose a status-cell change on one existing table row (M9.2).
    ProposeStatus {
        #[arg(default_value = ".")]
        root: PathBuf,
        /// Writable table binding id.
        #[arg(long)]
        binding: String,
        /// One-based data row offset in a table, or card ordinal in a front-matter board.
        #[arg(long, conflicts_with = "file")]
        row: Option<usize>,
        /// Workspace-relative file for a front-matter board.
        #[arg(long)]
        file: Option<String>,
        /// New status value written into the cell.
        #[arg(long)]
        value: String,
        /// Required human-readable reason for the change.
        #[arg(long)]
        reason: String,
        /// Author of the proposal: `human` or `ai`.
        #[arg(long, default_value = "human")]
        origin: String,
    },
    /// Apply an approved proposal by id.
    Apply {
        id: String,
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Explicitly reject a pending proposal without touching the project.
    Reject {
        id: String,
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// List stored proposals, oldest first.
    List {
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Show the table-backed board, including one supplied by an external profile.
    Board {
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Create, list or clear a saved board profile in application data.
    BoardProfile {
        #[command(subcommand)]
        command: BoardProfileCommand,
    },
    /// Inspect method packs.
    Pack {
        #[command(subcommand)]
        command: PackCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum BoardProfileCommand {
    /// Select a discovered table or front-matter key and save it outside the project.
    Select {
        #[arg(default_value = ".")]
        root: PathBuf,
        /// Relative Markdown file inside the opened folder (table selection).
        #[arg(long)]
        file: Option<String>,
        /// One-based header line of the chosen table (table selection).
        #[arg(long)]
        line: Option<usize>,
        /// Exact header text for the status column (table selection).
        #[arg(long)]
        status_header: Option<String>,
        /// Exact header text for the title column (table selection).
        #[arg(long)]
        title_header: Option<String>,
        /// Optional exact header text for an id column (table selection).
        #[arg(long)]
        id_header: Option<String>,
        /// Front-matter status key (front-matter selection).
        #[arg(long)]
        key: Option<String>,
        /// Optional workspace-relative file glob for the front-matter selection.
        #[arg(long)]
        glob: Option<String>,
        /// Optional front-matter title key.
        #[arg(long)]
        title_key: Option<String>,
    },
    /// List the saved profile for this folder without showing a path.
    List {
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Delete the saved profile; proposals and audit are kept.
    Clear {
        #[arg(default_value = ".")]
        root: PathBuf,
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
    let status = index.status()?;
    let state = status.state;
    let indexed = status.indexed;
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
            "indexed": indexed,
            "hits": values,
        }))
        .unwrap_or_else(|_| serde_json::json!({"hits": []}).to_string()));
    }
    let fuzzy = hits.iter().filter(|hit| hit.fuzzy).count();
    let mut out = format!(
        "search: hits={} state={} fuzzy={} indexed={}",
        hits.len(),
        state,
        fuzzy,
        indexed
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

/// Write-path report with distinct exit codes for the two M9.2 refusals.
///
/// `3` is a stale base hash and `4` is an ambiguous row; other failures keep
/// the existing `1`, and success keeps `0`.
fn report_write<T>(result: coresmart_core::Result<T>, render: impl FnOnce(T) -> String) -> i32 {
    match result {
        Ok(value) => {
            println!("{}", render(value));
            0
        }
        Err(err) => {
            let code = match err {
                Error::StaleHash { .. } | Error::ProfileStale(_) => 3,
                Error::AmbiguousRow { .. } | Error::ProfileAmbiguous(_) => 4,
                _ => 1,
            };
            eprintln!("{APP_NAME}: error: {err}");
            code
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
    onboard_report_in(root, &workflow::default_data_dir())
}

/// Read-only onboarding report against the profile/manifest actually in force.
pub fn onboard_report_in(
    root: &Path,
    data_dir: &std::path::Path,
) -> coresmart_core::Result<String> {
    let manifest =
        coresmart_core::profile::try_resolve(root, data_dir)?.map(|resolution| resolution.manifest);
    let report = coresmart_core::onboard_scan_with_manifest(
        root,
        &coresmart_core::onboard::ScanLimits::default(),
        manifest,
    )?;
    let mut out = format!(
        "onboard: files={} candidates={} truncated={}\n",
        report.scanned_files,
        report.candidates.len(),
        report.truncated
    );
    for candidate in &report.candidates {
        out.push_str(&format!(
            "table: {} ordinal={} line={} rows={} headers={} status={} hint_status={} hint_title={} hint_id={} bound={}\n",
            candidate.relative,
            candidate.ordinal,
            candidate.line,
            candidate.rows,
            candidate.headers.join("|"),
            candidate.status_hint.as_deref().unwrap_or("-"),
            candidate.hints.status.as_deref().unwrap_or("-"),
            candidate.hints.title.as_deref().unwrap_or("-"),
            candidate.hints.id.as_deref().unwrap_or("-"),
            candidate.bound
        ));
    }
    for candidate in &report.frontmatter {
        out.push_str(&format!(
            "frontmatter: key={} files={} hinted={}\n",
            candidate.key, candidate.files, candidate.hinted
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

/// Render the table-backed board from the manifest or profile in force.
pub fn board_report(root: &Path, data_dir: &std::path::Path) -> coresmart_core::Result<String> {
    let resolution = coresmart_core::profile::resolve(root, data_dir)?;
    resolution.writable()?;
    let view = coresmart_core::build_board(root, &resolution.manifest)?;
    let mut out = format!(
        "board: state={} binding={} total={}\n",
        view.state.as_str(),
        view.binding,
        view.total
    );
    for column in &view.columns {
        out.push_str(&format!(
            "column: {} cards={}\n",
            column.status,
            column.cards.len()
        ));
        for card in &column.cards {
            out.push_str(&format!(
                "card: {} row={} title={}\n",
                card.id, card.row, card.title
            ));
        }
    }
    for diagnostic in &view.diagnostics {
        out.push_str(&format!("diagnostic: {diagnostic}\n"));
    }
    Ok(out)
}

fn board_profile_list(root: &Path, data_dir: &std::path::Path) -> coresmart_core::Result<String> {
    let hash = coresmart_core::workspace_id(root)?;
    let saved = coresmart_core::profile::load_saved(root, data_dir)?;
    let Some(saved) = saved else {
        return Ok("profile: none\n".to_string());
    };
    let state = coresmart_core::profile::try_resolve(root, data_dir)?
        .map(|resolution| match resolution.state {
            coresmart_core::ProfileState::Active => "active",
            coresmart_core::ProfileState::Stale => "stale",
            coresmart_core::ProfileState::Ambiguous => "ambiguous",
            coresmart_core::ProfileState::Shadowed => "shadowed",
            coresmart_core::ProfileState::None => "none",
        })
        .unwrap_or("none");
    let mut out = format!("profile: hash={hash} state={state}\n");
    for (id, binding) in saved.bindings {
        if let Some(fingerprint) = coresmart_core::profile::TableFingerprint::from_binding(&binding)
        {
            out.push_str(&format!(
                "binding: {id} file={} ordinal={} headers={}\n",
                fingerprint.relative,
                fingerprint.ordinal,
                fingerprint.headers.join("|")
            ));
        }
    }
    Ok(out)
}

fn board_profile_select(
    root: &Path,
    data_dir: &std::path::Path,
    selection: &coresmart_core::BoardProfileSelection,
) -> coresmart_core::Result<String> {
    let addition = coresmart_core::profile::manifest_from_selection(root, selection)?;
    let manifest = coresmart_core::profile::merge_saved(root, data_dir, addition)?;
    let text = coresmart_core::profile::to_text(&manifest)?;
    coresmart_core::profile::save(root, data_dir, &text)?;
    Ok("profile: saved binding=board\n".to_string())
}

fn board_profile_select_frontmatter(
    root: &Path,
    data_dir: &std::path::Path,
    selection: &coresmart_core::FrontMatterProfileSelection,
) -> coresmart_core::Result<String> {
    let addition = coresmart_core::profile::manifest_from_frontmatter_selection(root, selection)?;
    let manifest = coresmart_core::profile::merge_saved(root, data_dir, addition)?;
    let text = coresmart_core::profile::to_text(&manifest)?;
    coresmart_core::profile::save(root, data_dir, &text)?;
    Ok("profile: saved binding=board-frontmatter\n".to_string())
}

fn board_profile_clear(root: &Path, data_dir: &std::path::Path) -> coresmart_core::Result<String> {
    coresmart_core::profile::delete(root, data_dir)?;
    Ok("profile: cleared\n".to_string())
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
/// Write commands use `3` for a stale hash and `4` for an ambiguous row.
pub fn run(cli: Cli) -> i32 {
    let data_dir = cli.data_dir.unwrap_or_else(workflow::default_data_dir);
    match cli.command {
        Command::Inspect { root, json } => match inspect_in(&root, json, &data_dir) {
            Ok(outcome) => {
                println!("{}", outcome.report);
                outcome.code
            }
            Err(err) => {
                eprintln!("{APP_NAME}: error: {err}");
                1
            }
        },
        Command::Onboard { root } => report(onboard_report_in(&root, &data_dir), |text| text),
        Command::Board { root } => report(board_report(&root, &data_dir), |text| text),
        Command::BoardProfile { command } => match command {
            BoardProfileCommand::Select {
                root,
                file,
                line,
                status_header,
                title_header,
                id_header,
                key,
                glob,
                title_key,
            } => {
                if let Some(key) = key {
                    if file.is_some()
                        || line.is_some()
                        || status_header.is_some()
                        || title_header.is_some()
                        || id_header.is_some()
                    {
                        eprintln!(
                            "{APP_NAME}: error: --key cannot be combined with table selection flags"
                        );
                        return 1;
                    }
                    let selection = coresmart_core::FrontMatterProfileSelection {
                        key,
                        glob,
                        title_key,
                    };
                    report(
                        board_profile_select_frontmatter(&root, &data_dir, &selection),
                        |text| text,
                    )
                } else {
                    let (Some(file), Some(line), Some(status_header), Some(title_header)) =
                        (file, line, status_header, title_header)
                    else {
                        eprintln!(
                            "{APP_NAME}: error: table selection needs --file, --line, --status-header and --title-header"
                        );
                        return 1;
                    };
                    let selection = coresmart_core::BoardProfileSelection {
                        relative: file,
                        line,
                        status_header,
                        title_header,
                        id_header,
                    };
                    report(board_profile_select(&root, &data_dir, &selection), |text| {
                        text
                    })
                }
            }
            BoardProfileCommand::List { root } => {
                report(board_profile_list(&root, &data_dir), |text| text)
            }
            BoardProfileCommand::Clear { root } => {
                report(board_profile_clear(&root, &data_dir), |text| text)
            }
        },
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
        Command::ProposeStatus {
            root,
            binding,
            row,
            file,
            value,
            reason,
            origin,
        } => match (parse_origin(&origin), row, file) {
            (Ok(origin), Some(row), None) => report_write(
                workflow::propose_status(&root, &data_dir, &binding, row, &value, &reason, origin),
                |proposal| proposal.id,
            ),
            (Ok(origin), None, Some(file)) => report_write(
                workflow::propose_status_file(
                    &root, &data_dir, &binding, &file, &value, &reason, origin,
                ),
                |proposal| proposal.id,
            ),
            (Err(err), _, _) => {
                eprintln!("{APP_NAME}: error: {err}");
                1
            }
            _ => {
                eprintln!("{APP_NAME}: error: one of --row or --file is required");
                1
            }
        },
        Command::Apply { id, root } => {
            report_write(workflow::apply(&root, &data_dir, &id), |proposal| {
                format!("applied {}", proposal.id)
            })
        }
        Command::Reject { id, root } => {
            report_write(workflow::reject(&root, &data_dir, &id), |proposal| {
                format!("rejected {}", proposal.id)
            })
        }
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
    inspect_in(root, json, &workflow::default_data_dir())
}

/// Inspect with an explicit application-data directory.
pub fn inspect_in(
    root: &Path,
    json: bool,
    data_dir: &std::path::Path,
) -> coresmart_core::Result<Outcome> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let resolution = coresmart_core::profile::try_resolve(&root, data_dir)?;
    let manifest = resolution.as_ref().map(|item| item.manifest.clone());

    let mut diagnostics: Vec<String> = Vec::new();
    let mut code = 0;
    if let Some(resolution) = &resolution {
        match resolution.state {
            coresmart_core::ProfileState::Shadowed => {
                diagnostics.push("saved profile is shadowed by the in-project manifest".to_string())
            }
            coresmart_core::ProfileState::Stale => {
                diagnostics.push("saved profile is stale; re-run board setup".to_string())
            }
            coresmart_core::ProfileState::Ambiguous => {
                diagnostics.push("saved profile is ambiguous; re-run board setup".to_string())
            }
            _ => {}
        }
    }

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
