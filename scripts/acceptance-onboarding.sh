#!/usr/bin/env bash
# Read-only acceptance evidence for the onboarding card.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"

cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs
node scripts/check-links.mjs
node scripts/check-shell.mjs

workspace=${1:-}
if [ -z "$workspace" ]; then
  cat <<'MANUAL'
Manual onboarding acceptance (maintainer):
  1. Open a folder without a manifest and confirm the candidate list contains
     relative paths, header lines and reasons only.
  2. Choose a table and status column; confirm the distinct count appears
     before the temporary board is drawn.
  3. Toggle fa/en and confirm direction and labels follow the locale.
  4. Confirm closing the app leaves the folder hash unchanged.
MANUAL
  echo "onboarding acceptance (automated part): PASS (no workspace supplied)"
  exit 0
fi

if [ ! -d "$workspace" ]; then
  echo "onboarding acceptance: workspace not found" >&2
  exit 1
fi

hash_tree() {
  find "$1" -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum
}

before=$(hash_tree "$workspace")
report=$(mktemp)
cargo run -q -p coresmart-cli -- onboard "$workspace" > "$report"
after=$(hash_tree "$workspace")

grep -E '^(onboard|table|diagnostic):' "$report" | head -20 || true
rm -f "$report"

if [ "$before" != "$after" ]; then
  echo "onboarding acceptance: workspace changed during scan" >&2
  exit 1
fi

echo "onboarding acceptance: PASS (workspace hash unchanged)"
