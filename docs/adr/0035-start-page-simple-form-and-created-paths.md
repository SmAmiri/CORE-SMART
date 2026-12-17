# ADR-0035: Start page: simple form and saved project paths

- Status: Proposed
- Date: 2026-12-15
- Basis: ADR-0006, ADR-0028, ADR-0030, mockup `docs/design/start-page/`
- Proposes to supersede: ADR-0030 decisions 1-3 (four start paths, name-status and documents questions)
- Amends: ADR-0028 decisions 2 and 4 for `origin = "created"` projects, and for an `origin = "existing"` project once the user has chosen its folder

## Context

ADR-0030's start screen asks one question with four ways in, a name
status and a documents question. The 2026-12-15 start-page mockup
replaces this with a two-column page: a core column with one
"new project" button, and a panel holding either the project list,
an empty message, a simple new-project form (name + parent folder),
or an error banner above the list. The mockup also shows each
project's folder path in its row.

## Decision

1. **Simple form.** One new-project form: name, parent folder,
   "create and open", "cancel". Nothing is written to disk before
   "create and open". Creation reuses ADR-0028 `create_new`
   (non-recursive create, ADR-0031 ideation tree, profile in app
   data, rollback on failure).
2. **Saved paths.** Projects with `origin = "created"` always store
   their path and `list_projects` returns it as optional `path` in
   `ProjectSummary`. An `origin = "existing"` project keeps
   ADR-0028's opt-in rule until the user chooses its folder: adding a
   folder still stores the path only on consent, but a successful
   folder choice while opening (a moved folder, or a project added
   without consent) is always saved, with `origin` unchanged, and is
   returned as `path`. The next open uses it directly and does not
   ask again. Choosing a new folder for a missing saved path replaces
   the old one. "Forget location" still clears it. This extends the
   ADR-0028 decisions 2 and 4 exception to "an existing project whose
   folder the user chose themselves": the user has already picked
   that folder once, so asking for it again on every open is repeated
   work, and the choice is as explicit as the consent checkbox.
3. **Kept features.** Rename and "choose folder again" stay as
   small row/error actions. The disabled existing-folder start
   button stays as-is (separate decision). Remove ("x" /
   "remove from list") touches only the registry.
4. **Relative open time.** A pure core function buckets
   `last_opened_at` (millis since epoch) against a caller-supplied
   "now" into today, yesterday, days, weeks, months; the shell
   formats it with Fluent. The core never formats locale text
   (kernel rule).
5. **Folder check on list.** When listing, a saved path that no
   longer exists is reported per row (read-only check, nothing
   written).

## Consequences

ADR-0030 stays Accepted and untouched until this ADR is accepted;
its `start_project` command and `ProjectStartCard` remain for
compatibility. Created projects and existing projects whose folder
was chosen expose a path, so reopening them is one click; existing
projects that were never chosen keep ADR-0028's consent rule and
still ask once.

## Alternatives considered

Always saving every path at add time (rejected: breaks
ADR-0028/ADR-0016 consent rule); showing a path for every project
(rejected: a project whose folder was never chosen has nothing to
show); asking again on every open of a project whose folder was
already chosen (rejected: repeated work with no new consent).

