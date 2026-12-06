#!/usr/bin/env bash
# Manual end-to-end check of a front-matter status change.
# Run on a git-committed copy of a real project; all arguments are supplied by
# the maintainer, so no project name or path is stored in this repository.
set -euo pipefail

if [ "$#" -lt 6 ]; then
  echo "usage: $0 <project-root> <file> <key> <glob> <new-status> <reason> [title-key]" >&2
  exit 2
fi

root="$1"
file="$2"
key="$3"
glob="$4"
value="$5"
reason="$6"
title_key="${7:-}"
data_dir="${CORESMART_DATA_DIR:-CORE-SMART Data}"

echo "before: $(git -C "$root" rev-parse --short HEAD)"

# Step 0: read-only discovery, then a human selection saved outside the project.
coresmart --data-dir "$data_dir" onboard "$root"
select_args=(--key "$key" --glob "$glob")
if [ -n "$title_key" ]; then
  select_args+=(--title-key "$title_key")
fi
coresmart --data-dir "$data_dir" board-profile select "$root" "${select_args[@]}"
coresmart --data-dir "$data_dir" board "$root"
git -C "$root" status --short

# Step 1: propose only. The project must stay byte-for-byte unchanged here.
id=$(coresmart --data-dir "$data_dir" propose-status "$root" \
  --binding board-frontmatter --file "$file" --value "$value" --reason "$reason" \
  --origin human)
echo "proposal: $id"
coresmart --data-dir "$data_dir" list "$root"
git -C "$root" status --short

# Step 2: review the proposal in the desktop app's Review screen. Approve or
# Reject there, or use the CLI apply below as the explicit human approval.
# There is deliberately no propose-and-apply chain in any single command.
coresmart --data-dir "$data_dir" apply "$id" "$root"

echo "after: $(git -C "$root" rev-parse --short HEAD)"
git -C "$root" status --short
git -C "$root" diff
