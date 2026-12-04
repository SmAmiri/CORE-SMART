# ADR-0019: M7 strategic cockpit and thinking companion decisions

- Status: Accepted (2026-12-04, maintainer)
- Date: 2026-12-03

## Context

M0 through M6 are complete and v0.1.0 was released on 2026-12-03. The engine
exists: a read-only kernel, a proposal-based write path, method packs, a
desktop shell, an AI hub with MCP, and public Linux packages. The remaining
gap is the experience of thinking with the tool: one view of the strategic
state, guided thinking sessions that end in proposals, decision memory, a
companion inside the interface, and a trial on a living project. The
maintainer answered all nineteen questions of the 2026-12-03 M7 decision
form, selecting the proposed default for every closed question. This ADR
records those answers; ADR-0012 (one card per session) remains in force.

## Decision

1. **Scope.** M7 has five cards in order: M7.1 strategic cockpit, M7.2 guided
   sessions, M7.3 decision memory, M7.4 in-interface AI companion, M7.5 real
   trial and gate. One card per session, five verification commands with raw
   output, then stop.
2. **First screen.** The strategic cockpit is the M7 entry view. Wonder means
   reducing the time from a signal to a decision, not adding features.
3. **Cockpit vocabulary.** Seven canonical, project-independent slots in a
   fixed order: current-plan, current-point, problems, obstacles, decisions,
   tasks, reports. A manifest maps them onto the project's own files.
   Existing pack entity ids remain valid aliases: problem/problems,
   blocker/blockers/obstacles, decision/decisions, task/tasks and
   report/reports map to the same slots. The packs themselves are unchanged.
4. **Freshness and anomalies.** Freshness is derived only from what is on
   disk: fresh means bound, present and carrying content; stale means bound
   and present but empty; unknown means unbound or missing. Stable anomaly
   codes are missing-binding, missing-file and empty-slot. Date-based
   freshness is deliberately out of M7.1.
5. **Read-only cockpit.** Building a cockpit reads files only, keeps no index
   and writes nothing into the workspace (ADR-0005, ADR-0006).
6. **Acceptance.** Trials use one real control-folder project plus synthetic
   fixtures. Gate evidence is the five standard checks, an acceptance script,
   a short real demo and a clean-machine build. Gate decision fields remain
   maintainer-only.
7. **Method packs.** decision-records is refined before smart-control.
8. **Companion.** It lives inside the interface and remains reachable to
   external agents through the existing MCP server. It can read, explain,
   question and propose; it cannot apply. Every proposal cites a file path
   and line. It uses the provider already configured in M5, and a human
   approves every write.
9. **Rhythm and language.** Weekly review plus on-demand requests. The
   interface defaults to Persian and treats English as an equal catalogue.
10. **Success.** Measured by decision time, plan freshness and maintainer
    satisfaction.
11. **Horizon.** After M7 the priority is local search and indexing
    (SQLite FTS5). Board/timeline/canvas views, OKR and RICE packs, MCP client,
    ACP and Windows/macOS builds stay unscheduled.
12. **Exclusions.** The free-text answers for what not to build, the dream
    image and the concerns were left blank. No extra exclusions are invented
    here. The standing vision still applies: help a human manager create
    wonder through strategic thinking with AI, do not continue an ambiguous
    path, review comprehensively and use every available capacity.

M7.1 implements decisions 2 through 5 only. Later cards propose their own
detail before implementation; an ADR may be superseded, never silently
rewritten.

## Consequences

The cockpit is testable without a clock and without fixtures taken from a
real project. Every slot is visible even when unbound, so a partial manifest
is diagnosed rather than hidden. Because freshness is coarse, a non-empty
file can still be old; date-aware freshness needs a later decision. M7 stays
bounded to five reviewable cards, and all write authority stays with the
human.

## Alternatives considered

Clock-based freshness (rejected for M7.1: time-dependent tests and a hidden
clock in the kernel); hiding unbound slots (rejected: hides the very gap the
cockpit should expose); auto-applying companion suggestions (rejected:
ADR-0008); starting M7 with the companion (rejected by the maintainer's first-
screen answer); building local search inside M7 (rejected: horizon priority,
not a current card).
