# M5 gate evidence

Status 2026-12-05: **implementation complete; gate passed by the maintainer on 2026-12-04**.
All fixtures are synthetic; no project content or personal data is included.
Decisions: [ADR-0017](adr/0017-m5-ai-hub-decisions.md) (Accepted).

## Automated evidence

Run from the repository root:

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs
node scripts/check-links.mjs
bash scripts/acceptance-m5.sh
```

The acceptance script creates a synthetic folder in a temporary directory,
checks that `coresmart inspect` leaves it byte-for-byte unchanged, then runs
the MCP read-only and proposal integration tests, the privacy review of all M5
code paths, the shell contract, Fluent parity, Markdown links, `tsc` and the
UI tests. Its raw output belongs in the session report; this file is the index.

The privacy review rejects local home paths, Windows user paths, file URLs,
personal names, email addresses and credential-shaped literals in the M5
sources and fixtures. No credential is written to settings; the MCP token is
generated per process, held in memory and printed once.

## Manual acceptance (maintainer)

1. Start the `coresmart-mcp` binary; note the one-time token on stderr and
   connect an external agent to the printed loopback SSE URL with that token.
2. Call `workspace_inspect`: only the project name and relative binding paths
   are returned; no absolute path appears in the JSON-RPC response.
3. Call `create_proposal` with synthetic content: one pending proposal and one
   `Proposed` audit event appear under CORE-SMART Data; the project is unchanged.
4. Confirm there is no apply tool: approve the proposal by hand in the desktop
   review queue; the bound file changes only on that explicit action.
5. Confirm `settings.toml` holds no key or token; the credential lives only in
   the OS keychain, and the MCP token appears in no file.

## Gate decision (maintainer)

- Result: **pass**
- Notes: Accepted by the maintainer on 2026-12-04 from the recorded automated evidence, MCP read-only and proposal tests, privacy checks and acceptance script.
- Date: 2026-12-04

The "repository stays private until M6" statement was the pre-release plan
(ADR-0011); v0.1.0 was tagged and the repository became public on explicit
maintainer instruction. Publication, releases and force-pushes remain
maintainer-only actions.
