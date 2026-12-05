# M4 gate evidence

Status 2026-12-05: **implementation complete; gate passed by the maintainer on 2026-12-04**.
All fixtures are synthetic; no project content or personal data is included.

## Automated evidence

Run from the repository root:

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs
node scripts/check-links.mjs
bash scripts/acceptance-m4.sh
```

The acceptance script creates a synthetic folder in a temporary directory,
runs `coresmart inspect --json` and `coresmart pack validate`, then checks
that the folder is byte-for-byte unchanged. It also verifies the shell
contract (RTL markup, logical CSS, visible focus, no absolute local paths or
personal names), Fluent parity, Markdown links, `tsc` and the UI tests.
Its raw output belongs in the session report; this file is the index.

## Manual acceptance (maintainer)

1. Open the synthetic folder with the workspace picker: the hub lists both
   bindings and reports no diagnostics; the project folder stays untouched.
2. Use the manifest wizard: select the built-in packs, fill synthetic paths,
   validate the preview, save it, and confirm it is under CORE-SMART Data.
3. Opt in to export `coresmart.toml` only if desired; confirm no file is
   written into the project without that explicit action.
4. In the decision form, edit a field binding, read the diff preview, create
   a proposal, then approve it; only the bound file changes.
5. Open the review queue: pending/applied/stale statuses and audit events are
   visible with no local paths or personal data.
6. Toggle the interface between fa and en: direction follows fa RTL default
   and en LTR; keyboard focus remains visible on every control.

## Gate decision (maintainer)

- Result: **pass**
- Notes: Accepted by the maintainer on 2026-12-04 from the recorded automated evidence, acceptance script, zero-footprint check and RTL checks.
- Date: 2026-12-04

After M4 the maintainer disables the legacy dashboard service and archives
its files (ADR-0012). This is not an AI action. The "repository stays private
until M6" statement was the pre-release plan (ADR-0011); v0.1.0 was tagged and
the repository became public on explicit maintainer instruction.
