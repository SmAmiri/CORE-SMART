#!/usr/bin/env bash
# Sync a local CORE-SMART checkout with GitHub main and install the GitHub
# `latest` release (the verified build of main) as the menu application.
#
# It never installs an unverified commit: the release COMMIT asset must equal
# the current origin/main SHA, and the AppImage must match its SHA-256 asset.
# The previous menu binary is archived by scripts/install-desktop-local.sh.
set -euo pipefail

log() { printf 'coresmart-sync: %s\n' "$*"; }

repo="${CORESMART_REPO:-$(cd "$(dirname "$0")/.." && pwd)}"
bin_dir="${XDG_BIN_HOME:-$HOME/.local/bin}"
installed_bin="$bin_dir/coresmart-desktop"
data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
state_dir="${CORESMART_SYNC_STATE_DIR:-$data_home/coresmart-sync}"
release_base="${CORESMART_RELEASE_BASE:-https://github.com/SmAmiri/CORE-SMART/releases/download/latest}"

mkdir -p "$state_dir"

# Syncs can be triggered by different events at the same time (session start,
# opening the app, a local publish); serialize them instead of overlapping.
exec 9>"$state_dir/sync.lock"
if ! flock -w 60 9; then
  log "another sync is still running; skipping"
  exit 0
fi

if [ ! -e "$repo/.git" ]; then
  echo "coresmart-sync: repository not found at $repo" >&2
  exit 1
fi

# 1. Keep the checkout on origin/main when it is safe (clean tracked tree).
if ! git -C "$repo" fetch origin main --quiet; then
  echo "coresmart-sync: could not fetch origin/main" >&2
  exit 1
fi
main_sha=$(git -C "$repo" rev-parse origin/main)
if [ -z "$(git -C "$repo" status --porcelain --untracked-files=no)" ]; then
  current_branch=$(git -C "$repo" symbolic-ref --short HEAD 2>/dev/null || echo "")
  if [ "$current_branch" = "main" ]; then
    if git -C "$repo" merge-base --is-ancestor HEAD origin/main; then
      git -C "$repo" merge --ff-only origin/main --quiet
      log "repository is on main at ${main_sha:0:7}"
    else
      log "local main has commits not on origin/main; leaving it untouched (only syncing the app binary)"
    fi
  else
    log "repository is on '${current_branch:-detached}', not main; leaving it untouched (only syncing the app binary)"
  fi
else
  log "repository has uncommitted tracked changes; leaving it untouched (only syncing the app binary)"
fi

# 2. Read the fixed latest release metadata.
tmp=$(mktemp -d "$state_dir/tmp.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

if ! curl -fsSL --retry 3 --retry-delay 2 "$release_base/COMMIT" -o "$tmp/COMMIT"; then
  log "no latest release yet at $release_base"
  exit 0
fi
release_sha=$(tr -d '[:space:]' < "$tmp/COMMIT")
if ! printf '%s' "$release_sha" | grep -Eq '^[0-9a-f]{40}$'; then
  echo "coresmart-sync: invalid COMMIT asset from latest release" >&2
  exit 1
fi

if [ "$release_sha" != "$main_sha" ]; then
  log "main is ${main_sha:0:7} but latest release is ${release_sha:0:7}; waiting for CI/Release latest"
  exit 0
fi

if [ -x "$installed_bin" ] && [ -f "$state_dir/installed-commit" ] \
  && [ "$(tr -d '[:space:]' < "$state_dir/installed-commit")" = "$release_sha" ]; then
  log "already at ${release_sha:0:7}"
  exit 0
fi

# 3. Download, verify and install the release binary.
log "downloading CORE-SMART ${release_sha:0:7} from GitHub latest"
curl -fsSL --retry 3 --retry-delay 2 \
  "$release_base/CORE-SMART-linux-x86_64.AppImage" \
  -o "$tmp/CORE-SMART-linux-x86_64.AppImage"
curl -fsSL --retry 3 --retry-delay 2 \
  "$release_base/CORE-SMART-linux-x86_64.AppImage.sha256" \
  -o "$tmp/CORE-SMART-linux-x86_64.AppImage.sha256"
(cd "$tmp" && sha256sum -c CORE-SMART-linux-x86_64.AppImage.sha256)
chmod +x "$tmp/CORE-SMART-linux-x86_64.AppImage"

# AppImage runtime sanity check (does not launch the GUI or need FUSE).
if ! "$tmp/CORE-SMART-linux-x86_64.AppImage" --appimage-offset >/dev/null 2>&1; then
  echo "coresmart-sync: downloaded AppImage failed its runtime sanity check" >&2
  exit 1
fi

CORESMART_BINARY="$tmp/CORE-SMART-linux-x86_64.AppImage" \
  "$repo/scripts/install-desktop-local.sh"
printf '%s\n' "$release_sha" > "$state_dir/installed-commit"
log "installed GitHub latest ${release_sha:0:7} into $installed_bin"
