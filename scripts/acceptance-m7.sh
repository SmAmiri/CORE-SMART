#!/usr/bin/env bash
# Read-only acceptance evidence for the completed M7 milestone.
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
if [ -z "$workspace" ]; then
  cat <<'MANUAL'
Manual M7 acceptance (maintainer):
  1. Open a control workspace and walk the four guided steps; the focus
     follows the first cockpit anomaly.
  2. Confirm decision memory lists only bound decisions with relative paths
     and line numbers.
  3. Ask the companion a question with and without a configured provider;
     both answers must be read-only and cite relative paths.
  4. Toggle fa/en and confirm direction and locale parity.
  5. Confirm the workspace hash is unchanged and review the five checks.
MANUAL
  echo "M7 acceptance (automated part): PASS (no workspace supplied)"
  exit 0
fi

if [ ! -d "$workspace" ]; then
  echo "M7 acceptance: workspace not found" >&2
  exit 1
fi

hash_tree() {
  find "$1" -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum
}

before=$(hash_tree "$workspace")
report=$(mktemp)
cargo run -q -p coresmart-cli -- thinking "$workspace" > "$report"
after=$(hash_tree "$workspace")

grep -E '^(thinking|step|decision):' "$report" | head -20 || true
rm -f "$report"

if [ "$before" != "$after" ]; then
  echo "M7 acceptance: workspace changed during thinking scan" >&2
  exit 1
fi

echo "M7 acceptance: PASS (workspace hash unchanged)"
