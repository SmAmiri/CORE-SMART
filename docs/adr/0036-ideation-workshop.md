# ADR-0036: Project ideation workshop — structured ideas in application data

- Status: Proposed
- Date: 2026-12-16
- Basis: ADR-0005, ADR-0006, ADR-0026, ADR-0028, ADR-0031, ADR-0032
  (Proposed), ADR-0033 (Proposed), ADR-0034 (Proposed);
  mockup `docs/design/mainidea-page/index.html` and
  `docs/design/mainidea-page/HANDOFF.md` (stage-gated ideation page,
  updated 2026-12-15)

## Context

The mainidea-page mockup designs a staged ideation page for a *project*:
free writing, quick idea capture, categorisation, value/difficulty
scoring, parking, links, picking, seven design sections and outputs
(report, build instruction, Markdown download, convert to plan). Every
feature appears in stages, gated by counts a few ideas at a time, and
the user can always show everything.

This ADR decides *where the workshop's structured data lives and what
the kernel's rules are*, independently of the page that will present
it. It covers only the **project** workshop. The plan-level workshop
and the inheritance of project ideas into plans are decisioned by a
later ADR; no plan-workshop field or model is created here.

Two existing decisions bound the storage choice:

1. **ADR-0031 (Accepted) clause 5.** CORE-SMART does not read, index
   specially, classify, move or delete anything inside the ideation
   folder tree; this module keeps that clause untouched. The ideation
   folders remain a plain user-filled tree that the app only creates
   on request (`coresmart_core::ideation`).
2. **Application data already carries per-project structured state** —
   the registry, saved manifests (ADR-0026) and home outlines
   (`outlines/<workspace-hash>.json`, ADR-0033). The workshop file
   follows the same pattern (`OutlineStore` in `outline.rs`).

## Decision (proposed clauses)

1. **Scope: project workshop only.** One workshop per project. A
   per-plan workshop and the way project ideas flow into plans are
   decided by a later ADR. `workshop.rs` is a module separate from
   `ideation.rs` (which only creates folders) and contains no
   plan-workshop model.
2. **Storage: one JSON file per project in application data,
   `CORE-SMART Data/workshops/<workspace-hash>.json`, `version: 1`,**
   written atomically (temporary file, then rename — the outline
   pattern). The raw project path never appears in the file. A
   missing file is an empty workshop and reading writes nothing. A
   corrupt file is reported, left untouched, and all mutations are
   refused while it is unreadable. A moved folder copies the file
   from the old hash to the new one when none exists there
   (`copy_for_move`); the source is never overwritten or deleted.
   Nothing is written in the background: every mutation is an
   explicit caller action that loads, mutates, refreshes the stage
   counter and saves.
3. **No storage in the project folder.** Workshop ideas are *not*
   stored in the project (and therefore not in the ADR-0031 ideation
   tree, whose clause 5 forbids classifying or moving anything
   there). The JSON file in application data is the structured
   reference. A Markdown file is produced only by an explicit
   `export_report` call to a destination the caller chose; the kernel
   never writes it anywhere by itself.
4. **Model.**
   - `Workshop { version, description, ideas, section_texts, parts,
     notes, reached, conversions }`. `description` is the workshop's
     free text, kept separate from the outline's `project_summary`
     (ADR-0033).
   - `Idea { id (ULID), text, tag (free-form), value 1..=5,
     difficulty 1..=5, scored, parked, picked, links (idea ids,
     never indexes) }`. New ideas start at value 3 / difficulty 3 but
     `scored: false` until the only scoring call (`set_scores`) runs.
   - `section_texts`: the six text sections with stable English
     keys — `problem_goal`, `audience_scenario`, `scope`,
     `questions_decisions`, `roadmap`, `risks` — plus the separate
     `parts` list, the seventh section.
   - `Part { id (ULID), text, shared: bool }`.
   - `notes` ("نظر تو", from stage 2 on): the stable keys
     `categorize`, `score_link`, `choose`, `design`, `output`; there
     is no stage-1 note.
   - `conversions`: ids of plans produced from this workshop.
     Each confirmed conversion creates one fresh plan (a new plan,
     not a copy of an existing plan, and never matched to an existing
     plan by title or summary); the created plan is recorded only by
     `record_conversion`. If recording the conversion fails, the
     created plan is kept and the error is a structured
     `RecordConversionFailed` error carrying the `plan_id`; an explicit
     retry with that `plan_id` records only that existing, unrecorded
     plan and never creates another plan.
