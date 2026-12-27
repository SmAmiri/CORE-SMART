# CORE-SMART

**A local-first command center for driving projects forward with structured,
strategic thinking — and with every AI model and tool you need, under your
control.**

> Status: **v0.1.0 tagged and released — M0–M10 implemented.** The M4, M5, M6
> and M8 gates are accepted; M8 evidence is in
> [docs/M8-ACCEPTANCE.md](docs/M8-ACCEPTANCE.md). ADR-0025, ADR-0026 and
> ADR-0027 are Accepted. M9.1–M9.6 and M9.3A are implemented; the M9 gate is
> pending the maintainer with evidence in
> [docs/M9-ACCEPTANCE.md](docs/M9-ACCEPTANCE.md). M10 is implemented; the M10
> gate is pending the maintainer with evidence in
> [docs/M10-ACCEPTANCE.md](docs/M10-ACCEPTANCE.md).
> V0.2.1 and V0.2.2 are complete and the V0.2.x numbering is closed. Next
> milestone: open.
> Repository: `SmAmiri/CORE-SMART` (public since v0.1, ADR-0011).
> Continue development here: [docs/HANDOFF.md](docs/HANDOFF.md).
> Release evidence: [docs/M6-ACCEPTANCE.md](docs/M6-ACCEPTANCE.md). The
> pre-publication review is kept as history in
> [docs/M6-PRIVACY-REVIEW.md](docs/M6-PRIVACY-REVIEW.md).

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

CORE-SMART is **project-independent** and **English-first**: its code,
identifiers and manifest contract are in English, while user-facing text is
localized (English and Persian ship first) and projects may keep their own
file names in any language or script.

## Documents

| Document | Purpose |
|---|---|
| [docs/VISION.md](docs/VISION.md) | Why CORE-SMART exists, principles, non-goals |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Kernel, layers, data flow, extension model |
| [docs/WORKSPACE-SPEC.md](docs/WORKSPACE-SPEC.md) | How a project folder is described (`coresmart.toml`) |
| [docs/ONBOARDING.md](docs/ONBOARDING.md) | Onboarding recipe and Unicode binding mapping |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Milestones, acceptance criteria and the post-v0.1 plan |
| [docs/HANDOFF.md](docs/HANDOFF.md) | Continuation plan for contributors and AI assistants |
| [docs/M4-ACCEPTANCE.md](docs/M4-ACCEPTANCE.md) | M4 gate evidence and maintainer checklist |
| [docs/M5-ACCEPTANCE.md](docs/M5-ACCEPTANCE.md) | M5 gate evidence and maintainer checklist |
| [docs/M6-ACCEPTANCE.md](docs/M6-ACCEPTANCE.md) | M6 release evidence and maintainer checklist |
| [docs/M6-MAINTAINER-RUNBOOK.md](docs/M6-MAINTAINER-RUNBOOK.md) | Completed maintainer-only release checklist for v0.1.0 |
| [docs/M6-PRIVACY-REVIEW.md](docs/M6-PRIVACY-REVIEW.md) | Pre-publication privacy review (historical) |
| [docs/PERSIAN-UX.md](docs/PERSIAN-UX.md) | Persian terminology glossary, typography, bidi rules and the visual checklist |
| [docs/adr/](docs/adr/) | Architecture decision records |

## Project structure

```
CORE-SMART/
├─ apps/
│  └─ desktop/          # Tauri 2 shell and React UI with typed IPC
├─ crates/
│  ├─ coresmart-core/     # kernel: manifests, bindings, safe paths (no UI)
│  ├─ coresmart-cli/      # `coresmart` command line interface
│  └─ coresmart-mcp/      # loopback MCP server (read-only + proposals)
├─ docs/                  # vision, architecture, spec, roadmap, ADRs
├─ schemas/               # JSON Schema for coresmart.toml
├─ locales/               # Fluent catalogues (en, fa)
└─ scripts/               # i18n, links, shell/privacy checks, acceptance
```

## Quick start

```bash
cargo test --workspace                          # run all tests
cargo run -p coresmart-cli -- inspect <folder>  # inspect any project folder
```

`inspect` is read-only: it reports the project's declared bindings and
missing files, and never writes into the folder it opens.

