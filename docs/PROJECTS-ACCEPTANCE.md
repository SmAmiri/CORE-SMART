# Project management acceptance evidence (ADR-0028)

- Date: 2026-12-09
- Status: implemented on a local branch; ADR-0028 is **Proposed** and the gate
  is for the maintainer to accept.
- Environment: Linux aarch64, Xvfb, WebKitWebDriver + tauri-driver, debug
  build of `coresmart-desktop`. The first project was a local clone of a real
  project opened read-only; the second project and the new-project location
  were synthetic temporary folders.

## Real-GUI run

`scripts/e2e-projects.py` drives the built desktop binary and answers the
native GTK folder dialog through xdotool. Result: **30/30 checks passed**.

| Scenario step | Checks | Result |
|---|---|---|
| 1. Open the first project and save its path | dialog opened; dashboard names the active project; board shows its data; listed with "location saved" | pass |
| 2. Back to the list, add another existing project | "Change project" returns to the list; second project added with consent | pass |
| 3. Second dashboard belongs to the second project | its board shows its tasks; a first-project task title and name are absent | pass |
| 4. Create a new project | folder created; folder holds only the empty ideation tree (ADR-0031); profile in CORE-SMART data; its dashboard opens; creating the same name again shows a clear error and changes nothing | pass |
| 5. Close and relaunch | three projects listed; saved-path state kept; all three reopen without a dialog | pass |
| 6. Forget one project's path | only that entry loses its path; it stays listed; no path left in the registry; its files unchanged; opening it asks for the folder again | pass |
| Extra: moved folder | clear error with "Choose folder again"; re-chosen folder opens the same entry; still three projects | pass |
| Zero footprint | first project byte-identical after the run; no registry or profile inside any project | pass |

## Criteria

| # | Criterion | Evidence | Result |
|---|---|---|---|
| 1.1 | Choose and open an existing folder | GUI step 1 | pass |
| 1.2 | Listed after opening | GUI step 2; `adding_an_existing_project_lists_it_and_writes_nothing_into_it` | pass |
| 1.3 | Saved path reopens without choosing again | GUI step 5; `a_remembered_path_reopens_without_choosing_the_folder_again` | pass |
| 1.4 | Unsaved path asks for the folder | GUI step 6; `without_consent_no_path_is_stored_and_the_folder_is_asked_again` | pass |
| 1.5 | Forget clears the path only | GUI step 6; `forgetting_clears_only_the_path_and_keeps_the_entry_and_files` | pass |
| 1.6 | Moved/deleted folder: clear error and re-choose | GUI extra; `a_moved_folder_…`, `a_deleted_folder_…` | pass |
| 1.7 | Path kept in CORE-SMART data only | registry is `CORE-SMART Data/projects.json`; zero-footprint checks | pass |
| 1.8 | List and path choices survive a restart | GUI step 5; `the_registry_survives_a_restart` | pass |
| 2.1 | Name and location of a new project | GUI step 4 | pass |
| 2.2 | Folder created at the location | GUI step 4 | pass |
| 2.3 | Existing or impossible folder: clear error, no overwrite | GUI step 4; `creating_over_an_existing_folder_…`, `creating_with_a_bad_name_or_parent_…` | pass |
| 2.4 | Profile saved in CORE-SMART data | GUI step 4; `creating_a_project_makes_one_empty_folder_…` | pass |
| 2.5 | Nothing written inside the new folder | GUI step 4 | pass |
| 2.6 | Listed and its dashboard opens | GUI step 4 | pass |
| 2.7 | Failure registers nothing and reports | `a_failed_registry_write_registers_nothing_and_removes_the_new_folder` | pass (unit level; a write failure was not forced in the GUI) |
| 3.1 | "Change project" back to the list | GUI step 2 | pass |
| 3.2 | Other project's dashboard shows its data | GUI step 3 | pass |
| 3.3 | Active project name visible | GUI steps 1, 3, 4 | pass |
| 3.4 | No previous search/board/selection state | dashboard remounted per project (key), GUI step 3 | pass |
| 3.5 | Late responses cannot change the new project | session-gate tests in `projects.test.ts` | pass (unit level; a delayed backend response was not simulated in the GUI) |
| 3.6 | Opening another project changes nothing of the previous | zero-footprint checks; `switching_between_projects_…` | pass |
| 4.1 | Add/open/switch leave files unchanged | zero-footprint checks | pass |
| 4.2 | Path stored only with explicit consent | checkbox unticked by default (`projectsScreen.test.tsx`); registry checks | pass |
| 4.3 | Forget per project | `forgetting_one_project_leaves_the_others_saved`; GUI step 6 | pass |
| 4.4 | Nothing moved between projects without consent | re-choosing a folder that belongs to another project is refused (`reconnecting_to_another_registered_folder_is_refused`) | pass |
| 5.1 | Automated tests for the listed flows | 16 Rust registry tests, 13 frontend tests | pass |
| 5.2 | Rust, frontend, build, fmt, clippy, i18n green | see below | pass |
| 5.3 | Main paths tested in the real GUI | `scripts/e2e-projects.py` | pass |
| 5.4 | Delivery report | this file | pass |

