# Radial status: native implementation

## Status

Not implemented in the theme yet. A CSS-only imitation is not reliable in Sunbird.

## Why this needs a native plugin

The BetterDiscord RadialStatus theme identifies Discord's SVG masks and status-coloured rectangles with selectors such as `foreignObject[mask*=online]` and `rect[fill="#43b581"]`. Sunbird's Phoenix element-rule selector language does not expose DOM classes or arbitrary SVG attributes, so those selectors cannot be ported directly.

A correct implementation needs to run around Phoenix's native `mana_gpui::components::avatar::Avatar` render function.

## Intended implementation

1. Use Sunbird's native plugin API and its per-build code index.
2. Locate Phoenix's Avatar render closures and decode the avatar cell layout, including the status and size byte offsets. Never bake one Discord build's raw memory offsets into the plugin.
3. Before the original render, read the avatar's own status byte. If it has no status, leave the avatar unchanged. Otherwise suppress the small status dot and temporarily choose the closest supported inset avatar size.
4. Call the original renderer.
5. After the render, add a GPUI overlay: a circular border in the status colour, centred on the avatar element. Restore the original footprint so the ring does not enlarge or shift the row.
6. Hide the separate status dots drawn beside avatars in DM/member rows, but only where the ring is present.

The status mapping seen in the upstream reference implementation is Online, Idle, Do Not Disturb, Offline and Streaming. The plugin must validate the mapping against the running client before enabling the hook.

## Reference implementation and licensing

- [PhoeCord RadialStatus hook](https://github.com/Nanda070/phoecord/blob/main/crates/phoecord-loader/src/hooks/radial_status.rs)
- [PhoeCord avatar layout locator](https://github.com/Nanda070/phoecord/blob/main/crates/phoecord-sigs/src/table/elements.rs)
- [PhoeCord license](https://github.com/Nanda070/phoecord/blob/main/LICENSE) — GPL-3.0.

PhoeCord is a separate mod and its loader hook cannot simply be dropped into Sunbird. It is a technical reference for the avatar/status decoding and ring geometry. A Silverglass port must preserve compatible licensing and be adapted to Sunbird's native plugin ABI.

## Safety and compatibility requirements

- Only hook a closure after the running binary's structural locator reports a unique match.
- Keep the original render function and call it unchanged.
- Guard every detour against panics and invalid/unreadable avatar cells; fall back to the original avatar if anything fails.
- Unhook on plugin unload.
- If the status byte, render signature or avatar layout cannot be decoded on a Discord update, disable radial status for that build rather than guessing.
- Test chat, DMs, member list, profile popout, voice list and small avatar sizes separately.
