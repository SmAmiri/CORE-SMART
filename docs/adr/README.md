# Architecture decision records

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-record-architecture-decisions.md) | Record decisions as ADRs | Accepted |
| [0002](0002-fresh-repository-nosidian-as-reference.md) | Fresh repository; NoSidian as reference | Accepted |
| [0003](0003-rust-kernel-tauri-shell.md) | UI-agnostic Rust kernel; Tauri 2 shell | Accepted |
| [0004](0004-react-typescript-ui.md) | React + TypeScript UI | Accepted |
| [0005](0005-files-are-source-of-truth.md) | Files are the source of truth | Accepted |
| [0006](0006-zero-footprint-workspaces.md) | Zero-footprint workspaces | Accepted |
| [0007](0007-declarative-method-packs-first.md) | Declarative method packs first | Accepted |
| [0008](0008-ai-hub-and-human-approval.md) | AI hub; every AI write is a proposal | Accepted |
| [0009](0009-mit-license.md) | MIT license | Accepted |
| [0010](0010-i18n-rtl-first.md) | Fluent i18n, RTL first, en + fa | Accepted |
| [0011](0011-release-policy.md) | Private repo until v0.1; public at M6 | Accepted |
| [0012](0012-development-governance.md) | One card per session; report and stop; transition timing | Accepted |
| [0013](0013-v01-product-decisions.md) | `CORE-SMART Data` dir, CodeMirror 6, native wizard | Accepted |
| [0014](0014-m2-write-path-decisions.md) | M2 write path: proposals, ULID, hash checks, atomic writes, audit, CLI | Accepted |
| [0015](0015-m3-method-pack-decisions.md) | M3 method packs (supersedes ADR-0013 wizard timing only) | Accepted |
| [0016](0016-m4-desktop-shell-decisions.md) | M4 desktop shell: scope, order, privacy, UX, acceptance | Accepted |
| [0017](0017-m5-ai-hub-decisions.md) | M5 AI hub: provider, keychain, skills, MCP, acceptance | Accepted |
| [0018](0018-m6-release-and-privacy-decisions.md) | M6 release: identity rewrite, packaging, gates | Accepted |
| [0019](0019-m7-strategic-cockpit-and-companion-decisions.md) | M7 cockpit, guided sessions, decision memory, companion, trial | Accepted |
| [0020](0020-project-advancement-system-and-v02-ordering.md) | Project Advancement System direction; v0.2 before M7 | Accepted |
| [0021](0021-folder-backed-status-and-board-columns.md) | Folder-backed status and pack-declared board columns | Accepted |
| [0022](0022-m8-local-search-scope-and-disposable-index.md) | M8 search scope: binding-driven SQLite FTS5 disposable index (decision 2 superseded) | Accepted |
| [0023](0023-m8-full-text-search-engine-and-language.md) | M8 full-text engine, query language and workspace discovery (decision 2 supersedes ADR-0022 decision 2) | Accepted |
| [0024](0024-m8-search-scope-whole-project-with-exclusions.md) | M8 whole-project search scope with exclusions; first engine removed | Accepted |
| [0025](0025-m9-task-status-change-through-reviewable-proposals.md) | M9 task status change through reviewable proposals; four-card slicing | Accepted |
| [0026](0026-external-local-project-profiles-for-manifest-free-board-bindings.md) | Saved-manifest external profiles supply manifest-free board bindings; additive fingerprints | Accepted |
| [0027](0027-front-matter-status-as-a-write-type.md) | Front-matter status as a reviewable write type | Accepted |
| [0028](0028-project-registry-opt-in-paths-and-new-project-folders.md) | Project registry, opt-in saved paths and new project folders | Accepted |
| [0029](0029-project-dashboard-plan-section-task-chain.md) | Project dashboard over the plan → section → task chain | Proposed |
| [0030](0030-start-screen-start-answers-and-display-names.md) | Start screen, start answers and display names | Accepted |
| [0031](0031-ideation-space-folders.md) | Ideation space folders in every project | Accepted |
| [0032](0032-project-home-overview-and-ideation.md) | Project home: overview and ideation only; tools below | Proposed |
| [0033](0033-project-home-outline-plans-and-shared-sections.md) | Project home outline: plans and shared sections in application data | Proposed |
| [0034](0034-project-home-graph.md) | Project home graph: core, plan buds, one circle grows; home is the landing view | Proposed |
| [0035](0035-start-page-simple-form-and-created-paths.md) | Start page: simple form and saved project paths | Proposed |
| [0036](0036-ideation-workshop.md) | Project ideation workshop: structured ideas in application data | Proposed |
| [0037](0037-two-themes-and-theme-switch.md) | Two themes (light/dark) with system default and manual switch | Proposed |

