# ADR-0029: Project dashboard over the plan → section → task chain

- Status: Proposed (2026-12-09)
- Date: 2026-12-09
- Basis: ADR-0005, ADR-0006, ADR-0008, ADR-0010, ADR-0016, ADR-0025, ADR-0026
- Maintainer decision: pending. Each clause below is open until the maintainer
  accepts, amends or rejects it. The implementation on the proposing branch is
  a draft for review; nothing here is decided by the implementation.

## Context

Control-folder projects keep a chain of levels in their own files: the plan in
force, the sections of that plan with one marked as current, the tasks of the
current section with one marked as current, and a free-text "current point"
for where execution of the current task stands. The cockpit (seven slots) shows
whether each source exists and how fresh it is, and the board shows one status
table, but no screen lets a person walk the chain: pick a plan, see its
sections, pick a section and see its tasks, status and files.

A real pilot showed three facts the design must respect:

1. Projects write labels with emphasis and list markers (`**Label:** value`,
   `- **Label:** value`). The `split_once(':')` readers missed those lines.
2. A project may keep a task list **only for the current section**. Other
   sections have no task list; their history lives in change logs.
3. A second status table (sections) next to the task table made the board
   ambiguous under the single-status-table rule.

## Decision (proposed clauses)

1. **New canonical binding ids**, all optional, English and project-independent:
   `plans` (table), `current-section` (field), `sections` (table),
   `current-task` (field). Existing ids `current-plan`, `tasks` and
   `current-point` keep their meaning. The cockpit's seven slots do not change.
2. **Level tables** map the columns `title` (required), `status` and `id`
   (optional) through the existing `columns` key. No new manifest key.
3. **Current row matching**: a row is current when its title equals the
   current value after emphasis stripping, NFC and whitespace folding; failing
   that, when exactly one title contains (or is contained in) the value. Zero
   or several matches mark nothing and raise `unmatched-current` or
   `ambiguous-current`. The view never guesses.
4. **Task scope**: the `tasks` binding lists the tasks of the current section.
   Selecting another section shows its title and status and says that the
   project lists tasks for the current section only. No tasks are invented.
5. **Related files**: the files that feed the dashboard, then files and folders
   named in the task and current-point documents through inline code spans
   (`` `path/` ``) and `[[wiki links]]` resolved by unique file stem. Hidden
   directories are skipped, targets must stay inside the workspace, and an
   ambiguous stem is reported, not resolved.
6. **Shared field reader**: one kernel reader (`field::read`) strips list or
   quote markers and emphasis around the label; the first matching line wins.
   The desktop decision preview uses it. The **writer is unchanged** in this
   ADR, so a field proposal on an emphasised label still fails safely with
   `TargetRegionNotFound` (open question 2).
7. **Board rule amendment**: `sections` and `plans` never compete for the
   board. Any other set of several status tables stays ambiguous, as before.
8. **Saved profiles everywhere**: the cockpit, dashboard, thinking companion and
   decision preview read the manifest in force (in-project manifest, else the
   saved profile, ADR-0026), like the hub and the board already do.
9. **Landing screen**: opening a folder with a manifest or profile lands on the
   dashboard; the hub stays one click away and keeps the editing form.
   *(Amended by proposed ADR-0032: a project opens on its quiet home —
   project overview and ideation space only — and the dashboard stays one
   click away in the collapsed tools area. Further amended by proposed
   ADR-0034: the home is the graph of `docs/design/main-page-mockup.html`,
   still the landing view, with the dashboard under Tools.)*
10. **Read-only**: building the dashboard writes nothing into the project.
    Every change still goes through the existing proposal → review → apply
    path (board status cells, field and table proposals).

## Open questions for the maintainer

1. **Project selection**: answered by ADR-0028 (project registry with opt-in
   saved paths); the dashboard opens for whichever project the registry opens.
2. **Writer and emphasised labels**: extend the writer so a proposal can
   replace the value of `**Label:** value` while keeping the emphasis bytes?
3. **Sections of other plans**: sections are read for the plan in force only.
   Is a per-plan section source needed later, or is that out of scope?

## Consequences

- Projects gain a navigable view without changing any of their files.
- The kernel learns no project, language or file name; real names stay in the
  user's saved profile.
- Tests use synthetic fixtures only.
