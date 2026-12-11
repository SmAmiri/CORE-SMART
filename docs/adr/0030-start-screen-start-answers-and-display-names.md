# ADR-0030: Start screen, start answers and display names

- Status: Accepted (2026-12-11, maintainer)
- Date: 2026-12-10
- Basis: ADR-0006, ADR-0028, the maintainer's start-screen brief of 2026-12-10

## Context

ADR-0028 made the project list the first screen and requires a name before a
new project can be created; the name becomes the folder name and, through the
profile, the display name. The maintainer's brief asks for a start screen that
opens on one question ("What do you want to bring to life?") with four ways
in, lets a user start without a settled idea or name, gives every new project
a real folder from the first moment, and keeps the display name independent
of the folder so a later rename harms nothing.

## Decision

1. **Start screen.** The first screen asks the question and offers four paths:
   `defined-idea`, `partial-idea`, `no-idea`, `existing`. Registered projects
   are listed under it. `existing` keeps the ADR-0028 "Add existing project"
   flow unchanged.
2. **Only what the path needs.** A new project asks the name status
   (`definite`, `temporary`, `none`; suggested per path) and a location. The
   documents question (`from-scratch`, `outline`, `files`, `partly-built`) is
   asked only on the two idea paths; `files` and `partly-built` offer the
   existing-folder flow as an alternative. Nothing but the location is
   required.
3. **Real folder first.** `start_project` creates the folder through the
   ADR-0028 `create_new` path (non-recursive create, profile in application
   data, rollback on failure), so a project is never registered without a
   folder. A `definite` name names the folder and an existing folder of that
   name is refused, as before. A `temporary` or missing name gets the first
   free default folder name (`پروژه جدید`, `پروژه جدید ۲`, ...; `New project`
   in English), so renaming later never has to move the folder.
4. **Display name apart from the folder.** The registry entry gains an
   optional `display_name`, which wins over the profile or folder name. A
   temporary name is stored there. `rename_project` changes only that field
   (and, for a project CORE-SMART created, the `name` in its own profile in
   application data); the folder, its path, its identity hash and every
   project file stay as they are.
5. **Start answers.** The registry entry gains an optional `start`
   (`path`, `name_status`, optional `documents`). It lives only in
   `CORE-SMART Data/projects.json`; `update_project_start` completes or
   changes it later from a collapsible card inside the project. Registries
   written before this ADR load unchanged (both fields are optional).
6. **Unchanged.** Opt-in saved paths (unticked by default), forget, reconnect,
   switching, the dashboard and every proposal/review path are untouched.
   Nothing is written into any project folder.

## Maintainer decisions (2026-12-11)

1. **Saved location stays opt-in.** "Remember this folder's location" stays
   unticked by default, also for projects created on the start screen
   (ADR-0028 decision 2 unchanged).
2. **A temporary name is only a display name.** It is stored as
   `display_name`; the folder keeps its own stable name (decision 3 and 4 as
   written) and is never renamed.
3. **"No idea yet" opens no guided session.** After creation the project
   simply opens; entering ideation is the user's own later choice (the
   ideation folders of ADR-0031 are there, nothing is started for them).

## Consequences

A user can start with nothing but a location. The registry carries two more
optional fields. The old `create_project` command stays for compatibility.

## Alternatives considered

Writing the answers into the project folder (rejected: ADR-0006); renaming the
folder on rename (rejected: changes the identity hash and breaks saved paths);
a multi-page wizard (rejected: the brief asks for no long mandatory form).