The MCP server is local-only: `cargo run -p coresmart-mcp` prints a one-time
token and listens on loopback for SSE clients. It exposes read-only tools plus
a proposal-only write tool; see [docs/M5-ACCEPTANCE.md](docs/M5-ACCEPTANCE.md).

## Linux packages

The desktop shell bundles to AppImage and Debian packages:

```bash
cd apps/desktop
npm ci
npx tauri build --bundles appimage,deb
```

Artifacts are written to `target/release/bundle/` at the repository root as
`appimage/CORE-SMART_0.1.0_amd64.AppImage` and
`deb/CORE-SMART_0.1.0_amd64.deb`. Building needs WebKitGTK 4.1 and librsvg
development packages (CI installs `libwebkit2gtk-4.1-dev` and
`librsvg2-dev`). The deb declares `libwebkit2gtk-4.1-0` and
`libgtk-3-0`; package metadata contains no personal data.

### Automatic `latest` release

Every push to `main` runs CI. After all four CI jobs (`rust`, `docs`,
`desktop`, `acceptance`) pass, the `Release latest` workflow builds the
AppImage from that exact commit with the Build Stamp embedded and updates the
fixed GitHub release [`latest`](https://github.com/SmAmiri/CORE-SMART/releases/tag/latest).
The workflow only publishes when `main` still points at that verified commit.

The fixed release carries four assets with stable names:

- `CORE-SMART-linux-x86_64.AppImage` — the executable;
- `CORE-SMART-linux-x86_64.AppImage.sha256` — its SHA-256 checksum;
- `COMMIT` — the full commit SHA the binary was built from;
- `CORE-SMART-linux-x86_64.AppImage.zsync` — zsync metadata for incremental
  updates.

The AppImage is built on Ubuntu 22.04 x86_64 so it runs on newer glibc
systems such as Arch-based desktops including Omarchy. On Arch/Omarchy, install the system webview and zsync packages once, then run:

```bash
sudo pacman -S --needed webkit2gtk-4.1 gtk3 zsync
chmod +x CORE-SMART-linux-x86_64.AppImage
sha256sum -c CORE-SMART-linux-x86_64.AppImage.sha256
./CORE-SMART-linux-x86_64.AppImage
```

The Tauri webview uses the system WebKitGTK 4.1 (`webkit2gtk-4.1` on Arch)
and GTK 3. If FUSE is unavailable, launch the AppImage with
`--appimage-extract-and-run`.

To update an existing copy in the current directory:

```bash
zsync https://github.com/SmAmiri/CORE-SMART/releases/download/latest/CORE-SMART-linux-x86_64.AppImage.zsync
```

### Desktop app for one user (no terminal at launch time)

On Arch-based desktops such as Omarchy, build once and install into your own
home directory. No sudo and no system paths are needed:

```bash
cargo build --release -p coresmart-desktop
bash scripts/install-desktop-local.sh
```

The script copies the release binary to `~/.local/bin`, adds an icon and a
`CORE-SMART` entry under `~/.local/share/applications`, and refreshes the
launcher database. Before replacing the binary it archives the previous
installed copy under `~/.local/share/coresmart-archives` and keeps only the
newest five (`CORESMART_ARCHIVE_KEEP=<n>` and `CORESMART_ARCHIVE_DIR=<dir>`
override that). Re-installing the same binary is not a new version and is not
archived. Open the app from the application menu (super key, then type
"CORE-SMART"). To remove it, run `bash scripts/install-desktop-local.sh --uninstall`.
The script contains no personal paths and never writes into a project folder.

Artifacts are build outputs and are not committed. The tag, public flip and
release artifacts for v0.1.0 are recorded in
[docs/M6-ACCEPTANCE.md](docs/M6-ACCEPTANCE.md); the M4/M5/M6 gates were
accepted by the maintainer on 2026-12-04.

## Screenshots

Screenshots for the v0.1 README are pending the maintainer; the shell contract
is recorded in [docs/M4-ACCEPTANCE.md](docs/M4-ACCEPTANCE.md).

## Acknowledgements

Ideas studied while designing CORE-SMART (no code copied unless noted in the
relevant ADR): NoSidian (MIT), Super Productivity (MIT), Obsidian Skills and
JSON Canvas (MIT), SilverBullet, AnythingLLM (MIT), GitHub Spec Kit (MIT),
BMAD Method, and the Agent Skills specification.

## License

MIT — see [LICENSE](LICENSE).
