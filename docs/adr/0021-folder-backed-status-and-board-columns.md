# ADR-0021: Folder-backed status and pack-declared board columns

- Status: Accepted (2026-12-04, maintainer)
- Date: 2026-12-04
- Basis: ADR-0005, ADR-0006, ADR-0007, ADR-0010, ADR-0015, ADR-0020
- Maintainer decision 2026-12-04: items 1 to 6 accepted; the pack schema stays
  coresmart/pack@1 with additive keys; a column is defined by the first path
  segment. V0.2.2 implementation is authorised.

## Context

V0.2.1 renders a board from one table binding whose columns map a status field.
The read-only onboarding card lists candidate tables and reports binding gaps,
but never reinterprets prose as task data. Some project folders keep work items
as one file per item inside status folders. Such a folder can feed the same
board without a status column.

The kernel must not hard-code status words in English or Persian, and every
projection stays disposable (ADR-0005, ADR-0006). The roadmap marks V0.2.2 as
blocked until a new ADR is proposed and accepted. This document is that
proposal; it does not authorise implementation yet.

## Decision (proposed)

1. **Reuse the folder binding.** No new binding kind and no new entity family.
   Add one optional key to a folder binding in the workspace manifest: view,
   referencing a board view of a selected pack as pack-id/view-id.
2. **Pack-declared columns.** A pack view of kind board may declare ordered
   [[views.columns]] entries with three keys: id (stable English kebab-case),
   folder (one path segment relative to the binding root; empty means root)
   and name_key (Fluent id). Pack names and keys stay English; translated
   literals are not stored in packs (ADR-0010, ADR-0015). Unknown keys keep the
   existing warning behaviour instead of rejecting the pack.
3. **Placement.** Each file matched by the folder binding is placed in the
   column whose folder equals the first path segment under the binding root.
   A file with no matching column is neither dropped nor guessed: the view
   reports an unmapped-folder board state with its relative path and no file
   content.
4. **Ordering.** Columns render in pack-declared order, including empty
   columns. This differs from V0.2.1, where columns are sorted distinct status
   values found in the data.
5. **Card labels.** A label comes from the folder listing title front matter
   when present, otherwise from the file stem. Free text is never turned into
   a task, status or confidence score.
6. **Footprint.** The projection is in memory and read-only, built on
   list_folders. No index, cache, watcher or write into the project or the
   application data directory.

## Consequences

The manifest stays the only link between stable app vocabulary and project
files; folder names remain project data. Boards gain explicit column order and
empty columns, which makes a pack's process visible even when no file is in
that folder yet. The pack format gains one additive section and the folder
binding gains one optional key, so validators and the wizard need updates;
existing manifests and packs without these keys keep their current behaviour.
An unmapped file becomes a visible diagnostic instead of a silent omission.
The ADR stays Proposed until the maintainer accepts it; V0.2.2 code must not
start before that decision.

## Alternatives considered

- Hard-coded folder names such as todo, doing and done in the kernel: rejected
  as project-specific vocabulary and a conflict with English-first,
  project-independent core rules.
- Deriving columns from folder names sorted by data, as in V0.2.1: rejected
  because empty columns and process order disappear.
- A new folder-status binding kind: rejected for now because the existing
  folder binding plus a view reference expresses the same contract.
- Full relative path as the column key: rejected as too rigid for nested
  project folders; a configurable depth is deferred.
- Writing an inferred manifest into the project: rejected under zero footprint
  and human approval rules.
- A persistent index: rejected; search indexing has its own later card and
  ADR.

## Maintainer decision required

- Accept or reject decisions 1 to 6. A rejection needs a replacement ADR
  before V0.2.2 implementation starts.
- Confirm that the pack schema remains coresmart/pack@1 with additive keys
  (recommended), or require a new coresmart/pack@2 schema.
- Confirm that only the first path segment defines a column (recommended), or
  that a configurable depth belongs in this card.
