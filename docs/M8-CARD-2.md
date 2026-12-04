# M8.2 - Local disposable index

- Status: authorised by ADR-0022 (Accepted 2026-12-04)
- Basis: ADR-0005, ADR-0006, ADR-0010, ADR-0019 decision 11, ADR-0020 decision 5, ADR-0022

## Goal

Build the disposable, binding-driven SQLite FTS5 index described by ADR-0022.
The index is a projection in CORE-SMART data, never a source of truth and never
a write into the opened project. This card delivers the kernel module and a
read-only CLI; the desktop search UI belongs to M8.3.

## In-scope work

1. Add a core search_index module with explicit rebuild, read-only status and
   read-only search; store one FTS5 database per workspace in the hashed
   application data folder.
2. Index only files reachable through declared bindings: bound files and files
   matched by folder-binding globs. Unbound files are never indexed.
3. Store one FTS5 row per text line with a relative path and line number, so a
   hit points back into the project without copying project identity.
4. Store a modified-time and size fingerprint per file and expose the stable
   codes missing-index and index-stale. There is no watcher and no index on
   workspace open.
5. Escape user queries into quoted FTS5 terms so operators are literal text.
6. Add CLI commands index rebuild, index status and index search with compact
   read-only reports, plus synthetic-fixture tests and an acceptance script
   that hashes the workspace before and after.

## Explicitly out of scope

- Desktop UI, Fluent keys, result cards and navigation (M8.3).
- Automatic indexing, file watchers, incremental refresh and any write into a
  project, a manifest or a pack.
- Treating a hit as evidence, a proposal or a decision.
- Mission, Project Graph storage, team sync, release and gate actions.
- Push, tag, release, force-push and gate-field edits without an explicit
  maintainer instruction.

## Acceptance criteria

1. Rebuild indexes bound files only; an unbound file with a unique token returns
   no hit.
2. Status reports missing-index before a rebuild, ready after a rebuild and
   index-stale after a bound file changes.
3. Rebuild is idempotent and never duplicates hits.
4. Query operators are treated as literal tokens and cannot break the FTS5
   expression.
5. The workspace hash is unchanged before and after status, rebuild and search.

## Definition of done

All five standard checks plus i18n, links and shell checks reported with raw
output; the acceptance script green on a synthetic workspace; one conventional
commit with the noreply identity; no push, tag, release or gate-field edit
unless explicitly instructed.
