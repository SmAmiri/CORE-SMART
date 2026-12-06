# M10 gate evidence

Status 2026-12-06: **implementation complete; gate pending the maintainer**.
All fixtures are synthetic; no project content or personal data is included.

## Milestone summary

- M10.1 - kernel: strict front-matter qualification, NFC key identity,
  byte-preserving scalar replacement, one card per file with `row = 0` and the
  value-line hash, and the additive `SetFrontMatter` proposal variant carrying
  the relative file, key, line hash and value.
- M10.2 - profile, onboarding and CLI: front-matter keys are discovered with a
  file count and an advisory status hint; `board-profile select --key` stores a
  key/glob/file-set fingerprint outside the project; table and front-matter
  selections coexist in one saved manifest; `propose-status --file` works on a
  front-matter board.
- M10.3 - desktop: setup lists table and front-matter candidates with the same
  hints; a front-matter card shows its file name and current value; the status
  form reuses the M9.3 reason, value-line diff, review, approve and reject flow.
- M10.4 - MCP and acceptance: `create_proposal` accepts a front-matter `file`
  target with `Origin::Ai` and a required reason and advertises no apply tool;
  this evidence, `scripts/acceptance-m10.sh` and
  `scripts/manual-m10-status-change.sh`.

## Decisions

- [ADR-0027](adr/0027-front-matter-status-as-a-write-type.md) - Accepted
  2026-12-06; clauses 1 to 11 as written, clause 12 amended so the four cards
  are sub-cards of one combined card, each with its own commit and CI run. No
  accepted decision was superseded.
- The M9 gate remains pending. The M9 manual run has not been done, so the
  three gate fields in [M9-ACCEPTANCE.md](M9-ACCEPTANCE.md) stay empty.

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
bash scripts/acceptance-m10.sh
```

Summarized output at the final M10 commit:

- `cargo test --workspace`: 329 passed, 0 failed.
- `cargo fmt --all -- --check`: no diffs, exit 0.
- `cargo clippy --all-targets -- -D warnings`: no warnings, exit 0.
- `node scripts/i18n-check.mjs`: i18n parity ok (en, fa).
- `node scripts/check-links.mjs`: markdown links ok.
- `node scripts/check-shell.mjs`: shell contract ok (RTL, logical CSS, focus,
  no local paths).
- `npm test` in `apps/desktop`: 16 files, 68 tests passed.
- `npm run build` in `apps/desktop`: exit 0.
- `bash scripts/acceptance-m8.sh`: PASS.
- `bash scripts/acceptance-m9.sh`: PASS.
- `bash scripts/acceptance-m10.sh`: PASS (offline, synthetic manifest-free
  fixture, front-matter key discovery, key/glob selection, propose with reason,
  reject, stale refusal with exit 3, duplicate-key refusal with exit 4,
  AI-origin MCP test, workspace hash unchanged before approval and exactly one
  value line changed after).

Raw output belongs in the session report; this file is the index.

## Manual acceptance (maintainer)

1. On a git-committed copy of a real project, run
   `scripts/manual-m10-status-change.sh <root> <file> <key> <glob>
   <new-status> <reason> [title-key]`.
2. Confirm `onboard` lists the key with its file count and hint, and that
   `board-profile select` changes no file in the project (`git status --short`
   is empty).
3. Open the folder in the desktop app, confirm a front-matter card shows the
   file name and current value, choose a new status, write a reason and inspect
   the value-line diff.
4. Confirm that nothing is written until you press **Approve and apply**; use
   **Reject** on a separate proposal and confirm no project file changed.
5. Confirm the review queue shows origin, status, reason and audit events
   without any absolute path, in both English and Persian.

## Known limitations

- Folder-backed board status remains out of scope; a folder change is a
  filesystem move with its own future ADR.
- Only top-level scalar keys inside a closed opening `---` block are read or
  written. Nested maps, lists, multi-line values and duplicate keys are refused
  with an explicit state instead of being guessed.
- A quoted value that contains its own quote character cannot be written; the
  write is refused instead of re-serialising the block.
- Moving or renaming a folder changes the canonical-root hash, so the saved
  profile is orphaned until the board is set up again.
- A saved manifest holding both a table and a front-matter status binding
  produces the explicit ambiguous-binding board state until one is cleared.
- A profile stores relative paths, the key, the glob and the matched file set;
  it never stores project content or status values.

## Gate decision (maintainer)

- Result: _(maintainer to fill)_
- Notes: _(maintainer to fill)_
- Date: _(maintainer to fill)_
