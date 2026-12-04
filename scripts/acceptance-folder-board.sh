#!/usr/bin/env bash
# Read-only acceptance evidence for the V0.2.2 folder-backed board.
set -eo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"

cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs
node scripts/check-links.mjs
node scripts/check-shell.mjs

workspace="$1"
if [ $# -eq 0 ] || [ -z "$workspace" ]; then
  cat <<'MANUAL'
Manual folder-board acceptance (maintainer):
  1. Open a folder with a manifest that selects a pack board view for a folder
     binding; confirm pack column order, including empty columns.
  2. Place a file outside the declared folders and confirm the unmapped-folder
     state with a relative path only.
  3. Toggle fa/en and confirm column labels and direction follow the locale.
  4. Confirm closing the app leaves the folder hash unchanged.
MANUAL
  echo "folder-board acceptance (automated part): PASS (no workspace supplied)"
  exit 0
fi

if [ ! -d "$workspace" ]; then
  echo "folder-board acceptance: workspace not found" >&2
  exit 1
fi

hash_tree() {
  find "$1" -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum
}

before=$(hash_tree "$workspace")
report=$(mktemp)
cargo run -q -p coresmart-cli -- folder-board "$workspace" > "$report"
after=$(hash_tree "$workspace")

grep -E '^(folder-board|column|diagnostic):' "$report" | head -20 || true
rm -f "$report"

if [ "$before" != "$after" ]; then
  echo "folder-board acceptance: workspace changed during scan" >&2
  exit 1
fi

echo "folder-board acceptance: PASS (workspace hash unchanged)"
