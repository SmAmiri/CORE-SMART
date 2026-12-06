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

usage() {
  echo "usage: $0 [--uninstall]" >&2
  exit 2
}

case "${1:-}" in
  "") ;;
  --uninstall)
    rm -f "$desktop_file" "$icon_dir/$desktop_name.png" "$bin_dir/$desktop_name"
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
install -m 755 "$source_binary" "$bin_dir/$desktop_name"
install -m 644 "$source_icon" "$icon_dir/$desktop_name.png"
cat > "$desktop_file" <<'DESKTOP'
[Desktop Entry]
Type=Application
Version=1.0
Name=CORE-SMART
Comment=Local-first command center for structured project work
Exec=coresmart-desktop
Icon=coresmart-desktop
Terminal=false
Categories=Office;Productivity;
Keywords=project;markdown;board;
DESKTOP

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$app_dir" >/dev/null 2>&1 || true
fi

echo "CORE-SMART installed for this user: $bin_dir/$desktop_name"
echo "Launch it from the application menu (super key, then type CORE-SMART)."
