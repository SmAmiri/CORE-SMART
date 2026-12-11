# ADR-0006: Zero-footprint workspaces

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-01

## Context
Some projects (e.g. GG-SMART) forbid tools from creating files inside them.
The application must not depend on any particular project or vault name.

## Decision
Opening a workspace writes nothing into it. The project manifest, settings,
index and audit log are stored in CORE-SMART's per-user data directory, keyed
by workspace path. Exporting the manifest into the project (`coresmart.toml`)
is an explicit opt-in. No project name or path is hard-coded anywhere in the
application; tests use synthetic, neutral fixtures.

## Amendments

- ADR-0031 (Accepted 2026-12-11): opening still writes nothing. Creating a
  new project writes the new folder with an empty `ایده‌پردازی/` tree, and in
  an existing project the user may explicitly ask for the missing empty
  folders of that tree. Nothing existing is ever changed.

## Consequences
Safe to open any folder. Moving a workspace folder requires re-linking it
(the app detects and offers this).
