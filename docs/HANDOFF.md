# Handoff: continuing CORE-SMART

**Read this file first.** It is the single entry point for any contributor or
AI assistant (including free-tier models) that continues this project. It is
self-contained: everything needed to continue safely is here or one link away.

## 1. What CORE-SMART is

CORE-SMART is a local-first, project-independent command center for advancing
projects with structured, strategic thinking. It opens an ordinary folder of
Markdown files, reads its state through a manifest (`coresmart.toml`), and lets
humans and AI models cooperate under explicit governance: **AI proposes,
humans decide.** It will be published as free, open-source software (MIT) on
GitHub. See `docs/VISION.md` and `docs/ARCHITECTURE.md` for depth.

## 2. Guardrails — every task must respect these

1. **English-first core.** Code, identifiers, canonical entity/binding names,
   docs and the manifest contract are English. User-facing text is localized
   through `locales/` (Fluent, en + fa). Never hard-code another language into
   the core.
2. **Project independence.** The application knows no specific project, vault
   or person. No project name, local path or private content is hard-coded
   anywhere. Projects like control-folder workspaces (e.g. RTL/Persian
   projects) are supported through manifests and method packs, not special
   cases in code.
3. **Zero footprint** (ADR-0006). Opening a workspace writes nothing into it.
   Manifests, settings, indexes and audit logs live in CORE-SMART's data
   directory; exporting `coresmart.toml` into a project is explicit opt-in.
   Creating a new project writes only the new folder and its empty
   `ایده‌پردازی/` tree; an existing project gets the missing empty folders of
   that tree only on the user's explicit request (ADR-0031).
4. **Files are the source of truth** (ADR-0005). Plain Markdown (+ front
   matter, tables, JSON Canvas later). Any index/cache is disposable.
5. **Every non-human write is a proposal** (ADR-0008): review queue →
   base-hash check → atomic write → (optional) single-file git commit →
   audit entry.
6. **MIT-only code** (ADR-0009). AGPL/GPL projects are studied for ideas,
   never copied. Attribution lives in `README.md`.
7. **No personal data.** Test fixtures are synthetic. Never commit real
   project content, local paths, emails or names of private systems.
8. **Decisions are ADRs** (ADR-0001). Foundational choice → new ADR in
   `docs/adr/`. Accepted ADRs are immutable; supersede them.

## 3. Current state (verified 2026-12-06)

Repository: public CORE-SMART, branch main, remote origin. Verified at 5d79792
(0/0, clean working tree) after M9.3; work from a local clone and no local path
is recorded here. The public tag v0.1.0 remains at the release commit; no new
tag or release was created.

| Area | Verified current state |
|---|---|
| M0 | Gate accepted by the maintainer (2026-12-02) |
| M1-M6 | Implementation and automated evidence complete |
| Gates M4 / M5 / M6 | Accepted by the maintainer (2026-12-04); fields filled |
| M7 | ADR-0019 Accepted; ordering superseded by ADR-0020; M7.1-M7.5 complete |
| V0.2.x | V0.2.1 and V0.2.2 complete; numbering stopped, remaining ideas moved to M8 |
| M8 | ADR-0022, ADR-0023 and ADR-0024 Accepted; M8.1-M8.5 complete; search is read-only |
| Gate M8 | Accepted by the maintainer (2026-12-05); see [M8-ACCEPTANCE.md](M8-ACCEPTANCE.md) |
| M9 | ADR-0025 and ADR-0026 Accepted. M9.1-M9.6, M9.3A, M9.4 and M9.5 are implemented; external saved-manifest profiles supply table bindings for folders without a manifest and onboarding ranks advisory hints. The M9 gate is pending; see [M9-ACCEPTANCE.md](M9-ACCEPTANCE.md) |
| M10 | ADR-0027 Accepted (2026-12-06). M10.1-M10.4 implemented: front-matter board and write type, key/glob profiles and onboarding, desktop setup and status flow, MCP AI origin and acceptance evidence. The M10 gate is pending; see [M10-ACCEPTANCE.md](M10-ACCEPTANCE.md) |
| v0.1.0 | Tagged, public and released with AppImage + deb artifacts on explicit maintainer instruction |
| Identity | Published history uses the noreply identity (ADR-0018, Accepted) |
| Verification | 329 Rust tests and 68 desktop tests green; five standard checks, acceptance-m8.sh, acceptance-m9.sh and acceptance-m10.sh exit 0 |

