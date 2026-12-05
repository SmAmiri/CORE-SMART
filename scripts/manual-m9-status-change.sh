#!/usr/bin/env bash
# Manual end-to-end check of the first reviewable status change.
# Run on a git-committed copy of a real project; all arguments are supplied by
# the maintainer, so no project name or path is stored in this repository.
set -euo pipefail

if [ "$#" -lt 5 ]; then
  echo "usage: $0 <project-root> <binding> <row> <new-status> <reason>" >&2
  exit 2
fi

root="$1"
binding="$2"
row="$3"
value="$4"
reason="$5"
data_dir="${CORESMART_DATA_DIR:-CORE-SMART Data}"

echo "before: $(git -C "$root" rev-parse --short HEAD)"
coresmart --data-dir "$data_dir" inspect "$root"

# Step 1: propose only. The project must stay byte-for-byte unchanged here.
id=$(coresmart --data-dir "$data_dir" propose-status "$root" \
  --binding "$binding" --row "$row" --value "$value" --reason "$reason" \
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
