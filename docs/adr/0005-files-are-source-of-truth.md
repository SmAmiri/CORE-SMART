# ADR-0005: Files are the source of truth; any index is disposable

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-01

## Context
Projects already live in Markdown and Git, are edited in other tools
(Obsidian, editors, agents) and must remain readable without CORE-SMART.

## Decision
Markdown, front matter, Markdown tables and JSON Canvas files are the only
record. Search indexes and caches (SQLite FTS5, later) live in the app data
directory and can be deleted and rebuilt at any time.

## Consequences
No lock-in, Git-friendly, works alongside other tools. Parsing must be
tolerant and must report what it could not understand. Queries over large
projects need the index for speed.
