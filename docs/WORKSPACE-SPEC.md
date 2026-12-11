# Workspace specification (`coresmart/workspace@1`)

Status: **Proposed.**

A project is described by a TOML manifest. By default the manifest is stored in
CORE-SMART's own data directory — **`CORE-SMART Data`** in the per-user data
location (ADR-0013) — and **nothing is written into the project**
(ADR-0006). A user may choose to export it into the project as
`coresmart.toml` so that it travels with the repository. The only folders
CORE-SMART creates in a project are the empty ideation tree (ADR-0031): in a
new project at creation, in an existing one only on the user's request.

## Example manifest (neutral English project)

```toml
schema = "coresmart/workspace@1"

[project]
id    = "atlas"
name  = "Atlas"
root  = "."                 # relative to the workspace folder
lang  = "en"                # content language; drives text direction

[[packs]]
id      = "smart-control"
version = "0.1.0"

[[packs]]
id      = "decision-records"
version = "0.1.0"

# Bindings: where each entity type lives in this project's files.

[bindings.current-plan]
kind  = "field"             # a "Label: value" line
file  = "control/current-plan.md"
label = "Current plan"
match = "prefix"            # label may be followed by a note

[bindings.current-point]
kind  = "file"
file  = "control/current-point.md"

[bindings.problems]
kind = "file"
file = "control/problems.md"

[bindings.tasks]
kind = "file"
file = "control/tasks.md"

[bindings.decisions]
kind    = "table"           # one entity per table row
file    = "control/decisions.md"
columns = { date = "Date", decision = "Decision", description = "Description", related = "Related" }
append  = true              # new rows may be appended through a proposal

[bindings.reports]
kind = "folder"
path = "control/reports"
glob = "*.md"

[bindings.changelog]
kind = "file"
file = "control/changelog.md"

[git]
commit_on_apply = true      # commit exactly the changed file after an approved write
message_prefix  = "coresmart:"
```

The approval screen shows a read-only Git indicator: green when the repository
is clean, yellow when other files have uncommitted changes, and a stronger
warning when the target file itself is dirty and `commit_on_apply` is enabled.
These notices never block approval. A folder outside Git gets a neutral notice
that undo through Git history is unavailable; opening a folder alone displays
no Git message.

The example uses English paths because the manifest contract is part of the
English-first core — but a project's *own* file names may be in any language
or script. Binding ids are the stable, English, kebab-case vocabulary of the
app; the manifest maps them onto whatever the project already uses. For
instance, a control-folder project that keeps its files under RTL-named
folders binds them through `bindings.*.file` without any change to the core;
method packs (M3) will provide the onboarding recipe for such projects.

## Binding kinds (v1)

| Kind | Selects | Notes |
|---|---|---|
| `file` | A whole Markdown file | Rendered; front matter exposed as properties |
| `folder` | Files under a path (`glob`) | Listed with title, date, front matter |
| `field` | A `Label: value` line | `match = "exact" \| "prefix"` |
| `section` | Content under a heading | `heading`, optional `level` |
| `table` | Rows of the first (or `index`-th) Markdown table in a file/section | `columns` maps entity fields to header text |
| `frontmatter` | Keys of a file's YAML front matter | `keys = [...]` |
| `canvas` | A JSON Canvas file | Nodes/edges exposed to views |

## Dashboard binding ids (ADR-0029, Proposed)

All optional. `plans`, `sections` and `tasks` are `table` bindings mapping
`title` (required), `status` and `id` through `columns`; `current-plan`,
`current-section` and `current-task` are `field` bindings; `current-point` is a
`file`. The `tasks` table lists the tasks of the current section. Field labels
match after list markers and Markdown emphasis are stripped (`**Label:** value`).

## Front matter and folder listings (v1 reader)

The v1 reader accepts a front matter block at the start of a Markdown file,
delimited by --- lines. It exposes top-level scalar keys (plain or quoted
values) and ignores comments, blank lines, nested maps and lists. Unclosed
front matter is reported as an error; a file without front matter is valid.

Folder bindings use glob (including ** for nested files). Matching files
are listed in sorted order with their workspace-relative path plus the
title and date front matter scalars when present. Listing only reads
files: no file or directory is created inside the project.

## Rules

- All paths are relative to the project root, Unicode, compared after NFC
  normalisation, and must stay inside the workspace.
- A binding that fails to resolve produces a diagnostic; the rest of the
  project still loads.
- Packs declare which entity types they need and which are optional; the
  manifest must bind every required type.
- Unknown keys are reported, not silently ignored.
- The schema is published as JSON Schema in `schemas/workspace-1.json` (M1).
- M3 ships a documented onboarding recipe for method packs; the **native
  wizard** arrives with the desktop shell in M4 (ADR-0015). Hand-editing
  stays supported.
