#!/usr/bin/env bash
set -euo pipefail

FONT_PATH="${XDG_DATA_HOME:-$HOME/.local/share}/fonts/FluentEmojiColor.ttf"
CONF_PATH="${XDG_CONFIG_HOME:-$HOME/.config}/fontconfig/conf.d/60-silverglass-fluent-emoji.conf"

rm -f "$FONT_PATH" "$CONF_PATH"
if command -v fc-cache >/dev/null 2>&1; then
  fc-cache -f "${XDG_DATA_HOME:-$HOME/.local/share}/fonts"
fi

printf '%s\n' "Removed the Silverglass Fluent Emoji Color font and Fontconfig preference."
printf '%s\n' "Your other installed emoji fonts were left untouched."
