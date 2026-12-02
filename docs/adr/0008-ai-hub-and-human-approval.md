# ADR-0008: AI through adapters, MCP and Agent Skills; every AI write is a proposal

- Status: Accepted (2026-12-02, maintainer)
- Date: 2026-12-01

## Context
Users want many models and tools, but the project's governance requires that
AI analyses and proposes while the human decides.

## Decision
- Models are reached through a provider trait (OpenAI-compatible, Anthropic,
  Gemini, Ollama). Secrets live in the OS keychain.
- The workspace is exposed to external agents via an MCP server (loopback,
  random token, read-only by default); write tools only create proposals.
- Reusable instructions follow the Agent Skills (`SKILL.md`) standard.
- All non-human writes go through the proposal queue with base-hash checks and
  an audit entry. Auto-apply is opt-in per workspace and origin.

## Consequences
Vendor-neutral, standards-based, auditable. Slower for users who want fully
autonomous agents; they can opt in explicitly.
