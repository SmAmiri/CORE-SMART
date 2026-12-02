# ADR-0014: M2 write-path decisions

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-02

## Context

M1 (read-only kernel) is complete. M2 introduces the first write path: a
proposal model, base-hash verification, atomic writes, an audit log and CLI
commands. The maintainer settled the open questions in the 2026-12-02 M2
decision form (13 of 13 answers). Those answers are recorded here so that
each task card can be implemented without re-deciding foundational matters.

## Decision

1. **Scope.** All of M2 is in scope; each section is one task card and one
   conventional commit (see ADR-0012).
2. **Approval gate.** A proposal is applied only after an explicit human
   action: `coresmart apply <id>`. There is no auto-apply in v0.1.
3. **Writable binding kinds.** `field` and `table` (row append) are the first
   kinds that may be written.
4. **Proposal storage.** One JSON file per proposal.
5. **Proposal id.** A lexicographically sortable ULID.
6. **Hash base.** SHA-256 of the exact bytes of the target file.
7. **Workspace folder.** Named with the SHA-256 of the canonical workspace
   path; it lives in the application data directory (ADR-0013), never in the
   project (ADR-0006).
8. **Stale hash.** Reject the proposal and record `stale` status; write
   nothing.
9. **Atomic write.** Temp file in the same directory, then rename, preserving
   file permissions.
10. **Formatting.** Change only the target region; layout and encoding of the
    rest of the file are preserved.
11. **Git after apply.** Optional single-file commit, never push.
12. **Audit log.** Append-only JSON lines.
13. **CLI in M2.** `propose`, `apply` and `list`.

## Consequences

Proposals are durable, inspectable artifacts in CORE-SMART Data; opening or
inspecting a project still writes nothing into it. Every write is gated by a
human and verified against the bytes it was based on, so concurrent edits
cannot be silently overwritten. The maintainer-only actions (making the
repository public, releases, force-push) are unchanged.

## Alternatives considered

A single consolidated proposal file (harder to reason about per-proposal
lifecycle); in-project proposal folders (violates zero footprint); UUIDv4 ids
(not sortable); timestamp-named workspace folders (leak local paths).