Only the maintainer may accept a gate or move an ADR to Accepted. AI must
never make the repository public, publish releases, force-push or fill a
gate field.

### Historical task-card timeline (2026-12-02/03, superseded)

The table below records how the work was done. Statements about a private
hldvd repository, a publication blocker and a missing tag were superseded by
the release recorded in [M6-ACCEPTANCE.md](M6-ACCEPTANCE.md).

Repository: **`hldvd/CORE-SMART` on GitHub (private, ADR-0011)**, branch
`main`, remote `origin`. Work from a local clone; its path is
intentionally not recorded here (see [M6 privacy review](M6-PRIVACY-REVIEW.md)).

| Commit | Content |
|---|---|
| `b974caa` | M0 — vision, architecture, workspace spec, roadmap, ADRs 0001–0010 |
| `6f19b07` | M1 — Rust kernel (`coresmart-core`), CLI (`coresmart inspect`), JSON Schema, en/fa locales, checks, CI, CONTRIBUTING, this handoff |
| `35c60ac` | docs — continuation handoff |
| `4ef38b8` | M1 card — minimal front matter reader (7 tests) |
| `27a11f8` | M1 card — folder listing via glob + CLI entries (8 tests) |
| *governance* | **M0 gate passed:** ADRs 0001–0010 accepted by the maintainer (2026-12-02); ADRs 0011–0013 record release policy, development governance and v0.1 product decisions from the decision form; ADR-0014 records the 13 M2 write-path decisions |
| *latest* | M1 implementation complete (34 tests green); gate awaits maintainer review of the evidence |
| *M2* | M2.1–M2.4 complete (8 + 11 + 8 + 11 new tests); milestone awaits maintainer review |
| *M3 / M4* | M3 complete (98 tests green overall); M4.1–M4.6 complete per ADR-0016, including RTL/a11y polish and the acceptance script; the M4/M5/M6 gates were accepted by the maintainer on 2026-12-04 |
| *M5* | ADR-0017 accepted on 2026-12-04; M5.1–M5.5 complete (10 + 8 + 9 + 7 tests, 160 tests overall); M5 acceptance evidence added; M5 gate accepted 2026-12-04 |
| *M6* | M6.1 docs pass and full-history privacy review complete; at that time publication was blocked by personal author email in all 30 commits — remediated before the v0.1.0 release |

All verification commands are green on the latest commit (test counts are in
the commit log). Zero-footprint spot check: `coresmart inspect` on a real
project reported "no manifest" and created no files.

The public flip, tagging and release publication are complete and remain
maintainer-only actions (ADR-0011, ADR-0018). AI must never force-push or
fill a maintainer gate field. Open work is listed in sections 8 and 9.

## 4. Repo layout

```
CORE-SMART/
├─ apps/desktop/           # Tauri 2 + React/TS/Vite shell (M4)
│  ├─ src/                # React UI, Fluent runtime, typed IPC wrappers
│  └─ src-tauri/          # Tauri commands and generated TS bindings
├─ crates/
│  ├─ coresmart-core/     # kernel: manifest, paths, front matter, folder listing (no UI)
│  └─ coresmart-cli/      # `coresmart` binary (inspect)
├─ docs/
│  ├─ HANDOFF.md          # this file
│  ├─ VISION.md / ARCHITECTURE.md / WORKSPACE-SPEC.md / ROADMAP.md
│  └─ adr/                # architecture decision records 0001–0019
├─ schemas/workspace-1.json   # JSON Schema for coresmart.toml
├─ locales/en/main.ftl, locales/fa/main.ftl   # Fluent catalogues
├─ scripts/               # i18n-check.mjs, check-links.mjs
└─ .github/workflows/ci.yml
```

