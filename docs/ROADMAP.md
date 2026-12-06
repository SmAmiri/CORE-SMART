# Roadmap to v0.1

Each milestone ends at a gate: **pass / needs-work / blocked**, decided by the
maintainer from evidence (tests, demo), not from a report alone.

| # | Milestone | Deliverable | Gate evidence |
|---|---|---|---|
| **M0** | Foundation | Vision, architecture, workspace spec, ADRs, license, repo | Maintainer accepts or amends the ADRs |
| **M1** | Kernel: read | `crates/coresmart-core` manifest + binding resolution; `schemas/workspace-1.json`; `coresmart inspect <path>` prints bindings and diagnostics (text, or JSON with `--json`) | `cargo test` green on synthetic fixtures incl. Unicode paths; opening a real project writes zero files |
| **M2** | Kernel: write | Proposals, hash-checked atomic writer, audit log, optional git commit of one file; `coresmart propose/apply` | Stale-proposal and path-escape tests; recorded decision appears as a correct table row |
| **M3** | Packs | Pack format + validator; built-in `smart-control` and `decision-records` packs | A pack can be added without kernel changes; invalid packs rejected with clear errors |
| **M4** | Desktop shell | Tauri 2 + React app: workspace picker, project hub, decision form with preview and approve, review queue, en/fa, RTL | Manual acceptance script on a real project; UI tests and type check green |
| **M5** | AI hub | One OpenAI-compatible provider, keychain secrets, Agent Skills loader, MCP server (read-only + proposals) | External agent reads the project via MCP; AI write lands only in the review queue |
| **M6** | Release v0.1 | Linux packages, CI, contributor docs, privacy-reviewed fixtures, public repository | Clean-machine install; no personal data in repo history |

Status 2026-12-02: **M0 gate passed** — ADRs 0001–0010 accepted by the
maintainer; release and governance policy recorded in ADRs 0011–0013.
**M1 implementation complete** — 34 tests green, zero-footprint check held;
gate awaits maintainer review of the evidence. Live plan and task cards:
[HANDOFF.md](HANDOFF.md).

Status 2026-12-02 (M4): **M4.1 scaffold/i18n and M4.2 picker/hub complete** —
Tauri 2 shell with React 18 + TypeScript + Vite, typed IPC, Fluent en/fa and
RTL default; workspace picker, binding-driven hub and hash-only recent list;
cards M4.3–M4.6 are pending. Decisions: [ADR-0016](adr/0016-m4-desktop-shell-decisions.md).
Status 2026-12-02 (M4.3): **Decision form complete** — CodeMirror 6 editing,
line diff preview, explicit approve on the M2 proposal path (hash check,
single-file apply, stale rejection); cards M4.4–M4.6 are pending.
Status 2026-12-02 (M4.4): **Review queue complete** — proposal statuses,
origin and append-only audit events shown without local paths; pending
proposals can be approved from the queue; cards M4.5–M4.6 are pending.
Status 2026-12-03 (M4.5): **Manifest wizard complete** — built-in and user
packs, generated manifest validated against the workspace schema, saved to
CORE-SMART Data and exported to the project only on explicit opt-in.
Status 2026-12-03 (M4): **All six cards complete** — RTL/accessibility polish,
acceptance script and gate evidence bundle added. Gate awaits the maintainer:
[M4-ACCEPTANCE.md](M4-ACCEPTANCE.md).
Status 2026-12-03 (M5.1): **Provider/keychain complete** — secret-free
settings in CORE-SMART Data, OS keychain store and the OpenAI-compatible
provider with an injectable transport; 10 new kernel tests. Decisions:
[ADR-0017](adr/0017-m5-ai-hub-decisions.md) (Accepted). Cards M5.2-M5.5 pending.
Status 2026-12-03 (M5.2): **Skills loader complete** — SKILL.md files are read
only from CORE-SMART Data/skills, summaries before instruction text, no code
execution and no arbitrary paths; 8 new kernel tests. Cards M5.3-M5.5 pending.
Status 2026-12-03 (M5.3): **Read-only MCP complete** — loopback HTTP/SSE with a
per-process in-memory token and two read-only tools; no write path yet.
9 new tests in the coresmart-mcp crate. Cards M5.4-M5.5 pending.
Status 2026-12-03 (M5.4): **MCP proposal tool complete** — an AI write creates
one M2 proposal plus a Proposed audit event in the app data directory; the
workspace stays untouched and no apply tool is exposed. 7 new tests.
Card M5.5 pending.
Status 2026-12-03 (M5): **All five cards complete** — acceptance script,
privacy review of M5 paths and gate evidence added. Gate awaits the maintainer:
[M5-ACCEPTANCE.md](M5-ACCEPTANCE.md).
Status 2026-12-03 (M6.1): **Docs pass and full-history privacy review complete**
— README reflects M0–M5 and the MCP crate, and the local checkout path was
removed from this handoff. At that time publication was blocked by personal
author metadata in all 30 commits; this was remediated before v0.1.0 and is
superseded by the M6 status line below. Details (historical):
[M6-PRIVACY-REVIEW.md](M6-PRIVACY-REVIEW.md).
Status 2026-12-03 (M6): **v0.1.0 released** — identity rewrite, Linux packages,
public flip, tag and release artifacts completed on explicit maintainer
instruction. Details: [M6-ACCEPTANCE.md](M6-ACCEPTANCE.md).
Status 2026-12-03 (M7.1): **Strategic cockpit complete** — a seven-slot
read-only kernel projection, the cockpit_view command, an RTL/fa+en cockpit
screen and synthetic-fixture tests. Card M7.2 pending. Decisions:
[ADR-0019](adr/0019-m7-strategic-cockpit-and-companion-decisions.md) (Accepted).

