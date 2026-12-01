# Architecture

Status: **Proposed** (see [ADRs](adr/)).

## 1. Shape: microkernel + packs + adapters

```text
┌──────────────────────────── Clients ────────────────────────────┐
│  Desktop app (Tauri 2 + React)   CLI `coresmart`   MCP server    │
└───────────────┬───────────────────────┬───────────────┬─────────┘
                │ typed commands / events (same API for all)
┌───────────────▼─────────────────────────────────────────────────┐
│                         CORE-SMART kernel (Rust)                 │
│  Workspace registry · Bindings engine · Change proposals         │
│  Safe writer · Index (disposable) · Event bus · Capabilities     │
│  Audit log · Pack host · AI hub                                  │
└───────┬──────────────┬──────────────┬──────────────┬────────────┘
        │              │              │              │
   Project files   Method packs   Model providers   MCP tools
   (.md .canvas)   (declarative)  (cloud / local)   (external)
```

The **kernel is a UI-agnostic Rust library**. The desktop app, the CLI and the
MCP server are thin clients over the same API, so every capability is testable
without a GUI and usable by agents.

## 2. Repository layout (target)

```text
crates/
  kernel/      workspace, bindings, proposals, safe writer, capabilities, audit
  markdown/    Markdown + front matter + tables + "Label: value" fields
  index/       SQLite FTS5 index, rebuilt from files at any time
  packs/       method-pack loader and validator (JSON Schema)
  ai/          provider trait + adapters, Agent Skills loader
  mcp/         MCP server (expose workspace) and client (consume tools)
apps/
  desktop/     Tauri 2 shell; IPC bindings generated from Rust types
  cli/         `coresmart` command line
ui/            React + TypeScript; RTL-first; Fluent i18n
packs/         built-in method packs (smart-control, decision-records, …)
schemas/       JSON Schemas: workspace manifest, pack manifest, proposal
docs/          this documentation and ADRs
```

## 3. Core concepts

| Concept | Meaning |
|---|---|
| **Workspace** | A folder registered in CORE-SMART (a vault, a repo). May hold one or more projects. |
| **Project** | A unit of steering inside a workspace, described by a manifest ([spec](WORKSPACE-SPEC.md)). |
| **Method pack** | Declarative bundle: entity types, templates, views, quality gates, Agent Skills. |
| **Entity** | A typed item a pack defines (decision, goal, plan, problem, task, current point…). |
| **Binding** | Rule that maps an entity type to where it lives in files (a table, a field, a heading, front matter, a folder). |
| **Proposal** | A pending change: target file, base hash, new content/diff, origin, reason. |
| **Capability** | A named permission (`workspace.read`, `proposal.create`, `file.write`, `git.commit`, `net.fetch:<host>`). |

## 4. Read path

1. The manifest selects packs and binds their entity types to files.
2. The `markdown` crate parses only the bound files; parsing is tolerant
   (labels matched by prefix, extra columns ignored, unknown rows reported, not
   fatal).
3. Results are typed entities plus **diagnostics** (missing file, unparsed
   row) shown to the user rather than hidden.
4. The index is a cache for search and backlinks; deleting it loses nothing.

## 5. Write path (single gate for humans, AI and plugins)

```text
intent ──► Proposal { file, base_hash, new_content, origin, reason }
           │
           ├─ origin = human, user pressed Save ─► apply
           └─ origin = ai | pack | mcp ─► review queue ─► approve ─► apply
apply  = re-read file → hash must equal base_hash → atomic write (temp + rename)
         → audit entry → optional `git commit` of exactly that file
```

- A stale proposal (file changed since it was made) is refused, never merged
  silently. This preserves the user's own edits.
- Writes are restricted to paths inside the workspace; symlinks escaping it are
  rejected.
- "Apply without asking" is an explicit, per-workspace, per-origin setting and
  is off by default.

## 6. Extension model

| Level | Form | Trust | When |
|---|---|---|---|
| 1. Method packs | TOML/Markdown/JSON + templates + `SKILL.md` | No code; validated by schema | v0.1 |
| 2. Views | Built-in view kinds (table, board, timeline, canvas, dashboard) parameterised by packs | No code | v0.1–v0.2 |
| 3. Code extensions | WebAssembly modules, capability-scoped host API | Sandboxed | after v0.1 |
| 4. UI extensions | Sandboxed iframe, message-passing API only | Sandboxed | after v0.1 |

All extension APIs carry a version (`pack-api = 1`). The kernel refuses packs
that require a newer API instead of half-loading them.

## 7. AI hub

- **Providers** behind one trait: OpenAI-compatible (covers many vendors and
  local servers), Anthropic, Gemini, Ollama. Keys are kept in the OS keychain,
  never in project files or logs.
- **Agent Skills**: `SKILL.md` folders from packs and from the user's skill
  directories, loaded by progressive disclosure (name/description first, body
  on activation).
- **MCP server**: exposes projects to external agents (Claude Code, Cursor,
  OpenCode…). Loopback only, random bearer token, read-only by default; write
  tools create proposals.
- **MCP client**: lets CORE-SMART's own assistant call external tools, each
  tool gated by capability and user consent.
- **Agent Client Protocol (ACP)**: evaluated after v0.1 for driving external
  coding agents.
- Model output is advisory text or proposals. It is never executed.

## 8. Governance and quality gates

Packs can declare gates, e.g. *"a stage is complete only with evidence and an
acceptance check"*. Gate results are one of **pass / needs-work / blocked**.
Overriding a gate requires an explicit human decision, which is itself recorded.

## 9. Cross-cutting

- **i18n**: Fluent catalogues; `en` and `fa` at v0.1; RTL layout tested.
- **Paths**: full Unicode, normalised (NFC) for comparison; Persian folder
  names are a test case, not an edge case.
- **Errors**: kernel returns typed errors; UI shows them in the user's language.
- **Testing**: kernel crates have fixture workspaces (synthetic, no personal
  data); CI runs `cargo test`, `clippy`, UI unit tests and type checks.
- **Platforms**: Linux first, then Windows and macOS. Mobile is out of scope.

## 10. What we reuse from earlier work

The GG-SMART parsing rules and the hash-checked atomic write written during the
NoSidian experiment (our own code, MIT) are ported into `crates/markdown`,
`crates/kernel` and the `smart-control` pack, with synthetic fixtures. NoSidian
itself is a reference, not a base (ADR-0002).
