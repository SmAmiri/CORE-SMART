#!/usr/bin/env bash
# Automated part of the M5 gate evidence, followed by a manual checklist.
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
grep -q '"total":2' "$work/inspect.json"
grep -q '"missing":0' "$work/inspect.json"

cargo test --quiet -p coresmart-mcp --test read_only
cargo test --quiet -p coresmart-mcp --test proposals

node scripts/check-privacy-m5.mjs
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
  1. Start the coresmart-mcp binary; note the one-time token on stderr and
     connect an external agent to the printed loopback /sse URL with it.
  2. Call workspace_inspect: only the project name and relative binding paths
     are returned; no absolute path appears in the JSON-RPC response.
  3. Call create_proposal with synthetic content: one pending proposal and one
     Proposed audit event appear under CORE-SMART Data; the project is unchanged.
  4. Confirm there is no apply tool: approve the proposal by hand in the
     desktop review queue; the bound file changes only on that explicit action.
  5. Confirm settings.toml holds no key or token; the credential lives only in
     the OS keychain, and the MCP token appears in no file.

Expected: an external agent can read the project, an AI write lands only in
the review queue, and no secret is ever written to a config file. The M5 gate
decision belongs to the maintainer.
MANUAL

echo "M5 acceptance (automated part): PASS"
echo "fixture kept at: $work"
