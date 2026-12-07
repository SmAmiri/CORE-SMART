#!/usr/bin/env bash
# Renders the Persian and English screen fixtures and captures the images used
# by docs/PERSIAN-UX.md. Synthetic data only; no project folder is read.
#
# Requirements: the local Chromium binary (or $CHROMIUM) and the desktop
# dev dependencies. Nothing is downloaded.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
desktop="$root/apps/desktop"
out="${PERSIAN_SHOTS_OUT:-$root/docs/persian-ux}"
chromium_bin="${CHROMIUM:-$(command -v chromium || command -v chromium-browser || true)}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

if [ -z "$chromium_bin" ]; then
  echo "chromium not found; set CHROMIUM=/path/to/chromium" >&2
  exit 1
fi

mkdir -p "$out/before" "$out/after"

# The catalogue that shipped before this card: the "before" images show it.
git -C "$root" show HEAD:locales/fa/main.ftl > "$tmp/old-fa.ftl"
git -C "$root" show HEAD:apps/desktop/src/styles.css > "$tmp/old.css"

render() {
  local stage="$1"
  shift
  (cd "$desktop" && env "$@" PERSIAN_FIXTURE_OUT="$tmp/$stage-html" \
    npx vitest run src/persianScreens.test.tsx >/dev/null)
}

PERSIAN_FIXTURE_BEFORE=1
export PERSIAN_FIXTURE_OLD_FA="$tmp/old-fa.ftl"
export PERSIAN_FIXTURE_OLD_CSS="$tmp/old.css"
render before PERSIAN_FIXTURE_BEFORE=1
render after PERSIAN_FIXTURE_OLD_FA="$tmp/old-fa.ftl" "PERSIAN_FIXTURE_OLD_CSS="

shoot() {
  local html="$1" png="$2" width="$3"
  "$chromium_bin" --headless --disable-gpu --no-sandbox --hide-scrollbars \
    --force-device-scale-factor=1 --virtual-time-budget=1500 \
    --window-size="$width,1500" --screenshot="$png" "file://$html" \
    >/dev/null 2>&1
}

for stage in before after; do
  for locale in fa en; do
    [ -d "$tmp/$stage-html/$locale" ] || continue
    for width in 1280 900; do
      # Before images are evidence of the reported defects at one width only.
      if [ "$stage" = "before" ] && [ "$width" != "1280" ]; then continue; fi
      if [ "$locale" = "en" ] && [ "$width" != "1280" ]; then continue; fi
      # English is unchanged by this card: no "before" images for it.
      if [ "$stage" = "before" ] && [ "$locale" = "en" ]; then continue; fi
      for html in "$tmp/$stage-html/$locale"/*.html; do
        name="$(basename "$html" .html)"
        shoot "$html" "$out/$stage/$locale-$width-$name.png" "$width"
      done
    done
  done
done

echo "screenshots written to $out"
