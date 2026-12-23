#!/usr/bin/env bash
set -euo pipefail

TITLE="Silverglass Updater"
BASE="https://raw.githubusercontent.com/ACS-Viitorul-Dragomiresti/Silverglass/main"
THEME_FILE="Silverglass-dev.theme.css"
SELF_PATH="$(readlink -f "$0" 2>/dev/null || printf '%s' "$0")"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
SYSTEM_THEMES="/usr/share/discord-phoenix/sunbird/themes"
USER_THEMES="$DATA_HOME/sunbird/themes"

if ! command -v kdialog >/dev/null 2>&1; then
  printf '%s\n' "Silverglass Updater needs kdialog (KDE)."
  exit 1
fi
if ! command -v curl >/dev/null 2>&1; then
  kdialog --title "$TITLE" --error "curl is required. Install it with: sudo pacman -S curl"
  exit 1
fi

# Prefer the system-wide Phoenix/Sunbird folder used by this installation.
# Allow an explicit override and fall back to a user-local Sunbird folder.
if [ -n "${SILVERGLASS_THEMES_DIR:-}" ]; then
  THEME_DIR="$SILVERGLASS_THEMES_DIR"
elif [ -d "$SYSTEM_THEMES" ]; then
  THEME_DIR="$SYSTEM_THEMES"
elif [ -d "$USER_THEMES" ]; then
  THEME_DIR="$USER_THEMES"
else
  THEME_DIR="$(kdialog --title "$TITLE" --getexistingdirectory "$HOME" "Select the Sunbird themes folder (the folder containing .theme.css files).")" || exit 0
fi
if [ ! -d "$THEME_DIR" ]; then
  kdialog --title "$TITLE" --error "That themes folder does not exist: $THEME_DIR"
  exit 1
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

download() {
  curl --fail --location --silent --show-error --retry 2 "$BASE/$1" --output "$2"
}

download "themes/$THEME_FILE" "$TMP/$THEME_FILE"
download "tools/silverglass-updater.sh" "$TMP/silverglass-updater.sh"
mkdir -p "$TMP/fonts"
FONT_FILES="Figtree-Regular.ttf Figtree-Medium.ttf Figtree-SemiBold.ttf Figtree-Bold.ttf Figtree-ExtraBold.ttf OFL-Figtree.txt"
for name in $FONT_FILES; do
  download "themes/fonts/$name" "$TMP/fonts/$name"
done

# A missing @image does not necessarily stop shader compilation: Sunbird can
# substitute a black 1x1 image. Ask for the existing wallpaper only if needed.
WALLPAPER="$THEME_DIR/Silverglass-wallpaper.jpg"
if [ ! -f "$WALLPAPER" ]; then
  SOURCE_WALLPAPER="$(kdialog --title "$TITLE" --getopenfilename "$HOME" "Images (*.jpg *.jpeg *.png)")" || exit 1
  if [ -z "$SOURCE_WALLPAPER" ] || [ ! -f "$SOURCE_WALLPAPER" ]; then
    kdialog --title "$TITLE" --error "Silverglass-wallpaper.jpg is missing. The shader cannot show your wallpaper without it."
    exit 1
  fi
  cp "$SOURCE_WALLPAPER" "$TMP/Silverglass-wallpaper.jpg"
fi

CHANGED=0
if ! cmp -s "$TMP/$THEME_FILE" "$THEME_DIR/$THEME_FILE"; then CHANGED=1; fi
if ! cmp -s "$TMP/silverglass-updater.sh" "$SELF_PATH"; then CHANGED=1; fi
for name in $FONT_FILES; do
  if ! cmp -s "$TMP/fonts/$name" "$THEME_DIR/fonts/$name"; then CHANGED=1; fi
done
if [ -f "$TMP/Silverglass-wallpaper.jpg" ]; then CHANGED=1; fi

VERSION="$(grep -m1 '@version' "$TMP/$THEME_FILE" | sed 's/.*@version //')"
if [ "$CHANGED" -eq 0 ]; then
  kdialog --title "$TITLE" --msgbox "You're already up to date.\n\n$VERSION\n\nTheme folder:\n$THEME_DIR"
  exit 0
fi

if ! kdialog --title "$TITLE" --yesno "A Silverglass update is available.\n\nBuild: $VERSION\nTheme folder: $THEME_DIR\n\nInstall the theme, fonts and updater now?"; then
  exit 0
fi

# The theme folder may be under /usr/share and require authorization. Use a
# small local helper with pkexec; only the already-downloaded files are copied.
cat > "$TMP/apply-update.sh" <<'ROOT_HELPER'
#!/usr/bin/env bash
set -euo pipefail
DEST="$1"
SRC="$2"
install -Dm644 "$SRC/Silverglass-dev.theme.css" "$DEST/Silverglass-dev.theme.css"
mkdir -p "$DEST/fonts"
for name in Figtree-Regular.ttf Figtree-Medium.ttf Figtree-SemiBold.ttf Figtree-Bold.ttf Figtree-ExtraBold.ttf OFL-Figtree.txt; do
  install -Dm644 "$SRC/fonts/$name" "$DEST/fonts/$name"
done
if [ -f "$SRC/Silverglass-wallpaper.jpg" ]; then
  install -Dm644 "$SRC/Silverglass-wallpaper.jpg" "$DEST/Silverglass-wallpaper.jpg"
fi
ROOT_HELPER
chmod 700 "$TMP/apply-update.sh"

if [ -w "$THEME_DIR" ]; then
  "$TMP/apply-update.sh" "$THEME_DIR" "$TMP"
else
  if ! command -v pkexec >/dev/null 2>&1; then
    kdialog --title "$TITLE" --error "The theme folder is protected and pkexec is unavailable. Install the update with administrator permission."
    exit 1
  fi
  pkexec "$TMP/apply-update.sh" "$THEME_DIR" "$TMP"
fi

# The updater itself lives in the user's home and does not need elevation.
if [ -w "$(dirname "$SELF_PATH")" ] || [ -w "$SELF_PATH" ]; then
  install -Dm755 "$TMP/silverglass-updater.sh" "$SELF_PATH"
fi

kdialog --title "$TITLE" --msgbox "Silverglass was updated to $VERSION.\n\nInstalled in:\n$THEME_DIR\n\nSwitch to another theme and back, or reload Sunbird. Your existing wallpaper was left untouched unless it was missing."

# Noto Color Emoji is a system fallback font, not a theme-local font face.
if command -v fc-match >/dev/null 2>&1; then
  if ! fc-match "Noto Color Emoji" 2>/dev/null | grep -qi "Noto Color Emoji"; then
    if command -v pacman >/dev/null 2>&1 && kdialog --title "$TITLE" --yesno "Noto Color Emoji isn't installed. Install the system emoji font now? This uses pacman and asks for your password."; then
      if command -v konsole >/dev/null 2>&1; then
        konsole --hold -e bash -lc 'sudo pacman -S --needed noto-fonts-emoji; echo; read -r -p "Press Enter to close this window..."'
      else
        kdialog --title "$TITLE" --msgbox "Open Konsole and run:\n\nsudo pacman -S --needed noto-fonts-emoji"
      fi
    fi
  fi
fi
