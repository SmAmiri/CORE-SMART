# ADR-0011: Release policy — private repository until v0.1

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-02

## Context
Publication to GitHub is irreversible in practice: forks and copies appear
immediately. The maintainer settled the publication plan in the 2026-12-02
decision form (24/24 answered).

## Decision
- The repository lives at `hldvd/CORE-SMART` (maintainer's `hldvd` account)
  and is created **private**; the local repository's `origin` points there.
- It becomes public at M6 (release v0.1), only after a privacy review of the
  full history (no personal data anywhere) and a clean-machine build.
- Each task card / phase is committed separately so the history stays
  reviewable and revertible.

## Consequences
Early users cannot follow along until M6; that is accepted. The private
repository already enables the HANDOFF workflow for free-model sessions.

## Alternatives considered
Public from the start (transparency, but unfinished work in public and no
privacy-review chance); local-only (no backup, no remote workflow).
