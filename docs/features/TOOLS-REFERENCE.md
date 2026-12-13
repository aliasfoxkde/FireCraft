# FireCraft Tools Reference (All 37 Tools)

This reference documents every tool in the FireCraft three-column Tools rail, grouped by CS6 category, with exact keyboard shortcuts, implemented behavior, and honest current limitations.

> **Note:** FireCraft is actively converging onto a single canonical `app/` shell (`ADR-0133`). Tool behaviors described here reflect `plan/two-tree-editor-consolidation-2026-12`.

---

## 1. Select Group

| Tool | Shortcut | Implemented Behavior | Current Notes / Gaps |
|---|---|---|---|
| **Pointer** | `V` | Click to select top object at pointer (alpha-aware for `Bitmap` objects); drag to move (`Shift` adds to selection); drag 8-point handles to resize; drag amber diamond handles on Smart Shapes/Rects/Stars; drag gradient axis endpoints directly on canvas. | Multi-object rotation handles on arbitrary shapes are not yet exposed on canvas. |
| **Subselection** | `A` | Displays contour-hugging selection outline and individual anchor points + cubic Bézier handles for `Path` and `Line` objects; click/drag individual anchors or control handles (`Shift+Click` toggles node selection). | Converting non-path primitives (`Rect`, `Ellipse`) with **Modify → Combine Paths → Convert to Path** (`Ctrl+Shift+P`) is required before node-level editing on primitives. |
| **Scale** | `Q` | Bounding-box resize and proportional scaling across the active selection. | Skew/Distort corners remain menu/transform actions rather than free-quad corner drags. |
| **Crop** | `C` | Marquee-crop region on canvas to trim page/bitmap bounds. | — |
| **Marquee** | `M` | Rectangular pixel/object marquee selection. | — |
| **Oval Marquee** | `O` | Elliptical marquee selection. | — |
| **Lasso** | `L` | Freeform polygon/lasso selection contour. | — |
| **Magic Wand** | `W` | Contiguous color-tolerance pixel selection on bitmaps. | Tolerance tuning UI is compact in Properties. |

---

## 2. Bitmap Group

| Tool | Shortcut | Implemented Behavior | Current Notes / Gaps |
|---|---|---|---|
| **Brush** | `B` | Freehand raster painting into active/new `Bitmap` layer using current stroke color, width, and hardness. | Brush texture presets are limited compared to CS6 raster textures. |
| **Pencil** | `B` (cycle) | Crisp 1px/hard-edged pixel drawing. | — |
| **Eraser** | `E` | Alpha-preserving, featherable pixel erasing (size & feather configurable in Properties) respecting locked layers/bitmaps. | — |
| **Blur** | `R` (retouch) | Local Gaussian softening dab along pointer drag on bitmap pixels. | — |
| **Sharpen** | — | Local contrast/edge sharpening dab on bitmap pixels. | — |
| **Dodge** | — | Local exposure lightening dab on bitmap pixels. | — |
| **Burn** | — | Local exposure darkening dab on bitmap pixels. | — |
| **Rubber Stamp** | `S` | Clone-stamp sampling (`Alt+Click` source, drag to clone) on bitmaps. | — |
| **Replace Color** | `R` | Replaces sampled source color range with target color along stroke. | — |
| **Red Eye Removal** | `Y` | Desaturates/darkens red-channel highlights inside sampled eye region. | – |
| **Smudge** | – | Pulls the bitmap colour under the brush along the drag direction (samples the previous dab and paints it forward with feather/opacity). | No default shortcut; uses the brush size/feather/shape settings. |

---

## 3. Vector Group

| Tool | Shortcut | Implemented Behavior | Current Notes / Gaps |
|---|---|---|---|
| **Line** | `N` | Click-drag straight vector line segment (`Shape::Line`); endpoints editable individually with **Subselection (`A`)**. | Arrowhead end-cap presets are not yet exposed in Properties. |
| **Pen** | `P` | Click for sharp corners; click-drag for symmetric cubic Bézier handles; click first anchor to close contour; `Enter`/`Esc` finishes open path. | Asymmetric corner-handle break (`Alt+Drag` mid-placement) is edited post-placement with Subselection. |
| **Freeform** | `F` | Freehand vector stroke simplified into an editable `Shape::Path`. | — |
| **Rectangle** | `U` | Click-drag rectangle (`Shift` constrains square); corner roundness adjustable via amber diamond handle or Properties slider. | — |
| **Rounded Rectangle** | `U` (cycle) | Rectangle with initial non-zero corner radius and live amber roundness handle. | — |
| **Ellipse** | `U` (cycle) | Click-drag ellipse/circle (`Shift` constrains circle); **Convert to Path** produces an exact 4-anchor cubic Bézier loop. | — |
| **Polygon** | `U` (cycle) | Regular N-sided polygon (`3–36` sides in Properties); **Star Ratio** handle adjusts pointiness. | — |
| **Star** | `U` (cycle) | Parametric star (`param1` inner ratio, `param2` points) with live amber inner-radius handle. | — |
| **Text** | `T` | Click canvas to place & edit text inline; supports bundled + dynamic Google Fonts, size, **Bold**, **Italic**, **Underline**, **Left/Center/Right alignment**, outline stroke, and Drop Shadow. | Per-character rich-text spans (mixed fonts/colors inside a single text run) are not yet supported. |
| **Knife** | — | Drag across open paths/lines to split at the crossing point, or across closed shapes (`Ellipse`, `Rect`, `Polygon`, `Path`) to slice into two closed halves preserving smooth cubic Bézier curves. | — |

---

## 4. Web Group

| Tool | Shortcut | Implemented Behavior | Current Notes / Gaps |
|---|---|---|---|
| **Rectangle Slice** | `K` | Creates exportable `Shape::Slice` regions (`URL`, `Alt`, `Target`, per-slice `PNG32`/`PNG24`/`PNG8`/`JPEG`/`GIF` format) for HTML5/image-slice export. | Polygon slices use Hotspot shape controls rather than arbitrary slice polygons. |
| **Rectangle Hotspot** | `J` | Creates `<area>` imagemap hotspots (`Rectangle`, `Circle`, `Polygon` shape options) for HTML5 export. | — |

---

## 5. Colors Group

| Tool | Shortcut | Implemented Behavior | Current Notes / Gaps |
|---|---|---|---|
| **Eyedropper** | `I` | Samples rendered canvas color under pointer into active Fill/Stroke well. | — |
| **Paint Bucket** | `G` | Flood-fills contiguous bitmap region or applies fill to vector object under pointer. | — |
| **Gradient** | `G` (cycle) | Applies linear gradient fill and enables interactive on-canvas Start/End axis handles (`gradient_handle_points`) to control direction and coverage. | Multi-stop (>2 stops) shape gradients remain unimplemented; see [Gradients](gradients.md). |

---

## 6. View Group

| Tool | Shortcut | Implemented Behavior | Current Notes / Gaps |
|---|---|---|---|
| **Hand** | `H` | Click-drag (or hold `Space`) to scroll the canvas viewport smoothly without moving objects. | — |
| **Zoom** | `Z` | Click to zoom in (`Alt+Click` zooms out); `Ctrl+0` fits page to viewport; `Ctrl+1` resets to `100%`. | — |
| **Fit / Screen Modes** | `Ctrl+0` / `Tab` / `F11` | `Tab` / `F4` toggles full-screen canvas; `Shift+Tab` toggles right dock; `F11` toggles window fullscreen. | — |
