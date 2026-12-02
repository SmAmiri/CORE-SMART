# ADR-0002: Start a fresh repository; NoSidian is a reference, not a base

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-01

## Context
The NoSidian fork proved the GG-SMART parser and a safe write path, but it is a
broad personal-knowledge studio (flashcards, media shelf, companion pet, focus
studio, 14 locales) on SolidJS. Its scope and identity differ from a strategic
project command center, and carrying it would make CORE-SMART's root heavy.

## Decision
Create `CORE-SMART` as a new repository with its own history. Nothing from the
experiment is ported verbatim: the kernel is built as a generic,
manifest-driven engine (amended 2026-12-02 — the core must be independent of
any project, so the GG-SMART-specific parser and the Persian-path fixtures
stay in the experiment archive; control-folder projects will onboard through
manifests and method packs from M3 on). Techniques proven in the experiment —
hash-checked atomic writes, prefix-matched labels — are re-implemented
generally, with synthetic English fixtures plus Unicode-path tests. Credit
NoSidian in the README.

## Consequences
Clean root, clear identity, no inherited modules to disable. More initial work
for the shell (settings, i18n, theming). The `hldvd/NoSidian` fork stays as an
archive of the experiment.

## Alternatives considered
Continue on the NoSidian fork and strip it down (path A) — faster start, but
permanent divergence from upstream and a large surface to maintain.
