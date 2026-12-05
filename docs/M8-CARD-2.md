# M8.2 - Local disposable index

- Status: implemented; scope superseded by ADR-0024 (Accepted 2026-12-05)
- Basis: ADR-0005, ADR-0006, ADR-0010, ADR-0019 decision 11, ADR-0020 decision 5, ADR-0022, ADR-0023

## Goal

Build one disposable SQLite FTS5 index with bm25 ranking. The index is a
projection in CORE-SMART data, never a source of truth and never a write into
the opened project. The original binding-driven scope was superseded by
ADR-0024: search now covers the whole project folder with exclusions.

## In-scope work

1. A core search_engine module with explicit rebuild, read-only status and
   read-only search; one FTS5 database per workspace in the hashed
   application data folder.
2. Safe discovery of Markdown files in the whole project folder with
   exclusion rules; no symlink following, no escape from the root.
3. Section-scoped documents with one-based line_start and line_end so a hit
   points back to the exact place in the project file.
4. A modified-time and size fingerprint per file with ready, stale, missing
   and failed states; no watcher and no index on workspace open.
5. Queries escaped into quoted FTS5 terms so operators are literal text.
6. CLI commands search and search-build with compact read-only reports,
   synthetic-fixture tests and an acceptance script that hashes the
   workspace before and after.

## Explicitly out of scope

- Automatic indexing, file watchers and any write into a project.
- Treating a hit as evidence, a proposal or a decision.
- Mission, Project Graph storage, team sync, release and gate actions.
- Push, tag, release, force-push and gate-field edits without an explicit
  maintainer instruction.

## Acceptance criteria

1. Rebuild indexes Markdown files in scope; excluded files return no hit.
2. Status reports missing before a rebuild, ready after a rebuild and stale
   after a file changes.
3. Rebuild is idempotent and never duplicates hits.
4. Query operators are treated as literal tokens and cannot break the FTS5
   expression.
5. The workspace hash is unchanged before and after status, rebuild and search.

## Definition of done

All standard checks plus i18n, links and shell checks reported with raw
output; scripts/acceptance-m8.sh green on a synthetic workspace; one
conventional commit with the noreply identity; no push, tag, release or
gate-field edit unless explicitly instructed.
