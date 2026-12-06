//! Proposal model and durable per-proposal JSON storage.
//! Proposals are artifacts of CORE-SMART, not of the opened project: they live
//! in the application data directory under a hash-named workspace folder
//! (ADR-0013, ADR-0006). A human approves a proposal before it can be applied
//! (ADR-0008, ADR-0014).

use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ulid::{Generator, Ulid};

use crate::error::{Error, Result};

/// Sub-folder holding one JSON file per proposal.
pub const PROPOSALS_DIR: &str = "proposals";

static GENERATOR: Mutex<Generator> = Mutex::new(Generator::new());

fn next_ulid() -> Ulid {
    let mut generator = GENERATOR.lock().unwrap_or_else(|err| err.into_inner());
    match generator.generate() {
        Ok(id) => id,
        Err(overflow) => overflow.commit_overflow_increment(),
    }
}

/// Return a new, monotonically sortable ULID in its canonical 26-character form.
pub fn new_id() -> String {
    next_ulid().to_string()
}

/// SHA-256 of the exact bytes, encoded as 64 lowercase hex characters.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// Data folder for `workspace_root`: SHA-256 of its canonical path, inside
/// `data_dir`. The hash keeps local paths out of directory names (ADR-0014).
pub fn workspace_dir(data_dir: &Path, workspace_root: &Path) -> Result<PathBuf> {
    Ok(data_dir.join(crate::profile::workspace_id(workspace_root)?))
}

/// Who authored a proposal. Non-human proposals always need approval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Human,
    Ai,
}

/// Lifecycle state of a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pending,
    Applied,
    Stale,
    Rejected,
    Ambiguous,
}

/// The mapped id column and value that identifies one row, when available.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowId {
    pub header: String,
    pub value: String,
}

/// Stable key of one existing table row (ADR-0025 decision 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowKey {
    /// SHA-256 of the exact source row bytes, excluding its line ending.
    pub hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<RowId>,
}

/// Structured edit carried by a proposal. Absent in proposals from M2 to M8.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProposedEdit {
    SetCell {
        binding: String,
        index: usize,
        header: String,
        key: RowKey,
        value: String,
    },
    /// Replace one scalar of a front-matter key (ADR-0027).
    ///
    /// `file` is the workspace-relative file that carries the key; it is part
    /// of the row identity (ADR-0027 clause 6) and is required for folder
    /// bindings, where one binding covers several files.
    SetFrontMatter {
        binding: String,
        file: String,
        key: String,
        line_hash: String,
        value: String,
    },
}

/// An edit proposed against the bytes of a specific binding file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    pub id: String,
    pub origin: Origin,
    pub binding: String,
    pub content: String,
    pub base_hash: String,
    /// Creation time as Unix milliseconds; taken from the ULID timestamp.
    pub created_at: u64,
    pub status: Status,
    /// Additive from M9.2; older JSON without this field still decodes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit: Option<ProposedEdit>,
    /// Additive from M9.3; older JSON decodes with an empty reason.
    #[serde(default)]
    pub reason: String,
}

impl Proposal {
    /// Record that the target file changed after this proposal was made.
    pub fn mark_stale(&mut self) {
        self.status = Status::Stale;
    }

    /// Record that the target row could not be identified uniquely.
    pub fn mark_ambiguous(&mut self) {
        self.status = Status::Ambiguous;
    }

    pub fn new(
        origin: Origin,
        binding: impl Into<String>,
        content: impl Into<String>,
        base_hash: impl Into<String>,
    ) -> Self {
        let id = next_ulid();
        Self {
            id: id.to_string(),
            origin,
            binding: binding.into(),
            content: content.into(),
            base_hash: base_hash.into(),
            created_at: id.timestamp_ms(),
            status: Status::Pending,
            edit: None,
            reason: String::new(),
        }
    }

    /// Create a structured status-cell proposal; `content` keeps the new value
    /// for review and for older renderers. The reason is required by M9.3.
    pub fn new_set_cell(
        origin: Origin,
        binding: impl Into<String>,
        value: impl Into<String>,
        base_hash: impl Into<String>,
        edit: ProposedEdit,
        reason: impl Into<String>,
    ) -> Self {
        let mut proposal = Self::new(origin, binding, value, base_hash);
        proposal.edit = Some(edit);
        proposal.reason = reason.into();
        proposal
    }
}

/// One JSON file per proposal, stored under a workspace data folder.
#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn path(&self, id: &str) -> Result<PathBuf> {
        Ulid::from_string(id).map_err(|_| Error::BadProposalId(id.to_string()))?;
        Ok(self.root.join(PROPOSALS_DIR).join(format!("{id}.json")))
    }

    /// Store a new proposal; refuse to overwrite an existing id.
    pub fn create(&self, proposal: &Proposal) -> Result<()> {
        let path = self.path(&proposal.id)?;
        let parent = path.parent().expect("proposal path has a parent");
        fs::create_dir_all(parent)
            .map_err(|source| Error::ProposalIo(parent.display().to_string(), source))?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|source| {
                if source.kind() == std::io::ErrorKind::AlreadyExists {
                    Error::ProposalExists(proposal.id.clone())
                } else {
                    Error::ProposalIo(path.display().to_string(), source)
                }
            })?;
        serde_json::to_writer_pretty(&mut file, proposal)
            .map_err(|source| Error::ProposalEncode(proposal.id.clone(), source))
    }

    /// Replace an existing proposal with its updated state.
    pub fn save(&self, proposal: &Proposal) -> Result<()> {
        let path = self.path(&proposal.id)?;
        let file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&path)
            .map_err(|source| Error::ProposalIo(path.display().to_string(), source))?;
        serde_json::to_writer_pretty(file, proposal)
            .map_err(|source| Error::ProposalEncode(proposal.id.clone(), source))
    }

    pub fn get(&self, id: &str) -> Result<Option<Proposal>> {
        let path = self.path(id)?;
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(Error::ProposalIo(path.display().to_string(), source)),
        };
        let proposal = serde_json::from_str(&text)
            .map_err(|source| Error::ProposalDecode(path.display().to_string(), source))?;
        Ok(Some(proposal))
    }

    /// All stored proposals, oldest first (ULIDs sort by creation time).
    pub fn list(&self) -> Result<Vec<Proposal>> {
        let dir = self.root.join(PROPOSALS_DIR);
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => return Err(Error::ProposalIo(dir.display().to_string(), source)),
        };
        let mut proposals: Vec<Proposal> = Vec::new();
        for entry in entries {
            let path = entry
                .map_err(|source| Error::ProposalIo(dir.display().to_string(), source))?
                .path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let text = fs::read_to_string(&path)
                .map_err(|source| Error::ProposalIo(path.display().to_string(), source))?;
            proposals.push(
                serde_json::from_str(&text)
                    .map_err(|source| Error::ProposalDecode(path.display().to_string(), source))?,
            );
        }
        proposals.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(proposals)
    }
}
