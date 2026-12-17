# ADR-0033: Project home outline — plans and shared sections in application data

- Status: Proposed (2026-12-13)
- Date: 2026-12-13
- Basis: ADR-0005, ADR-0006, ADR-0026, ADR-0028, ADR-0029, ADR-0030,
  ADR-0031, ADR-0032 (Proposed); the maintainer's brief of 2026-12-13
  ("صفحه اصلی پروژه" as a growing tendril network: project → plans →
  sections), its mockup screenshots (the linked artifact itself could not
  be opened here; the brief text and screenshots are the reference), and
  the maintainer's correction of the same day: a section's own page is a
  separate page designed later; for now only the home page is designed.
- Maintainer decision: pending. Every clause below is open until the
  maintainer accepts, amends or rejects it. Nothing here becomes Accepted
  by being written, and no implementation in this card follows from it.

## Context

The home page the maintainer asks for is a network that grows with the
project: a central circle for the project (overview on top, ideation
below), small circles for plans around it, and sections as links (not
circles) attached to plans. A section attached to exactly one plan is
exclusive to it; a section attached to several plans is shared — one
entity with several links, never copies — and is drawn distinctly
(warm colour in the mockup). Inside one plan only that plan's sections
show, labelled "اختصاصی این طرح" (exclusive to this plan) or
"مشترک با …" (shared with …). The project/plan overview title and
summary are editable (edit / save / cancel), the edit never renames the
project folder, and the data survives closing the app. Opening a project
writes nothing into it; writing happens only on an explicit user action
(save, "+"). A project without plans shows only the core and "+" — no
fabricated data.

Three existing mechanisms bound the choice:

1. **The dashboard chain (ADR-0029, Proposed)** already has words
   *plan* and *section*, but they are different things: read-only rows
   of Markdown tables inside the project (`plans`, `sections`,
   `current-plan`, …), where the sections shown are those of the current
   plan only and the tasks are those of the current section only. There
   is no shared section, no per-plan overview, and no place for a
   summary. Reusing those bindings as the home's data would make the
   home read-only or route every edit through the proposal/review path
   for project files.
2. **Application data already carries per-project UI state**: the
   registry `CORE-SMART Data/projects.json` (ADR-0028) holds each
   project's display name and start answers (ADR-0030), and saved
   manifests live at `CORE-SMART Data/manifests/<workspace-hash>.toml`
   (ADR-0026). The workspace hash (SHA-256 of the canonical root path)
   is the established per-project identity in application data.
3. **ADR-0032 (Proposed, uncommitted)** reshapes the home into two
   sections (overview, ideation) with every other view in a collapsed
   tools area, change-project outside the sections. The new brief keeps
   that placement (tools button, change-project at the top) but replaces
   the two-section home itself, so this ADR amends ADR-0032 clause 1 if
   ADR-0032 is accepted as written.

## Decision (proposed clauses)

1. **A home outline, separate from the dashboard.** The home shows an
   *outline* owned by CORE-SMART: the project overview, zero or more
   plans, zero or more sections, and links between sections and plans.
   It is not the ADR-0029 dashboard projection and adds no manifest
   keys. In code the types are prefixed (`OutlinePlan`,
   `OutlineSection`, …) so they cannot be confused with dashboard
   levels. Outline names are display/navigation text only: creating,
   renaming or deleting a plan or section never creates, renames or
   deletes any folder or file in the project (the ADR-0031 ideation
   tree remains the only folder this app creates there, on request).
2. **Storage: one JSON file per project in application data.**
   `CORE-SMART Data/outlines/<workspace-hash>.json`, `version: 1`,
   written atomically (temporary file, then rename — the registry
   pattern). The file stores no absolute path. A missing file is an
   empty outline (core only, no invented data) and opening writes
   nothing there either. A file that cannot be parsed is reported and
   never overwritten by a read; mutations are refused while it is
   unreadable (the ADR-0028 registry rule). Every write happens only
   on an explicit action: save, "+", create/connect/rename/remove.
3. **Schema sketch.**

   ```json
   {
     "version": 1,
     "project_summary": "",
     "plans": [
       { "id": "01…", "title": "", "summary": "" }
     ],
     "sections": [
       { "id": "01…", "name": "", "plan_ids": ["01…"] }
     ]
   }
   ```

   Ids are ULIDs (`proposal::new_id`). Array order is the display
   order. A section with one plan is exclusive; with several plans it
   is shared — the label is derived, never stored. `plan_ids` is the
   single home of the many-to-many link (one section entity, many
   links; no per-plan copies). Validation: unique ids, every
   `plan_ids` entry names an existing plan, no duplicate links.
   Whether a section may have zero plans is open question 3.
4. **The project title reuses the registry display name** (ADR-0030).
   Editing the core circle's title calls the existing rename path
   (display name only, folder untouched) and saves the summary to the
   outline; a plan's title and summary both live in the outline. This
   keeps one source for the project name (start list and home agree).
