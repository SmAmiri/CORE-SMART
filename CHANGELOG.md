# Changelog

All notable changes to CORE-SMART are recorded here.

## Ideation resources (ADR-0033, proposed) - 2026-12-11

### Added

- A "Resources" tab in the ideation space lists every file in
  `الهامات و منابع`, with kind, size and uses, searchable by name or note;
  files the board refers to but that are missing are marked.
- Images, PDF, text, Markdown, Word (.docx), HTML and other files can be
  added (copied under a free name; the source and existing files are never
  changed; program files are refused).
- A viewer inside the space: images with fit, 100 % and zoom; PDF with pages
  and zoom; text, Markdown and Word as readable text; HTML sandboxed with no
  scripts and no network. Any resource can be opened with the system's own
  application or shown in its folder.
- Resources can be attached to one or more cards (shown as chips that open
  them), placed on the board as their own cards, annotated, replaced or
  re-linked when missing. Removing a resource from a card never deletes the
  file; deleting a file is a separate, confirmed action that first removes
  its references.

## Ideation canvas (ADR-0032, proposed) - 2026-12-11

### Added

- "Ideation" in every project opens a free board of idea cards next to an
  always-visible panel of optional suggestions (main idea, vision, scope, new
  idea, question, group, connect, image, AI help - the last shown but not
  active yet). New projects open on it.
- Cards can be written, labelled or left free, dragged, branched, connected,
  grouped in frames and removed (with undo); the board grows with its
  content and can be zoomed.
- The board is one JSON Canvas file, `ایده‌پردازی/بوم ایده‌ها.canvas`,
  written only after an edit by the user; an outside change is never
  overwritten. Chosen images are copied into `الهامات و منابع`.

## Ideation space (ADR-0031, accepted) - 2026-12-11

### Added

- Every new project starts with an empty `ایده‌پردازی/` tree: `ایده‌های خام`,
  `الهامات و منابع`, `توسعه و بررسی ایده‌ها`, `ایده‌های منتخب`, `گفت‌وگوها`.
- An existing project without the tree shows "Create ideation folders"; only
  missing folders are created, nothing existing is changed, and running it
  again is harmless. Opening a project still writes nothing.

## Start screen (ADR-0030, accepted) - 2026-12-10

### Added

- The desktop opens on "What do you want to bring to life?" with four ways
  in: a clear idea, an incomplete idea, no idea yet, or an existing project.
  A small sapling mark is the only decoration.
- New projects ask only what the chosen path needs: the name status
  (definite, working name, none) and, for the two idea paths, what material
  already exists. Only a location is required.
- Every new project gets a real folder at once. A definite name names the
  folder; a working name or no name uses the first free default folder name
  ("پروژه جدید", "پروژه جدید ۲", ...).
- A display name kept apart from the folder: "Rename" in the list and in the
  project changes only CORE-SMART's own data; the folder and its path stay.
- Start answers are kept in `projects.json` and can be completed later from
  a card inside the project.

## Project management (ADR-0028, accepted) - 2026-12-09

### Added

- A project list is the desktop's first screen. Existing folders are added
  with "Add existing project"; their location is saved only when the user
  ticks "Remember this folder's location" (unticked by default) and kept in
  `CORE-SMART Data/projects.json`, never in the project.
- Saved projects reopen from the list without the folder dialog; projects
  without a saved location ask for the folder again. "Forget location" clears
  one project's path and keeps the project in the list.
- A moved or deleted folder shows a clear error with "Choose folder again",
  which re-points the same project (refused if the folder already belongs to
  another project).
- "New project" creates one empty folder at a chosen location and saves a
  minimal profile in application data; nothing is written inside the folder.
  An existing target or a failed step registers nothing and leaves no folder.
- "Change project" returns to the list; the dashboard is rebuilt for each
  project, the active project's name is always shown, and late responses of
  a previous project are dropped.
- Rust tests for the registry, the frontend IPC/state tests, and
  `scripts/e2e-projects.py`, a real-GUI run through tauri-driver.
## Unreleased — project dashboard (ADR-0029, Proposed)

### Added

- Project dashboard: plan in force, other valid plans, sections of the plan
  with the current one marked, tasks and current task of the current section,
  current point, related files and a freshness summary. Opening a folder with a
  manifest or saved profile lands on it; the hub stays one click away.
