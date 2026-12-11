# ADR-0032: Ideation canvas, a free board of idea cards with visible suggestions

- Status: Proposed
- Date: 2026-12-11
- Basis: the maintainer's brief of 2026-12-11 ("دستور طراحی اولیهٔ فضای ایده‌پردازی در CORE-SMART"), ADR-0006, ADR-0008, ADR-0016, ADR-0031

## Context

ADR-0031 gave every project an `ایده‌پردازی/` folder tree and nothing else.
The maintainer now asks for the first version of the ideation space itself:
a visual, free board where the user creates, edits, moves, groups and
connects idea cards, next to suggestions that are always visible and never
required. It must work for a project that starts with a clear idea and for
one that has none, it must let ideas grow non-linearly, and existing project
files must stay untouched. Broad AI features and ideation spaces for
products or separate plans are out of scope.

A board the user edits must be stored somewhere. Today the desktop shell is
read-only (ADR-0016 decision 4): every write goes through a reviewed
proposal (ADR-0008). Editing one's own idea board through a proposal for each
moved card would defeat the purpose, so this ADR proposes a narrow,
user-only write path.

## Decision (proposed)

1. **One board per project, in an open format.** The board is one file,
   `ایده‌پردازی/بوم ایده‌ها.canvas`, in JSON Canvas 1.0
   (https://jsoncanvas.org, MIT). Other canvas tools can open it. Cards are
   `text` nodes, images are `file` nodes, categories are `group` nodes, and
   relations are `edges`. Fields CORE-SMART does not know are kept as they
   are on every save.
2. **No required structure.** A card may carry an optional label
   (`coresmartRole`: main idea, vision and goal, scope, idea, question) and
   the matching preset colour. No label, card or field exists by default and
   none is required; a label can be removed again.
3. **Suggestions, not steps.** A side panel always lists: main idea, vision
   and goal, scope, new idea, question or doubt, group ideas, connect ideas,
   image or inspiration, and AI help. Each acts only when pressed, in any
   order, and shows a short state (for example "written; tap to complete").
   AI help is shown but inactive in this version (see open questions).
4. **Growing board.** Cards are placed freely and dragged; the drawing area
   is the cards' extent plus a margin, so it grows with the content. A card
   can sprout a connected branch card; any two cards can be connected; a
   group frame carries the cards inside it when moved; zoom 33 to 150 %.
5. **Narrow user write path (amends ADR-0016 decision 4).** Only an edit made
   by the user in the ideation space writes, and only:
   - the board file above, through a temporary file and one rename; and
   - an image the user picked, copied (never moved) into
     `ایده‌پردازی/الهامات و منابع/` under a free name; an existing file is
     never replaced. Only png, jpg, gif and webp up to 10 MB.
   Opening or viewing the board writes nothing; the board file is created by
   the first edit. Without the `ایده‌پردازی/` folder nothing is written and
   the space offers the ADR-0031 button instead. AI never writes here.
6. **Never overwrite outside edits.** Each save presents the hash of the
   board it read; when the file changed on disk meanwhile, the save is
   refused, the user is told, and can load the version on disk. An invalid
   board file, or a name taken by a folder or a link, is left untouched and
   the board stays read-only. Links are never followed.
7. **Entry.** An "Ideation" button is always in the project bar. A project
   CORE-SMART created (start screen or "new project"), and any folder
   without a manifest, opens on the ideation space; an added existing project
   that is set up still opens on its dashboard (ADR-0029 unchanged).

## Amends (if accepted)

- ADR-0016 decision 4: the shell gains one direct write path, limited to
  decision 5 above. Every other write still goes through ADR-0008.
- ADR-0031 decision 5: CORE-SMART now reads and writes the board file and
  copies chosen images into `الهامات و منابع`. It still does not read,
  classify, move or delete anything else inside the tree.

## Open questions for the maintainer

1. Accept the direct, user-only write path of decision 5 (instead of a
   proposal per edit)?
2. File name and place: `ایده‌پردازی/بوم ایده‌ها.canvas`, one board per
   project, JSON Canvas format?
3. Images: copy into `الهامات و منابع` (as built) or only reference files
   already in the project?
4. AI help: what should it do in the first active version (for example,
   propose new cards or questions that the user accepts one by one), and
   should it use the existing local companion (ADR-0008 path)?
5. Should added existing projects also open on the ideation space instead
   of the dashboard?
6. Are the five optional labels and their colours the right starting set?
7. Should the board's text be searchable (it is not indexed specially now)?

## Alternatives considered

One Markdown file per card in `ایده‌های خام` plus a layout file (rejected
for now: many files per small change and two sources of truth); keeping the
board in CORE-SMART's data directory (rejected: the ideas belong to the
project folder, ADR-0031); a third-party canvas library (rejected: new
dependencies; plain React and SVG are enough for this version); a proposal
per edit (rejected: makes free sketching impossible).
