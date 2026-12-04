# V0.2.1 - Read-only task board vertical slice

- Status: Planned, not started
- Status: Approved by the maintainer (2026-12-04), not started
- Date: 2026-12-04
- Depends on: [ADR-0019](adr/0019-m7-strategic-cockpit-and-companion-decisions.md) (Proposed), M7.1 cockpit
- Sequencing: M7.2-M7.5 come first unless the maintainer explicitly reorders the milestones
- Sequencing: first card of v0.2; v0.2 precedes M7.2-M7.5 per ADR-0020 (Proposed)

## Problem

A manager cannot see task status without opening raw Markdown. The seven-slot cockpit answers "where are we" at a high level, but not "what is moving". A board is the smallest useful next view.

## User-visible outcome

Opening a workspace whose manifest binds a task table shows one column per distinct status value found in the bound file and one card per task row. The view works in Persian/RTL by default and in English. Empty, malformed and missing-binding cases produce readable states instead of a crash or a blank screen.

## In-scope work

1. Add a pure, read-only kernel projection that resolves one table binding and groups its rows by the column mapped to the entity field "status". Column names come from the manifest columns map; status values come from the data, sorted, never hard-coded in the kernel.
2. Derive each card label from another mapped column when present (for example "title" or "task"), otherwise from the first non-status cell. No project-specific vocabulary is assumed.
3. Expose one read-only desktop command returning a typed, ts-rs-generated view with relative paths only.
4. Render the board in the React shell with logical CSS so RTL layout follows the locale.
5. Add en/fa Fluent keys with exact parity for labels, empty state, malformed state, missing binding and diagnostics.

## Explicitly out of scope

- Writing to project files, drag-and-drop mutation, apply, or any new write command.
- Any database, index file, cache or persistence layer, including SQLite.
- AI behaviour, providers, assistants, MCP changes or auto-apply.
- Team sync, collaboration, accounts or cloud storage.
- Folder-backed task status, custom column definitions in packs, board editing, timeline and search.
- Hard-coded project names, paths, languages or task schemas.

## Files or modules likely to change

- crates/coresmart-core/src/board.rs (new), crates/coresmart-core/src/lib.rs (export)
- crates/coresmart-core/tests/board.rs (new, synthetic fixtures only)
- apps/desktop/src-tauri/src/board.rs (new DTO and command), commands.rs, lib.rs
- apps/desktop/src/generated/BoardView.ts and related generated types (ts-rs)
- apps/desktop/src/board.ts, apps/desktop/src/board.test.ts, App.tsx, styles.css
- locales/en/main.ftl, locales/fa/main.ftl
- docs/ROADMAP.md (status line after the card)

## Acceptance criteria

1. A synthetic manifest with a table binding whose columns map status and title renders the expected columns and cards in canonical order.
2. No binding of a supported task kind renders the documented "no task binding" state; a bound but missing file renders "missing file"; a malformed table renders a diagnostic and leaves other views working.
3. The workspace folder is byte-for-byte unchanged after opening and rendering the board.
4. The IPC response contains only relative paths and manifest-derived text; no absolute path, personal name or email appears.
5. Persian RTL and English LTR render the same data with correct direction; locale parity check passes.

## Required automated tests

- Kernel: synthetic table with three statuses; empty table; missing bound file; malformed table; unknown extra columns ignored; zero-footprint snapshot.
- Desktop command module: typed mapping of kernel rows to the UI model; no-manifest case; zero-footprint snapshot.
- UI: column/card derivation helpers, locale key lookup, and the typed IPC command name and arguments.
- Repository standard checks and the shell/i18n/link checks remain green.

## Required manual verification

1. Open a synthetic control-folder workspace with the picker and confirm the board columns and cards match the source table.
2. Toggle fa/en and confirm direction and labels follow the locale.
3. Confirm a hash snapshot of the project folder is unchanged before and after the session.
4. Confirm the review queue, cockpit and decision form still work after adding the board.

## Privacy and zero-footprint checks

- Opening a workspace writes nothing into it; only the existing hashed recent-workspace record may be written to the application data directory.
- No local path, personal data or real project content in fixtures, IPC payloads or tests.
- The view holds no index; any later search index must stay disposable in the application data directory.

## Dependencies

- The manifest binding kind "table" with columns mapping entity fields to header text (WORKSPACE-SPEC).
- The M7.1 cockpit projection and its read-only command pattern.
- No new binding kind, no new pack contract and no ADR for this card.

## Risks

- Free-text status values can proliferate into many columns; keep values derived from data, sorted, and show a diagnostic instead of truncating silently.
- Large tables may make the projection slow; measure on a synthetic large fixture before adding any cache, and do not add persistence in this card.
- A malformed table must not abort opening the workspace; report a diagnostic and keep other views available.

## Definition of done

- In-scope work complete with synthetic-fixture tests; out-of-scope items untouched.
- All five standard checks, npm typecheck, npm test, npm build and check-shell pass with raw output in the session report.
- Manual verification steps recorded; project folder hash unchanged.
- One conventional commit with the verified noreply identity; no push, tag, release or gate-field edit.

## Reference acceptance observation (2026-12-04)

GG-SMART was used only as a read-only external workspace. It exposes Markdown
tables but no workspace manifest, so it has no board-compatible table binding
with a status column at this time. The exact gap is the missing binding map,
not the table syntax; no prose was reinterpreted as task data and no reference
file was rewritten. A whole-folder hash before and after a read-only inspect
was identical, confirming zero footprint. A separate read-only onboarding and
binding-diagnostics card is the recommended next step; it must not be part of
this card.
