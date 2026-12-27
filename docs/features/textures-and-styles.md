# Fill Textures, Live Filters & Styles

FireCraft provides non-destructive fill textures, geometric edge-extruded **Solid Shadows**, alpha-masked **Drop Shadows**, live **Styles**, and parametric **Auto Shapes** modeled directly on Adobe Fireworks CS6 workflows.

![Rectangle and shape editing with live properties and fills](../media/screenshots/04-tool-rectangle.png)

## Fill textures (Object vs Global space)

Every vector fill and Smart Shape supports procedural texture overlays directly in the **Properties** inspector:

- **Texture Space (`Object` / `Global`):**
  - **Object** (default): anchors the texture to the object's own bounding box so it moves and scales with the object at every rotation angle (including `0°`).
  - **Global:** anchors the texture in document-space coordinates so adjacent objects align to a continuous surface pattern.
- **Scale (`10%–400%`):** resizes the repeating texture pattern independently of object dimensions.
- **Angle:** rotates the texture pattern orientation for perspective matching and directional grain.
- **Amount / Strength:** blends the texture subtly into solid or gradient fills.

## Live Filters & stacking order

Every vector, text, and bitmap object maintains an ordered `effects: Vec<LiveEffect>` stack. Filters evaluate in exact top-to-bottom stack order:

| Filter | Key controls | Rendering notes |
| --- | --- | --- |
| **Solid Shadow** | Distance, Angle, Color | Exact geometric edge-quad polygon extrusion — crisp edges at high zoom with no sawtooth banding or fake alpha fading on rotated/polygon shapes. |
| **Drop Shadow** | Distance, Angle, Blur, Color | Applied around the composite silhouette (including any **Solid Shadow** that precedes it in the stack). Supports alpha-masked bitmaps and text. |
| **Inner Shadow** | Distance, Blur, Color | Clipped strictly inside the object perimeter with smooth quadratic feathering. |
| **Outer / Inner Glow** | Radius, Color | Soft alpha-aware halo outside or inside the shape contour. |
| **Inner Bevel** | Width, Highlight, Shadow | Crisp 3D rim shading along rounded rects, bevels, and vector paths. |
| **Gaussian Blur** | Radius | Non-destructive softening across vector and bitmap layers. |
| **Hue / Saturation / Brightness** | Brightness, Contrast, Saturation | Live color adjustment without mutating source pixels. |

### Reordering & editing filters

- Select any filter row and click **`↑` / `↓`** (or drag **`⋮⋮`**) to reorder evaluation order.
- Click **`⚙`** to open the parameter popover with integrated color picker and eyedropper controls.
- Click **`×`** on a row (or **`-`** on the footer) to remove a filter non-destructively.

## Styles & Auto Shapes

- **Styles libraries:** Built-in packs (`Dark Chrome`, `Chrome & Metal`, `Classic Gloss`, `Shadow & Glow`, `Pastels`) apply coordinated fills, gradients, strokes, and multi-filter stacks in one click.
- **Current Document:** Captures custom styles with **`+ New Style`** and lists presets actively used on the page.
- **Smart / Auto Shapes:** Rounded Rectangle, Chamfer/Bevel Rectangle, Star, Smart Polygon, Arrow, Talk Bubble, Pie, Doughnut, Spiral, Cog/Gear, L-Shape, and Cross expose amber diamond handles for live contour adjustment without converting to raw Bézier paths.

## Related guides

- [Panels, Live Filters, Styles & Smart Shapes](PANELS-AND-EFFECTS.md)
- [Gradients](gradients.md)
- [Vector Paths](vector-paths.md)
