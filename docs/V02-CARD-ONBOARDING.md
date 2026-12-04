# Read-only workspace onboarding and binding diagnostics

- Status: scope approved by the maintainer 2026-12-04; implemented; no card number assigned
- Date: 2026-12-04
- Depends on: V0.2.1 board projection, ADR-0019 and ADR-0020 (both Accepted)
- Sequencing: immediately after V0.2.1; V0.2.2 stays reserved for folder-backed status behind a new ADR

## Problem

A manager can open a project folder that has no manifest and still needs to
know what CORE-SMART could show. The existing board requires a declared table
binding with a status column, so a folder with Markdown tables but no manifest
produces only a missing-binding state. Free text must not be reinterpreted as
tasks to make a board appear.

## User-visible outcome

An "Onboard folder" action lists candidate Markdown tables with a relative
path, header line, row count and stable reasons. The human chooses a table, a
status column and an optional title column. Before any board is drawn, the
distinct status count is shown. Rendering feeds the selected table into the
same board projection used by V0.2.1. Closing the application leaves no saved
mapping and the opened folder is byte-for-byte unchanged.

## In-scope work

1. Bounded, read-only discovery of Markdown tables with Unicode-safe relative
   paths and 1-based header lines; explicit ceilings for file count, file size
   and depth; no symlink following; no .git, node_modules or target folders.
2. Five stable diagnostic codes: missing-binding, missing-file,
   ambiguous-header, unreadable-table, unicode-mismatch. Diagnostics carry
   paths, lines and fixed detail tokens, never cell content.
3. Only an exact canonical status key is suggested. Ambiguous or duplicate
   headers are never guessed; every other choice belongs to the human.
4. A temporary, in-memory mapping is converted to the same kernel board
   projection as a declared binding, with a distinct-status count first.
5. fa/RTL default and en/LTR parity through the existing Fluent catalogues.
6. A read-only CLI summary and an acceptance script that compares a workspace
   hash before and after an onboarding scan.

## Explicitly out of scope

- Writing a manifest, exporting a binding, saving a mapping, any Save button.
- A copyable binding-text snippet; it needs a schema and wizard decision, so
  it stays out of this card.
- PDF/DOCX extraction, free-text interpretation, frontmatter, folder-backed
  status, checkbox and task-list parsing.
- AI discovery, confidence percentages, persistent index or cache, file
  watcher, new binding kind, pack or schema changes.
- Board editing, drag-and-drop, Mission Engine, Project Graph storage and
  team sync.
- Gate-field edits, accepting an ADR, push, tag or release.

## Files or modules changed

- crates/coresmart-core/src/table.rs (new), board.rs, onboard.rs (new),
  error.rs, lib.rs
- crates/coresmart-core/tests/onboarding_scan.rs (new, synthetic fixtures only)
- crates/coresmart-cli/src/cli.rs, src/lib.rs, tests/onboard.rs (new)
- apps/desktop/src-tauri/src/onboard.rs (new), board.rs, commands.rs,
  lib.rs, generated TypeScript models
- apps/desktop/src/onboard.ts (new), onboard.test.ts (new),
  BoardPanel.tsx (new), App.tsx
- locales/en/main.ftl, locales/fa/main.ftl,
  scripts/acceptance-onboarding.sh (new), docs/ROADMAP.md

## Acceptance criteria

1. A synthetic folder without a manifest completes discover, choose, count and
   render with the existing board projection.
2. No suitable table, several candidates, an unreadable file, a duplicate
   header and an invalid mapping produce readable stable states.
3. Opening, scanning, counting and rendering leave the folder unchanged; a
   before/after hash check confirms zero footprint.
4. fa/RTL and en/LTR use the same keys and keyboard-accessible controls.
5. On a real reference workspace, either one genuinely suitable table is
   shown after human choice or the binding gap is reported precisely. A board
   at any cost is not a success criterion.

## Dependencies and decisions

ADR-0017 to ADR-0020 were verified Accepted on 2026-12-04, so no proposed ADR
blocks this card. No new binding kind or contract change is introduced.
The branch was already even with origin/main, so no push was needed or made.
The two pre-existing local changes (.gitignore and m4-tests-summary.md) were
left untouched.

## Verification

The five standard checks, the shell/i18n/link checks, npm typecheck, npm test,
npm build and the onboarding acceptance script were run in the session that
implemented this card. Raw output is in that session report.
