# Adobe Fireworks CS6 vs. FireCraft — Tool-by-Tool Parity Audit

**Date:** 2026-12-23  
**Branch / Worktree:** `feat/cs6-filters-gradients-ux-audit` (`C:\Repos\FireCraft-wt-ux-polish`)  
**Fireworks CS6 Evidence:** Live desktop computer-use captures of `*Untitled-1.fw.png` (`hwnd=656600`):
- Document view + Layers/Styles/Optimize panels (`9e2e917f-2f63-4252-8914-73785a4a0a82.jpg`)
- Path object selected + Properties Inspector showing `Inner Glow`, `Solid Shadow...`, `Edit Stroke`, Fill/Stroke textures (`3c6bfed4-4208-470c-b5e9-382a48133b4f.jpg`)
- `Edit Stroke` 3-tab dialog UIA tree (`Options`, `Shape`, `Sensitivity`) (`dcfaa7c2-cb10-453c-90a0-ee3074e92bc9.jpg`)  
**FireCraft Evidence:** Live browser session (`https://aliasfoxkde.github.io/FireCraft/app/`), user side-by-side screenshots, and unit tests in `C:\Repos\FireCraft-wt-ux-polish`.

---

## Scoring Rubric (0–10 per item)

- **10** — Full CS6 parity: behavior, layout, alignment, keyboard/double-click ergonomics, and `.fw.png` round-trip verified.
- **7–9** — Works well; minor visual polish, spacing, or secondary option gap vs. CS6.
- **4–6** — Functional but noticeably inconsistent, cramped, or missing key CS6 controls/interactions.
- **1–3** — Broken, misleading, or severely misaligned.
- **0** — Missing / non-functional.

---

## 1. Priority Defects Identified & Status

| # | Area | CS6 Reference Behavior | FireCraft Status (Before Fix) | Score (Before → After) | Status |
|---|---|---|---|---|---|
| 1 | **Solid Shadow Live Filter** | Distinct `Solid Shadow...` entry in Filters box with `✓ ⓘ` and crisp zero-blur shadow. | Menu button added `LiveEffect::DropShadow` with `blur: 0.0` (labeled `Drop Shadow`). Flattened raster export also skipped `SolidShadow`. | **1 → 8** | **Fixed** (`doc/effects.rs`, `canvas.rs`, `formats.rs`, `formats/raster_effects.rs`, `properties.rs`, round-trip test passing) |
| 2 | **Filter Editing UX** | Double-click / click `ⓘ` opens Properties dialog with Preview & parameters. | Gear button (`⚙`) opened a cramped nested menu; no double-click dialog. | **4 → 7** | **Fixed** (double-click row opens floating `{Filter} Properties` window with `Preview`, `OK`, Escape) |
| 3 | **Fill Texture Clipping** | Fill texture (`Grain`, `Grid`, `Dots`, etc.) is clipped strictly inside the vector shape boundary. | Clipped only to axis-aligned bounding box `bounds`, bleeding into the square corners of skewed/rotated shapes. | **2 → 8** | **Fixed** (`TextureClip` for `Rect`, `Ellipse`, `Polygon` scanlines) |
| 4 | **Grid Fill Texture** | Balanced, subtle drafting grid. | Uniform heavy square lines. | **4 → 7** | **Fixed** (minor `0.75px`/45% alpha + every-4th major `1.0px`/75% alpha) |
| 5 | **Layers Panel Eye/Lock Alignment** | Eye & Lock stay pinned in fixed left columns for **all** rows (layers & child objects); only thumbnail+name indent. | Child object rows indented Eye/Lock by `LAYERS_ICON_W`, breaking column alignment. Header icons shifted left relative to list frame. | **3 → 8** | **Fixed** (`panels/tabs.rs`, `9/9` tests passing) |
| 6 | **Dock Tab Bar Overflow (`3ehavior:`)** | Tab labels never clip on both sides; overflow handles narrow docks cleanly. | `max_visible = tabs_area_w / 42.0` squeezed 4 tabs into ~48px, clipping `Behaviors` into `3ehavior:`. | **3 → 8** | **Fixed** (`64px` minimum tab width threshold in `panels/mod.rs`) |
| 7 | **Gradient Stop Color Picker Stacking** | Double-clicking a stop opens its color picker cleanly without obscuring the gradient bar. | Inline HSV wheel expanded the popover to `430px+`, flipping upward directly over the Gradient editor. | **4 → 6** | **Partial** (double-click stop now opens color picker; side-by-side layout refactor queued next) |
| 8 | **Edit Stroke Dialog** | 3-tab dialog (`Options`, `Shape`, `Sensitivity`) with Ink amount, Spacing, Flow rate, Build-up, Texture, Edge texture, Edge effect, Tips, Variation, Dash. | Basic inline stroke controls only; no full 3-tab Edit Stroke modal. | **4 → 4** | **Queued** (full UIA control inventory captured above) |
| 9 | **`.fw.png` Compatibility** | Native editable Fireworks PNG (`mkTS` chunk) round-trip. | `SolidShadow` wasn't tested or rasterized on flattened export. | **6 → 8** | **Improved** (`fw_png_round_trips_solid_shadow_and_textures` passing) |

