//! Kernel error type.

use thiserror::Error;

/// All errors the kernel returns. CLI and UI layers map these to localized
/// messages; the kernel itself never formats locale text.
#[derive(Debug, Error)]
pub enum Error {
    #[error("manifest not found: {0}")]
    ManifestNotFound(String),

    #[error("cannot read {0}: {1}")]
    ManifestRead(String, #[source] std::io::Error),

    #[error("cannot parse {0}: {1}")]
    ManifestParse(String, #[source] Box<toml::de::Error>),

    #[error("manifest schema {found:?}: this build understands {supported:?}")]
    UnsupportedSchema { found: String, supported: String },

    #[error("project name must not be empty")]
    EmptyProjectName,

    #[error("unsupported project root {0:?}: only \".\" is supported in v0.1")]
    UnsupportedRoot(String),

    #[error("invalid binding id `{0}`: use lowercase kebab-case (a-z, 0-9, hyphen), at most 64 characters")]
    BadBindingId(String),

    #[error("unknown binding kind `{kind}` for binding `{id}`")]
    UnknownBindingKind { id: String, kind: String },

    #[error("binding `{0}` declares neither `file` nor `path`")]
    MissingBindingPath(String),

    #[error("binding `{0}` declares both `file` and `path`")]
    AmbiguousBindingPath(String),

    #[error("folder binding `{0}` needs a `glob`")]
    MissingGlob(String),

    #[error("front matter is opened with --- but never closed")]
    UnclosedFrontMatter,

    #[error("invalid glob for binding {id}: {pattern} ({reason})")]
    InvalidGlob {
        id: String,
        pattern: String,
        reason: String,
    },

    #[error("cannot walk glob for binding {id}: {reason}")]
    GlobWalk { id: String, reason: String },

    #[error("cannot read workspace entry {path}: {source}")]
    EntryRead {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error(
        "binding `{id}` declares an unsafe path `{path}`: paths must be relative, use `/` as \
         separator, and never contain `..`, empty segments, backslashes or a leading `/`"
    )]
    UnsafeBindingPath { id: String, path: String },

    #[error("invalid proposal id `{0}`")]
    BadProposalId(String),

    #[error("proposal {0} already exists")]
    ProposalExists(String),

    #[error("cannot access proposal store at {0}: {1}")]
    ProposalIo(String, #[source] std::io::Error),

    #[error("cannot encode proposal {0}: {1}")]
    ProposalEncode(String, #[source] serde_json::Error),

    #[error("cannot decode proposal {0}: {1}")]
    ProposalDecode(String, #[source] serde_json::Error),

    #[error("cannot canonicalize workspace path {0}: {1}")]
    WorkspaceCanonicalize(String, #[source] std::io::Error),

    #[error("stale proposal: base hash {expected} does not match current hash {actual}")]
    StaleHash { expected: String, actual: String },

    #[error("unsafe write target `{0}`: path must stay inside the workspace")]
    WriteTargetEscape(String),

    #[error("target file {0} is not UTF-8")]
    TargetNotUtf8(String),

    #[error("cannot find {0} in the target file")]
    TargetRegionNotFound(String),

    #[error("ambiguous row: {matches} rows match the key, expected exactly 1")]
    AmbiguousRow { matches: usize },

    #[error("proposal content and structured edit value disagree; refusing to choose one")]
    EditDisagreement,

    #[error("a reason is required for a status change proposal")]
    MissingReason,

    #[error("the external board profile is stale: {0}")]
    ProfileStale(String),

    #[error("the external board profile is ambiguous: {0}")]
    ProfileAmbiguous(String),

    #[error("cannot access external profile at {0}: {1}")]
    ProfileIo(String, #[source] std::io::Error),

    #[error("cannot encode external profile: {0}")]
    ProfileEncode(String),

    #[error("cannot decode external profile: {0}")]
    ProfileDecode(String),

    #[error("header {header} is mapped more than once")]
    AmbiguousStatusMapping { header: String },

    #[error("table at line {line} not found in {path}")]
    TableNotFound { path: String, line: usize },

    #[error("header {header} not found in table at {path}")]
    TableHeaderNotFound { path: String, header: String },

    #[error("binding {id} of kind {kind} cannot select a pack view")]
    ViewOnWrongKind { id: String, kind: String },

    #[error("invalid view reference {0}: expected pack-id/view-id")]
    BadViewReference(String),

    #[error("view {view} has a bad column folder {folder}")]
    BadViewColumnFolder { view: String, folder: String },

    #[error("view {view} column {column} has no name_key")]
    EmptyPackNameKey { view: String, column: String },

    #[error("cannot write {0}: {1}")]
    WriteIo(String, #[source] std::io::Error),

    #[error("cannot access audit log {0}: {1}")]
    AuditIo(String, #[source] std::io::Error),

    #[error("cannot encode audit event: {0}")]
    AuditEncode(#[source] serde_json::Error),

    #[error("cannot decode audit log line {line} in {path}: {source}")]
    AuditDecode {
        path: String,
        line: usize,
        #[source]
        source: serde_json::Error,
    },

    #[error("unknown binding `{0}`")]
    UnknownBinding(String),

    #[error("binding `{id}` of kind `{kind}` cannot be written")]
    UnsupportedWriteKind { id: String, kind: String },

    #[error("proposal `{0}` not found")]
    ProposalNotFound(String),

    #[error("proposal `{0}` is no longer pending")]
    ProposalNotPending(String),

    #[error("unknown origin `{0}`: use `ai` or `human`")]
    BadOrigin(String),

    #[error("git {0} failed: {1}")]
    GitCommand(String, String),

    #[error("pack not found: {0}")]
    PackNotFound(String),

    #[error("cannot read {0}: {1}")]
    PackRead(String, #[source] std::io::Error),

    #[error("cannot parse {0}: {1}")]
    PackParse(String, #[source] Box<toml::de::Error>),

    #[error("pack schema {found:?}: this build understands {supported:?}")]
    UnsupportedPackSchema { found: String, supported: String },

    #[error("invalid {section} id `{id}`: use lowercase kebab-case (a-z, 0-9, hyphen), at most 64 characters")]
    BadPackId { section: String, id: String },

    #[error("pack version must not be empty")]
    EmptyPackVersion,

    #[error("pack version `{0}` must be exact; ranges and wildcards are not supported")]
    RangePackVersion(String),

    #[error("unknown entity kind `{kind}` for entity `{id}`")]
    UnknownEntityKind { id: String, kind: String },

    #[error("unsafe path `{path}` in {section}")]
    UnsafePackPath { section: String, path: String },

    #[error("duplicate {section} id `{id}` in a pack")]
    DuplicatePackItem { section: String, id: String },

    #[error("gate `{gate}` refers to undeclared entity `{entity}`")]
    UnknownPackEntity { gate: String, entity: String },

    #[error("cannot read settings {0}: {1}")]
    SettingsRead(String, #[source] std::io::Error),

    #[error("cannot parse settings {0}: {1}")]
    SettingsParse(String, #[source] Box<toml::de::Error>),

    #[error("cannot encode settings: {0}")]
    SettingsEncode(String),

    #[error("cannot write settings {0}: {1}")]
    SettingsWrite(String, #[source] std::io::Error),

    #[error("invalid settings: {0}")]
    InvalidSettings(String),

    #[error("keychain error: {0}")]
    Keychain(String),

    #[error("missing secret for label `{0}`")]
    MissingSecret(String),

    #[error("provider request failed: {0}")]
    ProviderRequest(String),

    #[error("cannot encode provider request: {0}")]
    ProviderEncode(#[source] serde_json::Error),

    #[error("cannot decode provider response: {0}")]
    ProviderDecode(#[source] serde_json::Error),

    #[error("provider response contains no message text")]
    EmptyProviderResponse,

    #[error(
        "bad skill id `{0}`: use lowercase kebab-case (a-z, 0-9, hyphen), at most 64 characters"
    )]
    BadSkillId(String),

    #[error("cannot read skill {0}: {1}")]
    SkillRead(String, #[source] std::io::Error),

    #[error("invalid skill {id}: {reason}")]
    SkillInvalid { id: String, reason: String },

    #[error("search index error: {0}")]
    Index(String),

    #[error("invalid search query: {0}")]
    InvalidSearchQuery(String),

    #[error("project folder not found")]
    ProjectNotFound,

    #[error("cannot access outline at {0}: {1}")]
    OutlineIo(String, #[source] std::io::Error),

    #[error("cannot decode outline: {0}")]
    OutlineDecode(String),

    #[error("cannot encode outline: {0}")]
    OutlineEncode(String),

    #[error("outline entry not found: {0}")]
    OutlineNotFound(String),

    #[error("invalid outline: {0}")]
    OutlineInvalid(String),

    #[error("cannot access workshop at {0}: {1}")]
    WorkshopIo(String, #[source] std::io::Error),

    #[error("cannot decode workshop: {0}")]
    WorkshopDecode(String),

    #[error("cannot encode workshop: {0}")]
    WorkshopEncode(String),

    #[error("workshop entry not found: {0}")]
    WorkshopNotFound(String),

    #[error("invalid workshop: {0}")]
    WorkshopInvalid(String),

    #[error("cannot access design ideation at {0}: {1}")]
    DesignIdeationIo(String, #[source] std::io::Error),

    #[error("cannot decode design ideation: {0}")]
    DesignIdeationDecode(String),

    #[error("cannot encode design ideation: {0}")]
    DesignIdeationEncode(String),

    #[error("invalid design ideation data: {0}")]
    DesignIdeationInvalid(String),

    #[error("design not found: {0}")]
    DesignNotFound(String),

    #[error("design name must not be empty")]
    DesignNameEmpty,

    #[error("design name already exists: {0}")]
    DesignNameDuplicate(String),

    #[error("part not found: {0}")]
    PartNotFound(String),

    #[error("part name must not be empty")]
    PartNameEmpty,

    #[error("a shared part's name and role are read-only here")]
    PartSharedReadonly,

    #[error("a shared part can only be detached, not deleted")]
    PartSharedDetachOnly,

    #[error("part does not belong to this project")]
    PartProjectMismatch,

    #[error("item not found: {0}")]
    ItemNotFound(String),

    #[error("item name must not be empty")]
    ItemNameEmpty,

    #[error("invalid item kind: {0}")]
    ItemKindInvalid(String),

    #[error("subpart not found: {0}")]
    SubPartNotFound(String),

    #[error("subpart name must not be empty")]
    SubPartNameEmpty,

    #[error("task not found: {0}")]
    TaskNotFound(String),

    #[error("task name must not be empty")]
    TaskNameEmpty,

    #[error("invalid task verdict: {0}")]
    VerdictInvalid(String),

    #[error("a pass verdict requires both result and evidence")]
    PassRequiresResultEvidence,

    #[error("a finished task cannot become current")]
    TaskDoneCurrent,

    #[error("decision not found: {0}")]
    DecisionNotFound(String),

    #[error("decision text must not be empty")]
    DecisionTextEmpty,

    #[error("problem not found: {0}")]
    ProblemNotFound(String),

    #[error("problem text must not be empty")]
    ProblemTextEmpty,

    #[error("link not found: {0}")]
    LinkNotFound(String),

    #[error("link name must not be empty")]
    LinkNameEmpty,

    #[error("invalid link role: {0}")]
    LinkRoleInvalid(String),

    #[error("status is computed while tasks exist")]
    StatusComputed,

    #[error("invalid reorder list: {0}")]
    ReorderInvalid(String),

    #[error("cannot migrate design ideation from outline: {0}")]
    DesignIdeationMigrationSource(String),

    #[error("cannot migrate design ideation: {0}")]
    DesignIdeationMigrationConflict(String),

    #[error("cannot write design ideation backup at {0}: {1}")]
    DesignIdeationBackup(String, #[source] std::io::Error),
}

/// Convenience alias used throughout the kernel.
pub type Result<T, E = Error> = std::result::Result<T, E>;
