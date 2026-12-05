# ADR-0022: M8 local search scope and disposable index

- Status: Accepted (2026-12-04, maintainer)
- Date: 2026-12-04
- Basis: ADR-0005, ADR-0006, ADR-0010, ADR-0019 (decision 11), ADR-0020 (decision 5), ADR-0021
- Maintainer decision 2026-12-04: decisions 1 to 9 accepted. The scope is
  binding-driven, the engine is SQLite FTS5, and rebuild is explicit only.
  M8.2 local index implementation is authorised.
- Scope decision superseded by ADR-0024 (2026-12-05). Other decisions remain in force.

## Context

M7 is complete and the maintainer stopped the V0.2 numbering; the next
milestone is M8, local search and indexing. ADR-0019 decision 11 names SQLite
FTS5 as the horizon priority after M7. ADR-0020 decision 5 states that any
index, graph or embedding store is a disposable, rebuildable projection that
lives in CORE-SMART data and never changes a project file.

Search can easily become a second source of truth: an index that outlives its
files, a background watcher that writes into a workspace, or results that are
treated as evidence. The kernel must stay project-independent and English-first,
with all user-facing text in Fluent en/fa. This card decides the scope and the
index contract before any M8.2 code is written. It is a decision document only
and authorises no implementation.

## Decision

1. **Engine and location.** The index is SQLite FTS5, created inside the
   CORE-SMART data directory and never inside an opened project (ADR-0006).
   FTS5 is the engine named in ADR-0019 decision 11; no new search dependency
   is introduced in this milestone.
2. **Binding-driven scope.** Only files reachable through bindings declared in
   the workspace manifest are indexed. There is no implicit whole-workspace
   crawl, no new glob contract and no guessing: a file not covered by a
   binding is not indexed. This keeps the manifest the only link between the
   application and project files (ADR-0005, ADR-0020 decision 3).
3. **Indexed content.** Plain text of bound Markdown/text files plus their
   relative path. Front matter is indexed as text; no binary file, parsed
   semantics, entity inference, transliteration or language-specific analysis
   is added. A result carries a relative path and a line number only.
4. **Disposable lifecycle.** The index is fully rebuildable and is never
   evidence or truth. Rebuild happens on an explicit user action; there is no
   watcher and no automatic indexing when a workspace opens. Deleting the
   index leaves every project file byte-for-byte unchanged.
5. **Freshness diagnostic.** A per-file fingerprint (modified time and byte
   size) is stored with the index. A changed or missing file produces the
   stable index-stale diagnostic and results from a stale index are labelled
   as such. There is no silent refresh; rebuilding is explicit.
6. **Read-only contract.** Search is a pure kernel projection exposed through
   one typed desktop command. User queries are passed to FTS5 after escaping;
   results are read-only preview. Search never creates a proposal, applies a
   write or modifies a binding.
7. **Privacy.** Fixtures are synthetic. No real project content, local path,
   personal name, email, token or credential enters tests, logs or docs. The
   index stays local; there is no cloud call and no telemetry. The user can
   delete the index explicitly.
8. **Localisation.** Core identifiers, query operators and diagnostics stay
   English. User-facing strings use Fluent keys with exact en/fa parity; fa/RTL
   remains the default and en stays an equal catalogue (ADR-0010).
9. **Card order.** M8.2 builds the local index, M8.3 adds the read-only search
   UI and M8.4 provides acceptance evidence and the gate. One card per
   session, five standard checks with raw output, and a maintainer-only gate.

## Consequences

The index can be deleted and regenerated without any effect on project files,
so a failed or partial index is recoverable by construction. Binding-driven
scope means search only sees what the manifest already exposes, which avoids
reading unrelated or private files but also means unbound material is absent
until a human binds it. Explicit rebuild keeps tests deterministic and removes
background processes, at the cost of asking the user to refresh. Storing a
fingerprint makes staleness visible without treating the index as truth.

## Alternatives considered

- **Full-workspace text crawl (rejected):** reads unrelated or private files
  and makes the application guess what matters; conflicts with the
  binding-driven, project-independent design.
- **Persistent index inside the project (rejected):** violates zero footprint
  (ADR-0006).
- **In-memory scan with no stored index (rejected for M8):** ADR-0019 decision
  11 already selected SQLite FTS5; a stored disposable index also supports
  realistic workspace sizes.
- **Tantivy or another engine (rejected):** new dependency with no gain, and
  it would silently rewrite a maintainer decision.
- **Index on open or a file watcher (rejected):** non-deterministic, adds a
  background process and makes zero-footprint claims harder to verify.
- **Treating search hits as evidence (rejected):** violates ADR-0020 decision
  5; a hit is a pointer into a project file, not proof.

## Maintainer decision

On 2026-12-04 the maintainer accepted decisions 1 to 9, confirmed binding-driven
scope, confirmed SQLite FTS5 per ADR-0019 decision 11, and confirmed explicit
rebuild with no automatic indexing on open. M8.2 implementation is authorised.
