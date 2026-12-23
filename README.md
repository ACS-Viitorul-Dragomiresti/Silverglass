# Silverglass

A custom dark, Liquid Glass-inspired theme for Discord Phoenix, powered by Sunbird.

> **Status:** Early development. The theme is being built and tested against Discord Phoenix on CachyOS.

## Design direction

- Smoky silver-grey surfaces (not pure white)
- Neutral silver / slate accents
- Wallpaper-backed GPU shader with adjustable blur and dimming
- Frosted, translucent interface panels
- Floating panel layout with rounded, squircle-inspired corners
- Readable dark typography and restrained highlights

## Technical foundations

Silverglass is an original theme. The following projects are used as technical references:

- [Discord Rice](https://github.com/Plyxen/discord-rice) — Sunbird wallpaper shader and transparency implementation.
- [Midnight for Discord Phoenix](https://github.com/refact0r/midnight-discord) — adapted Phoenix component layout, panel geometry, spacing, and semantic tokens (MIT notice in licenses/).
- [CreArts](https://github.com/Fractyre/CreArts-Discord) — visual inspiration for rounded geometry only.

Any reused code must comply with its original project's license and attribution requirements. Silverglass will not bundle upstream theme files wholesale.

## Repository layout

```text
themes/       Sunbird-importable theme files and bundled Figtree fonts
assets/       Wallpaper and other original visual assets
docs/         Development notes, compatibility and design decisions
radial-status/ Native Sunbird plugin and Linux build sources
```

## Compatibility

Target: Discord Phoenix + Sunbird on Linux (initial testing on CachyOS).

Sunbird's theme parser and supported element rules differ from browser-based Discord theming systems. Compatibility must be verified in Phoenix; ordinary BetterDiscord/Vencord CSS is not assumed to work.

## Development plan

1. Establish a known-good Sunbird color and metadata baseline.
2. Integrate and verify the Discord Rice-style wallpaper shader.
3. Adapt Midnight's floating-panel layout to Silverglass's palette.
4. Refine translucency, highlights, corner geometry, and spacing.
5. Test across chat, DMs, settings, popouts, and different window sizes.
6. Determine the exact Sunbird-supported integration path for status rings and emoji artwork.

## Installation

The current experimental build is themes/Silverglass-dev.theme.css. Copy that file and the contents of themes/fonts/ into Sunbird's themes resource directory so the fonts/ folder sits beside the theme CSS. Keep Silverglass-wallpaper.jpg in the same directory. Then import Silverglass-dev.theme.css through Sunbird's Themes interface and enable Silverglass Dev. This is a development build, not a release.

## License

The theme includes a GPL-3.0-or-later shader adaptation and preserves Midnight's MIT notice in licenses/Midnight-MIT.txt. Bundled Figtree font files are separately licensed under SIL OFL 1.1 in themes/fonts/OFL-Figtree.txt.


## RadialStatus

The native library and WASM wrapper compile and package successfully, but the first runtime load failed on the target Discord Phoenix installation. The original wrapper hid the reason behind a generic toast. A diagnostic revision is being prepared; **the previous artifact is not a working release and should not be installed**.

A theme-only port of the BetterDiscord RadialStatus CSS is not possible with Sunbird's current selector/property subset. See [docs/radial-status-native.md](docs/radial-status-native.md).


## Current limitations

- RadialStatus is not currently working on the target Discord build. A successful compile/package does not establish runtime compatibility.
- Apple-style emoji replacement is not implemented. The provided EmojiReplace theme relies on browser CSS selectors and image replacement that Sunbird's theme engine does not support; see docs/emoji-font-options.md.
- Sunbird's element-rule CSS cannot resize Discord's native text by applying font-size to its containers. Figtree is a compact alternative to Inter. Sunbird does not expose a supported way to scale Discord's native text size through theme CSS.
