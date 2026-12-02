# ADR-0013: v0.1 product decisions

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-02

## Context
Small first-release decisions settled in the 2026-12-02 decision form.

## Decision
1. The application's data directory (settings, workspace manifests, audit
   log) is named **`CORE-SMART Data`** inside the per-user data location. It
   never lives inside a project (ADR-0006, zero footprint).
2. The in-app editor at v0.1 is **CodeMirror 6** (confirms and fixes
   ADR-0004's editor choice).
3. New projects are onboarded through a **native wizard** that generates the
   workspace manifest from method packs and writes nothing into the project;
   built with the pack system (M3). Hand-editing the manifest remains
   supported at all times.

## Consequences
Naming and onboarding are fixed early, preventing ad-hoc vocabulary later.
The wizard is UI work scheduled at M3; until then manifests are hand-written.

## Alternatives considered
Lowercase `coresmart` (Linux-idiomatic but less self-explanatory); pack
template onboarding only (faster for known shapes, worse for new users).
