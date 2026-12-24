# ADR-0038: Project Parts and Items, and persistent design ideation storage

- Status: Proposed
- Date: 2026-12-23
- Basis: ADR-0005, ADR-0006, ADR-0033 (Proposed), ADR-0036 (Proposed),
  `docs/contract/CONTRACT.proposed.md` (`0.2.0-proposed`, §4.3 and §5);
  decisions D2, D3, D4, D6

## Context

The design ideation page (`apps/desktop/src/designIdeation`) currently runs
only against an in-memory port with a development design id (`dsn_dev`). The
contract (`0.2.0-proposed`) defines permanent `Design`, `Part` and `Item`
entities, and the existing project home stores plans and sections in a
legacy outline (`outlines/<workspace-hash>.json`, ADR-0033).

Step 1 makes that model persistent and real:

- `Design` is the durable product of ideation inside a project.
- `Part` belongs to the project, not to a single design, and may be shared
  between several designs through `usedByDesignIds`.
- `Item` is a task, decision or question on a part, with optional `kind`
  and `done` fields that a simpler page must preserve untouched.
- Existing `OutlinePlan`/`OutlineSection` data must migrate without loss,
  with a backup and an explicit mapping, while the project folder stays
  untouched.

The project home remains on the legacy outline until a later step, so a
temporary divergence between home and design ideation is accepted.

## Decision (proposed clauses)

1. **Storage location and shape.** One JSON file per project lives in
   application data at
   `CORE-SMART Data/design-ideation/<workspace-hash>.json`, with root
   `{ "schemaVersion": 1, "designs": [], "parts": [] }`. The project path is
   never written into the file. Writes are atomic (temporary file in the
   same folder, then rename). A missing file reads as an empty document and
   writes nothing; a corrupt or conflicting file is reported and left
   untouched, and mutations fail without a partial write.
2. **`Design` model.** A design stores `id` (`dsn_` + ULID), `projectId`,
   `name` (non-empty, unique per project case-insensitively), `product`,
   `need`, `form`, `description`, optional `status` (`ideation`, `active`,
   `archived`; preserved when present and reported), optional/nullable
   `originIdeaId` (`null` means unknown, never guessed), `capabilities`,
   `variants`, `cells`, `notes` (keys `"0"`..`"5"`), `view` `0..=5`,
   `showAll`, `createdAt` and `updatedAt` (ISO-8601 UTC).
   `Design.partIds` is derived on read from `Part.usedByDesignIds` and is
   never persisted.
3. **`Part` model.** A part stores `id` (`prt_` + ULID), `projectId`, `name`
   (non-empty), `role`, `usedByDesignIds` (the sole membership source),
   `items`, `status` (`empty`, `working`, `done`), `subPartIds` (stored,
   reserved until the subpart mockup and D5 decision) and timestamps.
   Shared parts have `usedByDesignIds.len() > 1`. Their name and role are
   read-only in the design-ideation adapter (`part-shared-readonly`) and
   are edited only on the part's own page; deleting a shared part is
   refused (`part-shared-detach-only`) and callers detach instead.
4. **`Item` model.** An item stores `id` (`itm_` + ULID), `name`
   (non-empty), `description`, optional `kind` (`task`, `decision`,
   `question`) and optional `done`. Absent `kind` means no kind; absent
   `done` means open. Patches update only supplied fields, so hidden
   `kind`/`done` values survive saves from pages that do not display them.
   Adding the first item to an `empty` part moves it to `working`.
5. **Membership and deletion rules.** Adding a design-to-part link and a
   part's `usedByDesignIds` change together in one save. Deleting a design
   removes only its id from every part's `usedByDesignIds`; parts are never
   auto-deleted, remain with `usedByDesignIds: []` when unused, and stay
   visible to the project. Deleting a part removes its matrix cells from all
   designs. Deleting a variant removes its cells. `view` is clamped to
   `0..=5`, and cells are sanitized to variants and attached parts that
   still exist.
6. **IDs and validation.** New `dsn_`, `prt_` and `itm_` ids are generated
   in Rust as prefixed ULIDs; `cap_` and `var_` ids are generated
   synchronously in TypeScript in the same format. The Rust kernel validates
   the whole document before saving (ids, prefixes, references, uniqueness,
   names, item kinds, membership consistency) and returns kebab-case error
   codes that the UI maps to localized text.
7. **Migration from `OutlinePlan`/`OutlineSection`.** An explicit migration
   command maps each legacy plan to a `Design` (`title` → `name`,
   `summary` → `description`, other fields empty, `originIdeaId: null`
   reported as unknown) and each legacy section to a `Part` (`name`, `role`
   empty, `usedByDesignIds` mapped from `plan_ids` to the new design ids in
   order, items empty, status `empty`). Duplicate or conflicting names fail
   without writing anything. Before writing the new store, the source
   outline file is copied byte-for-byte and a mapping file
   (`plans` and `sections` old-id → new-id) is written under
   `CORE-SMART Data/backups/design-ideation/<hash>/<migration-ulid>/`.
   The legacy `outlines/<hash>.json` stays untouched. Re-running migration
   is idempotent: if the design-ideation file already exists it is a no-op.
8. **When migration and initial design creation run.** Migration is invoked
   when the design-ideation page loads for a project, never when the home
   opens; the home keeps using the legacy outline until a later step. If no
   design exists after migration, the screen creates one through the real
   adapter with an explicit non-empty name and uses the real Rust-issued
   design id. The screen no longer defaults to `dsn_dev` or the in-memory
   development port.
9. **Moved folders and removal.** `copy_for_move` copies the design-ideation
   file from the old workspace hash to the new one only when the destination
   does not exist; the source is untouched. Removing a project from the
   registry leaves every design-ideation file in place.
10. **Out of scope for Step 1.** The section-page UI, home integration,
    ADR-0034 clause 7 amendment, Vazirmatn bundling, `PERSIAN-UX.md`
    glossary changes, `docs/design/section-page/` replacement and migration
    of the workshop `Part` records stay untouched. Each later step requires
    explicit approval.

## Consequences

- The design ideation page reads and writes real per-project data and real
  Rust-issued ids; its existing port remains the single gateway.
- The legacy outline stays authoritative for the home screen until the later
  home step; users editing both views during that window can see temporary
  divergence, documented by this ADR.
- A failed migration or corrupt store never destroys legacy data; the backup
  keeps a byte-for-byte source and the mapping needed to audit or replay.
- `Design.partIds` can never drift from `Part.usedByDesignIds` because it is
  derived, at the cost of computing it on every read.
