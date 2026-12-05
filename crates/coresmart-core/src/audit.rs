//! Append-only JSON Lines audit trail, one log per workspace.
//! The log lives in CORE-SMART's data directory (ADR-0013), never in the
//! project (ADR-0006). Each line is one complete event, so new entries can be
//! appended without rewriting earlier ones (ADR-0014). Events carry identity,
//! never local paths or personal data.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::proposal::Origin;

/// File name of the per-workspace audit trail.
pub const AUDIT_FILE: &str = "audit.jsonl";

/// What happened to a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Proposed,
    Applied,
    Stale,
    Rejected,
    Ambiguous,
}

/// One audit record. `timestamp` is Unix milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub timestamp: u64,
    pub kind: EventKind,
    pub proposal_id: String,
    pub origin: Origin,
    pub binding: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl Event {
    pub fn new(
        kind: EventKind,
        proposal_id: impl Into<String>,
        origin: Origin,
        binding: impl Into<String>,
        detail: Option<String>,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis() as u64)
            .unwrap_or(0);
        Self {
            timestamp,
            kind,
            proposal_id: proposal_id.into(),
            origin,
            binding: binding.into(),
            detail,
        }
    }
}

/// The JSON Lines audit log of one workspace.
#[derive(Debug, Clone)]
pub struct AuditLog {
    path: PathBuf,
}

impl AuditLog {
    pub fn new(workspace_dir: PathBuf) -> Self {
        Self {
            path: workspace_dir.join(AUDIT_FILE),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append one event as a single line. Earlier lines are never rewritten.
    pub fn append(&self, event: &Event) -> Result<()> {
        let mut line = serde_json::to_string(event).map_err(Error::AuditEncode)?;
        line.push('\n');
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|source| Error::AuditIo(parent.display().to_string(), source))?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|source| Error::AuditIo(self.path.display().to_string(), source))?;
        file.write_all(line.as_bytes())
            .map_err(|source| Error::AuditIo(self.path.display().to_string(), source))
    }

    /// Read all events in append order; a missing log is an empty log.
    pub fn read_all(&self) -> Result<Vec<Event>> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => return Err(Error::AuditIo(self.path.display().to_string(), source)),
        };
        let mut events = Vec::new();
        for (index, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let event = serde_json::from_str(line).map_err(|source| Error::AuditDecode {
                path: self.path.display().to_string(),
                line: index + 1,
                source,
            })?;
            events.push(event);
        }
        Ok(events)
    }
}