- Optional binding ids `plans`, `sections`, `current-section` and
  `current-task` (kernel `dashboard` module, desktop `dashboard_view`).
- Shared kernel field reader (`field::read`) that accepts list markers and
  `**Label:** value` emphasis.

### Fixed

- The cockpit, thinking companion and decision preview now read a saved
  profile when the folder has no `coresmart.toml`, like the hub and board.
- The decision preview reads emphasised field labels.
- `sections` and `plans` no longer make the task board ambiguous.

## Persian UX and localisation - 2026-12-07

### Changed

- The Persian catalogue was audited against the English source and the actual
  screen: wording now names the action or state (`جدول پیشنهادی` for a candidate
  table, `پیشنهاد تغییر` for a proposal, `تاریخچهٔ تغییرات` for the audit
  history, `تنظیم پروژه` for the manifest wizard, `نمای راهبردی` for the
  cockpit, `نیازمند به‌روزرسانی` for stale, `تنظیمات بورد` for a board profile,
  `فراداده` for front matter). `board-state-ambiguous-status-mapping` no longer
  says `ستون وضعیت مهم است`.
- Persian typography: Persian comma, question mark and guillemets, and correct
  zero-width non-joiners in plurals and verb prefixes. No direction marks are
  inserted into translation strings.
- The document root now carries `lang` and `dir` for the chosen language
  (`fa`/`rtl`, `en`/`ltr`), not only the app container.
- A Persian-capable font stack (`Vazirmatn`, `Noto Sans Arabic`,
  `Noto Naskh Arabic`, then safe fallbacks) applies through `:lang(fa)`; code,
  paths, hashes and diffs keep a monospace stack. Nothing is downloaded at
  runtime.
- CSS uses logical properties only; board columns, selects, labels, diffs,
  focus outlines and empty states mirror correctly, and selection no longer
  shifts card text.

### Added

- `PathValue`, `CodeValue`, `AutoValue` and `BidiText` isolate every
  mixed-direction value (`bdi` with `dir="ltr"`/`dir="auto"`, `unicode-bidi:
  isolate`). `BidiText` splits a Fluent message into literal text and
  placeables, so Persian punctuation stays in place next to a Latin file name;
  Fluent's own `FSI`/`PDI` insertion is disabled to isolate exactly once.
- `DiffView`: LTR technical block with each line isolated by direction.
- `docs/PERSIAN-UX.md`: approved en/fa glossary (workspace, board, task, status,
  proposal, approve, reject, review, reason, diff, profile, binding, manifest,
  front matter, stale, ambiguous, audit history, source of truth, method pack),
  typography and bidi rules, and the manual visual checklist.
- Persian UX tests: document root language/direction, punctuation outside an
  isolated path, approval confirmation isolation, structured identifier/number
  rendering, absent mistranslations, absent broken forms, and exact en/fa key
  parity. `scripts/i18n-check.mjs` now also guards Persian typography and
  rejected wording; `scripts/check-shell.mjs` guards the document root, the
  Persian font stack, bidi isolation and the absence of physical CSS
  properties.
- `scripts/persian-screenshots.sh` and synthetic before/after screen fixtures
  used for the visual check in `docs/PERSIAN-UX.md`.

### Notes

- No milestone gate (M9 or M10) is filled and no product behaviour is added.
  This card corrects language, typography, bidi handling and Persian usability.
- The review screen's read-only Git indicator strings are included so the
  Persian catalogue stays complete; the feature itself belongs to its own card.

## M8.5 - 2026-12-05

### Changed

- ADR-0024 accepted by explicit maintainer decision: the search scope is the
  whole project folder with exclusions; ADR-0022 decision 2 is superseded.
- The first search engine was removed: its module, tests, CLI subcommands,
  acceptance script and search-index.sqlite3 file name. One engine remains:
  search and search-build with fulltext-index.sqlite3.
- A zero-result CLI line now reports state and indexed file count; the
  desktop no-results message reports both in en and fa with rebuild guidance.

### Notes

- An old search-index.sqlite3 in a user data directory is unused; deleting it
  by hand is safe and requires no code change.


## Decision closure - 2026-12-05

### Changed

