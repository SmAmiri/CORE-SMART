# ADR-0028: Project registry, opt-in saved paths and new project folders

- Status: Accepted (2026-12-11, maintainer), as amended by ADR-0031
- Amended by: ADR-0031 (Accepted 2026-12-11) for decisions 6 and 8: a new
  project folder holds the empty ideation tree and nothing else.
- Date: 2026-12-09
- Basis: ADR-0006, ADR-0016 decision 3, ADR-0026, the maintainer's project-management acceptance criteria (options 1B and 2A)
- Partly supersedes: ADR-0016 decision 3 ("raw local paths are never written to settings")

## Context

The desktop shell can open one folder at a time. Its recent list
(`recent-workspaces.json`) keeps only a SHA-256 of the path and the manifest
name (ADR-0016 decision 3), so a recent entry cannot be reopened: the user
must pick the folder again every time, and there is no way to create a new
project or to switch between projects without losing state.

The maintainer's acceptance criteria choose:

- **1B**: an existing project is registered; its folder path is stored only
  when the user explicitly accepts, and the user can forget it per project.
- **2A**: a new project is a new, empty folder at a chosen location plus a
  profile in CORE-SMART's local data; no content or skeleton is written into
  the folder at this stage.

## Decision

1. **Registry.** Projects are kept in `CORE-SMART Data/projects.json`
   (`{ version: 1, projects: [...] }`), written atomically (temporary file,
   then rename). Each entry has an opaque id, a display name, the workspace
   hash (ADR-0026 identity), its origin (`existing` or `created`), timestamps,
   and an optional saved path. A registry that cannot be parsed is reported
   and never overwritten.
2. **Opt-in path.** The raw folder path is stored only when the user ticks
   "remember this folder's location" for that action; the box starts unticked.
   Without it the entry keeps only the hash, as ADR-0016 requires, and opening
   the project asks for the folder again. This is the one exception to
   ADR-0016 decision 3, and it applies only to paths the user chose to save.
3. **Forget.** "Forget location" removes the saved path of one project only.
   The entry stays in the list; no project file is touched.
4. **Paths never leave the backend list.** `list_projects` returns no path;
   a path reaches the interface only for the project being opened, in memory.
5. **Moved or deleted folders.** A saved path that no longer resolves, or now
   resolves to a different canonical folder, is a clear error with a "choose
   folder again" action. Re-choosing re-points the same entry; it is refused
   if the chosen folder already belongs to another entry, so two entries never
   share data. A saved profile of the old identity is copied (never moved) to
   the new one when none exists there.
6. **New project.** `create_project(parent, name)` validates the name (no
   separators or reserved characters, not `.`/`..`), refuses an existing
   target, and creates exactly one empty directory with a non-recursive
   create. It then saves a minimal profile (schema, name, language, no packs
   or bindings) under `CORE-SMART Data/manifests/<hash>.toml` and registers
   the entry. If any step fails, the profile and the folder created by this
   call are removed and nothing is registered.
7. **Switching.** Each opened project gets a fresh dashboard instance; all
   per-project state (search, board, selections, drafts) belongs to it and is
   discarded on "Change project". Every open takes a ticket; a response whose
   ticket is no longer current is dropped, so a late result of the previous
   project cannot change the new one.
8. **Zero footprint is unchanged.** Adding, opening, switching and forgetting
   write nothing into any project folder. Creating a project writes only the
   new empty folder itself.

## Acceptance note (2026-12-11)

Accepted by the maintainer together with ADR-0031: the registry and the
opt-in saved path (decisions 1 to 5 and 7) stand as written; decisions 6 and
8 are read with ADR-0031, so a new project folder holds the empty ideation
tree and nothing else. ADR-0030 builds the start screen on this registry.

## Consequences

Projects can be reopened in one click when the user consents, and the default
remains hash-only. The registry is a second settings file next to the recent
list; the recent list is kept for compatibility but no longer shown. A new
project opens with a profile but no bindings; the existing board setup and
manifest wizard fill it in later.

## Alternatives considered

Storing every path by default (rejected: contradicts ADR-0016 and the opt-in
requirement); OS security-scoped bookmarks (not portable to Linux); writing a
marker file into new projects (rejected by 2A and ADR-0006); keeping all
projects mounted and hiding inactive ones (rejected: risks cross-project state
and late writes).