5. **Moves and removal.** Reconnecting a moved folder copies the
   outline from the old hash to the new one when none exists there
   (the `carry_profile` pattern for saved manifests); the old file is
   kept. Removing a project from the list deletes neither the outline
   nor the profile — only the registry entry (folder untouched).
6. **Ideation becomes a separate workshop screen.** The ideation half
   of each circle is a button to a different screen for the tools that
   produce and improve the project or plan; those tools are designed
   later and are not invented here. The existing ideation capability
   (ADR-0031 status and "create folders") moves into that screen for
   the project scope, as the brief requires. There are no per-plan
   ideation folders in this proposal (open question 7).
7. **No section page in this card.** A section's own specialised page
   is designed later (maintainer correction, 2026-12-13). What a
   section pill does before then — a minimal placeholder screen
   (name, using plans, back button, empty space, as the brief's §3
   describes) or nothing — is open question 4.
8. **Deletion and rename semantics are proposed, not decided.**
   Renaming a plan happens in its overview edit; renaming a section
   in place on the home. Deleting a plan (with confirmation listing
   the consequences) would remove its exclusive sections and unlink
   shared ones; deleting a section would remove only its outline
   record. Open questions 3, 5 and 6 pin down the edges.

## Consequences

- The home works for every opened folder, with or without a manifest,
  and opening still writes nothing into the project (ADR-0006 kept;
  the ADR-0031 exceptions are unchanged).
- The outline does not travel with the project (no Git, no other
  machine) and a moved folder needs the carry-over of clause 5 —
  the same price saved profiles already pay (ADR-0026).
- Two "plan/section" vocabularies now coexist (dashboard rows in
  project files vs. outline navigation). The prefix in code and the
  separate home/tools placement keep them apart; nothing maps outline
  entries onto dashboard rows in this proposal.
- A corrupt outline file degrades only the home, not the registry or
  the profiles, because it is a separate file.
- ADR-0032, if accepted as written, is amended by clauses 6 and 7 of
  this ADR (overview becomes the graph; ideation details move to the
  workshop screen) while its tools placement stands.

## Alternatives considered

- **Store the outline inside the project** (a JSON/TOML file, or a new
  manifest section). It would travel with the project, but any opened
  existing project would gain our file on the first explicit save —
  forbidden in some projects (ADR-0006's context), and app navigation
  state has so far deliberately lived in application data
  (ADR-0028/0030). Rejected for now; an explicit export could be a
  later ADR.
- **Nest the outline in `projects.json`.** One less file and moves
  carry for free, but a corrupt outline field would break the whole
  registry parse, and the registry would grow with user content.
  Rejected in favour of the per-hash file (clause 2).
- **Reuse the ADR-0029 bindings** (plans/sections tables in project
  files). Read-only today, scoped to the current plan, no shared
  sections, no summary field, and absent entirely in folders without
  a control chain. Rejected (see Context 1).
- **SQLite.** The search index uses it because it must scan; the
  outline is a few hundred records at most. Rejected as
  disproportionate lock-in for UI state.
- **Session-only state.** Rejected: the brief requires the data to
  survive closing the app.

## Open questions for the maintainer

1. **Storage.** Accept a separate application-data file
   (`outlines/<workspace-hash>.json`), or do you prefer the outline
   inside the project so it travels and is versioned with it?
2. **Project title.** Accept reusing the registry display name for
   the core circle (clause 4), so the home title and the project list
   can never disagree?
3. **Creating and connecting sections.** Proposed affordances:
   (a) inside a plan, "+ بخش" creates a section exclusive to that
   plan; (b) on the project home, "بخش تازه" with a multi-select of
   plans (one or more) creates a shared section directly;
   (c) a section's menu offers "وصل کردن به طرح…" /
   "قطع اتصال" with the same multi-select. Must at least one plan be
   selected (no orphan sections), and what happens when the last link
   is removed — the section is deleted, or kept plan-less on the home?
4. **Section page.** For this card: the minimal placeholder screen
   (name, using plans, back, empty space) as the pill's target, or no
   page at all until the specialised page is designed?
5. **Deleting a plan.** Proposed: confirmation first, then the plan
   and its exclusive sections are removed from the outline, shared
   sections lose only this link, and no project file is touched. Is
   that the wanted semantics, and is permanent removal (no undo)
   acceptable for outline-only data?
6. **Renaming.** Plan rename via its overview edit; section rename
   in place from the home. Are duplicate names acceptable (ids
   differ), or should names be forced unique within a project?
7. **Plan ideation.** The workshop screen's folders are project-level
   (ADR-0031). Should a plan's ideation button open the same project
   folders with the plan as context, or should per-plan folders be
   designed later and the plan button show only that context now?
8. **Creating a plan.** Proposed: "+" creates a plan with empty
   title/summary, jumps into it and opens its overview in edit mode
   (no fabricated "طرح تازه" name). Confirm, or prefer a generated
   placeholder name?
