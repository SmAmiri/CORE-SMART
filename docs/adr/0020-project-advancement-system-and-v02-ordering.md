# ADR-0020: Project Advancement System direction and v0.2 ordering

- Status: Accepted (2026-12-04, maintainer)
- Date: 2026-12-04

## Context

On 2026-12-04 the maintainer supplied a product design for CORE-SMART as a
"Project Advancement System" and explicitly approved three decisions: v0.2
comes before M7, GG-SMART is a reference acceptance workspace and not a
schema, and Mission plus Project Graph are accepted only as concepts whose
graph is a disposable projection over project files. ADR-0019 listed the M7
cards as the next queue; this ADR records the maintainer ordering change.
ADR-0019 remains Proposed and its other decisions are unchanged.

## Decision

1. **Positioning.** CORE-SMART is a local-first, human-governed system for
   advancing projects, not another knowledge vault, issue tracker or chat UI.
   Project files remain the source of truth.
2. **Ordering.** v0.2 Project Visibility is the next milestone. M7.2-M7.5
   follow v0.2. M7.1 (the seven-slot cockpit) stays implemented.
3. **Reference project.** GG-SMART is used only as a read-only acceptance
   workspace. No project name, Persian path, plan, label, task state or domain
   concept is hard-coded into the kernel or UI.
4. **Mission.** A Mission is the intended unit of controlled execution in a
   later milestone. Missions are created as proposals, carry acceptance
   criteria, evidence requirements and budgets, and never auto-apply.
5. **Project Graph.** Any graph, index or embedding store is a disposable,
   rebuildable projection in CORE-SMART data. Deleting it never changes a
   project file, and a stored projection is never treated as independent truth.
6. **First card.** V0.2.1 is a read-only task board over one supported table
   binding whose columns map includes a status field. Columns and card labels
   are derived from the manifest and the bound data; no database, persistent
   index, write path, drag-and-drop, AI behaviour or team sync is included.
7. **Contract sufficiency.** The existing table binding with a columns map
   already expresses task rows and a status column. No new binding kind or
   kernel contract change is required for V0.2.1, so no further ADR is needed
   to start that card.

## Alternatives considered

Keeping M7.2-M7.5 as the next queue (rejected by the maintainer); treating
GG-SMART as the product schema (rejected: breaks project independence);
making the Project Graph a source of truth (rejected: violates ADR-0005);
building visibility, missions, graph and agents together (rejected: not
evaluable); adding a board binding kind before proving the table path
(rejected: unnecessary contract change).

## Consequences

The active queue becomes v0.2.1 first. A proposed design document records
the longer-term direction without implementing it. Later Mission, evidence
and agent milestones need their own focused ADRs at the time they are
approved; none is drafted speculatively here.

## Compatibility implications

Existing manifests, binding ids, packs, proposals and ADR-0001 through
ADR-0019 stay valid. Only the ordering statement of ADR-0019 is superseded by
this maintainer decision; its cockpit decisions remain in force.

## Migration implications

None for V0.2.1. No fixture, manifest or pack needs migration. Mission and
Project Graph work, when scheduled, must define their own storage and
migration rules in a separate proposed ADR before any code is written.

## Security and privacy implications

Opening a workspace writes nothing into it. AI-originated writes remain
reviewable proposals requiring human approval. Reference-project checks use
read-only observation and synthetic fixtures only; no private content,
credential, token or local path enters tests, logs or documentation. Cloud
use remains optional and never a precondition.
