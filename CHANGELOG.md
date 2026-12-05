# Changelog

All notable changes to CORE-SMART are recorded here.

## M8.5 - 2026-12-05

### Changed

- ADR-0024 accepted by explicit maintainer decision: the search scope is the
  whole project folder with exclusions; ADR-0022 decision 2 is superseded.
- The first search engine was removed: its module, tests, CLI subcommands,
  acceptance script and search-index.sqlite3 file name. One engine remains:
  search and search-build with fulltext-index.sqlite3.
- A zero-result CLI line now reports state and indexed file count; the
  desktop no-results message reports both in en and fa with rebuild guidance.

### Notes

- An old search-index.sqlite3 in a user data directory is unused; deleting it
  by hand is safe and requires no code change.


## Decision closure - 2026-12-05

### Changed

- ADR-0023 accepted by the maintainer on 2026-12-05: SQLite FTS5 with bm25()
  remains the local engine and ADR-0022 decision 2 is superseded by safe
  workspace-wide discovery. No product code, test, dependency or gate field
  changed in this card.

## M8 (implementation complete, gate pending) - 2026-12-05

### Added

- M8.1 search contract: SearchDocument, SearchQuery, SearchHit, SearchLocation
  and SearchIndex, with section-scoped Markdown extraction and one-based lines.
- M8.2 local BM25 index: FTS5 field weights, incremental updates, deletion of
  removed files, corruption rebuild, status counters and a cancellation flag.
- M8.3 query language: quoted phrases, path:, section:, task:any|open|done,
  negation, default AND, explicit OR, bounded fuzzy fallback and clear errors.
- CLI commands: coresmart search <query> [path] [--json] and coresmart
  search-build [path], with relative-only output and explicit exit codes.
- M8.4 read-only desktop search view with loading, empty, no-result, result
  and error states, keyboard navigation, visible focus and RTL-safe paths.
- docs/SEARCH.md and scripts/acceptance-m8.sh for offline end-to-end evidence.
- ADR-0023 (Proposed) records the engine, scope and query-language decisions.

### Notes

- No push, tag, release or gate edit. The M8 gate belongs to the maintainer.

## M8 (in progress) - 2026-12-05

### Added

- ADR-0022: binding-driven search scope, SQLite FTS5 and explicit rebuild,
  accepted by the maintainer with all nine decisions on 2026-12-04.
- M8.2 disposable search index: one hashed FTS5 database per workspace in the
  application data directory, one row per text line with relative path and line
  number, and fingerprints that expose missing-index and index-stale.
- CLI commands search and search-build with compact read-only reports, plus a
  synthetic-workspace acceptance script.
- Card document M8-CARD-2. The desktop search UI belongs to M8.3.

### Fixed

- Files outside the safe discovery scope are never indexed, and user query operators are
  escaped into literal FTS5 terms.

### Notes

- No push, tag, release or gate-field edit was made. The M8 gate belongs to the
  maintainer and is decided after M8.4.

## v0.2.2 - 2026-12-04

### Added

- Read-only workspace onboarding: bounded Markdown table discovery, five stable
  diagnostic codes, human-chosen temporary board mapping and a read-only CLI
  summary (commit dcf639c).
- Folder-backed board under accepted ADR-0021: pack-declared ordered columns,
  including empty columns; status from the first path segment; unmapped-folder
  diagnostics; desktop command and CLI report (commit e69e8f6).
- Additive view columns in coresmart/pack@1 and an optional view key on folder
  bindings. The built-in smart-control pack declares a board view.
- ADR-0021 plus card documents V02-CARD-ONBOARDING and V02-CARD-2, and two
  read-only acceptance scripts.

### Changed

- One shared Markdown table parser and one board projection serve declared
  bindings, temporary onboarding mappings and folder-backed boards.
- Board columns may carry a Fluent name key; fa/RTL remains the default and en
  keeps exact parity.

### Fixed

- No status vocabulary is hard-coded in the kernel. Files outside declared
  folders are reported with relative paths instead of being guessed.

### Verification

- 32 Rust test binaries with 207 tests, 12 UI test files with 40 tests, all
  five standard checks plus i18n, links and shell checks green.
- Synthetic workspace hashes were unchanged before and after read-only CLI
  scans for both onboarding and folder-board cards.

### Notes

- This tag covers source and documentation only. Linux AppImage and deb
  artifacts remain those published with v0.1.0.
- No GitHub release was published as part of this preparation.

## M7 (complete) - 2026-12-04

- M7.2 guided sessions: four read-only steps from observation to verification.
- M7.3 decision memory: bound decisions with relative paths and line numbers.
- M7.4 in-interface companion: read-only, proposal-only answers, with an
  offline cockpit summary when no provider is configured.
- M7.5 acceptance script and read-only CLI thinking report.
- The maintainer stopped the V0.2 numbering; M8 local search and indexing is
  the next milestone.

## v0.1.0 - 2026-12-03

- First public release: Rust kernel, Tauri desktop shell, method packs, AI hub
  with MCP, AppImage and deb packages, and a clean noreply commit history.
