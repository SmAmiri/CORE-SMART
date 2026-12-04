//! Read-only onboarding command models: discovery and temporary human mapping.

use std::path::Path;

use coresmart_core::{
    board_distinct_statuses, build_board_selection, onboard_scan, Result,
    TableSelection as KernelSelection,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::board::{self, BoardView};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct OnboardDiagnostic {
    pub code: String,
    pub relative: String,
    pub line: usize,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct TableCandidate {
    pub relative: String,
    pub line: usize,
    pub headers: Vec<String>,
    pub rows: usize,
    pub bound: bool,
    pub status_hint: Option<String>,
    pub usable: bool,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct OnboardReport {
    pub has_manifest: bool,
    pub candidates: Vec<TableCandidate>,
    pub diagnostics: Vec<OnboardDiagnostic>,
    pub scanned_files: usize,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct StatusPreview {
    pub distinct: usize,
    pub rows: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct TableSelection {
    pub relative: String,
    pub line: usize,
    pub status_header: String,
    pub title_header: Option<String>,
}

impl From<TableSelection> for KernelSelection {
    fn from(value: TableSelection) -> Self {
        Self {
            relative: value.relative,
            line: value.line,
            status_header: value.status_header,
            title_header: value.title_header,
        }
    }
}

/// Discover candidate tables and stable binding-gap diagnostics.
pub fn scan(root: &Path) -> Result<OnboardReport> {
    let report = onboard_scan(root)?;
    Ok(OnboardReport {
        has_manifest: report.has_manifest,
        candidates: report
            .candidates
            .into_iter()
            .map(|candidate| TableCandidate {
                relative: candidate.relative,
                line: candidate.line,
                headers: candidate.headers,
                rows: candidate.rows,
                bound: candidate.bound,
                status_hint: candidate.status_hint,
                usable: candidate.usable,
                reasons: candidate.reasons.into_iter().map(str::to_string).collect(),
            })
            .collect(),
        diagnostics: report
            .diagnostics
            .into_iter()
            .map(|diagnostic| OnboardDiagnostic {
                code: diagnostic.code.to_string(),
                relative: diagnostic.relative,
                line: diagnostic.line,
                detail: diagnostic.detail.to_string(),
            })
            .collect(),
        scanned_files: report.scanned_files,
        truncated: report.truncated,
    })
}

/// Count distinct status values before a board is rendered.
pub fn distinct(root: &Path, selection: TableSelection) -> Result<StatusPreview> {
    let preview = board_distinct_statuses(root, &selection.into())?;
    Ok(StatusPreview {
        distinct: preview.distinct,
        rows: preview.rows,
    })
}

/// Render the selected table through the existing board projection.
pub fn preview(root: &Path, selection: TableSelection) -> Result<BoardView> {
    let view = build_board_selection(root, &selection.into())?;
    Ok(board::from_kernel(view, false))
}
