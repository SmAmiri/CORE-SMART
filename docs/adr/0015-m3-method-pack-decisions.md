# ADR-0015: M3 method-pack decisions

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-02

## Context

M0, M1 and M2 are complete (72 tests green; see `docs/HANDOFF.md`). M3
introduces declarative method packs (ADR-0007): the `pack.toml` format and its
validator, the built-in `smart-control` and `decision-records` packs, and an
onboarding recipe. The maintainer settled all nine open questions in the
2026-12-02 M3 decision form. They are recorded here so that each task card can
be implemented without re-deciding foundational matters.

## Decision

1. **Scope.** All of M3 is in scope: format + validator, two built-in packs,
   and the documented onboarding recipe. Each section is one task card and one
   conventional commit (ADR-0012).
2. **Pack locations.** Built-in packs live in `packs/` in this repository; user
   packs live in `CORE-SMART Data/packs` (ADR-0013). Packs inside a project
   folder are not read in M3, even as an opt-in, so zero footprint (ADR-0006)
   is preserved.
3. **Manifest selection.** The manifest keeps `[[packs]]` entries with an `id`
   and an exact `version`. Semver ranges and implicit names are not supported.
4. **Unknown keys in `pack.toml`.** Report a warning, matching the
   workspace-manifest diagnostics; do not reject the pack for unknown keys.
   Structural errors still fail validation.
5. **`smart-control` entities.** The documented canonical set is `decision`,
   `current-plan`, `current-point`, `problem`, `task`, `report`, `blocker`.
6. **`decision-records` shape.** One table row with `Date`, `Decision`,
   `Description` and `Related` columns, as specified in `WORKSPACE-SPEC.md`.
7. **Pack content language.** Names and keys are English; user-facing text uses
   Fluent translation ids (ADR-0010). Pack content is not bilingual.
8. **Validation entry point.** `coresmart pack validate <dir>` ships in M3; a
   kernel-only API with the CLI deferred to M4 is rejected.
9. **Onboarding.** M3 ships a documented recipe only; the native wizard is
   built in M4 with the desktop shell. This supersedes the wizard timing in
   ADR-0013 (decision 3 and its Consequences sentence) only. The
   `CORE-SMART Data` name and the CodeMirror 6 choice in ADR-0013 stand.

## Consequences

Packs remain declarative, reviewable folders with no executed code (ADR-0007).
Exact versions make manifest resolution deterministic; the `^0.1` example in
`WORKSPACE-SPEC.md` must be changed to an exact version in the pack-format
card, together with the wizard-timing sentence. Warning on unknown keys keeps
packs forward-compatible, so `pack validate` and manifest loading must surface
diagnostics without failing on them. Nothing is written into a project by
pack discovery or validation. Maintainer-only actions (making the repository
public, releases, force-push) are unchanged.

## Alternatives considered

Semver ranges in `[[packs]]` (rejected: nondeterministic resolution); implicit
pack names (rejected: ambiguous); strict unknown-key errors (rejected:
inconsistent with the workspace manifest); project-local packs (rejected:
breaks zero footprint); kernel-only validation in M3 (rejected: no usable
entry point); a CLI or UI wizard in M3 (rejected: belongs with the M4 shell);
standalone ADR files as the decision-record shape (rejected for v0.1: table
rows match the existing `table` binding and its append path).
