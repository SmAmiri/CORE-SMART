# Contributing to CORE-SMART

Read [`docs/HANDOFF.md`](docs/HANDOFF.md) and the ADRs in [`docs/adr/`](docs/adr/)
before proposing changes — they carry the current plan and the non-negotiable
rules of the project.

## Ground rules

- The core is **project-independent** and **English-first**; user-facing text
  lives in `locales/` (Fluent) and every locale must define the same ids.
- Opening a workspace must **write nothing into it** (zero footprint).
- Files are the source of truth; no database lock-in.
- Every AI write is a proposal that a human approves.
- Code may only come from MIT / Apache-2.0 / BSD sources; AGPL/GPL code is
  studied for ideas, never copied.
- Never commit personal data: real project content, local paths, emails.
- Significant architecture changes need an ADR first.

## Development

```bash
cargo test --workspace              # kernel + CLI tests
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs         # locale parity (en/fa)
node scripts/check-links.mjs        # Markdown links
```

CI runs all of the above on every push.

## Pull requests

Keep them small and focused; include tests and doc updates in the same PR.
Commit messages follow conventional style, e.g. `feat(kernel): ...`.
