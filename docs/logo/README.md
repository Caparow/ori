# Ori

Use `ori.svg` for the full logo or `ori-icon.svg` for the simplified 16–32 px icon. Both start with the light theme and switch to the dark palette when the renderer matches `prefers-color-scheme: dark`.

If your app has its own theme setting or the renderer ignores CSS media queries, choose the matching file in `light/` or `dark/`. Each folder contains both SVGs and seven transparent PNGs. The 16 and 32 px exports use the simplified artwork.

For a page that follows the system theme, embed the adaptive SVG directly.

```html
<img src="ori.svg" alt="Ori" width="128" height="128">
```
