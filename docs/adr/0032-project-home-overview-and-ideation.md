# ADR-0032: Project home shows only the overview and the ideation space

- Status: Proposed (2026-12-13)
- Date: 2026-12-13
- Basis: ADR-0028, ADR-0029, ADR-0030, ADR-0031; maintainer brief of
  2026-12-13 ("simplify the project home page")

## Context

Opening a project used to land on a crowded screen: the start answers, the
ideation offer, a row of operational buttons and the hub or dashboard all
competed for the first glance. The maintainer asks for a quiet home: when a
project opens, the user faces only two things — the project overview and the
ideation space. Existing capabilities must not be deleted; only their place
and way of access change. The first screen (project selection, ADR-0030) is
already approved and does not change, and the internal pages are not
redesigned here.

## Decision (proposed clauses)

1. **Landing.** A project opens on its home. The home has exactly two main
   sections:
   - **Project overview** — the main place for the picture of the whole
     project. It is deliberately empty for now: a kept, sized place for the
     project idea, descriptions and related images, to be filled gradually
     by a later design. No cards, forms or buttons are invented for it here.
   - **Ideation** — the direct entry to the ideation space (ADR-0031): its
     status and summary (the ready folder names, or the offer to create the
     missing folders) inside the section itself.
2. **Secondary place for everything else.** The change-project action sits
   in a small header row outside the two sections. Below the home, a
   collapsed "Tools and project details" area holds every existing view
   (project hub, review, dashboard, cockpit, task board, folder board,
   guided session, new manifest, search, onboard) and the project start
   answers (`ProjectStartCard`). Nothing is removed; each capability keeps
   its handlers, conditions and internal screens unchanged.
3. **Back returns home.** The back buttons of the board, folder board,
   onboard, guided session and cockpit screens, and the search back action,
   return to the home instead of the hub, and the tools area itself carries
   a "Project home" entry so every screen can return. The hub remains
   reachable from the tools area and keeps the bindings, diagnostics,
   decision form, review queue and manifest wizard; the wizard shows on
   the hub screen only, never on the home.
4. **No dashboard on landing.** Opening a project no longer auto-loads the
   ADR-0029 dashboard; it stays one click away in the tools area. This
   amends ADR-0029 clause 9 (landing screen), which is still Proposed.
5. **First screen untouched.** Project selection (ADR-0030) is unchanged.
6. **Read-only landing.** Landing on the home reads the ideation status
   only, as before; it writes nothing into the project (ADR-0006,
   ADR-0031 unchanged). Internal pages keep their existing behaviour,
   including proposal → review → apply for every write.

## Consequences

- The first glance inside a project is the overview and ideation only;
  whitespace and hierarchy serve those two sections.
- Operational clutter moves one click away instead of disappearing, so
  habits and deep links through existing buttons keep working.
- The overview is an honest empty place until a later card designs its
  content; no placeholder data is fabricated.
- Tests: `projectHome.test.tsx` pins the two-section home (heading-only
  overview, ideation entry inside its own section, no change-project or
  tool content inside the home component); panel and screen tests for the
  moved views are unchanged.

## Alternatives considered

- Deleting the other views from the shell (rejected: the brief keeps every
  capability and only relocates it).
- Keeping the dashboard as the landing screen (rejected: it contradicts
  the two-section home and ADR-0029 clause 9 is amended instead).
- Filling the overview now with bindings or dashboard fields (rejected:
  out of scope; the overview content is a later design, and inventing it
  here would crowd the home again).
- Moving the start answers to the first screen (rejected: the first
  screen is approved and unchanged; the answers belong to the open
  project, in the collapsed tools area).
