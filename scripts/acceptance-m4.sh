#!/usr/bin/env bash
# Automated part of the M4 gate evidence, followed by a manual checklist.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"
work=$(mktemp -d)
project="$work/synthetic-project"
mkdir -p "$project/control"

cat > "$project/coresmart.toml" <<'MANIFEST'
schema = "coresmart/workspace@1"

[project]
name = "Synthetic Project"
lang = "fa"

[bindings.status]
kind = "field"
file = "control/status.md"
label = "Status"
match = "exact"

[bindings.decisions]
kind = "table"
file = "control/decisions.md"
MANIFEST

printf 'Note: untouched\nStatus: old\n' > "$project/control/status.md"
printf '# Decisions\n\n| Date | Decision |\n| --- | --- |\n' > "$project/control/decisions.md"

before=$(find "$project" -type f | sort | xargs sha256sum | sha256sum)
cargo run --quiet -p coresmart-cli -- inspect "$project" --json > "$work/inspect.json"
after=$(find "$project" -type f | sort | xargs sha256sum | sha256sum)
test "$before" = "$after"
grep -q '"schema":"coresmart/workspace@1"' "$work/inspect.json"
grep -q '"total":2' "$work/inspect.json"
grep -q '"missing":0' "$work/inspect.json"

cargo run --quiet -p coresmart-cli -- pack validate packs/smart-control > "$work/pack.txt"
grep -q 'schema: coresmart/pack@1' "$work/pack.txt"

node scripts/check-shell.mjs
node scripts/i18n-check.mjs
node scripts/check-links.mjs
(
  cd apps/desktop
  npm run typecheck
  npm test
)

cat <<'MANUAL'

Manual acceptance on a synthetic project (maintainer):
  1. Open the synthetic folder with the workspace picker: the hub lists both
     bindings and reports no diagnostics; the project folder stays untouched.
  2. Use the manifest wizard: select the built-in packs, fill synthetic paths,
     validate the preview, save it, and confirm it is under CORE-SMART Data.
  3. Opt in to export coresmart.toml only if desired; confirm no file is
     written into the project without that explicit action.
  4. In the decision form, edit a field binding, read the diff preview,
     create a proposal, then approve it; only the bound file changes.
  5. Open the review queue: pending/applied/stale statuses and audit events
     are visible with no local paths or personal data.
  6. Toggle the interface between fa and en: direction follows fa RTL default
     and en LTR; keyboard focus remains visible on every control.

Expected: every step completes without writing outside CORE-SMART Data unless
explicitly exported. The M4 gate decision belongs to the maintainer.
MANUAL

echo "M4 acceptance (automated part): PASS"
echo "fixture kept at: $work"
