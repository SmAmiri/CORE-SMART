# M9 gate evidence

Status 2026-12-06: **implementation complete; gate pending the maintainer**.
All fixtures are synthetic; no project content or personal data is included.

## Milestone summary

- M9.1 - design card: ADR-0025 Proposed, M8 gate evidence and documentation
  alignment; no product code changed.
- M9.2 - kernel write type `SetCell`, structured additive proposal edit, row
  key, `ambiguous` audit kind, `propose-status` CLI and distinct exit codes.
- M9.3 - desktop board status control, required reason, one-row diff preview,
  explicit Reject action and reason/origin/status in the review queue.
- M9.3A - external saved-manifest profiles with additive table fingerprints:
  manifest-free folders can supply a table board without writing into the
  project; discovery stays read-only and a human selects the table and columns.
- M9.4 - AI origin through the MCP `create_proposal` tool using the same
  structured edit and reason; no apply tool is advertised.
- M9.5 - this acceptance evidence and the pending M9 gate.

## Decisions

- [ADR-0025](adr/0025-m9-task-status-change-through-reviewable-proposals.md) -
  Accepted 2026-12-05; clauses 1 to 8 as written, clause 9 amended to four
  cards. No accepted decision was superseded.
- [ADR-0026](adr/0026-external-local-project-profiles-for-manifest-free-board-bindings.md) -
  Accepted 2026-12-06; clauses 2 to 12 as written, clause 1 amended to the
  existing saved-manifest format with one additive fingerprint section per
  table binding. No accepted decision was superseded.

For the record: an in-project `coresmart.toml` always wins over an external
saved profile. The profile is reported as shadowed and is never merged. A
profile is keyed by the SHA-256 of the canonical opened root, the same identity
used by proposals, audit, recent workspaces and the search index.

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
bash scripts/acceptance-m9.sh
```

Summarized output at the final M9 commit:

- `cargo test --workspace`: 296 passed, 0 failed.
- `cargo fmt --all -- --check`: no diffs, exit 0.
- `cargo clippy --all-targets -- -D warnings`: no warnings, exit 0.
- `node scripts/i18n-check.mjs`: i18n parity ok (en, fa).
- `node scripts/check-links.mjs`: markdown links ok.
- `node scripts/check-shell.mjs`: shell contract ok (RTL, logical CSS, focus,
  no local paths).
- `npm test` in `apps/desktop`: 15 files, 54 tests passed.
- `npm run build` in `apps/desktop`: exit 0.
- `bash scripts/acceptance-m8.sh`: PASS (offline, relative hits, workspace hash
  unchanged).
- `bash scripts/acceptance-m9.sh`: PASS (offline, synthetic manifest-free
  fixture, onboard and profile selection, propose with reason, reject, propose
  again, ambiguous and stale refusals, AI-origin MCP test, workspace hash
  unchanged before approval and exactly one cell changed after).

Raw output belongs in the session report; this file is the index.

## Manual acceptance (maintainer)

1. On a git-committed copy of a real project, run
   `scripts/manual-m9-status-change.sh <root> <file> <line> <status-header>
   <title-header> <row> <new-status> <reason>`.
2. Confirm `onboard` lists the table you use and that `board-profile select`
   changes no file in the project (`git status --short` is empty).
3. Open the folder in the desktop app, confirm the board shows the selected
   table, choose a new status, write a reason and inspect the one-row diff.
4. Confirm that nothing is written until you press **Approve and apply**; use
   **Reject** on a separate proposal and confirm no project file changed.
5. Confirm the review queue shows origin, status, reason and audit events
   without any absolute path, in both English and Persian.

## Known limitations

- Folder-backed board status remains out of scope: ADR-0025 clause 3 limits M9
  to table-backed boards.
- Front-matter status fields are not writable in M9; they need a later binding
  and write type.
- Moving or renaming a folder changes the canonical-root hash, so the saved
  profile is orphaned until the board is set up again. Proposals and audit
  history remain readable by their original workspace hash.
- A profile stores only the relative path, table ordinal, normalized headers
  and column mapping; it never stores project content or status values.

## Gate decision (maintainer)

- Result: _(maintainer to fill)_
- Notes: _(maintainer to fill)_
- Date: _(maintainer to fill)_
