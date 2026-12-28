#!/usr/bin/env bash
# Install or remove the CORE-SMART desktop app for the current user only.
# No sudo, no system directories, no personal paths stored anywhere.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
bin_dir="${XDG_BIN_HOME:-$HOME/.local/bin}"
app_dir="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
icon_dir="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/128x128/apps"
desktop_file="$app_dir/CORE-SMART.desktop"
desktop_name="coresmart-desktop"
launcher_name="coresmart-launch"

usage() {
  echo "usage: $0 [--uninstall]" >&2
  exit 2
}

case "${1:-}" in
  "") ;;
  --uninstall)
    rm -f "$desktop_file" "$icon_dir/$desktop_name.png" "$bin_dir/$desktop_name" "$bin_dir/$launcher_name"
    if command -v update-desktop-database >/dev/null 2>&1; then
      update-desktop-database "$app_dir" >/dev/null 2>&1 || true
    fi
    echo "CORE-SMART removed from this user's launcher"
    exit 0
    ;;
  *) usage ;;
esac

source_binary="${CORESMART_BINARY:-$repo/target/release/coresmart-desktop}"
source_icon="${CORESMART_ICON:-$repo/apps/desktop/src-tauri/icons/128x128.png}"
if [ ! -x "$source_binary" ]; then
  echo "release binary not found; build it first:" >&2
  echo "  cargo build --release -p coresmart-desktop" >&2
  exit 1
fi
if [ ! -f "$source_icon" ]; then
  echo "desktop icon not found: ${source_icon##*/}" >&2
  exit 1
fi

mkdir -p "$bin_dir" "$app_dir" "$icon_dir"

# The copy in the launcher is the version the user opens, so replacing it
# retires a version. Archive that copy first, and keep only the newest
# ${CORESMART_ARCHIVE_KEEP:-5}; an identical binary is the same version and is
# not archived again.
archive_dir="${CORESMART_ARCHIVE_DIR:-${XDG_DATA_HOME:-$HOME/.local/share}/coresmart-archives}"
archive_keep="${CORESMART_ARCHIVE_KEEP:-5}"
case "$archive_keep" in '' | *[!0-9]*) archive_keep=5 ;; esac
if [ -x "$bin_dir/$desktop_name" ] && ! cmp -s "$source_binary" "$bin_dir/$desktop_name"; then
  mkdir -p "$archive_dir"
  stamp=$(date +%Y%m%d-%H%M%S)
  archive="$archive_dir/$desktop_name.$stamp"
  suffix=2
  while [ -e "$archive" ]; do
    archive="$archive_dir/$desktop_name.$stamp-$suffix"
    suffix=$((suffix + 1))
  done
  cp -p "$bin_dir/$desktop_name" "$archive"
  echo "previous version archived: $archive"
fi

install -m 755 "$source_binary" "$bin_dir/$desktop_name"
install -m 644 "$source_icon" "$icon_dir/$desktop_name.png"

# Event-driven sync: opening CORE-SMART from the menu triggers a bounded sync
# with the approved GitHub latest before starting the installed binary.
cat > "$bin_dir/$launcher_name" <<LAUNCH
#!/usr/bin/env bash
set -uo pipefail
binary="$bin_dir/$desktop_name"
sync_script="$repo/scripts/sync-local-from-github.sh"
if [ -x "\$sync_script" ]; then
  CORESMART_REPO="$repo" timeout "\${CORESMART_LAUNCH_SYNC_TIMEOUT:-10}s" "\$sync_script" >/dev/null 2>&1 || true
fi
exec "\$binary" "\$@"
LAUNCH
chmod 755 "$bin_dir/$launcher_name"

cat > "$desktop_file" <<DESKTOP
[Desktop Entry]
Type=Application
Version=1.0
Name=CORE-SMART
Comment=Local-first command center for structured project work
Exec=$launcher_name
Icon=$desktop_name
Terminal=false
Categories=Office;Productivity;
Keywords=project;markdown;board;
DESKTOP

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$app_dir" >/dev/null 2>&1 || true
fi

# Newest archives first; everything past the keep count is an old version.
if [ -d "$archive_dir" ] && [ "$archive_keep" -gt 0 ]; then
  find "$archive_dir" -maxdepth 1 -type f \
    \( -name "$desktop_name" -o -name "$desktop_name.*" \) -printf '%T@\t%p\n' \
    | sort -rn -k1,1 \
    | cut -f2- \
    | tail -n +"$((archive_keep + 1))" \
    | while IFS= read -r old; do rm -f -- "$old"; done
fi

echo "CORE-SMART installed for this user: $bin_dir/$desktop_name"
echo "Launch it from the application menu (super key, then type CORE-SMART)."
