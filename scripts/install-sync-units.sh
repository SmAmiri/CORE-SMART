#!/usr/bin/env bash
# Install and start the user-level systemd timer that keeps the menu app in
# step with GitHub main and the fixed `latest` release.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
unit_dir="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
mkdir -p "$unit_dir"

cat > "$unit_dir/coresmart-sync.service" <<EOF
[Unit]
Description=CORE-SMART sync from GitHub main and latest release

[Service]
Type=oneshot
Environment=CORESMART_REPO=$repo
ExecStart=$repo/scripts/sync-local-from-github.sh
Nice=10

[Install]
WantedBy=default.target
EOF

cat > "$unit_dir/coresmart-sync.timer" <<'EOF'
[Unit]
Description=Periodically sync CORE-SMART from GitHub main and latest release

[Timer]
OnBootSec=30s
OnActiveSec=30s
OnUnitActiveSec=1min
AccuracySec=15s
Unit=coresmart-sync.service

[Install]
WantedBy=timers.target
EOF

systemctl --user daemon-reload
systemctl --user enable --now coresmart-sync.timer
systemctl --user start coresmart-sync.service || true
echo "CORE-SMART sync timer installed: $unit_dir/coresmart-sync.timer"
