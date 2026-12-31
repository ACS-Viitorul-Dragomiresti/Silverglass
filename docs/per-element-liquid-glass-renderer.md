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
