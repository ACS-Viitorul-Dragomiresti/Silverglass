#!/usr/bin/env bash
set -eo pipefail

TITLE="Silverglass Updater"
BASE="https://raw.githubusercontent.com/ACS-Viitorul-Dragomiresti/Silverglass/main"
THEME_FILE="Silverglass-dev.theme.css"
SELF_PATH="$(readlink -f "$0" 2>/dev/null || printf '%s' "$0")"
DATA_HOME="$HOME/.local/share"
if [ -n "$XDG_DATA_HOME" ]; then DATA_HOME="$XDG_DATA_HOME"; fi
THEME_DIR="$DATA_HOME/sunbird/themes"

if ! command -v kdialog >/dev/null 2>&1; then
  printf '%s\n' "Silverglass Updater needs kdialog (KDE)."
  exit 1
fi
if ! command -v curl >/dev/null 2>&1; then
  kdialog --title "$TITLE" --error "curl is required. Install it with: sudo pacman -S curl"
  exit 1
fi

if [ ! -d "$THEME_DIR" ]; then
  THEME_DIR="$(kdialog --title "$TITLE" --getexistingdirectory "$DATA_HOME/sunbird" "Select your Sunbird themes folder (the folder containing .theme.css files).")" || exit 0
fi
if [ ! -d "$THEME_DIR" ]; then
  kdialog --title "$TITLE" --error "That themes folder does not exist."
  exit 1
fi

# Sunbird resolves @image files relative to its themes directory. When the
# wallpaper is absent it silently supplies a black 1x1 picture to the shader.
WALLPAPER="$THEME_DIR/Silverglass-wallpaper.jpg"
if [ ! -f "$WALLPAPER" ]; then
  SOURCE_WALLPAPER="$(kdialog --title "$TITLE" --getopenfilename "$HOME" "Images (*.jpg *.jpeg *.png *.webp)")" || exit 1
  if [ -z "$SOURCE_WALLPAPER" ] || [ ! -f "$SOURCE_WALLPAPER" ]; then
    kdialog --title "$TITLE" --error "Silverglass wallpaper was not selected. The background shader would only show black without it."
    exit 1
  fi
  install -Dm644 "$SOURCE_WALLPAPER" "$WALLPAPER"
fi
if [ ! -f "$THEME_DIR/$THEME_FILE" ]; then
  if ! kdialog --title "$TITLE" --yesno "I couldn't find $THEME_FILE in:\n$THEME_DIR\n\nInstall Silverglass Dev into this folder anyway?"; then
    exit 0
  fi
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

CHANGED=0
if ! cmp -s "$TMP/$THEME_FILE" "$THEME_DIR/$THEME_FILE"; then CHANGED=1; fi
if ! cmp -s "$TMP/silverglass-updater.sh" "$SELF_PATH"; then CHANGED=1; fi
for name in $FONT_FILES; do
  if ! cmp -s "$TMP/fonts/$name" "$THEME_DIR/fonts/$name"; then CHANGED=1; fi
done

VERSION="$(grep -m1 '@version' "$TMP/$THEME_FILE" | sed 's/.*@version //')"
if [ "$CHANGED" -eq 0 ]; then
  kdialog --title "$TITLE" --msgbox "You're already up to date.\n\n$VERSION"
else
  if ! kdialog --title "$TITLE" --yesno "A Silverglass update is available.\n\nRemote build: $VERSION\n\nInstall it now?"; then
    exit 0
  fi
  install -Dm644 "$TMP/$THEME_FILE" "$THEME_DIR/$THEME_FILE"
  mkdir -p "$THEME_DIR/fonts"
  for name in $FONT_FILES; do
    install -Dm644 "$TMP/fonts/$name" "$THEME_DIR/fonts/$name"
  done
  if [ -w "$(dirname "$SELF_PATH")" ] || [ -w "$SELF_PATH" ]; then
    install -Dm755 "$TMP/silverglass-updater.sh" "$SELF_PATH"
  fi
  kdialog --title "$TITLE" --msgbox "Silverglass was updated to $VERSION.\n\nIn Sunbird, switch to another theme and back (or reload Sunbird) to apply the updated fonts and styling. Your wallpaper file was left untouched."
fi

# Noto Color Emoji is a system fallback font, not a Discord theme asset.
# On CachyOS it is available from the official Arch Extra repository.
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