## Transition decisions (ADR-0012)

- The legacy Python dashboard (`server.py`, port 9241) stays active during
  the transition and is retired **after M4**, then archived (never deleted).
- The `GG-SMART` folder stays where it is; no reorganization is required.

## v0.2 - Project Visibility (approved 2026-12-04, in progress)

Goal: let a manager understand project status visually without reading raw
Markdown. Priority order: a binding-driven task board vertical slice, then
search and disposable indexing, then a timeline or progress-history view.
These are separate small cards, never one implementation task.

The maintainer ordered v0.2 before M7.2-M7.5 on 2026-12-04 (ADR-0020,
Accepted). V0.2.1 is the first card; M7 follows v0.2.

Status 2026-12-04 (V0.2.1): **read-only task board complete** - kernel
projection, board_view command, RTL en/fa screen and synthetic-fixture tests;
reference workspace stayed unchanged. Commit 4df4e41. Next card: GG-SMART
read-only onboarding and binding diagnostics.

Status 2026-12-04 (onboarding): **read-only onboarding and binding diagnostics
complete** - bounded table discovery, five stable diagnostic codes, human
choice and a temporary board through the V0.2.1 projection, plus a hash-checked
read-only CLI scan. No card number assigned; see V02-CARD-ONBOARDING.md. V0.2.2
remains blocked until a new ADR is accepted.

Status 2026-12-04 (ADR-0021): **accepted** - items 1 to 6, additive
coresmart/pack@1 keys and first-path-segment columns. V0.2.2 is authorised.

Status 2026-12-04 (V0.2.2): **folder-backed board complete** - pack-declared
columns in order, unmapped-folder state, read-only desktop and CLI views, and
a hash-checked acceptance run. Next card: V0.2.3 search scope decision.

Status 2026-12-04 (maintainer decision): the V0.2 card numbering is stopped.
The remaining v0.2 ideas are carried into M8. M7.2-M7.5 are complete, so M7 is
done and the next milestone is M8 - local search and indexing (ADR-0019,
decision 11). V0.2.3-V0.2.6 rows below are historical and superseded.

Status 2026-12-04 (ADR-0022): **accepted** - binding-driven scope, SQLite FTS5
and explicit rebuild only. M8.1 is complete; M8.2 local index is the next card.

| Card | Scope | Depends on |
|---|---|---|
| V0.2.1 | Read-only task board vertical slice over one table binding with a status column. Detailed scope: [V02-CARD-1.md](V02-CARD-1.md). | M7.1 cockpit |
| Onboarding | Read-only table discovery, stable diagnostics and a human-chosen temporary board. No number; see [V02-CARD-ONBOARDING.md](V02-CARD-ONBOARDING.md). | V0.2.1 |
| V0.2.2 | Folder-backed task status and pack-declared board columns; detailed scope: [V02-CARD-2.md](V02-CARD-2.md). [ADR-0021](adr/0021-folder-backed-status-and-board-columns.md) accepted 2026-12-04. | V0.2.1, ADR-0021 |
| V0.2.3 | Superseded: search scope decision moves to M8.1. | Historical |
| V0.2.4 | Superseded: read-only search moves to M8.3. | Historical |
| V0.2.5 | Superseded: timeline view remains unscheduled. | Historical |
| V0.2.6 | Superseded: gate evidence moves to M8.4. | Historical |

## M8 - Local search and indexing (implementation complete, gate accepted 2026-12-05)

Goal: find information across a workspace without making the index a source
of truth. Based on ADR-0019 decision 11, cards are M8.1 search scope and
disposable-index ADR, M8.2 local index, M8.3 read-only search UI, and M8.4
acceptance and gate evidence. No work starts before its card is approved.

Status 2026-12-04 (M8.1): **complete** - ADR-0022 accepted by the maintainer
with all nine decisions. M8.2 builds the disposable FTS5 index in CORE-SMART
data; no workspace file is written.

