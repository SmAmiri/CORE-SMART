# Onboarding a project (M3)

CORE-SMART does not rename, move or rewrite files in a project. Onboarding
means describing the files and tables a project already uses: the manifest
maps stable, English binding ids onto paths in whatever language or script
those files have. This is a **zero footprint** operation (ADR-0006): opening
or inspecting a project writes nothing into it.

The native wizard is scheduled for M4 (ADR-0015). Until then, follow this
recipe and edit the manifest by hand; hand-editing stays supported at all
times.

## Steps

1. List the files and tables that already hold the project's current plan,
   current point, problems, tasks, decisions, reports and blockers. Keep their
   existing names, including RTL or Unicode names; rename nothing.
2. Choose method packs. `smart-control` declares seven entity types and
   `decision-records` stores one decision per table row. Write them under
   `[[packs]]` with exact versions: ranges such as `^0.1` are not accepted.
3. Keep the manifest in the application data directory (`CORE-SMART Data` by
   default, ADR-0013). Exporting `coresmart.toml` into the project is an
   explicit opt-in and is not part of onboarding.
4. Map each entity to a binding. Binding ids stay English kebab-case; only
   path, label and column values use the project's language. Paths are
   relative to the project root, compared after NFC normalisation, and must
   stay inside the workspace.
5. Run `coresmart inspect <root>` and read every diagnostic. Unknown manifest
   keys are reported, not silently ignored.
6. Validate the packs with `coresmart pack validate <pack-dir>`. A valid pack
   has no diagnostics; unknown keys in `pack.toml` are warnings, not errors.

## Example: a project with Persian file names

The manifest below is synthetic. It maps English binding ids onto an existing
RTL layout without changing any file in the project.

```toml
schema = "coresmart/workspace@1"

[project]
id    = "atlas"
name  = "Atlas"
root  = "."
lang  = "fa"

[[packs]]
id      = "smart-control"
version = "0.1.0"

[[packs]]
id      = "decision-records"
version = "0.1.0"

[bindings.current-plan]
kind  = "field"
file  = "کنترل/طرح-جاری.md"
label = "طرح جاری"
match = "prefix"

[bindings.current-point]
kind = "file"
file = "کنترل/نقطه-فعلی.md"

[bindings.problems]
kind = "file"
file = "کنترل/مسائل.md"

[bindings.tasks]
kind = "file"
file = "کنترل/وظایف.md"

[bindings.decisions]
kind    = "table"
file    = "کنترل/تصمیمات.md"
columns = { date = "تاریخ", decision = "تصمیم", description = "توضیح", related = "مرتبط" }
append  = true

[bindings.reports]
kind = "folder"
path = "کنترل/گزارشات"
glob = "*.md"

[bindings.blockers]
kind = "file"
file = "کنترل/موانع.md"
```

## Entity-to-binding map

| Pack entity | Binding id | Project path |
| --- | --- | --- |
| `decision` | `decisions` | `کنترل/تصمیمات.md` |
| `current-plan` | `current-plan` | `کنترل/طرح-جاری.md` |
| `current-point` | `current-point` | `کنترل/نقطه-فعلی.md` |
| `problem` | `problems` | `کنترل/مسائل.md` |
| `task` | `tasks` | `کنترل/وظایف.md` |
| `report` | `reports` | `کنترل/گزارشات` |
| `blocker` | `blockers` | `کنترل/موانع.md` |

Pack entity ids are the canonical English vocabulary (ADR-0015). Binding ids
are the manifest's stable English ids; a project may keep familiar plural ids
such as `decisions`. The `columns` map is where the canonical table fields
`Date`, `Decision`, `Description` and `Related` meet the project's own header
text, so the core never has to learn another language.

## Rules

- Pack display names and descriptions are Fluent ids shipped with each pack;
  pack content itself is not bilingual (ADR-0015).
- The kernel contains no project-specific names. All ids and paths above are
  synthetic examples, not a template tied to one project.
- Reading, validating and inspecting never write into the project. Only an
  approved proposal through `coresmart propose` / `coresmart apply` may change
  a bound file, and that is a separate, human-gated step.
- The M4 wizard will generate this manifest from the same bindings; the
  hand-written manifest remains the source of truth.

