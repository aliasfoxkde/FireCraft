# Adobe Fireworks CS6 vs FireCraft — 1-to-1 Parity Rubric & Sign-Off Checklist

**Source of Truth:** Adobe Fireworks CS6 (desktop reference)
**Target Under Audit:** FireCraft (`aliasfoxkde/FireCraft`, web & native desktop)
**Sign-Off Rule:** No item may be marked `SIGNED OFF` until all 5 rubric criteria pass and total score is `>= 9 / 10` with live visual and behavioral verification against Adobe Fireworks CS6.

---

## 10-Point Scoring Rubric (2 pts per dimension)

| # | Dimension | 0 pts (Fail) | 1 pt (Partial) | 2 pts (CS6-Grade) |
|---|---|---|---|---|
| **D1** | **Visual Polish, Spacing & Taste** | Cramped, misaligned, clipped, or dead voids | Usable, minor alignment/padding flaws | Crisp CS6 proportions, aligned columns, clean dark-mode hierarchy, zero clipping |
| **D2** | **CS6 Layout & Mental-Model Fidelity** | Wrong grouping or unintuitive flow | Recognizable but diverges from CS6 | Matches CS6 muscle memory (tool groups, inspector columns, row structure, flyouts) |
| **D3** | **Functional Completeness & Parameters** | Stub, no-op, or visually wrong output | Partial options or raster/canvas mismatch | Full parameter set works end-to-end on live canvas and matches PNG / `.fw.png` / SVG export |
| **D4** | **Right-Click Menus, Shortcuts & Affordances** | No context menu, broken double-click, or missing tooltips | Basic actions only | Complete right-click context menu, double-click editing, tooltips, keyboard shortcuts, undo/redo |
| **D5** | **Live Side-by-Side CS6 Verification** | Unit test only / unverified | Verified in FireCraft only | Visually and interactively verified side-by-side against Adobe Fireworks CS6 with screenshot receipt |

---

## 1. Properties Inspector, Fill, Stroke, Textures & Live Filters