- ADR-0023 accepted by the maintainer on 2026-12-05: SQLite FTS5 with bm25()
  remains the local engine and ADR-0022 decision 2 is superseded by safe
  workspace-wide discovery. No product code, test, dependency or gate field
  changed in this card.

## M8 (implementation complete, gate pending) - 2026-12-05

### Added

- M8.1 search contract: SearchDocument, SearchQuery, SearchHit, SearchLocation
  and SearchIndex, with section-scoped Markdown extraction and one-based lines.
- M8.2 local BM25 index: FTS5 field weights, incremental updates, deletion of
  removed files, corruption rebuild, status counters and a cancellation flag.
- M8.3 query language: quoted phrases, path:, section:, task:any|open|done,
  negation, default AND, explicit OR, bounded fuzzy fallback and clear errors.
- CLI commands: coresmart search <query> [path] [--json] and coresmart
  search-build [path], with relative-only output and explicit exit codes.
- M8.4 read-only desktop search view with loading, empty, no-result, result
  and error states, keyboard navigation, visible focus and RTL-safe paths.
- docs/SEARCH.md and scripts/acceptance-m8.sh for offline end-to-end evidence.
- ADR-0023 (Proposed) records the engine, scope and query-language decisions.

### Notes

- No push, tag, release or gate edit. The M8 gate belongs to the maintainer.

## M8 (in progress) - 2026-12-05

### Added

- ADR-0022: binding-driven search scope, SQLite FTS5 and explicit rebuild,
  accepted by the maintainer with all nine decisions on 2026-12-04.
- M8.2 disposable search index: one hashed FTS5 database per workspace in the
  application data directory, one row per text line with relative path and line
  number, and fingerprints that expose missing-index and index-stale.
- CLI commands search and search-build with compact read-only reports, plus a
  synthetic-workspace acceptance script.
- Card document M8-CARD-2. The desktop search UI belongs to M8.3.

### Fixed

- Files outside the safe discovery scope are never indexed, and user query operators are
  escaped into literal FTS5 terms.

### Notes

- No push, tag, release or gate-field edit was made. The M8 gate belongs to the
  maintainer and is decided after M8.4.

## v0.2.2 - 2026-12-04

### Added

- Read-only workspace onboarding: bounded Markdown table discovery, five stable
  diagnostic codes, human-chosen temporary board mapping and a read-only CLI
  summary (commit dcf639c).
- Folder-backed board under accepted ADR-0021: pack-declared ordered columns,
  including empty columns; status from the first path segment; unmapped-folder
  diagnostics; desktop command and CLI report (commit e69e8f6).
- Additive view columns in coresmart/pack@1 and an optional view key on folder
  bindings. The built-in smart-control pack declares a board view.
- ADR-0021 plus card documents V02-CARD-ONBOARDING and V02-CARD-2, and two
  read-only acceptance scripts.

### Changed

- One shared Markdown table parser and one board projection serve declared
  bindings, temporary onboarding mappings and folder-backed boards.
- Board columns may carry a Fluent name key; fa/RTL remains the default and en
  keeps exact parity.

### Fixed

- No status vocabulary is hard-coded in the kernel. Files outside declared
  folders are reported with relative paths instead of being guessed.

### Verification

- 32 Rust test binaries with 207 tests, 12 UI test files with 40 tests, all
  five standard checks plus i18n, links and shell checks green.
- Synthetic workspace hashes were unchanged before and after read-only CLI
  scans for both onboarding and folder-board cards.

### Notes

- This tag covers source and documentation only. Linux AppImage and deb
  artifacts remain those published with v0.1.0.
- No GitHub release was published as part of this preparation.

## M7 (complete) - 2026-12-04

- M7.2 guided sessions: four read-only steps from observation to verification.
- M7.3 decision memory: bound decisions with relative paths and line numbers.
- M7.4 in-interface companion: read-only, proposal-only answers, with an
  offline cockpit summary when no provider is configured.
- M7.5 acceptance script and read-only CLI thinking report.
- The maintainer stopped the V0.2 numbering; M8 local search and indexing is
  the next milestone.

## v0.1.0 - 2026-12-03

- First public release: Rust kernel, Tauri desktop shell, method packs, AI hub
  with MCP, AppImage and deb packages, and a clean noreply commit history.
