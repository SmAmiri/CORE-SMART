# Changelog

All notable changes to CORE-SMART are recorded here.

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