---

## 2. Complete Tool-by-Tool Checklist (All 47 FireCraft `Tool` Variants vs. CS6)

| Category | Tool | Present in CS6 | FireCraft Enum | Checklist Status | Score | Notes |
|---|---|---|---|---|---|---|
| Select | Pointer | Yes | `Tool::Select` | `[x]` Audited | 7/10 | Selection works; verify transform handle parity |
| Select | Subselection | Yes | `Tool::Subselect` | `[ ]` Pending live test | — | Verify Bezier handle dragging |
| Select | Scale / Transform | Yes | `Tool::Scale` | `[ ]` Pending live test | — | Verify pivot & corner scaling |
| Select | Mirror | No (plugin/menu) | `Tool::Mirror` | `[ ]` Pending live test | — | |
| Select | Skew | Yes | `Tool::Skew` | `[ ]` Pending live test | — | |
| Select | Distort | Yes | `Tool::Distort` | `[ ]` Pending live test | — | |
| Select | 9-Slice Scaling | Yes | `Tool::NineSlice` | `[ ]` Pending live test | — | |
| Select | Crop | Yes | `Tool::Crop` | `[ ]` Pending live test | — | |
| Bitmap | Marquee Select | Yes | `Tool::Marquee` | `[ ]` Pending live test | — | |
| Bitmap | Oval Marquee | Yes | `Tool::OvalMarquee` | `[ ]` Pending live test | — | |
| Bitmap | Lasso | Yes | `Tool::Lasso` | `[ ]` Pending live test | — | |
| Bitmap | Polygon Lasso | Yes | `Tool::PolygonLasso` | `[ ]` Pending live test | — | |
| Bitmap | Magic Wand | Yes | `Tool::Wand` | `[ ]` Pending live test | — | |
| Bitmap | Brush | Yes | `Tool::Brush` | `[ ]` Pending live test | — | |
| Bitmap | Pencil | Yes | `Tool::Pencil` | `[ ]` Pending live test | — | |
| Bitmap | Eraser | Yes | `Tool::Eraser` | `[ ]` Pending live test | — | |
| Bitmap | Blur | Yes | `Tool::Blur` | `[ ]` Pending live test | — | |
| Bitmap | Sharpen | Yes | `Tool::Sharpen` | `[ ]` Pending live test | — | |
| Bitmap | Dodge | Yes | `Tool::Dodge` | `[ ]` Pending live test | — | |
| Bitmap | Burn | Yes | `Tool::Burn` | `[ ]` Pending live test | — | |
| Bitmap | Rubber Stamp | Yes | `Tool::Stamp` | `[ ]` Pending live test | — | |
| Bitmap | Smudge | Yes | `Tool::Smudge` | `[ ]` Pending live test | — | |
| Bitmap | Replace Color | Yes | `Tool::ReplaceColor` | `[ ]` Pending live test | — | |
| Bitmap | Red Eye Removal | Yes | `Tool::RedEye` | `[ ]` Pending live test | — | |
| Vector | Line | Yes | `Tool::Line` | `[ ]` Pending live test | — | |
| Vector | Rectangle | Yes | `Tool::Rectangle` | `[x]` Audited | 7/10 | Shape rendering & texture clip fixed |
| Vector | Rounded Rectangle | Yes | `Tool::RoundedRect` | `[x]` Audited | 8/10 | Corner radius texture clip fixed |
| Vector | Ellipse | Yes | `Tool::Ellipse` | `[x]` Audited | 8/10 | Ellipse texture clip fixed |
| Vector | Polygon | Yes | `Tool::Polygon` | `[x]` Audited | 8/10 | Polygon scanline texture clip fixed |
| Vector | Star | Yes | `Tool::Star` | `[ ]` Pending live test | — | |
| Vector | Pen | Yes | `Tool::Path` | `[ ]` Pending live test | — | |
| Vector | Vector Path | Yes | `Tool::VectorPath` | `[ ]` Pending live test | — | |
| Vector | Redraw Path | Yes | `Tool::RedrawPath` | `[ ]` Pending live test | — | |
| Vector | Freeform | Yes | `Tool::Freeform` | `[ ]` Pending live test | — | |
| Vector | Reshape Area | Yes | `Tool::ReshapeArea` | `[ ]` Pending live test | — | |
| Vector | Path Scrubber (Additive) | Yes | `Tool::PathScrubberAdd` | `[ ]` Pending live test | — | |
| Vector | Path Scrubber (Subtractive) | Yes | `Tool::PathScrubberSub` | `[ ]` Pending live test | — | |
| Vector | Knife | Yes | `Tool::Knife` | `[ ]` Pending live test | — | |
| Vector | Text | Yes | `Tool::Text` | `[ ]` Pending live test | — | |
| Web | Slice | Yes | `Tool::Slice` | `[ ]` Pending live test | — | |
| Web | Hotspot | Yes | `Tool::Hotspot` | `[ ]` Pending live test | — | |
| Colors | Color Picker | Yes | `Tool::Picker` | `[ ]` Pending live test | — | |
| Colors | Paint Bucket | Yes | `Tool::Fill` | `[ ]` Pending live test | — | |
| Colors | Gradient | Yes | `Tool::Gradient` | `[x]` Audited | 5/10 | Popover stacking needs side-by-side layout |
| View | Hand | Yes | `Tool::Hand` | `[ ]` Pending live test | — | |
| View | Zoom | Yes | `Tool::Zoom` | `[ ]` Pending live test | — | |
| View | Fit in Window | Yes | `Tool::Fit` | `[ ]` Pending live test | — | |

