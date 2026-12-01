# Workspace specification (`coresmart/workspace@1`)

Status: **Proposed.**

A project is described by a TOML manifest. By default the manifest is stored in
CORE-SMART's own data directory and **nothing is written into the project**
(ADR-0006). A user may choose to export it into the project as
`coresmart.toml` so that it travels with the repository.

## Example: a control-folder project (G&G^SMART style)

```toml
schema = "coresmart/workspace@1"

[project]
id    = "gg-smart"
name  = "G&G^SMART"
root  = "."                 # relative to the workspace folder
lang  = "fa"                # content language; drives RTL rendering

[[packs]]
id      = "smart-control"   # goal → plan → section → problem → priority → task → current point → review
version = "^0.1"

[[packs]]
id      = "decision-records"
version = "^0.1"

# Bindings: where each entity type lives in this project's files.

[bindings.current-plan]
kind  = "field"             # a "Label: value" line
file  = "کنترل/وضعیت پروژه/طرح جاری.md"
label = "طرح جاری"           # matches "**طرح جاری:** …" (bold markers ignored)
match = "prefix"            # label may be followed by a note

[bindings.current-point]
kind  = "file"
file  = "کنترل/وضعیت پروژه/نقطه فعلی.md"

[bindings.problems]
kind = "file"
file = "کنترل/مشکلات.md"

[bindings.tasks]
kind = "file"
file = "کنترل/کارهای جاری.md"

[bindings.decisions]
kind    = "table"           # one entity per table row
file    = "کنترل/تصمیمات.md"
columns = { date = "تاریخ", decision = "تصمیم", description = "شرح", related = "مربوط به" }
append  = true              # new rows may be appended through a proposal

[bindings.reports]
kind = "folder"
path = "کنترل/گزارش‌ها"
glob = "*.md"

[bindings.changelog]
kind = "file"
file = "کنترل/وضعیت پروژه/آخرین تغییرات.md"

[git]
commit_on_apply = true      # commit exactly the changed file after an approved write
message_prefix  = "core-smart:"
```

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

## Rules

- All paths are relative to the project root, Unicode, compared after NFC
  normalisation, and must stay inside the workspace.
- A binding that fails to resolve produces a diagnostic; the rest of the
  project still loads.
- Packs declare which entity types they need and which are optional; the
  manifest must bind every required type.
- Unknown keys are reported, not silently ignored.
- The schema is published as JSON Schema in `schemas/workspace-1.json` (M1).
