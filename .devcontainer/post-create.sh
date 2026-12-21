#!/usr/bin/env bash
# Runs once when the dev container is created.
# Mirrors the dependency steps of .github/workflows/ci.yml so the codespace
# starts ready to run `cargo test --workspace` and the desktop checks.
set -euo pipefail

cd "$(dirname "$0")/.."

# Frontend dependencies (same step as CI: npm ci in apps/desktop).
(cd apps/desktop && npm ci)

# Build the frontend that `tauri::generate_context!()` embeds; without
# apps/desktop/dist the desktop crate fails to compile (CI builds it too).
(cd apps/desktop && npm run build)

# Pre-fetch Rust crate sources so the first offline-ish build is quicker.
cargo fetch
