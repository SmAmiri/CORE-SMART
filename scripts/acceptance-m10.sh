#!/usr/bin/env bash
# Offline acceptance evidence for M10 front-matter status changes.
# All fixtures are synthetic; no project content or path is stored here.
set -eo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"

work=$(mktemp -d)
data=$(mktemp -d)
trap 'rm -rf "$work" "$data"' EXIT
mkdir -p "$work/notes"

cat > "$work/notes/a.md" <<'DOC'
---
title: Alpha
status: open
---
DOC
cat > "$work/notes/b.md" <<'DOC'
---
status: doing
---
DOC
cat > "$work/notes/c.md" <<'DOC'
---
status: done
---
DOC

hash_tree() {
  find "$1" -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum
}

cli() { CORESMART_DATA_DIR="$data" cargo run -q -p coresmart-cli -- "$@"; }
before=$(hash_tree "$work")

echo '== onboard and profile =='
onboard=$(cli onboard "$work")
echo "$onboard" | grep -q 'frontmatter: key=status files=3 hinted=true'
cli board-profile select "$work" --key status --glob 'notes/*.md' --title-key title
board=$(cli board "$work")
echo "$board" | grep -q 'state=valid'
echo "$board" | grep -q 'total=3'
echo "$board" | grep -q 'row=0'

echo '== propose, reject, propose again =='
first=$(cli propose-status "$work" --binding board-frontmatter --file notes/a.md \
  --value closed --reason 'acceptance review')
rejected=$(cli reject "$first" "$work")
echo "$rejected" | grep -q 'rejected'
second=$(cli propose-status "$work" --binding board-frontmatter --file notes/a.md \
  --value closed --reason 'second review')
echo "$second" | grep -qE '^01'

echo '== stale and duplicate-key refusals =='
stale="$work-stale"
data_stale="$data-stale"
mkdir -p "$stale/notes"
cp "$work/notes/a.md" "$stale/notes/a.md"
CORESMART_DATA_DIR="$data_stale" cargo run -q -p coresmart-cli -- board-profile select "$stale" \
  --key status --glob 'notes/*.md'
stale_proposal=$(CORESMART_DATA_DIR="$data_stale" cargo run -q -p coresmart-cli -- propose-status "$stale" \
  --binding board-frontmatter --file notes/a.md --value closed --reason 'stale review')
printf '%s\n' '---' 'status: changed' '---' > "$stale/notes/a.md"
set +e
CORESMART_DATA_DIR="$data_stale" cargo run -q -p coresmart-cli -- apply "$stale_proposal" "$stale" >/dev/null 2>&1
stale_code=$?
set -e
if [ "$stale_code" -ne 3 ]; then
  echo "m10 acceptance: stale apply exited $stale_code instead of 3" >&2
  exit 1
fi

duplicate="$work-duplicate"
data_duplicate="$data-duplicate"
mkdir -p "$duplicate"
cat > "$duplicate/task.md" <<'DOC'
---
status: open
status: done
---
DOC
cat > "$duplicate/coresmart.toml" <<'DOC'
schema = "coresmart/workspace@1"

[project]
name = "Synthetic"

[bindings.tasks]
kind = "frontmatter"
file = "task.md"
columns = { status = "status" }
DOC
set +e
CORESMART_DATA_DIR="$data_duplicate" cargo run -q -p coresmart-cli -- propose-status "$duplicate" \
  --binding tasks --file task.md --value closed --reason 'duplicate review' >/dev/null 2>&1
duplicate_code=$?
set -e
if [ "$duplicate_code" -ne 4 ]; then
  echo "m10 acceptance: duplicate key exited $duplicate_code instead of 4" >&2
  exit 1
fi

echo '== AI origin through MCP (offline test) =='
cargo test -q -p coresmart-mcp --test proposals ai_frontmatter_proposal_from_a_profile_carries_edit_and_reason

before_approve=$(hash_tree "$work")
if [ "$before" != "$before_approve" ]; then
  echo 'm10 acceptance: project changed before approval' >&2
  exit 1
fi

echo '== approve exactly one value line =='
cli apply "$second" "$work"
text=$(cat "$work/notes/a.md")
echo "$text" | grep -q 'status: closed'
echo "$text" | grep -q 'title: Alpha'
if [ "$(printf '%s\n' "$text" | grep -c 'closed')" -ne 1 ]; then
  echo 'm10 acceptance: more than one value changed' >&2
  exit 1
fi
if ! grep -q 'status: doing' "$work/notes/b.md" || ! grep -q 'status: done' "$work/notes/c.md"; then
  echo 'm10 acceptance: an unrelated file changed' >&2
  exit 1
fi

echo '== privacy =='
for output in "$onboard" "$board" "$first" "$rejected" "$second" "$text"; do
  if printf '%s' "$output" | grep -Fq "$work"; then
    echo 'absolute project path leaked' >&2
    exit 1
  fi
done

echo 'm10 acceptance: PASS (offline, synthetic profile, workspace hash unchanged before approval, exactly one value line changed after)'
