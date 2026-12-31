# Per-element Liquid Glass renderer requirement

## Status

Design specification only. The current Silverglass Mocha Glass theme does **not** implement in-window backdrop blur. Its `@backdrop blur` declaration asks a Wayland compositor to blur outside the whole Discord window; it cannot blur messages, images, channel lists, or other Discord content behind a panel in the same Phoenix window.

A theme-only CSS change or a normal WASM plugin cannot supply the missing GPU operation with the current Sunbird desktop APIs.

## Goal

Add a native per-element backdrop-filter primitive to Sunbird's desktop renderer so a theme can blur and tint the already-rendered Phoenix scene underneath selected containers.

The first useful target is Linux x86-64 / WGPU on KDE Wayland, with a renderer-neutral theme API so D3D and Metal can be added later.

## Proposed theme surface API

The syntax is provisional. The smallest useful first version is a blur radius:

```css
#settings-panel {
  backdrop-filter: blur(18px);
  background: rgb(30 30 46 / 16%);
  border: 1px solid rgb(203 166 247 / 24%);
  border-radius: 24px;
}
```

Later filter functions could add `saturate(165%)` and `contrast(108%)`. Refraction/displacement is a separate, optional phase; real blur is the mandatory primitive.

The parser should expose a typed property rather than silently accepting arbitrary browser CSS. Unsupported renderers must log a clear warning and fall back to the ordinary background fill.

## Renderer behaviour

For each marked glass surface:

1. Identify the glass background quad and its final screen-space bounds, clip and corner radii.
2. At the correct paint-order point, preserve the current scene contents beneath that element. It must not include elements painted later.
3. Copy only the affected bounds (with a blur-radius padding margin) into a reusable offscreen texture.
4. Downsample the region, run a separable horizontal/vertical Gaussian blur, then sample it through the same rounded-rectangle mask.
5. Composite the blurred sample, then the theme's translucent Mocha tint and normal element content.
6. Let theme rules add edge highlights and specular overlays using supported `::before` / `::after` pseudo-elements.

The crucial requirement is **paint-order correctness**. A full-window blur behind Discord, a desktop compositor blur, a static wallpaper shader, or a blur applied after the entire scene is rendered does not meet it.

## Performance and correctness constraints

- Make the effect opt-in per element.
- Use bounded, clipped regions rather than blurring the full window for every panel.
- Reuse downsampled textures and blur pipelines where possible.
- Keep the original surface content and text sharp; only the backdrop sample should blur.
- Clip the blur to the element's rounded corners.
- Handle nested/overlapping glass surfaces without sampling content that paints later.
- Provide a solid/translucent fallback for unsupported GPU backends, disabled effects, or allocation failures.
- Respect display scale and Discord zoom.
- Avoid stalling the UI thread; GPU copies and blur passes belong in the render command stream.
- Add a debug setting to outline the sampled bounds and show blur regions.

## Suggested implementation phases

### Phase 1: WGPU/Linux proof of concept

Extend the desktop renderer integration at the scene/quad level. Split the draw stream at marked glass quads, copy the current render target region, blur it using a ping-pong/downsampled texture, and composite the glass quad. Add a minimal `backdrop-filter: blur(Npx)` element rule and tests for parsing, clipping and ordering.

### Phase 2: Material controls

Add saturation/contrast adjustment, tint compositing, a directional edge/meniscus highlight and a soft specular sheen. These are styling layers above the sampled blur, not substitutes for it.

### Phase 3: Optional refraction

Add a small bounded displacement map to warp the sampled pixels near panel edges. Keep this optional and disabled by default; it costs more GPU work and is not required for the initial Liquid Glass result.

### Phase 4: Other desktop backends

Implement equivalent render-target copy and blur passes for D3D and Metal while keeping the theme syntax identical.

## Relevant Sunbird source

- [Element-rule documentation](https://github.com/sunbird-tools/sunbird/blob/main/docs/element-rules.md)
- [Element property parser](https://github.com/sunbird-tools/sunbird/blob/main/crates/themes/src/elements/props.rs)
- [Desktop element painting](https://github.com/sunbird-tools/sunbird/blob/main/crates/runtime-desktop/src/elements/paint.rs)
- [GPUI renderer draw hook and scene locator](https://github.com/sunbird-tools/sunbird/blob/main/crates/runtime-desktop/src/gpui_theme/radius.rs)
- [Renderer scene layout locator](https://github.com/sunbird-tools/sunbird/blob/main/crates/sigs/src/locate/mana_theme.rs)
- [Current whole-window Wayland blur](https://github.com/sunbird-tools/plugins/blob/main/shader-background/native/src/blur.rs)
- [Silverglass Mocha Glass theme](https://github.com/ACS-Viitorul-Dragomiresti/Silverglass/blob/feat/mocha-liquid-glass/themes/Silverglass-Mocha-Glass.theme.css)

## Acceptance test

Open a chat containing high-contrast text and a colourful image. Place a translucent rounded glass panel over the chat. The pixels visible through the panel must be visibly softened, while panel text/icons and the rest of the chat remain sharp. Move/scroll the chat behind the panel and verify the blur updates in the same frame cadence. The effect must not depend on a wallpaper image or on the desktop wallpaper being blurred.

## Repository investigation (December 31, 2026)

The source inspection confirms the relevant integration points:

- `crates/runtime-desktop/src/elements/paint.rs` hooks `paint_quad`. It can read the element path and rewrite a copied `PaintQuad`, including its fill, bounds and corner radii.
- `crates/sigs/src/locate/paint.rs` locates the four paint functions and the `PaintQuad` layout.
- `crates/runtime-desktop/src/gpui_theme/radius.rs` hooks `WgpuRenderer::draw` on Linux and locates `Scene::quads`.
- `crates/runtime-desktop/src/elements/lens.rs` demonstrates that Sunbird can re-paint a known image source in the same frame, but this is limited to the media viewer's picture; it is not a general scene backdrop API.
- `plugins/shader-background/native/src/vulkan.rs` already intercepts Vulkan window render-pass setup and draw commands, allocates GPU resources and draws a background pipeline.
- `plugins/shader-background/native/src/blur.rs` asks KWin to blur behind the whole Wayland surface. That is a separate compositor feature and cannot be repurposed as an in-window blur.

### What remains unproven

The current hooks expose scene construction and renderer entry, but they do not expose a reusable in-window snapshot texture or a supported point between arbitrary scene elements where a blur pass can be inserted. The Vulkan layer's existing background pass runs at the start of the window render pass, before Discord's own scene content; it is not a per-panel capture.

Therefore a working implementation still needs a renderer-level mechanism to preserve the scene contents at the glass element's paint-order position, blur the selected bounds, and composite the glass before later elements are drawn. A draw-entry snapshot taken after the whole frame would be too late and would blur the panel's own foreground content.

The first engineering spike should answer two questions before adding a public CSS property:

1. Can the current WGPU/Vulkan command stream be safely split or augmented at the correct point in the GPUI scene's draw order?
2. Can the layer capture and sample the current window target without violating the active render pass, synchronization, or swapchain layout rules?

Do not expose `backdrop-filter` in the theme parser until this GPU path is implemented. An accepted CSS declaration with no functioning renderer would only recreate the current misleading result.

### Access/build constraint for this work session

The connected GitHub integration can read Sunbird but has no write permission to `sunbird-tools/sunbird`, and it exposes no fork/create-repository operation. The local execution environment also cannot resolve `github.com` and has no Rust toolchain installed. The Silverglass-owned branch can hold design work, but it is not a fork of Sunbird and cannot be compiled as one. A writable fork plus a build environment is required for actual renderer patches and validation.