## 5. Milestones and task cards

Each card is sized for one short AI session. **DoD** = definition of done:
the commands that must pass, plus the specific test evidence.

### M1 — Kernel: read (complete)

- [x] Manifest parse + validation + path safety (`coresmart-core`)
- [x] `coresmart inspect <root>` — text report, `--json` switch, exit codes
      (0 ok / 1 error / 2 missing), diagnostics for unknown keys
- [x] `schemas/workspace-1.json`
- [x] NFC-normalize binding paths before comparison (spec rule) + test
- [x] `folder` binding listing (glob iteration, sorted, front-matter peek)
- [x] Front-matter parser (YAML scalar subset) for `file` bindings
DoD: as above + `cargo test --workspace` green; opening a real project still
writes zero files (`git status` inside the opened project stays clean).

Evidence 2026-12-02: 34 tests green. The inspect report (text and --json)
includes folder entries with title/date peeked from front matter. The M1
gate decision belongs to the maintainer; the implementation side is done.

### M2 — Kernel: write (complete)

Decisions: [ADR-0014](adr/0014-m2-write-path-decisions.md) (ULIDs, one JSON
file per proposal, SHA-256 base hash, hashed workspace folder, stale status,
atomic writes, append-only audit, `propose`/`apply`/`list`).

1. [x] **M2.1** Proposal model in `coresmart-core::proposal`: ULID id, origin
   (human|ai), binding id, new content, `base_hash` (SHA-256 of exact file
   bytes), created_at, status; one JSON file per proposal in the hash-named
   workspace folder under `CORE-SMART Data`. Evidence: 8 new tests.
2. [x] **M2.2** Hash-checked atomic writer: read → hash → compare `base_hash`
   → change only the target region (`field` value or appended `table` row,
   CRLF preserved) → temp file in the same directory → copy permissions →
   rename. Stale hash → error and `stale` status, nothing written; relative
   and symlink escapes are rejected. Evidence: 11 new tests.
3. [x] **M2.3** Append-only JSON Lines audit log (`audit.jsonl`) in the
   hash-named workspace folder under `CORE-SMART Data`. Events carry kind,
   proposal id, origin and binding — never local paths or personal data.
   Evidence: 8 new tests.
4. [x] **M2.4** CLI: `coresmart propose --binding <id> --content-file <file>`,
   `coresmart apply <id>` and `coresmart list`. `--data-dir` overrides the
   default `CORE-SMART Data` location. A stale hash marks the proposal `stale`
   and is logged; an already-applied proposal cannot be applied twice. When
   `[git] commit_on_apply = true`, only the changed file is staged and
   committed (with `message_prefix`); never push. Evidence: 11 new tests.
DoD: unit tests for stale-hash rejection, path escape, atomic replace;
integration test appending a row to a synthetic decisions-table binding.

### M3 — Method packs

Pack format `pack.toml` + validator (entity types, templates, quality gates,
views). Built-in packs: `smart-control`, `decision-records`. Then a documented
onboarding recipe for control-folder projects (the manifest maps Persian file
names through bindings) — with zero GG-specific names in the core.
DoD: a pack installs without kernel changes; invalid packs rejected with
clear errors.

The documented onboarding recipe is [ONBOARDING.md](ONBOARDING.md).

### M4 — Desktop shell

Tauri 2 + React 18 + TypeScript + Vite. Workspace picker, hub views driven by
bindings, decision form with preview/approve (on M2), review queue, en/fa +
RTL, Fluent runtime. DoD: `tsc` + UI tests green; manual acceptance script on
a real project; no hard-coded paths in the shell.
Evidence and the maintainer checklist: [M4-ACCEPTANCE.md](M4-ACCEPTANCE.md).

### M5 — AI hub

