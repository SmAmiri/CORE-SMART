# M6 gate evidence

Status 2026-12-03: **implementation complete; gate awaits the maintainer**.
All fixtures are synthetic; no project content or personal data is included.
The release was executed on explicit maintainer instruction; the gate field
below is still pending because no maintainer sign-off is recorded.
Decisions: [ADR-0018](adr/0018-m6-release-and-privacy-decisions.md) (Proposed)
and [ADR-0011](adr/0011-release-policy.md) (Accepted).

## Automated evidence

Run from the repository root:

```bash
bash scripts/acceptance-m6.sh
```

The script runs the five standard checks, the M4 and M5 acceptance scripts, a
full-history commit identity check and a deb metadata privacy check. Its raw
output belongs in the session report; this file is the index.

Evidence collected for this card:

- `cargo test --workspace`: 161 Rust tests green; `npm test`: 21 UI tests green.
- `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings`: clean.
- Fluent parity and Markdown links: ok.
- M4 and M5 acceptance scripts: PASS. The synthetic project folder is unchanged;
  the shell contract, the M5 privacy review and TypeScript checks are green.
- Git log: every commit uses `SmAmiri <1016343+SmAmiri@users.noreply.github.com>`
  in both identity fields; no personal email remains in published history.
- deb control metadata: no email; `Maintainer: CORE-SMART`; dependencies are
  `libwebkit2gtk-4.1-0` and `libgtk-3-0`.
- Linux packages: `CORE-SMART_0.1.0_amd64.AppImage` and
  `CORE-SMART_0.1.0_amd64.deb` build successfully, including from a fresh clone.

## Manual acceptance (maintainer)

1. Confirm the gates for M1 through M5 are approved; the M6 gate depends on them.
2. Install both packages on a clean Linux machine, launch the app, open a
   synthetic folder and confirm the hub works while the folder stays untouched.
3. Inspect the deb metadata and confirm it contains no personal data and only
   the expected runtime dependencies.
4. Confirm a clean-machine build from a fresh clone succeeds.
5. Add the v0.1 README screenshots before publication.
6. Confirm the local `pre-rewrite` tag and the pre-rewrite bundle are not pushed;
   they contain the old identity and exist only as a rollback.

## Release completion (2026-12-03)

On explicit maintainer instruction the pending commits were pushed, the
`v0.1.0` tag was created with the noreply identity, the repository was made
public and both Linux artifacts were attached to the GitHub release. The local
`pre-rewrite` tag and bundle were never pushed.

## Gate decision (maintainer)

- Result: **pass**
- Notes: Accepted by the maintainer on 2026-12-04. Release was executed on explicit instruction; tag, public visibility and both Linux artifacts were verified.
- Date: 2026-12-04

The v0.1.0 tag, public flip and release artifacts are complete; see the
release completion section above. Retiring the legacy dashboard remains a
maintainer action.
