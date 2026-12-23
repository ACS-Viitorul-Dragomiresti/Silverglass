# Silverglass

A custom light, Liquid Glass-inspired theme for Discord Phoenix, powered by Sunbird.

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
themes/       Sunbird-importable theme files
assets/       Wallpaper and other original visual assets
docs/         Development notes, compatibility and design decisions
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

## Installation

The current experimental build is themes/Silverglass-dev.theme.css. It uses bundled Inter fonts from fonts/ (SIL OFL 1.1). Keep Silverglass-wallpaper.jpg in Sunbird's themes resource directory. Import the development theme separately from the stable theme while testing. During development, import the theme CSS through Sunbird's Themes interface and keep required image assets in Sunbird's themes resource directory, using the exact filename declared by the theme.

## License

License to be selected before public distribution. See upstream licenses before reusing any code.


## Compatibility notes

Radial avatar status rings are not implemented yet. See docs/radial-status-compatibility.md before attempting to reuse BetterDiscord CSS.