| Surface / Feature | D1 | D2 | D3 | D4 | D5 | Score | Status | Notes |
|---|---:|---:|---:|---:|---:|---:|---|---|
| **Properties: Col 1 (Identity, W/H/X/Y, Lock)** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Tightened `W/H/X/Y` grid (`min_col_width(14.0)`). |
| **Properties: Col 2 (Fill, Edge, Gradient Bar)** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Aligned `Edge:`/`Texture:` (`46px`/`82px`), fixed rainbow hex stop icon and side-by-side color wheel. |
| **Properties: Fill Textures (40 Categorized + None)** | 2 | 2 | 2 | 2 | 0 | **8/10** | LIVE WEB VERIFIED | 40 procedural textures across 6 categories, GPU-textured UV mesh clipped to exact shape triangulation, adaptive dark/light luminance relief, true Transparent knockout, and matching PNG / `.fw.png` raster export (#357, #358, live verified on `d7b6dc85`). |
| **Properties: Col 3 (Stroke & Edit Stroke)** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Added `Edit Stroke` popover (Tip Size, Edge Softness, Position, Remove Stroke). |
| **Properties: Col 4 (Opacity, Blend, Filters)** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Moved `[+]` flyout and `[-]` to top row, removed per-row `x`, separated checkbox/label, fixed double-click Filter Properties, extruded `SolidShadow` 3D, expanded right-click context menu. |
| **Properties: Col 5 (Combine, Style, Transform)** | 2 | 2 | 2 | 1 | 0 | **7/10** | IN PROGRESS | Verify all 5 Combine ops and spacing side-by-side vs CS6. |

## 2. Tools Palette — All 6 CS6 Categories

| Category | Tool Group | D1 | D2 | D3 | D4 | D5 | Score | Status | Notes |
|---|---|---:|---:|---:|---:|---:|---:|---|---|
| **Select** | Pointer / Select Behind (`V`) | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Verify marquee, Shift multi-select, double-click path edit, canvas right-click menu. |
| **Select** | Subselection (`A`) | 2 | 2 | 2 | 1 | 0 | **7/10** | NEEDS CS6 VERIFY | Verify anchor/handle drag and node operations. |
| **Select** | Scale / Skew / Distort / 9-Slice (`Q`) | 2 | 2 | 1 | 1 | 0 | **6/10** | IN PROGRESS | Verify 9-Slice guides on vectors + numeric transform feedback. |
| **Select** | Crop / Export Area (`C`) | 2 | 2 | 2 | 1 | 0 | **7/10** | NEEDS CS6 VERIFY | Verify Enter/Esc commit/cancel. |
| **Bitmap** | Marquee / Oval / Lasso / Wand (`M`/`L`/`W`) | 2 | 2 | 2 | 1 | 0 | **7/10** | NEEDS CS6 VERIFY | Verify Feather, Tolerance, and marching ants. |
| **Bitmap** | Brush (Krita Dynamics & Presets) / Pencil / Eraser | 2 | 2 | 2 | 1 | 0 | **7/10** | NEEDS CS6 VERIFY | Flow/Spacing/Scatter/Angle/Roundness + 5 presets live check. |
| **Bitmap** | Retouch (Blur/Sharpen/Dodge/Burn/Smudge/Stamp/Red Eye) | 2 | 2 | 2 | 1 | 0 | **7/10** | NEEDS CS6 VERIFY | Verify live retouching on bitmap layers. |
| **Vector** | Line / Pen / Vector Path / Redraw / Shapes (`N`/`P`/`U`) | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Verify Bezier handles and live yellow smart-shape handles. |
| **Vector** | **Text Group** (`T`: Text, Vertical, Text on Path, Area) | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Ungrouped from Knife and expanded to 4 real type tools. |
| **Vector** | Freeform / Reshape Area / Path Scrubber (`O`) | 2 | 2 | 2 | 1 | 0 | **7/10** | NEEDS CS6 VERIFY | Auto-subdivides lines into editable paths. |
| **Vector** | **Knife Group** (`Y`: Knife, Freehand, Scissors, Path Eraser) | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Ungrouped from Text and expanded to 4 real vector cutting tools. |
| **Web** | Hotspot (`J`), Slice (`K`), Hide/Show Slices (`2`) | 2 | 2 | 2 | 1 | 0 | **7/10** | NEEDS CS6 VERIFY | Verify slice guides and Properties fields. |
| **Colors** | Eyedropper (`I`), Paint Bucket / Gradient (`G`) | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Verify on-canvas gradient vector handles and stop double-click. |
| **View** | Screen Modes (`F`), Hand (`H`), Zoom (`Z`) | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Verify Spacebar viewport drag, Alt-click zoom out, Fit in Window. |

## 3. Windows, Docked Panels & Right-Click Context Menus

| Panel / Window | D1 | D2 | D3 | D4 | D5 | Score | Status | Notes |
|---|---:|---:|---:|---:|---:|---:|---|---|
| **Layers / Pages / States** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Aligned Eye/Lock columns and row context menus. |
| **History** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Added right-click menu (Jump, Undo, Redo, Clear History). |
| **Document Library / Symbols** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Added double-click place + right-click menu (Place, Duplicate, Delete). |
| **CSS Properties** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Editable CSS + Gradient CSS/HTML + right-click menu (Copy CSS/HTML, Apply, Reset). |
| **Styles / Swatches / Color Mixer** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Side-by-side color picker + Swatches left/right fill/stroke. |
| **Align / Path / Optimize / Auto Shapes / Info / Chars / Image Editing / Behaviors / URL** | 2 | 2 | 2 | 1 | 0 | **7/10** | NEEDS CS6 VERIFY | Verify side-by-side layout and controls against CS6. |
| **Check for Updates & Export Dialogs** | 2 | 2 | 2 | 2 | 0 | **8/10** | NEEDS CS6 VERIFY | Fixed web `BUILD-INFO.txt` SHA update detection and exact HTTP error reporting. |
| **Symbol Properties (`Name \| Value` Grid)** | 2 | 2 | 2 | 2 | 0 | **8/10** | LIVE WEB VERIFIED | CS6 2-column striped table with editable `Instance Name` (#360, live verified on `d7b6dc85`). |
| **Extensions Tab & Store Marketplace** | 2 | 2 | 2 | 2 | 0 | **8/10** | LIVE WEB VERIFIED | Condensed bottom tab with category filter chips + centered responsive Store Marketplace (#358, #362, #363, live verified on `b63b138f`). Minor open: `Escape` focus priority (`EXT-MKT-ESC`). |
| **Markdown Editor (Split Pane)** | 2 | 2 | 2 | 2 | 0 | **8/10** | LIVE WEB VERIFIED | Full-height edit/preview, `Edit ▾` / `Insert ▾` menus, rich inline/block preview, status footer (#362, live verified on `cf7cc87c`). Minor open: `MD-01`. |
| **Notebook Editor (Split Pane)** | 2 | 2 | 2 | 2 | 0 | **8/10** | LIVE WEB VERIFIED | Color-coded status rails, `Snippets ▾`, `Run All`, `Clear Out`, per-cell controls, Output `Copy` (#362, live verified on `cf7cc87c`). |
| **Interactive Ruler Guides & Snapping** | 2 | 2 | 2 | 2 | 0 | **8/10** | LIVE WEB VERIFIED | Click/drag from top & left rulers, hover highlight & drag, drag-to-ruler delete, right-click menu (`X`/`Y`, `Center`, `Lock`, `Snap`, `Remove`, `Clear All`) (#364, live verified 7/7 on `7b7575f1`). |
| **Web Version Selector** | 2 | 2 | 2 | 2 | 0 | **8/10** | LIVE WEB VERIFIED | `v0.4.7.1 ▾` top-right selector (#358, live verified on `d7b6dc85`). |
