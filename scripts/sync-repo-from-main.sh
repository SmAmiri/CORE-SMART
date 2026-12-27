#!/usr/bin/env bash
# Bring a server (or any secondary) checkout to the exact GitHub main version.
# It never merges or overwrites uncommitted tracked work: a dirty tree stops it.
# Pass --build to also refresh frontend dependencies and build the desktop app.
set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: scripts/sync-repo-from-main.sh [--build]
EOF
}

build=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    --build) build=1 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown option: $1" >&2; usage; exit 2 ;;
  esac
  shift
done

repo="${CORESMART_REPO:-$(cd "$(dirname "$0")/.." && pwd)}"
cd "$repo"

git fetch origin main
if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  echo "Refusing to sync $repo: tracked working tree has uncommitted changes." >&2
  git status --short >&2
  exit 1
fi

current_branch=$(git symbolic-ref --short HEAD 2>/dev/null || echo "")
if [ "$current_branch" != "main" ]; then
  git switch main
fi
git merge --ff-only origin/main

if [ "$build" -eq 1 ]; then
  (cd apps/desktop && npm ci --no-audit --no-fund && npm run build)
  cargo build --release -p coresmart-desktop
fi

echo "repository synced to GitHub main $(git rev-parse --short=7 HEAD)"