Provider trait (OpenAI-compatible first), OS keychain secrets, Agent Skills
(`SKILL.md`) loader, MCP server over loopback with a random token
(read-only by default; write tools only create proposals).
DoD: an external agent reads the project through MCP; an AI write lands only
in the review queue; secrets never touch config files.
Decisions: [ADR-0017](adr/0017-m5-ai-hub-decisions.md) (Accepted). Card order:
provider/keychain (M5.1), skills (M5.2), read-only MCP (M5.3), MCP proposals
(M5.4), acceptance (M5.5). M5.1 adds secret-free settings, the OS keychain
store and the OpenAI-compatible provider with an injected HTTP seam; its ten
tests are in `crates/coresmart-core/tests/ai.rs`.
M5.2 adds a read-only loader for `CORE-SMART Data/skills/<id>/SKILL.md`:
name/description summaries first, instruction text on load. Skill files are
never executed and arbitrary paths are rejected; its eight tests are in
`crates/coresmart-core/tests/skills.rs`.
M5.3 adds `crates/coresmart-mcp`: HTTP/SSE bound to loopback only, a
per-process random token kept in memory and printed once, and two read-only
tools (`workspace_inspect`, `binding_entries`). It exposes no write
or proposal tool yet (M5.4); its nine tests are in
`crates/coresmart-mcp/tests/read_only.rs`.
M5.4 adds `create_proposal`, which reuses the M2 `propose` workflow:
an AI proposal with a base hash lands in the review queue and audit log, and
is never applied. The data directory must stay outside the workspace. Its
seven tests are in `crates/coresmart-mcp/tests/proposals.rs`.
M5.5 adds the gate evidence bundle: `docs/M5-ACCEPTANCE.md`,
`scripts/acceptance-m5.sh` and `scripts/check-privacy-m5.mjs`
(no local paths, personal names, emails or credential literals in M5 paths).

### M6 — Release v0.1

README with screenshots, docs pass, privacy review of full history, tags
`v0.1.0`, then private → public repo flip. DoD: clean-machine build from the
public repo; `git log` contains no personal data.
Completed on explicit maintainer instruction; see
[M6-ACCEPTANCE.md](M6-ACCEPTANCE.md). The M6 gate decision was accepted by the maintainer on
2026-12-04. README screenshots remain open.

