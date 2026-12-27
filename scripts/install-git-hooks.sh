#!/usr/bin/env bash
# Use the repository's tracked hooks; the pre-push hook blocks direct pushes to
# main unless scripts/publish-approved.sh has recorded explicit owner approval.
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
git -C "$repo" config core.hooksPath .githooks
chmod +x "$repo/.githooks/pre-push"
echo "git hooks installed for $repo (core.hooksPath=.githooks)"
