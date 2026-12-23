#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "$0")" && pwd)"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
mkdir -p "$BIN_DIR" "$APP_DIR"
install -Dm755 "$SCRIPT_DIR/silverglass-updater.sh" "$BIN_DIR/silverglass-updater"

escape_exec() {
  printf '%s' "$1" | sed 's/\\/\\\\/g; s/ /\\s/g; s/"/\\"/g'
}
EXEC_PATH="$(escape_exec "$BIN_DIR/silverglass-updater")"

cat > "$APP_DIR/Silverglass-Updater.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Silverglass Updater
Comment=Check and install Silverglass updates from GitHub
Exec=$EXEC_PATH
Icon=system-software-update
Terminal=false
Categories=Utility;Settings;
StartupNotify=true
EOF
chmod 644 "$APP_DIR/Silverglass-Updater.desktop"

if command -v kbuildsycoca6 >/dev/null 2>&1; then
  kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
fi

printf '%s\n' "Installed Silverglass Updater."
printf '%s\n' "Open the KDE application launcher and search for: Silverglass Updater"