## 6. Verification commands

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs
node scripts/check-links.mjs
node scripts/check-shell.mjs
(cd apps/desktop && npm test)
(cd apps/desktop && npm run build)
bash scripts/acceptance-m10.sh
```

## 7. How to run a continuation session (free models included)

Prompt template:

> You are continuing CORE-SMART. First read `docs/HANDOFF.md` (guardrails,
> state, task cards) and the ADRs in `docs/adr/`. Pick task **<card id>**
> (e.g. "M2.1 proposal model"). Implement it with tests first where practical.
> Obey every guardrail; if a task requires a foundational choice, draft an ADR
> instead of deciding silently. Run every command in section 6 and include the
> raw output in your final report. Never commit personal data. Use one
> conventional commit per task (`feat(kernel): ...`). Do not force-push, do
> not edit accepted ADRs, do not touch files outside the repo.

Rules for session hosts: one task card per session (ADR-0012); the model must
paste verification output; a human (the maintainer) reviews and merges. AI
must not repeat the completed public flip or release, must not force-push,
and must not decide foundational matters without an ADR. The M4/M5/M6 gate
fields were filled by the maintainer on 2026-12-04.

## 8. M7 — Strategic cockpit and thinking companion

Decisions: [ADR-0019](adr/0019-m7-strategic-cockpit-and-companion-decisions.md)
(Accepted). Card order: cockpit (M7.1), guided sessions (M7.2), decision
memory (M7.3), in-interface companion (M7.4), real trial and gate (M7.5).
M7.1 adds a read-only seven-slot cockpit projection in coresmart-core, a
cockpit_view command and a localized cockpit screen; it writes nothing into
the opened project. Its tests are in crates/coresmart-core/tests/cockpit.rs,
apps/desktop/src-tauri/src/cockpit.rs and apps/desktop/src/cockpit.test.ts.
DoD for the milestone: five checks, an acceptance script, a real demo and a
clean build; the gate decision belongs to the maintainer.
The maintainer ordered v0.2 before M7.2–M7.5 on 2026-12-04 (ADR-0020,
Accepted); the V0.2 numbering was then stopped and M7.2–M7.5 were completed.

Status 2026-12-04 (M7 complete): M7.2 guided sessions, M7.3 decision memory,
M7.4 in-interface companion and M7.5 acceptance evidence are implemented.
The maintainer then ordered the V0.2 track stopped and M7 finished in full.
M8 (local search and indexing) is next. Gate decisions remain maintainer-only.

## 9. Post-v0.1 plan - v0.2 Project Visibility

The approved next milestone is v0.2 Project Visibility. Its priority order
is a binding-driven task board vertical slice, then search with disposable
indexing, then a timeline or progress-history view. Each is a separate small
card. See [ROADMAP.md](ROADMAP.md) for the card list and
[V02-CARD-1.md](V02-CARD-1.md) for the detailed first card.

v0.2 was approved on 2026-12-04 as the next milestone (ADR-0020, Accepted).
V0.2.1 is complete (commit 4df4e41); the remaining cards are not started.
The first card is read-only and needs no new binding contract: a table binding with a
columns map already expresses task rows and a status column. Folder-backed
status and any persistent index need their own proposed ADR before work begins.

## 10. M9 - status changes through reviewable proposals

ADR-0025 is Accepted (2026-12-05): clauses 1 to 8 as written, clause 9 amended
to four cards. M9.2 adds one write type, `SetCell`, inside the existing `table`
binding kind. It replaces one status cell of one existing row and copies every
other byte unchanged, including CRLF, table spacing and trailing content. The
row key is the mapped `id` column when present, otherwise the SHA-256 of the
exact source row bytes; the binding id, table ordinal and resolved status
header are also carried in the proposal. Zero or several matching rows produce
`ambiguous` and never a guess. A stale base hash is still rejected. Audit
events carry binding ids, edit kind and status labels, never paths.

CLI usage (human proposal; nothing is written until `apply`):

```bash
coresmart --data-dir <data-dir> propose-status <root> \
  --binding tasks --row 1 --value "in progress" \
  --reason "reviewed with the maintainer" --origin human
coresmart --data-dir <data-dir> list <root>
coresmart --data-dir <data-dir> apply <proposal-id> <root>
```

`--row` is only a selector when the proposal is created; the stored row key is
the SHA-256 of the exact source row bytes, plus the mapped `id` value when the
project declares an `id` column. Reordering rows therefore never retargets an
approved proposal.

Desktop usage (M9.3): open the table-backed Board, select a card, choose one of
the status values already present in that column or a custom value, write the
required reason, inspect the one-row before/after diff, and press **Create
status proposal**. Selection, preview and creation never write into the project.
In **Review**, every item shows origin, status, reason and preview; **Approve
and apply** is the only action that writes, and **Reject** records a human
rejection without touching files. An applied or rejected proposal cannot be
approved again. Governance: AI origin through MCP remains M9.4 and the M9 gate
remains M9.5.

M9.3A (implemented): [ADR-0026](adr/0026-external-local-project-profiles-for-manifest-free-board-bindings.md)
is Accepted. A folder without a manifest can supply a table binding through a
saved manifest in CORE-SMART application data, keyed by the canonical-root hash
and extended with one additive fingerprint section per table binding. Discovery
stays read-only and a human selects the table and column mapping. CLI
`onboard`, `board-profile select/list/clear`, `board`, `propose-status`,
`apply` and `reject` work on such a folder; the desktop offers “Set up a board”,
and MCP creates AI status proposals through the same profile. An in-project
manifest wins and shadows the profile. The M9 gate remains pending.

`apply` reuses `[git] commit_on_apply` unchanged. Write-command exit codes are
`0` success, `3` stale hash, `4` ambiguous row and `1` other errors. Older
proposals without the structured `edit` field still decode and apply as before.
M9.3 (board and review UX), M9.4 (MCP origin) and M9.5 (evidence and gate) are
later cards; desktop and MCP are unchanged by M9.2.

## 11. M10 - front-matter status

ADR-0027 is Accepted (2026-12-06): clauses 1 to 11 as written and clause 12
amended so the four M10 cards are sub-cards of one combined card, each with its
own commit and CI run. A `frontmatter` binding maps `status` (and optional
`title`) to top-level keys of a closed opening block. Only one scalar on one
line is replaced; quoting, comments, CRLF and every other byte stay unchanged.
A duplicate key, a missing key or an unclosed block is an explicit state, never
a guess. Each file is one board card with `row = 0` and the value-line hash as
`row_hash`. `SetFrontMatter` proposals carry the relative file, key, line hash
and value; apply re-checks the file hash and the line hash.

CLI usage (human proposal; nothing is written until `apply`):

```bash
coresmart --data-dir <data-dir> onboard <root>
coresmart --data-dir <data-dir> board-profile select <root> --key status --glob 'notes/*.md' --title-key title
coresmart --data-dir <data-dir> board <root>
coresmart --data-dir <data-dir> propose-status <root> \
  --binding board-frontmatter --file notes/task.md --value done \
  --reason "reviewed with the maintainer" --origin human
