# M8 gate evidence

Status 2026-12-05: **Accepted by the maintainer**. All fixtures are synthetic;
no project content or personal data is included.

## Milestone summary

- M8.1 - search scope decisions, query contract, parser and Markdown extractor
  with section documents, one-based lines, tasks and deterministic en/fa
  tokenisation.
- M8.2 - disposable FTS5 index with BM25 weights, incremental update, deletion,
  corruption rebuild, status counters, cancellation flag and safe workspace
  discovery. The index lives in CORE-SMART data, never in the project.
- M8.3 - query grammar with path:, section:, task:any|open|done, negation,
  default AND, explicit OR and bounded fuzzy fallback; CLI search and
  search-build with clear exit codes.
- M8.4 - read-only desktop search view with all states, keyboard navigation,
  visible focus and RTL-safe paths, plus docs and the acceptance script.
- M8.5 - first search engine removed, ADR-0024 accepted, whole-project scope
  with exclusions confirmed, and zero-result messages enriched in CLI and
  desktop with en/fa parity and Persian digits for file counts.

## Decisions

- [ADR-0022](adr/0022-m8-local-search-scope-and-disposable-index.md) - Accepted
  2026-12-04; decisions 1 to 9, including the disposable FTS5 index and
  explicit rebuild. Its decision 2 is superseded.
- [ADR-0023](adr/0023-m8-full-text-search-engine-and-language.md) - Accepted
  2026-12-05; decisions 1 to 10 for the full-text engine, query language and
  fuzzy policy. Its decision 2 supersedes ADR-0022 decision 2.
- [ADR-0024](adr/0024-m8-search-scope-whole-project-with-exclusions.md) -
  Accepted 2026-12-05; decisions 1 to 3. Decision 1 states the final scope,
  decision 2 removes the first engine and decision 3 retains the other
  ADR-0022 decisions.

For the record: ADR-0022 decision 2 is **Binding-driven scope** - only files
reachable through manifest bindings are indexed, with no implicit whole-
workspace crawl, no new glob contract and no guessing. ADR-0023 decision 2
superseded it with workspace discovery; ADR-0024 decision 1 later stated the
whole-project scope with exclusions. Accepted ADR text is unchanged here.

## Automated evidence

Run from the repository root:

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs
node scripts/check-links.mjs
node scripts/check-shell.mjs
(cd apps/desktop && npm test)
(cd apps/desktop && npm run build)
bash scripts/acceptance-m8.sh
```

Summarized output at 51bcdc1:

- `cargo test --workspace`: 242 passed, 0 failed.
- `cargo fmt --all -- --check`: no diffs, exit 0.
- `cargo clippy --all-targets -- -D warnings`: no warnings, exit 0.
- `node scripts/i18n-check.mjs`: i18n parity ok (en, fa).
- `node scripts/check-links.mjs`: markdown links ok.
- `node scripts/check-shell.mjs`: shell contract ok (RTL, logical CSS, focus,
  no local paths).
- `npm test` in `apps/desktop`: 14 files, 50 tests passed.
- `npm run build` in `apps/desktop`: exit 0.
- `bash scripts/acceptance-m8.sh`: PASS (offline, relative hits, workspace hash
  unchanged). The script builds the index outside the workspace, runs English,
  Persian, path, section, task, negation and zero-result queries, checks that
  no absolute path leaks into output, and compares a hash of the synthetic
  project tree before and after.

Raw output belongs in the session report; this file is the index.

## Manual acceptance (maintainer)

1. Open a synthetic project folder and build the index; confirm the index file
   appears under CORE-SMART Data and not in the project.
2. Run a simple query, a path or section query, a task query and a query with
   no hits; confirm line locations and the zero-result message in en and fa.
3. Confirm the desktop Search view keeps focus visible, renders RTL-safe paths
   and reports the same states as the CLI.
4. Confirm that browsing and searching leave the project byte-for-byte
   unchanged, and that no absolute path appears in any result or diagnostic.

## Known limitations

- JSON Canvas files are not indexed; they are reported as skipped.
- No Persian stemming: tokenisation is deterministic and ZWNJ-aware only.
- Query grammar has no parentheses and no regex; unsupported syntax is
  reported instead of silently reinterpreted.
- Index rebuild is explicit; there is no watcher or automatic indexing on open.

## Gate decision (maintainer)

- Result: Accepted
- Notes: Evidence at commit 51bcdc1 (242 Rust tests, 50 desktop tests, acceptance-m8.sh PASS with workspace hash unchanged); CI run 47491913357 succeeded.
- Date: 2026-12-05
