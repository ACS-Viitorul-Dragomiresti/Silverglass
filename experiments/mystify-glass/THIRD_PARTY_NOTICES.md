# Third-party notices

## Mystify / rust-glass

The experimental glass shader in this directory adapts optical and geometric ideas from:

- Repository: https://github.com/Angelydapeely56/Mystify
- Vendored renderer: https://github.com/Angelydapeely56/Mystify/tree/main/vendor/rust-glass
- Relevant source files: `vendor/rust-glass/src/gpu/common.wgsl` and `vendor/rust-glass/src/gpu/glass.wgsl`
- Mystify project license: MIT
- Vendored rust-glass MIT notice: copyright (c) 2026 Mohammad Amara

The adapted portions are the continuous squircle signed-distance field, the quarter-circle bevel/lens profile, and the directional rim-lighting approach. Silverglass does not copy the full rust-glass renderer or its WGPU pipeline.

Full license texts are preserved in `LICENSES/Mystify-MIT.txt` and
`LICENSES/rust-glass-MIT.txt`. The two copyright notices are retained there.

## Discord-Rice wallpaper sampling

The 13-tap wallpaper sampler is adapted from Discord-Rice by Plyxen:
https://github.com/Plyxen/discord-rice

Discord-Rice is GPL-3.0-or-later. Its complete license is preserved at
`LICENSES/Discord-Rice-GPL-3.0.txt`. The sampler is kept as a small isolated
function and is not copied into the Mystify-derived material routines. A
combined derivative distribution must comply with the applicable GPL terms.
