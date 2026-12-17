# ADR-0034: Project home graph, and the home as the landing view

- Status: Proposed (2026-12-13)
- Date: 2026-12-13
- Basis: ADR-0005, ADR-0006, ADR-0026, ADR-0028, ADR-0029, ADR-0030,
  ADR-0031, ADR-0032 (Proposed), ADR-0033 (Proposed); the maintainer's brief
  of 2026-12-13 ("دستور کار CORE-SMART: فقط صفحه‌ی اصلی، طبق ماکت") and its
  mockup `docs/design/main-page-mockup.html`. Where the mockup and the brief
  differ, the brief wins.
- Maintainer decision: pending. Nothing here becomes Accepted by being
  written.

## Context

ADR-0032 shaped the home as two plain sections, and ADR-0033 sketched a
tendril graph with plans and shared section pills, all of it still open. The
maintainer now confirms one concrete scope: the home page as the mockup
draws it, implemented as it stands, with sections deliberately left out.
The same brief rules that this home replaces the dashboard as the first view
of every opened project, with or without `coresmart.toml`.

The mockup (`docs/design/main-page-mockup.html`) is a 1200×680 canvas: a
white core circle at (600, 340) with a green wavy bottom, the overview above
and the ideation half below, and five 72 px bud circles on wavy tendrils at
(980,150), (980,530), (220,340), (250,590), (250,90). Clicking a bud grows
that same circle into the core; the project name in the path returns. The
mockup's sample plans and section pills are illustration only and must not
become data in the app.

## Decision (proposed clauses)

1. **The home is the landing view.** Every opened project starts on the home
   graph, with or without a manifest. This amends ADR-0029 clause 9 (the
   dashboard is one click away under Tools) and replaces the two plain
   sections of ADR-0032 clause 1 with the graph below; ADR-0032's tools
   placement stands.
2. **One page shape.** The project page fills the window: full width,
   right-to-left in Persian, `#f6f8f5` background, `#1f2a24` text, the
   existing `--font-fa` stack. No font is downloaded. The top bar holds only
   the path (project name, then the plan being viewed, separated by "‹") on
   the right and the "تغییر پروژه" and "ابزارها" buttons on the left. The big
   header, the active-project line and the two bordered cards are gone from
   this page.
3. **The graph.** A 1200×680 canvas, centred and scaled down proportionally
   to the window width (never up), so a 1200×800 window shows it full size
   and narrower windows never scroll sideways. The core is a circle at
   (600, 340), radius 270, white fill, `#2f6b4f` stroke 4, with the green
   wavy half at the bottom. Above the centre: the "نمای کلی" caption, the
   large title, the summary and an "ویرایش" button that turns into title and
   summary inputs with "ذخیره" and "انصراف". Below the centre: "ایده‌پردازی"
   and "ورود به کارگاه ایده", disabled with a "به‌زودی" badge until the
   workshop exists.
4. **Plans are buds.** Each plan is a 72 px circle with the core's structure,
   its name below it, joined to the core by a wavy 3 px `#7fa68d` tendril that
   starts at the core edge. Slots follow the mockup's order. The dashed "+"
   sits in the first free slot and creates one new plan (`outline_add_plan`)
   with an empty title and summary, then opens it in edit mode. More than
   five plans are not refused: the sixth and later rings push outward from
   the core along the same directions, so no two buds overlap.
5. **One circle grows.** Clicking a bud opens no new page: the core is
   remounted at that bud's centre with a 0.5 s grow (scale and opacity), so
   it appears to come from the bud. Inside a plan only that plan's own
   circle and tendril are drawn. The project name in the path goes back. All
   of this is transform/opacity only on real buttons, so keyboard focus and
   the controls inside stay usable, and `prefers-reduced-motion` turns the
   grow and the hover scaling off.
6. **Data.** The outline of ADR-0033 clause 2 stays the single store
   (`CORE-SMART Data/outlines/<workspace-hash>.json`, version 1, atomic
   writes): the project summary and each plan's title and summary. The core
   title is not stored again: it is the registry display name (ADR-0030),
   edited through the existing rename path (`rename_project`), so the start
   list and the home can never disagree. Opening the home reads the outline
   only; a missing file is an empty outline and nothing is created. Writes
   happen only on "ذخیره" or "+". The outline carries over when a moved
   folder is reconnected (`copy_for_move`), and removing a project from the
   list deletes neither the outline nor the profile.
7. **Sections are not in this page.** `OutlineStore` keeps its full section
   API (add, rename, connect, disconnect, delete) for the later section page,
   and ADR-0033's section model stands; but no section pill, button or
   connection is drawn here, and no section page is created. The fake
   `_unused_*` functions are removed (none exist in the code).
8. **Every existing capability stays, under Tools.** Review, dashboard,
   cockpit, task board, folder board, setup, search, thinking room, the
   manifest wizard, ideation folder creation, the start answers and the
   language switch are reachable from the "ابزارها" panel, with the same
   handlers and internal screens as before, and each of those screens keeps
   its way back to the home. The project list screen (ADR-0030) is
   unchanged.
9. **Text from the catalogues.** Every home string comes from
   `locales/fa/main.ftl` and `locales/en/main.ftl`.

## Consequences

- The home works for every opened folder and shows no fabricated data: an
  empty outline is the core and the "+".
- The outline does not travel with the project (application data only), the
  same price the saved profiles already pay (ADR-0026); a moved folder needs
  the carry-over of clause 6.
- Two plan/section vocabularies still coexist (dashboard rows in project
  files, outline navigation); the `Outline` prefix keeps them apart in code
  and nothing maps one onto the other.
- A corrupt outline file degrades only the home, never the registry.
- Tests: `projectHome.test.tsx` pins the top bar, the disabled ideation
  entry, the bud per plan, the single-circle plan view, the scale, the
  non-overlapping slots and the tendrils starting at the core edge; the
  kernel's `outline` tests pin storage, read-only opening and folder safety.

## Alternatives considered

- **Keep the two plain sections (ADR-0032 as written).** Rejected by the
  brief: the graph is the approved design, and ADR-0032's own clauses 6 and
  7 were already amended by ADR-0033.
- **Draw section pills now, as the mockup hints.** Rejected: sections have
  their own page later; this card is the home only.
- **Store the core title in the outline too.** Rejected: a second name for
  the same project would drift from the registry and the start list.
- **Refuse more than five plans.** Rejected: the brief forbids overlap, not
  growth; pushing further rings outward keeps the mockup's five places exact
  and stays readable.
- **A separate plan page.** Rejected: the brief wants the same circle to grow
  in place, with no page change.
