# Radial status compatibility notes

## Reference

- Upstream theme: https://github.com/DiscordStyles/RadialStatus
- Upstream description: status indicators are drawn as rings around avatars.
- Upstream license: MIT (see https://github.com/DiscordStyles/RadialStatus/blob/master/LICENSE.md).

## Why the BetterDiscord CSS cannot be pasted into Sunbird

The upstream stylesheet relies on selectors such as .wrapper-3t9DeA, .mask-1l8v16, foreignObject[mask*=online], and rect[fill="#43b581"]. Those are DOM class and SVG-attribute selectors.

Sunbird's Phoenix element-rule selector language is based on Discord's element-ID paths and component names. It does not support CSS classes or arbitrary attribute selectors, so those RadialStatus selectors cannot be used directly.

## Remaining implementation step

Inspect a real Phoenix avatar's component path and status SVG in DevTools. Then target the Phoenix component path with supported Sunbird selectors. Do not apply a single green ring to every avatar: online, idle, DND, offline, invisible, and streaming need their own state colors.


## What is needed to finish the ring

Send a DevTools Elements screenshot with one avatar expanded far enough to show the avatar image/container and the status element that overlaps it. Ideally show one Online avatar and one Idle or Do Not Disturb avatar. The exact Phoenix path and node type are needed before writing a status-dependent ring rule. A generic border on every Avatar would not reproduce RadialStatus correctly.
