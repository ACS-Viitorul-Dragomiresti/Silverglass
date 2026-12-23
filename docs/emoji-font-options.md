# Emoji font options

## Apple Color Emoji

Apple Color Emoji is proprietary Apple software. Silverglass will not bundle, extract or redistribute Apple's font binaries. A theme CSS file cannot legally turn a macOS system font into a redistributable theme asset.

## Best open alternative

[Microsoft Fluent Emoji](https://github.com/microsoft/fluentui-emoji) is MIT-licensed artwork and has a dimensional, colourful style that is closer to the polished look requested than flat Twemoji-style artwork.

A community webfont build provides `FluentEmojiColor.ttf`, but the complete font is about 88 MB. Sunbird's theme-local font loader rejects individual files above 64 MiB, and the theme's `@font-face` support only remaps Discord's main and monospace font families. It does not configure Unicode emoji fallback.

The workable route is therefore a user-installed system font and a Fontconfig emoji fallback preference. That changes emoji fallback for other desktop applications too, not just Discord. It must be treated as an optional system-wide change, not as part of the theme CSS.

## Current behaviour

Silverglass keeps Figtree as Discord's main UI font. Emoji remain on the operating system's configured colour-emoji fallback until an optional system font is chosen and tested on the user's CachyOS installation.
