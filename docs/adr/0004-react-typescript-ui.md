# ADR-0004: React + TypeScript for the UI

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-01

## Context
The UI needs boards, timelines, canvases (JSON Canvas), a Markdown editor and
RTL support, and a public project needs contributors.

## Decision
React + TypeScript, Vite, CodeMirror 6 for editing, React Flow (or equivalent)
for canvas views, Fluent for i18n.

## Consequences
Largest contributor pool and component ecosystem. Larger runtime than SolidJS.

## Alternatives considered
SolidJS (smaller and faster, used by NoSidian, smaller ecosystem); Svelte.
