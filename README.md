# CORE-SMART

**A local-first command center for driving projects forward with structured,
strategic thinking — and with every AI model and tool you need, under your
control.**

> Status: **M0 — foundation.** Design documents only; no code yet.
> Every decision below is *Proposed* until the maintainer accepts it.

## What it is

CORE-SMART opens an ordinary folder of Markdown files (an Obsidian vault, a Git
repository, a plain directory) and turns it into a working project hub:

- **Your files stay the source of truth.** Plain Markdown and JSON Canvas. No
  database lock-in, no cloud requirement. CORE-SMART writes nothing into a
  project unless you ask it to.
- **Thinking methods as packs.** Strategic and structured-thinking methods
  (decision records, goal → plan → action control loops, OKRs, systems maps,
  quality gates) are installable *method packs*, not hard-coded features.
- **Any model, any tool.** Cloud and local models through provider adapters;
  external tools through the Model Context Protocol (MCP); reusable know-how
  through Agent Skills (`SKILL.md`).
- **Humans decide.** AI analyses and proposes. Every change it wants to make is
  a reviewable proposal (diff + reason) that you approve or reject.
- **Built to grow.** A small Rust kernel with stable, versioned extension
  points. New views, methods and integrations are added around it, not into it.

## Documents

| Document | Purpose |
|---|---|
| [docs/VISION.md](docs/VISION.md) | Why CORE-SMART exists, principles, non-goals |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Kernel, layers, data flow, extension model |
| [docs/WORKSPACE-SPEC.md](docs/WORKSPACE-SPEC.md) | How a project folder is described (`coresmart.toml`) |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Milestones to v0.1 and acceptance criteria |
| [docs/adr/](docs/adr/) | Architecture decision records |

## Acknowledgements

Ideas studied while designing CORE-SMART (no code copied unless noted in the
relevant ADR): NoSidian (MIT), Super Productivity (MIT), Obsidian Skills and
JSON Canvas (MIT), SilverBullet, AnythingLLM (MIT), GitHub Spec Kit (MIT),
BMAD Method, and the Agent Skills specification.

## License

MIT — see [LICENSE](LICENSE).
