#!/usr/bin/env bash
set -euo pipefail

FONT_URL="https://raw.githubusercontent.com/tetunori/fluent-emoji-webfont/b7fc5ad4ceb3c7d665087040073d4b64490af96f/dist/FluentEmojiColor.ttf"
FONT_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/fonts"
CONF_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/fontconfig/conf.d"
FONT_PATH="$FONT_DIR/FluentEmojiColor.ttf"
CONF_PATH="$CONF_DIR/60-silverglass-fluent-emoji.conf"
TMP="$(mktemp)"
trap 'rm -f "$TMP"' EXIT

if ! command -v curl >/dev/null 2>&1 || ! command -v fc-cache >/dev/null 2>&1 || ! command -v fc-match >/dev/null 2>&1; then
  printf '%s\n' "This needs curl and Fontconfig (fc-cache, fc-match)."
  printf '%s\n' "On CachyOS, install the fontconfig package if those commands are missing."
  exit 1
fi

if [ -f "$FONT_PATH" ] && fc-scan --format '%{family}\n' "$FONT_PATH" 2>/dev/null | grep -q "Fluent Emoji Color"; then
  printf '%s\n' "Fluent Emoji Color is already installed at:"
  printf '%s\n' "$FONT_PATH"
else
  printf '%s\n' "This installs Microsoft's open-source Fluent Emoji Color as your system emoji fallback."
  printf '%s\n' "Download size: about 84 MiB. This is not Apple's proprietary emoji font."
  printf '%s' "Continue? [y/N] "
  read -r answer
  case "$answer" in y|Y|yes|YES) ;; *) printf '%s\n' "Cancelled."; exit 0 ;; esac

  curl --fail --location --retry 2 --progress-bar "$FONT_URL" --output "$TMP"
  if ! fc-scan --format '%{family}\n' "$TMP" 2>/dev/null | grep -q "Fluent Emoji Color"; then
    printf '%s\n' "Downloaded file did not identify itself as Fluent Emoji Color; refusing to install it." >&2
    exit 1
  fi
  install -Dm644 "$TMP" "$FONT_PATH"
fi

mkdir -p "$CONF_DIR"
cat > "$CONF_PATH" <<'XML'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <alias binding="strong">
    <family>emoji</family>
    <prefer>
      <family>Fluent Emoji Color</family>
      <family>Noto Color Emoji</family>
    </prefer>
  </alias>
</fontconfig>
XML

fc-cache -f "$FONT_DIR"
printf '\n%s\n' "Installed Fluent Emoji Color and set it as the preferred generic emoji font."
printf '%s\n' "Font match:"
fc-match emoji
printf '\n%s\n' "Restart Discord Phoenix to test it."
printf '%s\n' "To undo this, run: bash fonts/uninstall-fluent-emoji.sh"
