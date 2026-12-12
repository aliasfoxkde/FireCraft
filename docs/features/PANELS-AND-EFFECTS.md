# Panels, Live Filters, Styles & Smart Shapes Reference

---

## 1. Live Filters & Blend Modes (`Properties` Inspector)

### Live Filters Stack
Every vector, text, and bitmap object supports a non-destructive `effects: Vec<LiveEffect>` stack:

- **Drop Shadow** (`distance`, `angle_deg`, `blur`, `color`):
  - Renders alpha-masked feathered shadows for `Bitmap` (`paint_bitmap_alpha_shadow`), `Text`, `Group`, and vector silhouettes using 10-step quadratic falloff.
  - **Flatten Selection** automatically expands raster bounds to include Drop Shadow, Glow, Gaussian Blur, and stroke margins.
- **Inner Shadow** (`distance`, `blur`, `color`):
  - Renders strictly inside the shape perimeter (`StrokeKind::Inside` / clamped corner radius for `Rect`, interior contour for `Ellipse`/`Path`) with 12-step quadratic feathering.
- **Outer Glow** (`radius`, `color`, `inner: false`) & **Inner Glow** (`radius`, `color`, `inner: true`):
  - Supports alpha-aware `Bitmap` outer glow and feathered interior glow.
- **Inner Bevel** (`width`, `highlight`, `shadow`)
- **Gaussian Blur** (`radius`)
- **Hue / Saturation / Brightness** (`ColorAdjust`: `brightness`, `contrast`, `saturation`)

**Filter Stack Interactions:**
- Click a filter row to select/highlight it; click **`-`** to remove the selected filter (or the last filter if none is selected), or click **`×`** on a row.
- Drag the `⋮⋮` handle or click **`↑` / `↓`** to reorder filters in the stack.
- Click **`⚙`** on any filter row to adjust parameters in a popover.

### Live Blend Modes
Supported per-object compositing modes rendered via offscreen RGBA blending on the canvas:
`Normal`, `Multiply`, `Screen`, `Overlay`, `Darken`, `Lighten`, `Difference`.

---

## 2. Styles & Auto Shapes (Smart Shapes)

### Styles Panel
- Built-in libraries (`Dark Chrome`, `Chrome & Metal`, `Classic Gloss`, `Shadow & Glow`, `Pastels`) combine gradients, strokes, and multi-filter stacks (`Bevel + InnerGlow + DropShadow`).
- **Current Document** shows saved custom presets plus active session styles/filters used by objects in the active document.
- **`+ New Style`** captures the selected object's fill, gradient, stroke, and filter stack as a reusable preset.

### Auto Shapes (Smart Shapes)
12 parametric Auto Shapes displayed as square vector preview tiles:
`Rounded Rectangle`, `Star`, `Smart Polygon`, `Arrow`, `Talk Bubble`, `Pie`, `Doughnut`, `Spiral`, `Cog / Gear`, `Chamfer Rectangle`, `L-Shape`, `Cross`.

- Drag the amber diamond handle on the canvas (`DragKind::AdjustSmartParam`) or use the Properties sliders (`Corner`, `Sides`/`Inner`, `Sweep`/`Start`, `Hole`, `Turns`, `Ratio`, `Tail`) to regenerate geometry non-destructively.

---

## 3. Core Workspace Panels

| Panel | Purpose & Key Controls |
|---|---|
| **Layers** | Add/delete/reorder layers, toggle visibility (`👁`) & lock (`🔒`), expand object list; `Ctrl+Left/Right` cycles selection in exact Layers-panel top-to-bottom order; `Alt+Up/Down` (or `Ctrl+Up/Down`) reorders depth. |
| **Pages & States** | Multi-page document tabs (`Page 1..N`) and per-page animation States (`State 1..M`) with frame delay, onion skinning, and playback. |
| **Optimize** | Export format (`PNG32`, `PNG24`, `PNG8`, `JPEG`, `GIF`, `WebP`), quality, scale (`25%–400%`), and live file-size estimate. |
| **Find & Replace** | Centered modal (`Ctrl+F`) with Text, Name, Font, Color, and Selection Color Extraction swatches (`Fill`, `Stroke`, `Gradient Start/End`, `Live Effects`) + `Swap ⇅`. |
| **CSS Properties** | Generates live CSS3 rules (`background`, `linear-gradient`, `border`, `border-radius`, `opacity`, `box-shadow`) with one-click copy. |
| **Intelligence** | 4-tab hub: **Chat & Keys**, **Memory & RAG**, **MCP & API** (opt-in local HTTP API + `/docs` webhook tester), and **SDK Docs**. |