5. **Validation and rules.**
   - Idea text and part text are NFC-normalised and trimmed like
     `clean_title`; empty values are refused. Free-form long text
     (description, sections, notes) is stored trimmed; renaming to
     empty text is rejected (the text must be non-empty after NFC
     and trim).
   - Scores are integers 1..=5 only; `scored` becomes true only
     through `set_scores` (the slider actually moved).
   - Parking removes a pick; picking a parked idea is refused.
   - Links are symmetric and unique (each pair once), never a
     self-link, and only to existing ideas. Deleting an idea strips
     all of its links from the remaining ideas.
6. **Stage gates: sticky, derived once.** Thresholds: stage 2 at
   ≥1 idea, stage 3 at ≥3 ideas, stage 4 at ≥2 scored ideas, stage 5
   at ≥1 picked idea, stage 6 at ≥3 of the 7 sections filled (parts
   count as one section, filled when ≥1 part exists; text sections
   when their text is non-empty). After every mutation,
   `reached = max(reached, derived)`, and it never decreases — even
   when ideas or picks are deleted. The "next work" function returns
   data only (counters, `reached`, `derived`, next stage) and no
   text. "Show everything" is a session-only UI state and has no
   place in the kernel.
7. **Suggested pick and comparison.**
   - `suggest_pick`: among scored, unparked ideas, candidates with
     value ≥ 4 and difficulty ≤ 2, in ranked order; when none
     qualify, the top two by (value − difficulty) descending. Ties:
     higher value first, then lower difficulty, then registration
     order (deterministic and stable). Parked ideas never appear.
   - `compare_rows`: every idea in the same ranked order, parked
     included, each row flagged `scored` / `parked` / `picked` /
     `suggested` — unscored ideas come back flagged, never scored by
     default. (In the UI the compare button becomes visible at
     stage 4, not 3; that is a presentation rule with no logic in
     the kernel.)
8. **Report.**
   `build_report` returns ordered data formatted as Markdown with
   labels supplied by the caller (`ReportLabels`); the kernel
   hard-codes no Persian/English label text. It lists active ideas,
   the parking lot with resolved link texts, the seven sections,
   parts, and notes (stage order). "Build instruction" is a caller
   prefix followed by the same report, combined by
   `build_instruction_text` and nothing more.

## Consequences

- The workshop survives closing the app, stays off every project
  folder, and opens every existing folder without writing a byte
  (ADR-0006 intact); ADR-0031 clause 5 is kept verbatim — nothing in
  this ADR reads or writes the ideation tree.
- `reached` is a stored counter, not derived on read: a stage once
  earned stays earned after deletions, which is the mockup's
  "nothing is removed, it just appears later" rule.
- The workshop file does not travel with the project (no Git, no
  other machine); a moved folder needs the `copy_for_move` carry-over
  — the same price outlines and saved profiles already pay.
- A corrupt workshop file degrades only the workshop, because it is
  a separate file; the outline and registry keep working.
- A per-plan workshop and idea inheritance into plans are later
  ADRs and later cards. Conversion to a real plan is decided here:
  each confirmed conversion creates one fresh plan and records it
  via `record_conversion`; if recording fails, the created plan is
  kept and the error is a structured `RecordConversionFailed` error
  carrying the `plan_id`; an explicit retry with that `plan_id`
  records only that existing, unrecorded plan and never creates
  another plan.

## Alternatives considered

- **Store workshop ideas inside the project** (a file in the project
  or in the ADR-0031 tree). It would travel with the project, but any
  opened project would gain our file on the first explicit save, and
  clause 5 of ADR-0031 forbids classifying anything in the tree.
  Rejected.
- **Nest the workshop in the outline file.** One less file, but the
  outline is navigation state and the workshop is user content with
  its own lifecycle; a corrupt workshop field would break the home
  page. Rejected in favour of the per-hash file (clause 2).
- **Keep the workshop only in memory.** Rejected: the brief requires
  the data to survive closing the app.
- **Derive `reached` on every read.** Rejected: deleting the idea
  that opened a stage would close it again, breaking the mockup rule
  that stages never disappear.

## Maintainer decision

Pending. All clauses above mirror the confirmed stage-A brief
(thresholds 1/3/2/1/3-of-7, sticky reached, suggestion rule, report
labels) and the mainidea-page mockup. Nothing here becomes Accepted
by being written; ADR-0031, ADR-0033 and ADR-0034 are unchanged.
