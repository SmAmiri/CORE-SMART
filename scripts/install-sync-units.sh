#!/usr/bin/env bash
# Install the event-driven CORE-SMART sync for the current user.
#
# There is no polling timer. Syncing the checkout and the menu app with GitHub
# main / the fixed `latest` release happens on events:
#   - user session start: coresmart-sync.service (wanted by default.target)
#   - opening CORE-SMART from the menu: coresmart-launch (installed by
#     scripts/install-desktop-local.sh)
#   - a successful local publish: scripts/publish-approved.sh
#   - manually: systemctl --user start coresmart-sync.service
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
unit_dir="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
mkdir -p "$unit_dir"

cat > "$unit_dir/coresmart-sync.service" <<EOF
[Unit]
Description=Sync CORE-SMART checkout and menu app with GitHub latest
After=network-online.target
Wants=network-online.target

[Service]
Type=oneshot
Environment=CORESMART_REPO=$repo
ExecStart=$repo/scripts/sync-local-from-github.sh
Nice=10

[Install]
WantedBy=default.target
EOF

# Retire the old polling timer; sync is event-driven now.
systemctl --user disable --now coresmart-sync.timer >/dev/null 2>&1 || true
rm -f "$unit_dir/coresmart-sync.timer"

systemctl --user daemon-reload
systemctl --user enable coresmart-sync.service
# Sync once now so the menu app is current right after installation.
systemctl --user start --no-block coresmart-sync.service || true
echo "CORE-SMART event-driven sync installed: $unit_dir/coresmart-sync.service"
