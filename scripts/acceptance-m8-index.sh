#!/usr/bin/env bash
# Read-only acceptance evidence for the M8.2 disposable search index.
set -eo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"

cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs
node scripts/check-links.mjs
node scripts/check-shell.mjs

work=$(mktemp -d)
data=$(mktemp -d)
trap 'rm -rf "$work" "$data"' EXIT

cat > "$work/coresmart.toml" <<'MANIFEST'
schema = "coresmart/workspace@1"

[project]
name = "Synthetic"
lang = "en"

[bindings.notes]
kind = "file"
file = "notes.md"
MANIFEST

cat > "$work/notes.md" <<'NOTES'
# Notes
delta omega
NOTES

cat > "$work/outside.md" <<'OUTSIDE'
gammaomega unbound
OUTSIDE

hash_tree() {
  find "$1" -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum
}

before=$(hash_tree "$work")
cargo run -q -p coresmart-cli -- index status "$work" --data-dir "$data"
cargo run -q -p coresmart-cli -- index rebuild "$work" --data-dir "$data"
cargo run -q -p coresmart-cli -- index status "$work" --data-dir "$data"
report=$(cargo run -q -p coresmart-cli -- index search "$work" --query omega --limit 10 --data-dir "$data")
after=$(hash_tree "$work")

echo "$report"
if [ "$before" != "$after" ]; then
  echo "m8-index acceptance: workspace changed during index build" >&2
  exit 1
fi
if ! echo "$report" | grep -q 'notes.md line=2'; then
  echo "m8-index acceptance: expected bound hit not found" >&2
  exit 1
fi
if echo "$report" | grep -q 'outside.md'; then
  echo "m8-index acceptance: unbound file was indexed" >&2
  exit 1
fi

echo "m8-index acceptance: PASS (workspace hash unchanged, binding-scoped hits)"
