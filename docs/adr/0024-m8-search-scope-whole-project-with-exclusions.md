# ADR-0024: M8 search scope: whole project folder with exclusions

- Status: Accepted (2026-12-05, explicit maintainer decision)
- Date: 2026-12-05
- Basis: ADR-0005, ADR-0006, ADR-0020 decision 5, ADR-0022, ADR-0023

## Context

ADR-0022 defined the first M8 index as binding-driven: only files reachable
through manifest bindings were indexed. The completed M8 implementation and
its desktop Search view traverse the whole opened project with exclusions.
The 2026-12-05 review of a folder without a manifest showed that this folder
is fully searchable under the wider scope and would have been invisible
under the binding-driven scope: a project without a manifest has no bindings
at all. Accepted ADRs are immutable, so this ADR supersedes only the scope
decision of ADR-0022 and records the maintainer decision explicitly.

## Decision

1. **Scope.** The search scope is the whole opened project folder with the
   existing exclusion rules: symlinks, dot-directories, .git, node_modules,
   target, dist, build, vendor, __pycache__, coverage, simple .gitignore
   patterns, files above 2 MiB and files with invalid UTF-8 encoding.
   Discovery never leaves the canonical root and never writes into it.
2. **One engine.** The first engine is removed in full: the search_index
   module, its tests, the index rebuild, index status and index search CLI
   subcommands, its acceptance script and the search-index.sqlite3 file name.
   Only the second engine remains: search, search-build and
   fulltext-index.sqlite3.
3. **Retained decisions.** All other decisions of ADR-0022 stay in force:
   SQLite FTS5 with bm25 ranking, a disposable and rebuildable index,
   explicit rebuild and storage in CORE-SMART data, never in the project.
   ADR-0023 remains Accepted for the engine, query language and fuzzy policy.

## Consequences

There is one search engine, one index file and one set of CLI commands.
Bindings keep their role for the board, cockpit and inspection; they no
longer define the search scope. A workspace without a manifest can be
searched, which is the behaviour the maintainer approved after review.
An old search-index.sqlite3 left in a user data directory is unused;
deleting it by hand is safe and requires no code change.

## Alternatives considered

- Keeping both engines (rejected: two index files and two command sets made
  status ambiguous, as the 2026-12-05 review showed).
- Retaining binding-driven scope (rejected: a folder without a manifest is
  then unsearchable, and the maintainer chose whole-folder scope).
- Crawling without exclusions (rejected: violates zero footprint, privacy
  and the safety rules for symlinks and large or binary files).

## Maintainer decision

On 2026-12-05 the maintainer explicitly accepted this ADR, confirmed the
removal of the first engine and confirmed that ADR-0022 decision 2 is
superseded. No gate field was changed.