coresmart --data-dir <data-dir> apply <proposal-id> <root>
```

The saved profile stores the key, the glob and the sorted matched file set; a
new matching file, a missing key or a changed file set makes it stale. A table
and a front-matter selection can coexist in one saved manifest; while both map
a status the board reports the explicit ambiguous-binding state. The desktop
setup lists both kinds and the status form reuses the M9.3 reason, diff,
approve and reject flow. MCP `create_proposal` accepts `file` with
`Origin::Ai` and a required reason and still advertises no apply tool. The M10
gate is pending the maintainer; see [M10-ACCEPTANCE.md](M10-ACCEPTANCE.md).

## 12. Project home graph (ADR-0032, ADR-0033, ADR-0034 — all proposed)

ADR-0032, ADR-0033 and ADR-0034 were all proposed on 2026-12-13 and await
the maintainer. A project opens on its home (`ProjectHome.tsx`,
ADR-0034): a 1200×680 graph with the project core in the centre — the
overview above the centre line (title, summary, edit/save/cancel) and the
ideation space below it (ADR-0031, still disabled until its workshop
exists, with the create-folders offer shown there when folders are missing
or blocked). Each plan is a bud circle on a wavy tendril from the core;
the first five buds take the mockup's slots and later plans are pushed
radially outward, so buds never overlap. The dashed "+" in the first free
slot creates one new plan and opens it in edit mode. Clicking a bud does
not leave the page: the same circle grows in place from that bud (0.5 s,
transform/opacity only, off under `prefers-reduced-motion`), and the
project name in the path goes back to the core. The canvas scales down to
the window width, so a 1200×800 window shows it full size with no
horizontal scrolling.

Plan titles and summaries and the project summary live in the home outline
in application data (`CORE-SMART Data/outlines/<workspace-hash>.json`),
never in the project folder; the core title is the registry display name,
edited through the existing rename path. Reading the outline writes
nothing — a missing file is an empty outline — and writes happen only on
save or on "+". Opening a project only updates the registry (last_opened_at and the name). It never touches the project folder or the outline. Writing happens only on an explicit user action.
Sections are not connected to this page yet: no section pill, button or
link is drawn here, and the section API (`add_section`, `rename_section`,
`delete_section`, `connect_section`, `disconnect_section`) stays in the
kernel for its own later page (ADR-0033's model stands).

Every existing view stays reachable from the "ابزارها" panel in the top
bar: project hub, review, dashboard (ADR-0029), cockpit, task board,
folder board, guided session, new manifest wizard, search and onboard,
plus the project start answers, with the same handlers as before; each of
those screens keeps its way back to the home. Opening a project no longer
auto-loads the dashboard. `projectHome.test.tsx` pins the graph home.
Keep the boundary that still holds: only the top-bar triggers (change
project, tools) live in `ProjectHome`; the tool bodies and the start
answers stay in the `toolsArea` in `App.tsx` passed into it — do not
inline them into `ProjectHome`.
