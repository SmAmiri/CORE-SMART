#!/usr/bin/env bash
# Offline acceptance evidence for the complete M8 search milestone.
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
mkdir -p "$work/docs" "$work/archive"

cat > "$work/review-file.md" <<'DOC'
---
title: Authentication Review
---

# Decision

A reviewable proposal about authentication failure and Persian تصمیم.

## Open questions

- [ ] open authentication follow-up
- [x] done authentication decision
DOC

cat > "$work/docs/plan_decisions.md" <<'DOC'
# Roadmap

Another authentication note with hyphen and underscore in the file name.
DOC

cat > "$work/archive/old.md" <<'DOC'
deprecated flow archive token
DOC

cat > "$work/.gitignore" <<'IGNORE'
ignored.md
IGNORE

cat > "$work/ignored.md" <<'DOC'
ignoredtoken should not appear
DOC

head -c 2097153 /dev/zero | tr '\0' 'a' > "$work/large.md"

hash_tree() {
  find "$1" -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum
}
before=$(hash_tree "$work")

echo '== index build =='
CORESMART_DATA_DIR="$data" cargo run -q -p coresmart-cli -- search-build "$work"

run() { CORESMART_DATA_DIR="$data" cargo run -q -p coresmart-cli -- search -- "$1" "$work"; }

echo '== searches =='
english=$(run authentication)
echo "$english" | head -5
echo "$english" | grep -q 'hit: .*line='

persian=$(run تصمیم)
echo "$persian" | head -3
echo "$persian" | grep -q 'line='

path_hits=$(run 'path:docs authentication')
echo "$path_hits" | grep -q 'plan_decisions.md'
if echo "$path_hits" | grep -q 'review-file.md'; then echo 'path filter leaked' >&2; exit 1; fi

section_hits=$(run 'section:decision authentication')
echo "$section_hits" | grep -q 'review-file.md'

open_hits=$(run 'task:open authentication')
echo "$open_hits" | grep -q 'open authentication follow-up'

done_hits=$(run 'task:done authentication')
echo "$done_hits" | grep -q 'done authentication decision'

negative=$(run '-path:archive token')
if echo "$negative" | grep -q 'archive/old.md'; then echo 'negative filter leaked' >&2; exit 1; fi

zero=$(run nonexistenttokenzero)
echo "$zero" | grep -q 'hits=0'

echo '== privacy =='
for output in "$english" "$persian" "$path_hits" "$section_hits" "$open_hits" "$done_hits" "$negative" "$zero"; do
  if printf '%s' "$output" | grep -Fq "$work"; then
    echo 'absolute project path leaked' >&2
    exit 1
  fi
done

after=$(hash_tree "$work")
if [ "$before" != "$after" ]; then
  echo 'm8 acceptance: workspace changed' >&2
  exit 1
fi

echo 'm8 acceptance: PASS (offline, relative hits, workspace hash unchanged)'
