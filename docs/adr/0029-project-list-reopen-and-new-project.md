# ADR-0029: Project list, re-opening a listed project and creating a new project

- Status: Proposed (2026-12-09)
- Date: 2026-12-09
- Basis: ADR-0005, ADR-0006, ADR-0008, ADR-0016, ADR-0026, ADR-0028
- Maintainer decision: pending. Questions 1 and 2 are open. The proposing
  branch implements only what accepted decisions already allow (see "What the
  branch does now"); nothing below is decided by that implementation.

## Context

The desktop shell opened one folder at a time and had no clear place to
choose, add or create a project. The maintainer asked for a projects screen
from which a person can open an existing project, add one to a list and pick
it again later, create a new project, and switch between projects without one
project's data leaking into another's screens.

Two accepted decisions limit what can be built without a new decision:

- ADR-0016 clause 3: the recent list keeps only a SHA-256 hash of the folder
  path and the manifest name; raw paths are never written to settings.
- ADR-0016 clause 4 and ADR-0006: the shell is read-only; the only write path
  is an approved proposal (ADR-0008). Creating a folder or files is a write.

There is also no complete project skeleton in the repository: the
`smart-control` pack declares its entities (decision table, current-plan
field, current-point file, optional problem, task, report and blocker) but
ships templates only for the current-plan line and the decision row. The
dashboard bindings of ADR-0028 (`plans`, `sections`, `current-section`,
`current-task`) have no template at all.

## What the branch does now (within accepted decisions)

1. A projects screen is shown whenever no project is open: open or add an
   existing project by picking its folder, and a list of known projects.
2. A folder with a manifest or saved profile opens on its dashboard and joins
   the list. A folder without one opens with setup; once the wizard saves its
   profile it joins the list and opens on its dashboard.
3. Choosing a listed project asks for its folder again and opens it only when
   the picked folder's path hash equals the listed hash; otherwise it reports
   the mismatch and opens nothing. No path is stored.
4. The open project's name is always shown with a "Change project" action.
   Every per-project state lives in one component that is re-mounted on each
   open or switch, so no data of the previous project survives and a late
   answer from its commands cannot reach the new project's screen.
5. No "new project" action is offered until question 2 is decided.

## Question 1: how a listed project is re-opened

- **1A. Hash only, pick the folder again (implemented).** Keeps ADR-0016
  clause 3 unchanged. Cost: one folder dialog per switch; a moved folder is
  simply picked again.
- **1B. Store the canonical path in application data, opt-in per project.**
  One click to open. The path stays in `CORE-SMART Data`, is never exported,
  and a "forget" action removes it; 1A stays as the fallback when the stored
  path no longer exists or its hash differs. Supersedes ADR-0016 clause 3 and
  needs `check-privacy-m5` updated to allow that one file.
- **1C. Store the path for every listed project, no opt-in.** Simplest, but
  widens the privacy change of 1B to every project.

Recommendation: 1B. The maintainer asked for picking projects from a list;
opt-in keeps the default as private as today.

## Question 2: what "create a new project" creates

- **2A. Folder plus saved profile only.** The person names the project and
  chooses its location; the app creates the empty folder and runs the existing
  manifest wizard, which saves the profile in `CORE-SMART Data`. No file is
  written inside the folder; the dashboard shows "not set" for each level until
  the person adds files. Needs an exception to ADR-0016 clause 4 for creating
  one empty folder on an explicit action.
- **2B. Pack skeleton through a reviewable proposal.** As 2A, then a proposal
  lists every file to create from pack templates with a diff; nothing is
  written until it is approved on the ADR-0008 path. Needs a new "create file"
  proposal kind and templates for every bound entity in `en` and `fa`, whose
  headers and wording the maintainer approves. No template set exists today, so
  writing one now would invent project content.
- **2C. 2A plus the existing opt-in export of `coresmart.toml`** into the new
  folder, for projects that should carry their manifest.

Recommendation: 2A now, with 2C available as today's opt-in; 2B as its own
ADR once the maintainer defines the template set.

## Consequences

Accepting 1B supersedes ADR-0016 clause 3 for opted-in projects. Accepting 2A
or 2B amends ADR-0016 clause 4 for an explicit create action only; opening a
folder stays write-free (ADR-0006).

## Alternatives considered

Keeping a separate project registry file in a user-chosen location (rejected
for now: another place where paths live); scanning the disk for projects
(rejected: reads folders the person did not choose).
