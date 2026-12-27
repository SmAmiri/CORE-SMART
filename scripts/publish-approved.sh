#!/usr/bin/env bash
# Publish user-approved changes to GitHub main, wait for CI + Release latest,
# and (by default) install the verified GitHub latest build into the menu.
#
# The script refuses to run unless the caller passes --approved; that flag is
# the explicit approval from the project owner. Never pass it before the owner
# has approved the changes and the file list shown by this script.
set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: scripts/publish-approved.sh --approved -m "commit message" [options]

Options:
  --staged-only    commit only the already staged files (default: stage all)
  --no-wait        do not wait for GitHub CI and Release latest
  --no-sync        do not run scripts/sync-local-from-github.sh afterwards
  --skip-checks    skip local checks (CI still runs them on GitHub)
  -h, --help       show this help
EOF
}

approved=0
message=""
staged_only=0
wait_release=1
sync_local=1
skip_checks=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --approved) approved=1 ;;
    -m|--message)
      [ "$#" -ge 2 ] || { echo "missing commit message" >&2; exit 2; }
      message="$2"
      shift
      ;;
    --staged-only) staged_only=1 ;;
    --no-wait) wait_release=0 ;;
    --no-sync) sync_local=0 ;;
    --skip-checks) skip_checks=1 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown option: $1" >&2; usage; exit 2 ;;
  esac
  shift
done

if [ "$approved" -ne 1 ]; then
  echo "Refusing to publish: explicit owner approval is required (--approved)." >&2
  echo "Show the change report and file list, wait for the owner's approval, then run again." >&2
  exit 2
fi
if [ -z "${message//[[:space:]]/}" ]; then
  echo "Refusing to publish: a commit message is required (-m)." >&2
  exit 2
fi

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

branch=$(git symbolic-ref --short HEAD 2>/dev/null || echo "")
if [ "$branch" != "main" ]; then
  echo "Refusing to publish: current branch is '${branch:-detached}', expected main." >&2
  exit 1
fi

echo "=== syncing with origin/main ==="
git fetch origin main
if ! git merge-base --is-ancestor HEAD origin/main; then
  echo "Local main has diverged from origin/main; reconcile before publishing." >&2
  exit 1
fi
if [ "$(git rev-parse HEAD)" != "$(git rev-parse origin/main)" ]; then
  git merge --ff-only origin/main
fi

if [ "$staged_only" -eq 0 ]; then
  git add -A
fi

if git diff --cached --quiet; then
  echo "Nothing staged to publish." >&2
  exit 1
fi

echo "=== files to publish ==="
git diff --cached --name-status

suspicious=$(git diff --cached --name-only --diff-filter=AM | while IFS= read -r file; do
  [ -n "$file" ] || continue
  case "$file" in
    *.zip|*.tar|*.tar.gz|*.tgz|*.7z|*.rar|*.AppImage|*.appimage|*.exe|*.msi|*.dmg|*.pkg|*.deb|*.rpm|*.iso|*.mhtml|*.mht|*.webarchive)
      echo "  $file (archive/binary/installer)"
      continue
      ;;
    *.log)
      echo "  $file (log file)"
      continue
      ;;
  esac
  if [ -f "$file" ]; then
    size=$(stat -c%s "$file" 2>/dev/null || echo 0)
    if [ "$size" -gt $((5 * 1024 * 1024)) ]; then
      echo "  $file ($size bytes > 5 MiB)"
    fi
  fi
done)

if [ -n "$suspicious" ]; then
  echo "Refusing to publish non-project or large files:" >&2
  printf '%s\n' "$suspicious" >&2
  echo "Move them out of the repository (for example to ~/core-smart-removed/) or unstage them." >&2
  exit 1
fi

git diff --cached --check

if [ "$skip_checks" -eq 0 ]; then
  echo "=== local checks ==="
  node scripts/i18n-check.mjs
  node scripts/check-links.mjs
  (cd apps/desktop && npm run typecheck && npm test)
  cargo fmt --all -- --check
fi

echo "=== commit ==="
git commit -m "$message"

echo "=== push to origin/main ==="
CORESMART_APPROVED=1 git push origin main

sha=$(git rev-parse HEAD)
short=$(git rev-parse --short=7 HEAD)
slug=$(git remote get-url origin | sed -E 's#^git@github.com:##; s#\.git$##; s#^https://github.com/##')
echo "published $short to $slug main"

if [ "$wait_release" -eq 1 ] && command -v gh >/dev/null 2>&1; then
  echo "=== waiting for CI on $short ==="
  ci_id=""
  for _ in $(seq 1 30); do
    ci_id=$(gh run list -R "$slug" --workflow CI --branch main --commit "$sha" --limit 10 \
      --json databaseId,headSha,url 2>/dev/null \
      | jq -r --arg sha "$sha" '.[] | select(.headSha == $sha) | .databaseId' | head -n1 || true)
    [ -n "$ci_id" ] && break
    sleep 5
  done
  if [ -z "$ci_id" ]; then
    echo "CI run for $short not found; check GitHub Actions manually." >&2
    exit 1
  fi
  if ! gh run watch "$ci_id" -R "$slug" --exit-status; then
    echo "CI failed: $short" >&2
    gh run view "$ci_id" -R "$slug" --web >/dev/null 2>&1 || true
    exit 1
  fi

  echo "=== waiting for Release latest on $short ==="
  release_id=""
  for _ in $(seq 1 30); do
    release_id=$(gh run list -R "$slug" --workflow "Release latest" --branch main --limit 20 \
      --json databaseId,headSha,url 2>/dev/null \
      | jq -r --arg sha "$sha" '.[] | select(.headSha == $sha) | .databaseId' | head -n1 || true)
    [ -n "$release_id" ] && break
    sleep 10
  done
  if [ -z "$release_id" ]; then
    echo "Release latest run for $short not found; check GitHub Actions manually." >&2
    exit 1
  fi
  if ! gh run watch "$release_id" -R "$slug" --exit-status; then
    echo "Release latest failed: $short" >&2
    exit 1
  fi
  echo "release latest updated to $sha"
fi

if [ "$sync_local" -eq 1 ] && [ "${CORESMART_SKIP_LOCAL_SYNC:-0}" != "1" ] && [ -x "$root/scripts/sync-local-from-github.sh" ]; then
  CORESMART_REPO="$root" "$root/scripts/sync-local-from-github.sh"
fi
