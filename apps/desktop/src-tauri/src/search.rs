//! Read-only search command: pure projection, no workspace writes (ADR-0023).

use std::path::Path;

use coresmart_core::{parse_search, LocalSearchIndex, SearchIndex};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct SearchLocationView {
    pub relative_path: String,
    pub line: usize,
    pub line_end: usize,
    pub section: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct SearchHitView {
    pub location: SearchLocationView,
    pub file_name: String,
    pub title: String,
    pub snippet: String,
    pub kind: String,
    pub task_open: bool,
    pub fuzzy: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct SearchView {
    pub state: String,
    pub query: String,
    pub hits: Vec<SearchHitView>,
    pub scanned: usize,
    pub indexed: usize,
    pub skipped: usize,
    pub errors: usize,
    pub fuzzy_count: usize,
}

/// Build one read-only search view; never writes into the opened project.
pub fn view(root: &Path, text: &str) -> coresmart_core::Result<SearchView> {
    if !root.is_dir() {
        return Err(coresmart_core::Error::ProjectNotFound);
    }
    let query = parse_search(text)
        .map_err(|error| coresmart_core::Error::InvalidSearchQuery(error.to_string()))?;
    let data_dir = crate::workspace::data_dir();
    let index = LocalSearchIndex::new(root, &data_dir);
    let status = index.status()?;
    let hits = index.search(&query, 40)?;
    let fuzzy_count = hits.iter().filter(|hit| hit.fuzzy).count();
    Ok(SearchView {
        state: status.state,
        query: text.to_string(),
        hits: hits
            .into_iter()
            .map(|hit| SearchHitView {
                location: SearchLocationView {
                    relative_path: hit.location.relative_path,
                    line: hit.location.line,
                    line_end: hit.location.line_end,
                    section: hit.location.section,
                },
                file_name: hit.file_name,
                title: hit.title,
                snippet: hit.snippet,
                kind: hit.kind,
                task_open: hit.task_open,
                fuzzy: hit.fuzzy,
            })
            .collect(),
        scanned: status.scanned,
        indexed: status.indexed,
        skipped: status.skipped,
        errors: status.errors,
        fuzzy_count,
    })
}

#[cfg(test)]
mod tests {
    use super::view;

    #[test]
    fn invalid_query_is_an_error_not_a_panic() {
        let root = std::path::Path::new("/nonexistent-coresmart-search-project");
        assert!(view(root, "widget:foo").is_err());
    }
}
