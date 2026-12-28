# Mystify Glass experiment

This branch is an isolated renderer experiment for Silverglass. It does not modify the working `main` theme.

## Preview

Theme file: `themes/Silverglass-Mystify-test.theme.css`

Canonical WGSL: `experiments/mystify-glass/mystify-glass.wgsl`

Install the preview theme through Sunbird. Keep `Silverglass-wallpaper.jpg` in Sunbird's themes directory, as with the existing Silverglass Dev theme. Disable the old test theme before enabling this one.

## What this prototype does

- Uses Mystify-derived continuous squircle distance fields.
- Uses the bevel/lens displacement profile to shift wallpaper sampling near glass edges.
- Samples a blurred version of the theme wallpaper as the backing image.
- Adds smoky graphite tint, directional specular rims, an inner dark edge and restrained light spill.
- Draws proportional glass shells behind Silverglass's left sidebar, chat pane, optional member pane, title area and composer.
- Leaves the existing Discord controls, messages and interaction rendering to GPUI.

The shader is designed to make the floating Discord panels look like separate glass surfaces. Their foreground fills are made translucent in the preview theme so the shader shells remain visible.

## Important limitation: wallpaper is not live UI capture

Sunbird's existing `shader-background` plugin draws at the beginning of GPUI's main window pass on Linux. It samples the theme wallpaper and draws behind Discord. It does not expose a per-panel screenshot of the already-rendered Discord UI.

Therefore this is an **optical wallpaper-backed preview**, not yet true backdrop refraction of messages and controls beneath every panel. It cannot refract a message, avatar or moving UI control that is rendered later in GPUI. Getting that behavior requires deeper integration with GPUI/Vulkan's scene rendering or a separate native renderer that can safely capture panel backdrops.

Mystify's Windows-only "desktop behind the glass" capture path is not used. Only its reusable glass geometry and optical material ideas are adapted.

## Performance

This preview uses a 13-tap wallpaper blur sampler per glass surface sample. It is intentionally a first visual proof, not an optimized production pipeline. Watch frame pacing and GPU use on lower-end hardware. The next performance step would be a downsampled blur pyramid and cached region sampling, rather than increasing tap counts.

## Validation

The WGSL validator prepends a small stand-in for Sunbird's shader built-ins, parses the code with Naga, validates the module, and checks that the shader embedded in the preview theme matches the canonical WGSL file.

GitHub Actions runs it on pushes to this branch.

## Next stages

1. Validate shader syntax and install the preview theme in Sunbird.
2. Tune shell geometry, wallpaper blur, tint and rim intensity against the real Discord layout.
3. Profile shader cost and reduce sampling where needed.
4. Only then investigate a native GPUI/Vulkan path for true per-panel live backdrop capture.

No changes from this branch should be merged into `main` until the preview has been tested on the user's actual CachyOS installation.
