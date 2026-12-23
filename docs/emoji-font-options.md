# Emoji replacement in Sunbird

## What the supplied BetterDiscord theme actually does

EmojiReplace is not simply a font switch. Its Apple stylesheet imports sprite-sheet rules and large per-emoji mappings. It matches Discord's generated CSS classes and SVG asset URLs, then replaces each image with an Apple-style PNG using declarations such as `content: url(...)` and `background-image: url(...)`.

That relies on browser CSS features and Discord DOM details which Sunbird's theme engine does not expose.

## Sunbird limitations

Sunbird does not read `@import` in a theme. Its selector language has no arbitrary CSS class selectors or `[src=...]` / `[style*=...]` matching, and its supported element-rule properties do not include the image replacement operations this theme depends on. Its `content` property is text-only; it is not CSS `content: url(...)`.

Unicode emoji in Phoenix's desktop message renderer are drawn as text glyphs, while custom server emoji are image assets. A faithful Apple-provider replacement therefore needs renderer-level support or a compatible companion plugin, not a theme-only CSS rule.

## Apple artwork

Apple's emoji artwork is proprietary. Silverglass will not bundle Apple's font or image assets. The supplied EmojiReplace theme uses remote Apple-style PNG assets, but its original BetterDiscord CSS cannot be pasted into Sunbird. A separate, legally distributable asset source or user-provided assets and a renderer integration would be needed.

## Current status

Apple-style emoji replacement is **not implemented**. Fluent Emoji was previously suggested as a fallback, but it is not equivalent to Apple's artwork and is not considered completion of this feature.
