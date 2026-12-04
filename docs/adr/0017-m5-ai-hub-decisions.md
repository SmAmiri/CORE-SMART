# ADR-0017: M5 AI-hub decisions

- Status: Accepted (2026-12-04, maintainer)
- Date: 2026-12-03

## Context

M0-M4 are implemented and their milestone gates await the maintainer
(ADR-0016). M5 adds the AI hub: a provider abstraction with one concrete
provider, secrets in the OS keychain, an Agent Skills loader, and an MCP
server that exposes the workspace to external agents under the governance of
ADR-0008. The maintainer answered all thirteen questions in the 2026-12-03 M5
decision form. They are recorded here so each task card can be implemented
without re-opening product questions.

## Decision

1. **Scope.** All of M5 is in scope: provider/keychain, skills, read-only MCP,
   MCP proposals, and acceptance evidence. Each section is one task card and
   one conventional commit (ADR-0012).
2. **Card order.** provider/keychain -> skills -> MCP read-only -> MCP proposals
   -> acceptance (M5.1-M5.5).
3. **First provider.** OpenAI-compatible chat completions (ADR-0008).
4. **Provider count.** Only this one provider implementation in v0.1. Other
   providers remain possible through the trait; they are not implemented now.
5. **Secrets.** API credentials live in the OS keychain via `keyring`. There is
   no fallback to a file.
6. **Settings.** Provider choice, model and base URL live in
   `CORE-SMART Data/settings.toml`. No key or token is written to settings.
7. **SKILL.md source.** User skills are read from `CORE-SMART Data/skills`.
   Arbitrary skill paths are not imported in v0.1.
8. **Skill level.** A skill is instruction text only. The loader never executes
   code from a skill file.
9. **MCP transport.** HTTP/SSE on loopback only, protected by a random token.
10. **Default MCP access.** Read-only. Write tools may only create proposals
    (ADR-0008).
11. **Auto-apply.** Never. A human must approve every non-human write. This
    supersedes the opt-in auto-apply clause of ADR-0008 for v0.1.
12. **MCP token.** Random for each process, held only in memory, printed once
    to a secure log. It is never persisted.
13. **Acceptance.** M5 passes on `tsc`, UI tests, MCP integration tests and a
    privacy review of the new code paths and fixtures.

## Consequences

Every M5 card has a settled decision behind it. Keeping credentials in the OS
keychain and settings free of secrets avoids the leakage risks of config-file
tokens. Loopback-only MCP plus a per-process token limits exposure to local
processes; read-only defaults and proposal-only writes keep the human approval
gate intact. "Never auto-apply" narrows ADR-0008: M5 offers no automatic write
path at all. Loading skills as text avoids executing untrusted instructions.
One provider means less surface to audit before v0.1; the trait keeps the door
open for later providers without changing callers.

Maintainer-only actions are unchanged: making the repository public,
publishing releases, force-pushing and retiring the legacy dashboard.

## Alternatives considered

Additional provider implementations now (rejected: more surface to audit
before v0.1); storing the API key in settings or an environment variable
(rejected: no file fallback and no secrets in config); executing skill code
(rejected: instruction text only); exposing MCP on all interfaces or reusing a
persistent token (rejected: loopback and a per-process token reduce exposure);
auto-applying approved writes (rejected: a human must always decide).
