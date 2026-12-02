# ADR-0003: UI-agnostic Rust kernel; Tauri 2 desktop shell

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-01

## Context
The core work is file parsing, safe writes, indexing, Git and sandboxing — all
of which benefit from Rust's safety and speed. The same logic must serve a GUI,
a CLI and an MCP server.

## Decision
All domain logic lives in Rust library crates with no UI dependency. The
desktop app uses Tauri 2; the CLI and MCP server link the same crates. IPC
types are generated from Rust types so UI and kernel cannot drift.

## Consequences
Small binaries, low memory, strong filesystem permission model, headless
testability. Contributors need Rust for kernel work.

## Alternatives considered
Electron + Node (largest ecosystem, heavier runtime, weaker sandbox defaults);
pure web app with a local server (simpler, but a second process and HTTP
surface to secure).
