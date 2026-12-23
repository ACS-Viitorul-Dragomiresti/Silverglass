# Silverglass design and implementation notes

## Visual specification

- Appearance: light, but deliberately subdued; smoky mid-grey rather than white.
- Accent: neutral silver / slate.
- Glass intensity: balanced.
- Geometry: rounded panels inspired by CreArts Slim Squircle.
- Background: original wallpaper rendered by Sunbird's shader-background plugin.
- Blur: blur the supplied wallpaper in the shader; this is not live desktop-backdrop sampling.

## Architecture

1. Wallpaper shader: use the verified Sunbird shader syntax demonstrated by Discord Rice.
2. Phoenix layout: adapt the component-specific floating-panel layout demonstrated by Midnight.
3. Color system: define Sunbird-recognized color tokens; do not rely on arbitrary browser CSS variables.
4. Surface treatment: transparent/translucent fills, subtle borders, and restrained highlights.

## Validation checklist

- [ ] Theme imports without Sunbird color/parser errors.
- [ ] Wallpaper declared by metadata loads.
- [ ] Shader compiles and renders.
- [ ] Blur and dim controls work if exposed by the theme metadata.
- [ ] Text and interactive states remain legible.
- [ ] Panels retain rounded clipping and spacing.
- [ ] No major layout regressions in chat, DMs, settings, and popouts.
