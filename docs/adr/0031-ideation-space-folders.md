# ADR-0031: Ideation space folders in every project

- Status: Proposed (2026-12-11, AI draft from the maintainer's brief; awaiting maintainer decision)
- Date: 2026-12-11
- Basis: the maintainer's brief of 2026-12-11 ("ایجاد بخش ایده‌پردازی"), ADR-0006, ADR-0028, ADR-0030

## Context

The maintainer asks for a permanent, simple place in every project to keep
ideas at any stage of the project: one folder tree at the project root, with
the exact Persian names below, created automatically for new projects and
available for existing ones. Only the folders are in scope; no interface,
brainstorming tool, AI feature, workflow or forms.

ADR-0006 says opening a workspace writes nothing into it, and ADR-0028 says a
new project folder is created empty. This ADR is the first time CORE-SMART
creates anything inside a project folder.

## Decision

1. **Tree.** At the project root:

   ```text
   ایده‌پردازی/
   ├── ایده‌های خام/
   ├── الهامات و منابع/
   ├── توسعه و بررسی ایده‌ها/
   ├── ایده‌های منتخب/
   └── گفت‌وگوها/
   ```

   The names are fixed constants in `coresmart_core::ideation` (NFC, with the
   zero-width non-joiner where the brief has it) and are not translated.
2. **New projects.** `create_new` (and therefore `start_project`) creates the
   tree right after creating the new folder. Only empty folders are created.
   If any step of project creation fails, the folders this call created are
   removed again and nothing is registered. Creating over an existing folder
   is still refused, so no tree is ever added to a folder by "create".
3. **Existing projects: explicit request only.** Adding or opening an existing
   project still writes nothing (ADR-0006 unchanged for opening). When the
   tree is incomplete, the project shows one line with "Create ideation
   folders"; pressing it calls `ensure_ideation`.
4. **Never harm what exists.** `ensure` creates each missing folder with a
   non-recursive create and keeps every existing folder and file. A name taken
   by a file or a link is reported and left untouched, and nothing is created
   beneath it; links are never followed. Running it again changes nothing.
5. **No other behaviour.** CORE-SMART does not read, index specially,
   classify, move or delete anything inside the tree.

## Amends

ADR-0006: "opening writes nothing" stays; creating a project now writes the
empty ideation tree, and the user may ask for it in an existing project.
ADR-0028 decision 6: a new project folder is no longer empty; it holds the
empty ideation tree and nothing else.

## Open questions for the maintainer

1. Should the profile or a pack bind these folders (for example for search
   filters or the dashboard) later? Not done here.
2. Projects whose own rules forbid tool-created files (such as a pilot whose
   `AGENTS.md` restricts writes) only get the tree when the user presses the
   button; is that enough, or should the button be hidden per project?

## Alternatives considered

Creating the tree whenever a project is opened (rejected: breaks ADR-0006 and
would write into projects silently); keeping ideas in CORE-SMART's data
directory (rejected: the brief asks for real folders the user fills freely);
a marker or index file in the tree (rejected: not needed, more footprint).