Status 2026-12-05 (ADR-0023): **accepted** - the maintainer accepted all ten
decisions; SQLite FTS5 with bm25() is the local engine. ADR-0023 decision 2
supersedes ADR-0022 decision 2 (binding-driven scope); ADR-0024 decision 1
later states the final whole-project scope.

Status 2026-12-05 (M8.1): **complete** - search contract, query parser and
Markdown extractor with section documents, one-based lines, tasks and
deterministic en/fa tokenisation.

Status 2026-12-05 (M8.2): **complete** - disposable FTS5 index with BM25 field
weights, incremental update, deletion, corruption rebuild, status counters,
cancellation flag and safe workspace discovery.

Status 2026-12-05 (M8.3): **complete** - query grammar with path:, section:,
task:any|open|done, negation, default AND, explicit OR, bounded fuzzy fallback,
CLI search and search-build commands with clear exit codes.

Status 2026-12-05 (M8.4): **complete** - read-only desktop search view with
all states, keyboard navigation, visible focus, RTL-safe paths, line-focused
result opening, docs and scripts/acceptance-m8.sh. M7 and M8.1 through M8.4
are implemented; the V0.2.x series was stopped and its remaining cards moved
into M8. The M8 gate was accepted by the maintainer on 2026-12-05.

Still unscheduled after v0.2: more method packs (OKR, RICE/ICE, pre-mortem,
systems maps, spec-driven), WebAssembly code extensions, MCP client for the
built-in assistant, ACP, and Windows/macOS builds.

Status 2026-12-05 (M8.5): **complete** - first search engine removed, ADR-0024 accepted,
scope confirmed as whole project folder with exclusions, and zero-result messages
enriched in CLI and desktop.

Next milestone: M10 implemented. ADR-0025, ADR-0026 and ADR-0027 are Accepted;
M9.1-M9.6 and M9.3A are implemented and the M9 gate is pending the maintainer.
M9.6 added advisory candidate hints to onboarding. M10 added front-matter
status through the same reviewable proposal path; the M10 gate is pending the
maintainer with evidence in [M10-ACCEPTANCE.md](M10-ACCEPTANCE.md).

Status 2026-12-05 (M9.1): **closed** - ADR-0025 Accepted with all nine clauses
decided, M8 gate accepted, M8-ACCEPTANCE.md filled and the four-card slicing
recorded; no product code, test or dependency changed.

Status 2026-12-05 (M9 cards): M9.2 kernel writer and CLI; M9.3 board control,
reason, diff, Reject and audit kinds in the desktop review queue; M9.4 AI origin
through MCP (paused); M9.5 acceptance evidence and the M9 gate.

Status 2026-12-05 (M9.2): **complete** - `Edit::SetCell`, structured additive
proposal edit, row key and ambiguity, `propose-status` CLI, `ambiguous` audit
kind, and CLI exit codes 3/4 for stale and ambiguous.

Status 2026-12-05 (M9.3): **complete** - desktop status control on the
table-backed board, required reason on proposals and CLI, one-row diff preview,
explicit Reject action, and reason/origin/status in the review queue. MCP origin
and the M9 gate remain for M9.4 and M9.5.

Status 2026-12-06 (M9.6): **complete** - onboarding candidates carry advisory
hints (status/title/id headers from a small en/fa vocabulary) computed in the
kernel; hinted tables sort first, every candidate stays visible and nothing is
preselected. CLI prints plain hint columns and the desktop setup list shows
localized labels with Persian digits.

Status 2026-12-06 (M9.3A): **complete** - [ADR-0026](adr/0026-external-local-project-profiles-for-manifest-free-board-bindings.md)
is Accepted with the saved-manifest amendment. M9.3A.1 added kernel profile
identity, storage, fingerprint validation and staleness; M9.3A.2 added CLI
`onboard` and `board-profile` commands; M9.3A.3 added the desktop “Set up a
board” flow. M9.4 (MCP AI origin) and M9.5 (evidence) are complete and the M9
gate is pending.

Status 2026-12-06 (M10): **complete** - [ADR-0027](adr/0027-front-matter-status-as-a-write-type.md)
is Accepted. M10.1 added the front-matter board and byte-preserving write type;
M10.2 added key/glob profiles, onboarding discovery and the CLI `--file`
selection; M10.3 added desktop setup and the value-line status flow; M10.4
added the MCP AI-origin target, acceptance evidence and the manual/automated
scripts. The M10 gate is pending the maintainer.

A folder-backed board and a local search index now have their own accepted
ADRs: ADR-0021, ADR-0022, ADR-0023 and ADR-0024; ADR-0024 holds the current
search scope. Search is a local SQLite FTS5 projection, not a memory-only idea.
