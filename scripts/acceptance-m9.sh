#!/usr/bin/env bash
# Offline acceptance evidence for the complete M9 status-change milestone.
# All fixtures are synthetic; no project content or path is stored here.
set -eo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"

echo '== checks =='
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs
node scripts/check-links.mjs
node scripts/check-shell.mjs
(cd apps/desktop && npm test)
(cd apps/desktop && npm run build)

work=$(mktemp -d)
data=$(mktemp -d)
trap 'rm -rf "$work" "$data"' EXIT
mkdir -p "$work/tasks"

cat > "$work/tasks/status.md" <<'DOC'
| Task | Status |
| --- | --- |
| Alpha | open |
| Beta | doing |
DOC

hash_tree() {
  find "$1" -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum
}

cli() { CORESMART_DATA_DIR="$data" cargo run -q -p coresmart-cli -- "$@"; }
before=$(hash_tree "$work")

echo '== onboard and profile =='
onboard=$(cli onboard "$work")
echo "$onboard" | head -5
echo "$onboard" | grep -q 'ordinal=0'
echo "$onboard" | grep -q 'headers=Task|Status'
cli board-profile select "$work" --file tasks/status.md --line 1 \
  --status-header Status --title-header Task
board=$(cli board "$work")
echo "$board" | grep -q 'state=valid'
echo "$board" | grep -q 'card: board:1 row=1'

echo '== propose, reject, propose again =='
first=$(cli propose-status "$work" --binding board --row 1 --value done \
  --reason 'acceptance review')
rejected=$(cli reject "$first" "$work")
echo "$rejected" | grep -q 'rejected'
second=$(cli propose-status "$work" --binding board --row 1 --value done \
  --reason 'second review')
echo "$second" | grep -qE '^01'

echo '== ambiguous and stale refusals =='
ambiguous="$work-ambiguous"
mkdir -p "$ambiguous"
cat > "$ambiguous/status.md" <<'DOC'
| Task | Status |
| --- | --- |
| Alpha | open |
| Alpha | open |
DOC
CORESMART_DATA_DIR="$data-ambiguous" cargo run -q -p coresmart-cli -- board-profile select "$ambiguous" \
  --file status.md --line 1 --status-header Status --title-header Task
if CORESMART_DATA_DIR="$data-ambiguous" cargo run -q -p coresmart-cli -- propose-status "$ambiguous" \
  --binding board --row 1 --value done --reason 'ambiguous review' 2>/dev/null; then
  echo 'm9 acceptance: ambiguous proposal was accepted' >&2
  exit 1
fi

stale="$work-stale"
mkdir -p "$stale"
printf '%s\n' '| Task | Status |' '| --- | --- |' '| Alpha | open |' > "$stale/status.md"
CORESMART_DATA_DIR="$data-stale" cargo run -q -p coresmart-cli -- board-profile select "$stale" \
  --file status.md --line 1 --status-header Status --title-header Task
printf '%s\n' '| Task | State |' '| --- | --- |' '| Alpha | open |' > "$stale/status.md"
if CORESMART_DATA_DIR="$data-stale" cargo run -q -p coresmart-cli -- propose-status "$stale" \
  --binding board --row 1 --value done --reason 'stale review' 2>/dev/null; then
  echo 'm9 acceptance: stale proposal was accepted' >&2
  exit 1
fi

echo '== AI origin through MCP (offline test) =='
cargo test -q -p coresmart-mcp --test proposals ai_status_proposal_from_a_profile_carries_edit_and_reason

before_approve=$(hash_tree "$work")
if [ "$before" != "$before_approve" ]; then
  echo 'm9 acceptance: project changed before approval' >&2
  exit 1
fi

echo '== approve exactly one cell =='
cli apply "$second" "$work"
text=$(cat "$work/tasks/status.md")
echo "$text" | grep -q '| Alpha | done |'
echo "$text" | grep -q '| Beta | doing |'
if [ "$(printf '%s\n' "$text" | grep -c 'done')" -ne 1 ]; then
  echo 'm9 acceptance: more than one cell changed' >&2
  exit 1
fi

echo '== privacy =='
for output in "$onboard" "$board" "$first" "$rejected" "$second" "$text"; do
  if printf '%s' "$output" | grep -Fq "$work"; then
    echo 'absolute project path leaked' >&2
    exit 1
  fi
done

echo 'm9 acceptance: PASS (offline, synthetic profile, workspace hash unchanged before approval, one cell changed after)'
