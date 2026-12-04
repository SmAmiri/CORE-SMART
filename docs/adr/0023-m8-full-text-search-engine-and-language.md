# ADR-0023: M8 full-text search engine, scope and query language

- Status: Proposed (2026-12-05) - awaiting maintainer decision
- Date: 2026-12-05
- Basis: ADR-0005, ADR-0006, ADR-0010, ADR-0019 decision 11, ADR-0020 decision 5, ADR-0022

## Context

ADR-0022 accepted a binding-driven, disposable SQLite FTS5 index with explicit
rebuild. The maintainer then asked for the whole M8 milestone: local full-text
search over project files with BM25 ranking, structural operators, precise line
and section locations, a desktop view and a CLI command. ADR-0022 decision 2
limited indexing to files reachable through manifest bindings; a full-text
search over project files needs a wider, still safe discovery rule. Accepted
ADRs are immutable, so this document proposes a supersession of that single
decision and records the other new choices.

## Decision (proposed)

1. **Engine.** Use SQLite FTS5 through the already integrated rusqlite
   dependency, with its native bm25() ranking, instead of adding Tantivy.
   FTS5 is an embedded, local-only, file-backed engine with no daemon, no cloud
   and no network. It already ships in the workspace; Tantivy would add a large
   dependency tree and grow the AppImage and deb artifacts for no functional
   gain. This is the local-only equivalent with BM25 allowed by the maintainer.
   UI code never touches the engine; all access goes through core and one typed
   desktop command.
2. **Scope (supersedes ADR-0022 decision 2).** Discovery walks the opened
   workspace for Markdown text files in addition to bound files. It never
   follows symlinks, never enters .git, node_modules, target, dist, build or
   dot-directories, never reads a file above a documented size cap, and never
   leaves the canonical project root. The manifest stays the source of binding
   truth; search scope is a separate, disposable projection.
3. **Storage.** One index database per workspace, keyed by a SHA-256 hash of the
   canonical root, inside CORE-SMART's data directory. No path, cache key or
   hash is shown in the UI. No bytes are written into the project (ADR-0006).
4. **Documents.** Markdown is split into section-scoped documents with
   one-based line_start and line_end, a title, headings, body, task text and a
   content hash. Front matter is read for a title and excluded from body text;
   code fences are indexed as ordinary text but checkboxes inside them are not
   tasks.
5. **Canvas.** JSON Canvas is not indexed in this milestone: the repository has
   no Canvas text parser or contract, and inventing one would add a new kernel
   contract outside this card. Skipped Canvas files receive a diagnostic.
6. **Field weights.** Behavioral tests, not score snapshots, fix the ordering:
   title and file name outrank headings, headings outrank task text and section
   names, and body is the base. Relative path is searchable at a lower weight.
7. **Language.** The grammar supports quoted phrases, path:, section:,
   task:any|open|done, negation with a leading hyphen, default AND and explicit
   OR. Parentheses are deferred because the chosen engine has no unambiguous
   nesting contract in this milestone; they produce a clear error, never a
   silent ignore. An unknown operator is an error. An empty query yields no
   results and a help state.
8. **Fuzzy fallback.** Exact tokens and BM25 run first. Fuzzy matching with a
   bounded edit distance runs only when exact results are insufficient, only
   for tokens of at least five characters, never for paths, operators or task
   values, and its hits always rank below exact hits. The user's query text is
   never rewritten and the UI labels fuzzy results.
9. **Tokenisation.** Unicode-aware lowercase tokenisation with Persian ZWNJ
   normalisation. No Persian stemming: a simple, deterministic rule is safer
   than an unreliable analyser.
10. **Lifecycle.** Index creation, incremental update, deletion of removed
    files, corruption rebuild, status values (ready, building, stale, failed)
    and counters for scanned, indexed, skipped and errored files are all local.
    Rebuild publishes through a temporary database and atomic rename. A cheap
    freshness check runs before search. Cancellation uses a plain atomic flag;
    there is no other cancellation infrastructure in the workspace.

## Consequences

Search becomes useful on workspaces without a manifest while the manifest
keeps its role for bindings, cockpit and boards. The wider crawl is bounded by
explicit exclusions and a size cap. FTS5 keeps the dependency surface small and
the whole pipeline offline. Deferring Canvas and parentheses keeps this
milestone testable; both need their own later decision. The status and counters
make failures visible instead of leaving a silently outdated index.

## Alternatives considered

- **Tantivy (deferred):** a capable local BM25 engine, but a heavy new
  dependency tree with a larger binary for capabilities FTS5 already provides.
  Revisit if BM25 quality or tokenisation proves insufficient.
- **In-memory-only index (rejected):** cannot support incremental updates,
  status or persistence across sessions; the maintainer allowed it only when
  no safe data directory exists, and one does.
- **Binding-only scope (superseded):** misses ordinary project prose, which
  the new full-text requirement explicitly targets.
- **Persian stemming (deferred):** no reliable, dependency-free analyser; the
  simple rule is deterministic and documented.
- **Parentheses (deferred):** no unambiguous grammar in the chosen engine
  without a larger parser; a clear error is safer than a silent misread.

## Maintainer decision required

- Accept or reject decisions 1 to 10; a rejection needs a replacement ADR
  before the affected behaviour is changed.
- Confirm superseding ADR-0022 decision 2 (recommended) or retain binding-only
  scope and narrow the CLI and UI accordingly.
- Confirm FTS5 as the local BM25 engine (recommended) or require Tantivy and
  accept its dependency and packaging impact.

This ADR remains Proposed until the maintainer decides. No gate field is
changed by this document.