New ADRs: copy [0000-template.md](0000-template.md). Accepted ADRs are
immutable; supersede them with a new ADR (see ADR-0001).

ADR-0019 has twelve decisions; ADR-0020 supersedes only its ordering statement.
All other ADR-0019 decisions remain in force.

ADR-0021 was accepted on 2026-12-04; V0.2.2 implementation is authorised.

ADR-0022 was accepted on 2026-12-04; M8.2 local index implementation is authorised.

ADR-0023 was accepted on 2026-12-05 for the full M8 engine, scope and query
language by explicit maintainer decision.

ADR-0025 was accepted on 2026-12-05: clauses 1 to 8 as written and clause 9
with the four-card M9 slicing. It supersedes no numbered decision of an earlier
Accepted ADR.

ADR-0026 was accepted on 2026-12-06: clauses 2 to 12 as written and clause 1
with the saved-manifest amendment. It adds a way to supply the table binding
ADR-0025 already consumes and supersedes no accepted decision.

ADR-0027 was accepted on 2026-12-06: clauses 1 to 11 as written and clause 12
with the amendment that its four cards are sub-cards of one combined card,
each with its own commit and CI run. It adds one front-matter write type and
supersedes no accepted decision.

ADR-0028 was accepted on 2026-12-11 as amended by ADR-0031: a project
registry in application data, opt-in saved paths with per-project forget, and
new projects as new folders (holding only the empty ideation tree) with a
profile in application data. It supersedes ADR-0016 decision 3 only for
paths the user explicitly chose to save.
ADR-0029 (project dashboard over the plan → section → task chain) was
proposed on 2026-12-09 and awaits the maintainer.
ADR-0030 (start screen, start answers and display names) was accepted on
2026-12-11 with three decisions: saved locations stay opt-in and unticked,
a temporary name is only a display name and never names or renames the
folder, and the "no idea yet" path opens no guided session.
ADR-0031 (ideation space folders in every project) was accepted on
2026-12-11 with its scope as implemented: the offer in existing projects is
not hideable for now, opening still writes nothing, and dashboard, search and
profile bindings stay out of scope. It amends ADR-0006 and
ADR-0028 decisions 6 and 8.
ADR-0032 (project home: overview and ideation only) was proposed on
2026-12-13 and awaits the maintainer. It amends ADR-0029 clause 9: a project
opens on its quiet two-section home, and every other view plus the project
start answers move to a collapsed tools area below it. The first screen
(ADR-0030) is unchanged.
ADR-0033 (project home outline: plans and shared sections) was proposed on
2026-12-13 and awaits the maintainer. It proposes storing the home's
plans, sections and their many-to-many links in application data
(`outlines/<workspace-hash>.json`), separate from the ADR-0029 dashboard
chain, and amends ADR-0032 clause 1 if that ADR is accepted as written.
ADR-0034 (project home graph) was proposed on 2026-12-13 and awaits the
maintainer. It implements the approved home mockup
(`docs/design/main-page-mockup.html`): the core circle with the overview and
ideation halves, plan buds on tendrils, one circle growing in place, tools
behind one button; sections are left for their own later page. It makes the
home the landing view of every opened project (amending ADR-0029 clause 9)
and replaces the two plain sections of ADR-0032 clause 1 while keeping its
tools placement.
