#!/usr/bin/env bash
# Runs once when the dev container is created.
# Mirrors the dependency steps of .github/workflows/ci.yml so the codespace
# starts ready to run `cargo test --workspace` and the desktop checks.
set -euo pipefail

cd "$(dirname "$0")/.."

# Frontend dependencies (same step as CI: npm ci in apps/desktop).
(cd apps/desktop && npm ci)

# Pre-fetch Rust crate sources so the first offline-ish build is quicker.
cargo fetch