---

## 3. Panel & Window Audit

| Panel | CS6 Dock Group | Score | Key Gaps / Action Items |
|---|---|---|---|
| **Properties** | Bottom | 7/10 | `SolidShadow` & double-click filter dialog fixed. Normalize fixed `242px` Filters well width; add `Edit Stroke` 3-tab modal. |
| **Layers** | Right #2 | 8/10 | Eye/Lock alignment, header offset, and Blend/Opacity spacing fixed. Optional next pass: consolidate footer into single CS6 icon row with `State 1` label. |
| **Styles / Color Palette / Swatches / Color Mixer** | Right #3 | 6/10 | Live browser confirmed 3rd row of `Dark Chrome Styles` thumbnails clips above `Copy | Paste | + New` footer bar. |
| **Optimize / History / Info** | Right #1 | 6/10 | Live browser confirmed `Palette:`/`Matte:` small-font kerning/glyph rendering looks cramped; History lacks CS6 left drag scrubber and logs both Solid Shadow & Drop Shadow generically as `Add Live Filter`. |
| **Pages / States** | Right #2 | 7/10 | Live browser confirmed Pages (`01 Page 1`) and States (`01 State 1 (2)`, `7 /100s`, Onion/Tween/Ease) are functional and uncluttered. |
| **Align / Path / Auto Shape / Image Editing / URL / Behaviors / Libraries** | Right #4 | 8/10 | Live browser confirmed `Align` has no clipping/overlap; tab overflow clipping fixed (`64px` min tab width). |

---

## 4. Additional Live Browser Findings (`https://aliasfoxkde.github.io/FireCraft/app/`, 1280×800)

Verified by the integrated `browser` subagent (`final_step_185.png`):

1. **Confirmed live bugs (already fixed in this worktree):**
   - Clicking `Solid Shadow` adds `Drop Shadow` and logs `Added Live Filter: Drop Shadow`.
   - Child `Rectangle` row indents Eye and Lock icons rightward in the Layers panel.
2. **New live bugs fixed in this pass (`app/src/panels/tools.rs`):**
   - **`Hotspot (1 tools)` grammar bug** → fixed singular/plural formatting (`1 tool` vs. `N tools`).
   - **Duplicate `Pencil (B)` tooltip** → clarified as `Pencil (B — cycles with Brush)`.
3. **New live bugs queued for next pass:**
   - **Tools panel vertical overflow at `1280×800`:** `Colors` clips at bottom; `View`, `CODE`, and `AI` require scrolling.
   - **Dropdown `Escape` handling:** Pressing `Escape` with Blend Mode dropdown open switches active tool to `Pointer` instead of closing the dropdown.
   - **Properties `Shadow and Glow` submenu overlap:** Extends rightward out of Properties over `Behaviors` / `Styles`; Drop Shadow `⚙` popover overlaps the `Styles` footer bar.
   - **Gradient editor & Color Picker stacking:** Stop color picker covers ~80% of the Gradient editor popover; Gradient editor bottom edge slightly overlaps `Properties | Symbol Properties | Extensions` tab bar.
   - **Styles panel clipping:** 3rd row of `Dark Chrome Styles` clips slightly above `Copy | Paste | + New`.
   - **Optimize panel font hinting:** `Palette:` / `Matte:` `tt` glyphs look merged at small UI scale.
   - **History logging:** Both `Solid Shadow` and `Drop Shadow` log generically as `Add Live Filter` instead of naming the specific filter.
