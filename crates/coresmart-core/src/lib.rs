//! CORE-SMART kernel — the UI-agnostic domain layer of CORE-SMART.
//!
//! The kernel is project-independent: it knows nothing about any specific
//! project, vault or folder layout. A project describes itself through a
//! [`coresmart.toml`](MANIFEST_FILE) manifest that maps stable, English
//! binding ids onto files that already exist in the project, in whatever
//! language or naming scheme the project uses.
//!
//! Invariants (see `docs/adr/`):
//!
//! * Zero footprint — opening a workspace never writes into it (ADR-0006).
//! * Files are the source of truth — any index is a disposable projection in
//!   application data, never a second source of truth (ADR-0005, ADR-0022).
//! * The kernel never formats locale text; CLI and UI layers map
//!   [`Error`] values to localized messages.

pub mod ai;
pub mod audit;
pub mod board;
pub mod cockpit;
pub mod dashboard;
pub mod decision_memory;
pub mod design_ideation;
pub mod error;
pub mod field;
pub mod folder_board;
pub mod frontmatter;
pub mod ideation;
pub mod listing;
pub mod manifest;
pub mod onboard;
pub mod outline;
pub mod pack;
pub mod paths;
pub mod profile;
pub mod proposal;
pub mod relative_time;
pub mod search_engine;
pub mod search_extract;
pub mod search_query;
pub mod search_text;
pub mod session;
pub mod settings;
pub mod skills;
pub mod table;
pub mod unicode;
pub mod workshop;
pub mod writer;

pub use ai::{
    Completion, CompletionRequest, KeychainStore, Message, OpenAiCompatibleProvider, Provider,
    Role, SecretStore, Transport, UreqTransport,
};
pub use audit::{AuditLog, Event, EventKind, AUDIT_FILE};
pub use board::{
    build as build_board, build_selection as build_board_selection,
    distinct_statuses as board_distinct_statuses, BoardCard, BoardColumn, BoardState, BoardView,
    StatusPreview, TableSelection, STATUS_FIELD, TITLE_FIELD, UNKNOWN_STATUS,
};
pub use cockpit::{
    build as build_cockpit, CockpitView, Freshness, Slot, EMPTY_SLOT, MISSING_BINDING,
    MISSING_FILE, SLOTS,
};
pub use dashboard::{
    build as build_dashboard, DashboardView, FieldLevel, LevelList, LevelRow, RelatedFile,
};
pub use decision_memory::{build as build_decision_memory, DecisionMemoryView, DecisionRecord};
pub use design_ideation::{
    design_ideation_error_code, Capability, CapabilityStatus, CloseTaskInput, Decision,
    DecisionPatch, Design, DesignIdeationStore, DesignPatch, DesignStatus, DesignSummary, DocLink,
    Item, ItemKind, ItemPatch, LinkPatch, LinkRole, MigrationMapping, MigrationReport,
    NewDecisionInput, NewDesignInput, NewItemInput, NewLinkInput, NewPartInput, NewProblemInput,
    NewSubPartInput, NewTaskInput, PartPatch, PartStatus, Problem, ProblemPatch, SubPart,
    SubPartPatch, Task, TaskPatch, Variant, VariantCell, Verdict, DESIGN_IDEATION_DIR,
    DESIGN_IDEATION_VERSION, LEGACY_DESIGN_IDEATION_VERSION,
};
pub use error::{Error, Result};
pub use folder_board::build as build_folder_board;
pub use frontmatter::{parse as parse_frontmatter, FrontMatter};
pub use listing::{list_folders, FolderEntry};
pub use manifest::{Binding, Manifest, Pack, Project, MANIFEST_FILE, SUPPORTED_SCHEMA};
pub use onboard::{
    scan as onboard_scan, scan_with as onboard_scan_with,
    scan_with_manifest as onboard_scan_with_manifest, CandidateHints,
    Diagnostic as OnboardDiagnostic, FrontMatterCandidate, OnboardReport, ScanLimits,
    TableCandidate, CODE_AMBIGUOUS_HEADER, CODE_MISSING_BINDING, CODE_MISSING_FILE,
    CODE_UNICODE_MISMATCH, CODE_UNREADABLE_TABLE,
};
pub use pack::{
    load as load_pack, parse as parse_pack, PackReport, PACK_FILE,
    SUPPORTED_SCHEMA as SUPPORTED_PACK_SCHEMA,
};
pub use paths::{resolve_bindings, ResolvedBinding};
pub use profile::{
    expand_glob, manifest as profile_manifest, resolve as resolve_workspace,
    try_resolve as try_resolve_workspace, workspace_id, BoardProfileSelection, FingerprintState,
    FrontMatterFingerprint, FrontMatterProfileSelection, ProfileState, ProfileSummary, Resolution,
    TableFingerprint, WorkspaceSource, BOARD_BINDING, PROFILES_DIR,
};
pub use proposal::{
    new_id, sha256_hex, workspace_dir, Origin, Proposal, ProposedEdit, RowId, RowKey, Status,
    Store, PROPOSALS_DIR,
};
pub use relative_time::{bucket as relative_bucket, RelativeBucket};
pub use search_engine::{
    IndexStatus as FulltextStatus, IndexSummary as FulltextSummary, LocalSearchIndex,
    SearchHit as FulltextHit, SearchIndex, SearchLocation, MAX_INDEX_FILE_BYTES,
};
pub use search_query::{parse as parse_search, QueryError, SearchQuery, TaskFilter};
pub use search_text::{levenshtein, normalize as normalize_search, tokenize};
pub use session::{build as build_session, SessionStep};
pub use settings::{
    load as load_settings, save as save_settings, settings_path, ProviderKind, ProviderSettings,
    Settings, SETTINGS_FILE,
};
pub use skills::{
    list as list_skills, load as load_skill, skills_path, Skill, SkillSummary, SKILLS_DIR,
    SKILL_FILE,
};
pub use table::{
    parse_all as parse_tables, parse_first as parse_table, replace_cell, row_hash, ParsedTable,
};
pub use unicode::{find_path, nfc};
pub use workshop::{
    build_report as build_workshop_report, compare_rows as workshop_compare_rows,
    next_work as workshop_next_work, suggest_pick as workshop_suggest_pick, CompareRow, Counts,
    Idea, NextWork, NoteKey, Part, RankedIdea, ReportLabels, SectionKey, Workshop, WorkshopStore,
    SCORE_MAX, SCORE_MIN, WORKSHOPS_DIR, WORKSHOP_VERSION,
};
pub use writer::{apply, Edit, FieldMatch};

/// The name of the application, kept in exactly one place on purpose.
pub const APP_NAME: &str = "CORE-SMART";
