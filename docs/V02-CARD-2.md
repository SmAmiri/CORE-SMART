# V0.2.2 - Folder-backed board

- Status: Complete 2026-12-04 - ADR-0021 accepted by the maintainer
- Date: 2026-12-04
- Depends on: V0.2.1 board projection, read-only onboarding card,
  [ADR-0021](adr/0021-folder-backed-status-and-board-columns.md) (Accepted)
- Sequencing: starts only after the maintainer accepts ADR-0021; V0.2.3 is the
  following card

## Problem

V0.2.1 needs a table binding with a status column. Projects that keep one file
per work item inside status folders cannot show a board even though the folder
binding already lists those files. The onboarding card can now reveal that
gap, but it must not invent a table or a status from prose.

## User-visible outcome (conditional on ADR-0021)

Opening a workspace whose manifest selects a pack board view for a folder
binding shows one column per pack-declared entry, in pack order, including
empty columns. Each matched file becomes one card with a relative path and a
title from front matter or file stem. Files outside declared folders produce a
readable unmapped-folder state. fa/RTL and en/LTR use the same keys, and the
workspace is unchanged after the view is built.

## In-scope work

1. Parse the additive pack view section and the optional manifest view key,
   with warnings for unknown keys and unchanged behaviour when absent.
2. Add a pure kernel projection over list_folders: first path segment selects
   the column, pack order is preserved, empty columns remain, and unmapped
   files are reported with relative paths only.
3. Expose one read-only desktop command returning a typed ts-rs view and reuse
   the existing BoardPanel component; no second rendering path.
4. Add en/fa Fluent keys with exact parity, including the unmapped-folder
   state and diagnostics.
5. Add synthetic-fixture tests, a before/after workspace hash assertion and a
   card acceptance script.

## Explicitly out of scope

- Any write into a project, a manifest export, a Save button or board editing.
- Drag-and-drop, status mutation, proposal creation and AI behaviour.
- A new binding kind, new entity family, persistent index, cache or watcher.
- New translated literals inside packs and changes to accepted ADRs.
- Mission Engine, Project Graph storage, team sync and release actions.
- Gate-field edits, tag, release, force-push and push without an explicit
  maintainer instruction.

## Files likely to change

- crates/coresmart-core/src/pack.rs, manifest.rs, lib.rs and a new board folder
  projection module
- crates/coresmart-core/tests/ (new synthetic folder-board fixtures)
- apps/desktop/src-tauri/src/ (typed command and generated models)
- apps/desktop/src/ (view model, tests, BoardPanel reuse, App.tsx)
- locales/en/main.ftl, locales/fa/main.ftl, docs/ROADMAP.md

## Acceptance criteria

1. A synthetic manifest with a folder binding and a pack board view renders
   pack-declared columns in order, including an empty column.
2. A file whose first path segment is not declared produces the
   unmapped-folder state with a relative path and no guessed column.
3. Manifests and packs without the new keys keep their current behaviour.
4. Opening and rendering leave the workspace byte-for-byte unchanged; a hash
   snapshot confirms zero footprint.
5. Persian RTL and English LTR show the same data with correct direction and
   locale parity.

## Required automated tests

- Pack parser: valid board view, unknown key warning, malformed column entry.
- Manifest: view key accepted on a folder binding, wrong reference reported.
- Kernel: ordered empty columns, unmapped file, nested file under the first
  segment, missing folder, Unicode relative paths, zero-footprint snapshot.
- Desktop: typed mapping, i18n keys and IPC command name.

## Definition of done

ADR-0021 accepted by the maintainer before any code is written; in-scope work
complete with synthetic fixtures only; all five standard checks plus i18n,
links and shell checks reported with raw output; one conventional commit with
the noreply identity; no push, tag, release or gate-field edit unless explicitly
instructed.

## Reference observation (2026-12-04)

A synthetic workspace with a folder binding and the built-in pack board view
produced pack-ordered columns todo, doing and done, including one empty column.
A file in an undeclared folder produced unmapped-folder with a relative path
instead of a guessed column, and the workspace hash was unchanged before and
after the read-only CLI scan.
