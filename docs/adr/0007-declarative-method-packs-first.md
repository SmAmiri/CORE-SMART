# ADR-0007: Declarative method packs first; sandboxed code extensions later

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-01

## Context
Strategic-thinking methods differ per user and evolve. Running third-party
code inside the app is a security risk (several popular apps run plugins
unsandboxed in the renderer).

## Decision
v0.1 extensibility is declarative: a method pack is a versioned folder with a
manifest, entity types, templates, view definitions, quality gates and Agent
Skills, validated by JSON Schema. Code extensions come later as WebAssembly
modules with capability-scoped host APIs; UI extensions as sandboxed iframes.
Built-in features use the same pack format.

## Consequences
Packs are safe to share and easy to review. Some ideas must wait for the code
extension tier.