## Standard checks

- `cargo test --workspace`: all green (356 tests).
- `cargo fmt --all -- --check`: clean. `cargo clippy --all-targets -- -D warnings`: clean.
- `npm test`: 103 tests green. `npm run typecheck` and `npm run build`: clean.
- `node scripts/i18n-check.mjs`, `check-links.mjs`, `check-shell.mjs`: ok.
- The M8/M9/M10 acceptance shell scripts were not re-run in this session.

## Remaining issues

- ADR-0028 must be accepted by the maintainer; it relaxes ADR-0016 decision 3
  only for paths the user chose to save.
- The project list is functional but unstyled (plain list and buttons).
- `FirstUse` and the recent-workspaces list are no longer shown; the
  component and its tests remain for now.
- There is no "remove project from list" action; only "forget location".
- The GUI run needs a D-Bus session and an X display; it is not wired into CI.

## Start screen (ADR-0030, 2026-12-10)

`scripts/e2e-projects.py` now starts on the start screen and covers the four
paths. Result on a debug build under Xvfb: **43/43 checks passed** (first
project: a read-only `/tmp` copy of a real project; all others synthetic).

| Step | Checks | Result |
|---|---|---|
| First screen | asks "می‌خواهی چه چیزی را به وجود بیاوری؟"; four ways in; no input fields | pass |
| Existing project | "continue a project" path opens the ADR-0028 add-existing flow unchanged | pass |
| Definite name | folder named after the project; same name again refused, nothing changed | pass |
| No idea, no name | documents not asked; real folder `پروژه جدید` holding only the empty ideation tree; project opens; start card offered | pass |
| Working name | shown as the project name; folder gets the next free default (`پروژه جدید ۲`); answers kept in `projects.json` | pass |
| Restart | five projects listed; each reopens from its saved path, including the unnamed and working-name ones | pass |
| Rename | folder name unchanged; renamed project reopens from its saved path | pass |
| Existing flows | forget, unsaved path, moved folder, zero footprint all as before | pass |

## Ideation space (ADR-0031, accepted 2026-12-11)

| Check | How |
| --- | --- |
| A new project folder holds exactly the empty `ایده‌پردازی/` tree (5 sub-folders, exact names) | `e2e-projects.py`: "new folder holds only the ideation tree", "unnamed project gets a real default folder" |
| Opening an existing project writes nothing; it offers "ساخت پوشه‌های ایده‌پردازی" | "existing project is offered the ideation folders, nothing created"; first project byte-identical |
| Pressing it creates only missing folders and keeps every existing file | "ideation folders created in the existing project with exact names", "existing project's previous files unchanged" |
| Running it again or creating over an existing folder harms nothing | Rust: `ideation::tests`, `projects::tests` |
