# Third-party notices

## Mystify / rust-glass

The experimental glass shader in this directory adapts optical and geometric ideas from:

- Repository: https://github.com/Angelydapeely56/Mystify
- Vendored renderer: https://github.com/Angelydapeely56/Mystify/tree/main/vendor/rust-glass
- Relevant source files: `vendor/rust-glass/src/gpu/common.wgsl` and `vendor/rust-glass/src/gpu/glass.wgsl`
- Mystify project license: MIT
- Vendored rust-glass MIT notice: copyright (c) 2026 Mohammad Amara

The adapted portions are the continuous squircle signed-distance field, the quarter-circle bevel/lens profile, and the directional rim-lighting approach. Silverglass does not copy the full rust-glass renderer or its WGPU pipeline.

MIT license notice:

Copyright (c) 2026 Mystify contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.

## Discord-Rice wallpaper sampling

The 13-tap wallpaper sampler is adapted from Discord-Rice by Plyxen:
https://github.com/Plyxen/discord-rice

Discord-Rice is GPL-3.0-or-later. Silverglass preserves this attribution; consult the upstream license before redistributing a combined derivative. The sampler is kept as a small isolated function and is not copied into the Mystify-derived material routines.
