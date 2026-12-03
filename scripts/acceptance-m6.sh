#!/usr/bin/env bash
# Automated part of the M6 release evidence, followed by a manual checklist.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"

cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
node scripts/i18n-check.mjs
node scripts/check-links.mjs

bash scripts/acceptance-m4.sh
bash scripts/acceptance-m5.sh

identity="SmAmiri|1016343+SmAmiri@users.noreply.github.com"
expected="$identity|$identity"
if git log --format='%an|%ae|%cn|%ce' | grep -v -F -x "$expected" | grep -q .; then
  echo "M6 privacy: unexpected commit identity in history" >&2
  exit 1
fi
echo "M6 privacy: all commits use the noreply identity"

deb=$(find target/release/bundle/deb -name '*.deb' -print -quit 2>/dev/null || true)
if [ -n "$deb" ]; then
  control=$(ar p "$deb" control.tar.gz | tar xzO control)
  if printf '%s\n' "$control" | grep -E -q '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}'; then
    echo "M6 privacy: email address found in deb metadata" >&2
    exit 1
  fi
  echo "M6 packages: deb metadata clean ($deb)"
else
  echo "M6 packages: no deb artifact present; build with 'npx tauri build --bundles appimage,deb'"
fi

cat <<'MANUAL'

Manual release acceptance (maintainer):
  1. Confirm every milestone gate M1-M5 is approved and the git log has no
     personal data; the local pre-rewrite tag and bundle are never pushed.
  2. Install the AppImage and the deb on a clean Linux machine, launch the
     app and open a synthetic folder: the hub works and the folder is unchanged.
  3. Confirm the deb metadata has no personal email and only expected
     runtime dependencies.
  4. Confirm the clean-machine build from a fresh clone succeeds.

Expected: both packages install and run, the published history is clean, and
release actions stay with the maintainer. The M6 gate decision belongs to the
maintainer.
MANUAL

echo "M6 acceptance (automated part): PASS"
