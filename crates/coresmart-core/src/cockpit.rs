//! Read-only strategic cockpit projection.
//!
//! The cockpit presents seven canonical slots in a fixed order. Slot ids are
//! English and project-independent; a project maps them onto its own files
//! through the manifest. Building a view only reads files: no index is kept
//! (ADR-0005) and nothing is written into the workspace (ADR-0006).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::error::{Error, Result};
use crate::manifest::Manifest;
use crate::paths::{resolve_bindings, ResolvedBinding};

/// Canonical cockpit slots in display order; part of the English contract.
pub const SLOTS: [&str; 7] = [
    "current-plan",
    "current-point",
    "problems",
    "obstacles",
    "decisions",
    "tasks",
    "reports",
];

/// Accepted aliases for a canonical slot, in priority order. Existing packs
/// use singular entity ids and call an obstacle a blocker; both still map to
/// the same cockpit slot without changing the pack contract.
fn aliases(id: &str) -> &'static [&'static str] {
    match id {
        "problems" => &["problem", "problems"],
        "obstacles" => &["blocker", "blockers", "obstacles"],
        "decisions" => &["decision", "decisions"],
        "tasks" => &["task", "tasks"],
        "reports" => &["report", "reports"],
        _ => &[],
    }
}

/// Stable anomaly codes, also used as Fluent key suffixes by UI layers.
pub const MISSING_BINDING: &str = "missing-binding";
pub const MISSING_FILE: &str = "missing-file";
pub const EMPTY_SLOT: &str = "empty-slot";

/// Freshness of a cockpit slot, derived only from what is on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// Bound, present and carrying content.
    Fresh,
    /// Bound and present, but the target has no content yet.
    Stale,
    /// Unbound or the declared target does not exist.
    Unknown,
}

impl Freshness {
    /// Stable English value for transports and locale lookups.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Stale => "stale",
            Self::Unknown => "unknown",
        }
    }
}

/// One row of the cockpit, in canonical slot order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub id: String,
    pub kind: String,
    pub relative: String,
    pub present: bool,
    pub entries: usize,
    pub date: Option<String>,
    pub freshness: Freshness,
    pub anomalies: Vec<String>,
}

/// A complete seven-slot cockpit view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitView {
    pub slots: Vec<Slot>,
    pub anomalies: Vec<String>,
}

/// Build the cockpit from a manifest and the files it points at.
///
/// The seven slots always appear, even when a project binds none of them;
/// missing bindings are reported rather than hidden. Table parsing is out of
/// scope for v1, so a table slot counts as one entry when its file is
/// non-empty.
pub fn build(root: &Path, manifest: &Manifest) -> Result<CockpitView> {
    let resolved = resolve_bindings(root, manifest)?;
    let by_id: BTreeMap<&str, &ResolvedBinding> = resolved
        .iter()
        .map(|binding| (binding.id.as_str(), binding))
        .collect();
    let folders = crate::listing::list_folders(root, manifest)?;

    let mut slots = Vec::with_capacity(SLOTS.len());

    for id in SLOTS {
        let matched = by_id.get(id).map(|binding| (id, binding)).or_else(|| {
            aliases(id)
                .iter()
                .find_map(|alias| by_id.get(alias).map(|binding| (*alias, binding)))
        });
        let Some((bound_id, binding)) = matched else {
            slots.push(Slot {
                id: id.to_string(),
                kind: "unbound".to_string(),
                relative: String::new(),
                present: false,
                entries: 0,
                date: None,
                freshness: Freshness::Unknown,
                anomalies: vec![MISSING_BINDING.to_string()],
            });
            continue;
        };

        let mut row_anomalies = Vec::new();
        let mut entries = 0usize;
        let mut date = None;

        if !binding.exists {
            row_anomalies.push(MISSING_FILE.to_string());
        } else if binding.kind == "folder" {
            let listed = folders.get(bound_id).cloned().unwrap_or_default();
            entries = listed.len();
            date = listed.iter().filter_map(|item| item.date.clone()).max();
            if entries == 0 {
                row_anomalies.push(EMPTY_SLOT.to_string());
            }
        } else {
            let text = fs::read_to_string(&binding.target).map_err(|source| Error::EntryRead {
                path: binding.relative.clone(),
                source,
            })?;
            date = crate::frontmatter::parse(&text)?
                .get("date")
                .map(str::to_string);
            entries = usize::from(!text.trim().is_empty());
            if entries == 0 {
                row_anomalies.push(EMPTY_SLOT.to_string());
            }
        }

        let freshness = if row_anomalies.iter().any(|item| item == MISSING_FILE) {
            Freshness::Unknown
        } else if entries == 0 {
            Freshness::Stale
        } else {
            Freshness::Fresh
        };
        slots.push(Slot {
            id: id.to_string(),
            kind: binding.kind.clone(),
            relative: binding.relative.clone(),
            present: binding.exists,
            entries,
            date,
            freshness,
            anomalies: row_anomalies,
        });
    }

    let anomalies: Vec<String> = slots
        .iter()
        .flat_map(|slot| slot.anomalies.iter().cloned())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();

    Ok(CockpitView { slots, anomalies })
}
