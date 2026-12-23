# Radial status: native implementation

## Current status

The native library builds and passes its 15 unit tests, and Sunbird successfully packages the WASM wrapper. However, the first runtime attempt on the target CachyOS/Discord Phoenix installation failed during `native::load`.

The first wrapper hid the underlying error behind a generic toast. A diagnostic revision now displays the actual `native::load` error so we can distinguish permission, download, checksum, ABI/load and avatar-locator failures. Until that is tested, **do not treat RadialStatus as working or install the previous artifact**.

## Why the BetterDiscord CSS cannot be copied into a Sunbird theme

The BetterDiscord implementation works by selecting Discord DOM classes and SVG attributes such as `.wrapper_...`, `rect[fill="#43a55a"]` and `foreignObject[mask*=mobile]`, then changing masks, clipping and SVG strokes.

Sunbird's theme engine does not have a browser DOM. Its selector language does not support those class and arbitrary attribute selectors, and its element-rule properties do not expose the SVG mask/clip-path/background-image operations used by RadialStatus. Sunbird does support limited rules and pseudo-elements, but those cannot read the user's current presence state and recolor an avatar ring accordingly.

A purely CSS theme may be able to add a static decorative outline at a known container; it cannot reproduce status-aware RadialStatus across avatar sizes and contexts.

## Intended implementation

The companion native plugin reads the avatar's presence state and draws an overlay around the original avatar. This cannot be embedded in the `.theme.css` file: Sunbird loads themes and plugins through separate systems.

1. Locate Phoenix's Avatar render paths for the running build.
2. Decode the avatar cell layout, including status and size offsets.
3. Preserve the original render call and add an overlay only after validating the layout.
4. Unhook on unload and refuse unsupported builds rather than guessing.

## Runtime debugging

The plugin wrapper now needs to report the real host error instead of replacing it with a generic toast. When the diagnostic package is ready, its toast will say whether the native library was denied, couldn't be downloaded, failed SHA-256 verification, couldn't load, or failed during avatar layout discovery.

## Reference implementation and licensing

- [PhoeCord RadialStatus hook](https://github.com/Nanda070/phoecord/blob/main/crates/phoecord-loader/src/hooks/radial_status.rs)
- [PhoeCord avatar layout locator](https://github.com/Nanda070/phoecord/blob/main/crates/phoecord-sigs/src/table/elements.rs)
- [PhoeCord license](https://github.com/Nanda070/phoecord/blob/main/LICENSE) — GPL-3.0.

PhoeCord is a technical reference, not a drop-in Sunbird plugin. Any port must preserve compatible licensing and be adapted to Sunbird's native plugin ABI.
