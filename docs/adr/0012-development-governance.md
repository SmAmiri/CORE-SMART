# ADR-0012: Development governance and transition policy

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-02

## Context
Work continues in the main assistant thread and through free-model sessions.
The transition from the legacy Python dashboard and the GG-SMART folder needs
explicit timing to avoid drift (decisions from the 2026-12-02 form).

## Decision
1. **One task card per session** — for the main assistant and for free models
   alike. At the end of every card: run the verification commands, include
   the raw output in the report, then stop and wait.
2. `docs/HANDOFF.md` (English) is the single entry point for any session.
3. The legacy Python dashboard (`server.py`, service `mohsen-dashboard`,
   port 9241) stays active during the transition and is retired only **after
   M4** (desktop shell complete): service disabled, files archived, roles
   recorded. Nothing is deleted.
4. The `GG-SMART` folder stays at `~/mohsen/GG-SMART`; it is not moved into
   `MOHSEN-SMART/` for now. CORE-SMART depends on no specific path, so this
   can be revisited at any time.

## Consequences
Progress is slower than running cards in parallel, but every step is
reviewable and stoppable. Two tools (legacy dashboard and CORE-SMART) run in
parallel until M4, which is accepted.

## Alternatives considered
Immediate dashboard retirement (interrupts daily work); moving GG-SMART now
(reference updates and real risk for no immediate gain).
