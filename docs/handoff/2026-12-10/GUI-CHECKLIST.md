# GUI & Surface Checklist (exhaustive, source-derived)

Derived from `app/src` at `main` @ `045fcc8` (menus.rs, panels/*, dialogs/*, canvas.rs, layout.rs, mcp.rs, main.rs, docs/SHORTCUTS.md). Every row is one **atomic check**. Result column values: `PASS` / `FAIL(<finding id>)` / `N/A(<reason>)`. Record results in `live-audit/CHECKLIST-RESULTS.md` (copy this file, fill the last column). A row is PASS only if the control (a) exists, (b) performs the stated effect on real document/app state, (c) is undoable if it edits the document, (d) is not clipped/overlapped at 1280x800.

Labels are copied from source; if the UI shows a different label that is itself a finding (`FAIL`, cosmetic).
Items marked ⚑ are static-review observations that need confirming (possible defect or parity gap).

---
## §1 Menu bar (10 menus; `MENU_TITLES` in menus.rs:20)
Mechanics for every menu: click opens; click another title switches; Left/Right arrow moves between menus; Up/Down/Enter navigate; Esc closes; Alt+mnemonic opens; disabled items greyed when precondition missing.

### 1.1 File
New… (Ctrl+N) · Open… (Ctrl+O) · Browse in Bridge… (labelled "not available" ⚑ confirm disabled and no-op is clear) · Close (Ctrl+W) · Close All · Save (Ctrl+S) · Save As… (Ctrl+Shift+S) · Save a Copy… · Save All · Revert · Import… (Ctrl+R) · Export… (Ctrl+Shift+R) · Image Preview… (Ctrl+Shift+X) · Image Preview (4-Up)… · Export HTML5 + CSS… · HTML Setup… · Preview in Browser (F12) · Page Setup… · Print… · Batch Process / MCP Console… · Canvas Size… ⚑(duplicate of Modify>Canvas) · Welcome Screen… · Install App (PWA)… · Exit (Ctrl+Q)
Submenus: **New from Template ▸** (list every entry) · **Open Recent ▸** (list every entry; empty state).
⚑ Exit/Print/Install PWA on wasm: confirm behavior is sensible in browser.

### 1.2 Edit
Undo (Ctrl+Z) · Redo (Ctrl+Y) · Find and Replace… (Ctrl+F) · Cut · Copy · Copy HTML / CSS Code… (Ctrl+Shift+C) · Paste · Paste Attributes (Ctrl+Alt+Shift+V) · Clear (Backspace) · Duplicate (Ctrl+D) · Clone (Ctrl+Shift+D) · Crop Document to Selection · Preferences… (Ctrl+U) · Keyboard Shortcuts… (F1)
**Insert ▸**: New Layer · New Page · New Animation State · New Symbol… (F8) · Rectangular Slice · Hotspot

### 1.3 View
Zoom In (Ctrl++) · Zoom Out (Ctrl+-) · Magnification 100% (Ctrl+1) · 50% (Ctrl+5) · 200% (Ctrl+2) · Fit All in Window (Ctrl+0) · Full Screen / Hide Panels (Tab / F4) · Original View · Preview View · 2-Up Split View · 4-Up Compare View · Rulers (Ctrl+Alt+R) · ruler Unit radios (every `RulerUnit::ALL` value) · Grid (Ctrl+Alt+G) · Snap to Grid (Ctrl+Alt+Shift+G) · Snap to Guides & Canvas · Snap to Objects (Smart Guides) · Guides (Ctrl+;) · Slice Guides & Overlay · Onion Skinning
(Each checkbox: toggle on shows effect, toggle off hides; state persists across tab switch.)

### 1.4 Select
Select All (Ctrl+A) · Deselect (Ctrl+D) · Superselect / Next Object (Ctrl+Right) · Subselect / Previous Object (Ctrl+Left) · Select Similar · Select Inverse (Ctrl+Shift+I) · Feather Edge… (Ctrl+Alt+Shift+D) · Expand Marquee (+4 px)… · Contract Marquee (-4 px)… · Convert Marquee to Path

### 1.5 Modify
**Canvas ▸** Image Size… · Canvas Size… · Fit Canvas (Ctrl+Alt+F) · Rotate Canvas 90° CW
**Symbol ▸** Convert to Symbol… (F8) · Tween Instances (3-Step)…
**Arrange ▸** Bring to Front · Bring Forward · Send Backward · Send to Back
**Align ▸** Left · Center Horizontal · Right · Top · Center Vertical · Bottom
**Transform ▸** Rotate 90° CW (Ctrl+9) · Rotate 90° CCW (Ctrl+7) · Flip Horizontal · Flip Vertical
**Combine Paths ▸** Join Paths (Ctrl+J) · Split Paths (Ctrl+Shift+J) · Union · Intersect · Punch · Crop · Convert to Path · Simplify Path
Top level: Convert to Path (Ctrl+Shift+P) · Simplify Path · Snap To Pixel · Flatten Selection (Ctrl+Alt+Shift+Z) · Lock / Unlock Selection (Ctrl+Alt+L) · Group (Ctrl+G) · Ungroup (Ctrl+Shift+G)
⚑ Convert to Path appears both at top level and under Combine Paths; Convert to Path shares Ctrl+Shift+P with Text>Convert Text to Path — confirm no conflict and one behavior.

### 1.6 Text
Header rows: "Current text: {family} · {size} pt" / "Current selection: no text object" · Font ▸ (family list; every family applies) · Size ▸ (every size entry applies) · Bold (Ctrl+B) · Italic (Ctrl+I) · Convert Text to Path (Ctrl+Shift+P) · Check Spelling… (Shift+F7)
⚑ Only ~4 actions: compare with CS6 Text menu (Alignment, Style, Spacing, Attach to Path, Orientation, Editor…) — record parity gaps from `docs/CS6-PARITY.md`.

### 1.7 Commands
Command Palette… (Ctrl+K) · MCP & Headless CLI Console… · Manage Saved Commands… · Repeat Last Command / Replay Steps (Ctrl+Shift+Y) · Creative ▸ Add Picture Frame / Add Drop Shadow Card / Convert to Grayscale / Convert to Sepia Tone · Document ▸ Center Selection on Canvas / Distribute 3×3 Guides · Web ▸ Create Slice from Selection / Copy CSS3 Rules to Clipboard

### 1.8 Filters
Repeat {last filter} / Repeat Last Filter · "Live effects on selection" list (each: toggle Enable, Remove) · Adjust Color ▸ Brightness / Contrast, Invert, Grayscale, Sepia Tone · Blur ▸ Gaussian Blur…, Box Blur (Bitmap) · Sharpen ▸ Unsharp Mask (Bitmap) · Shadow and Glow ▸ Drop Shadow, Inner Shadow, Outer Glow · Bevel and Emboss ▸ Inner Bevel · Clear All Live Filters
⚑ Compare with Properties "Filters +" list (also Inner Glow, Hue/Saturation/Brightness) and Command Palette filters (Inner Glow, Sharpen, Dodge, Burn): Inner Glow missing from Filters menu — verify; list all asymmetries.

### 1.9 Window
Hide Panels (F4 / Tab) · Main Toolbar · Tools (Ctrl+F2) · Properties (Ctrl+F3) · one toggle row per panel (all 21 `PanelId`s, with their F-keys, see §6) · Application Full Screen (F11) · Customize Theme… · Workspace presets (Expanded Mode, CS6 Dual-Column, All Panels Floating) · Reset Workspace Layout

### 1.10 Help
FireCraft Help & Keyboard Shortcuts… (F1) · Welcome Screen… · FireCraft Exchange (MCP / CLI)… · Load FireCraft Demo · Check for Updates… · About FireCraft…

---
## §2 Main toolbar (layout.rs `main_toolbar`)
New (Ctrl+N) · Open (Ctrl+O) · Save (Ctrl+S) · Import (Ctrl+R) · Export (Ctrl+Shift+R) · Cut · Copy · Paste · Duplicate · Undo · Redo · Group · Ungroup · Bring to Front · Bring Forward · Send Backward · Send to Back · Align ▾ (Center on Canvas, Center Both Axes, Align Left, Center Horizontally, Align Right, Align Top, Center Vertically, Align Bottom) · To Canvas · Rotate 90° CCW · Rotate 90° CW · Flip Horizontal · Flip Vertical
Header chrome: FC badge, GitHub icon, mobile version switcher (features CHROME-*), compact header `≡` / `»` overflow behaviors at narrow widths.

---
## §3 Tools rail (panels/tools.rs) — 36 tools in 6 categories
Categories: SELECT · BITMAP · VECTOR · WEB · COLORS · VIEW (abbrev SEL/BMP/VEC/WEB/CLR/VIEW when collapsed; hover shows full name).
Rail mechanics (each is a check): expand/collapse (`<<`/`>>`), double-click header collapses, drag to float, snap Left/Right, grouped-tool corner triangle opens flyout, flyout clamps inside window, right-click opens group, 1-/2-column layouts, footer color wells (Fill, Stroke: click opens CS6 picker popover), Swap Fill & Stroke (X), Default Colors (D), No Fill on Selection, Full-Screen Canvas (Tab/F4), Hide/Show Slices and Hotspots toggle, overflow menu in compact rail.

| Tool | Key | Primary acceptance (on 800x600 doc) |
|---|---|---|
| Select (Pointer) | V | click selects topmost; drag moves; Shift multi-select; marquee-drag selects; 8 handles resize; arrow keys nudge |
| Subselect | A | shows path nodes; drag node moves it; handle drag reshapes; Shift multi node |
| Scale (Transform) | Q | handles scale/rotate/skew selection; Enter commits; Esc cancels |
| Crop | C | drag defines crop; Enter crops canvas & pixels; Esc cancels |
| Marquee | M | drag creates rect selection; Shift add; status shows size; Ctrl+C copies pixels |
| Oval Marquee | M (group) | elliptical selection; Shift=circle |
| Lasso | L | freehand closed selection |
| Magic Wand | W | click selects contiguous similar color; tolerance option works |
| Hand | H / Space | drag pans without changing tool |
| Zoom | Z | click zoom in; Alt+click out; drag-zoom |
| Fit | Ctrl+0 | fits canvas in window |
| Brush | B | soft strokes on bitmap; size/feather/tip shape options apply |
| Pencil | B (group) | hard-edged 1-px pixel stroke (feather 0) |
| Eraser | E | erases pixels; size option applies |
| Blur / Sharpen / Dodge / Burn (Retouch) | — | stroke alters pixels locally; undoable |
| Rubber Stamp | S | Alt+click sets source; stroke clones; source crosshair shown |
| Replace Color | — | click a fill replaces color per pickers |
| Red Eye Removal | — | corrects red-dominant pixels under stroke |
| Line | N | drag draws line; Shift snaps 45° |
| Rectangle / Rounded Rectangle | U | drag draws; roundness option; Shift square |
| Ellipse | U (group) | drag draws; Shift circle |
| Polygon / Star | U (group) | Sides/Points & Inner % options apply; amber diamond handle adjusts |
| Pen (Path) | P | click points; drag handles; double-click/Enter finishes; Esc cancels |
| Freeform | F | drag draws smooth path |
| Knife | — | drag across selected vector path splits it into two (vector only) |
| Text | T | click creates; typing; click outside commits (no phantom empty object); font/size/bold/italic/color apply |
| Slice | K | drag creates slice with CS6 badge; shows in Web layer; format/link/alt/target editable |
| Hotspot | J | drag creates hotspot (rect/circle/polygon); cyan overlay |
| Color Picker | I | click samples color into Fill (Alt → Stroke) |
| Paint Bucket (Fill) | G | click fills closed shape / region |
| Gradient | G (group) | drag defines gradient axis; editable stops |
Also verify: Esc returns to Pointer; `status_bar` shows `Tool: X · Selected: N · X,Y`.

---
## §4 Properties inspector (panels/properties.rs) — every mode
**Document (nothing selected):** Canvas: size label, `Canvas Size…`, `Image Size…`, `Fit Canvas`, canvas color, export format combo (incl. AVIF), State selector + `+ Add State`, per-tool option rows: Brush Size, Eraser Size, Stamp Size, Feather, Tip Shape (Round/Square), Stamp Source readout.
**Single object:** X, Y, W, H (+Lock aspect toggle), Fill (picker/`No fill`), Stroke (picker), Stroke Width, Opacity, Blend mode combo (all modes), Roundness (rect), Sides (polygon), Star Ratio (star), Text controls (Text field, Font family combo with "Filter fonts…" and OS/built-in badges, size, Bold, Italic, color), `+ Gradient` / Gradient editor (stops, angle, Radial Gradient toggle, Remove), Filters: `+` menu (Drop Shadow, Inner Shadow, Outer Glow, Inner Glow, Inner Bevel, Gaussian Blur, Hue/Saturation/Brightness) with per-filter params (Distance, Angle, Blur, Radius, Width, Brightness, Contrast, Saturation), `-` removes one, "Remove all live filters", "No live filters applied" empty state, `+ Shadow` quick add.
**Slice:** Shape, Export format (PNG 32/24/8, JPEG, GIF, WebP, SVG), Link, Alt, Target (combo with `(None)`), `Behaviors…`.
**Hotspot:** Shape (Rectangle/Circle/Polygon), Color, Link, Alt, Target.
**Group:** `Group ({n} members)`, `Ungroup`, Layer label.
**Multi-selection:** "{n} Objects Selected", Group, Duplicate, Delete, Align Selection (Left, Center H, Right, Top, Center V, Bottom), Fill all, Stroke all.
**Symbol instance:** Symbol name/kind/count, Place Another Instance, Document Library, Convert to Symbol… (F8), New Button Symbol.
All edits: push undo once per gesture; continuous drags do not flood History.

---
## §5 Canvas interactions
Original/Preview/2-Up/4-Up tabs (hit-testing correct in 2/4-Up) · zoom controls in footer (compact at narrow width) · rulers (units) · grid · guides (drag from ruler creates, drag out deletes) · smart guides/snapping (grid, guides, canvas center, layers, objects) · selection handles (8-point; hidden during Subselect) · rotate/skew via Scale · inline text editor (Type text…) · page bounds vs God view (infinite canvas toggle; "PAGE BOUNDS · flat exports crop here" banners) · drag & drop files · clipboard image paste (OS) · pan (Space/middle-drag/Alt+wheel) · multi-monitor floating canvas (`Dock to Main Workspace`) · document tabs (switch, close, unsaved dot, reorder, middle-click close).
**Canvas context menu (right-click):** Undo · Redo · Cut · Copy · Copy CSS Properties · Paste · Paste Attributes · Duplicate · Clone in Place · Delete · Group Objects · Ungroup · Arrange ▸(4) · Transform ▸(Rotate CW/CCW, Flip H/V) · Toggle Bold · Toggle Italic · Bitmap Filter ▸ (Sharpen, Blur, Dodge, Burn) · Add Swap Image Behavior… · Add Status Bar Message… · Add Pop-up Menu… · Assign URL… · Attach Behavior… · Edit Path Points (Subselect) · Convert to Path · Combine Paths ▸ (Union, Intersect, Punch, Crop, Join Endpoints, Split Path) · Align Selection ▸(6) · Snap To Pixel · Flatten Selection · Convert to Symbol… (F8) · Add Live Drop Shadow · Insert Web Slice · Lock/Unlock Selection · Show All · Magnification ▸ (Fit Selection, Fit All, 50/100/200/300/400/800/1600%) · Select All · Flatten Layers · Modify Canvas ▸ (Image Size…, Canvas Size…, Canvas Color…, Trim Canvas, Fit Canvas, Rotate 180/90 CW/90 CCW) · Insert New Button… · Insert New Symbol… · Insert Empty Bitmap · Import… · Export… · Image Preview… · Toolbars ▸ (Rulers, Grid, Guides) · Load FireCraft Demo · Panels ▸ (Tools, Properties, Optimize, Layers, States, History, Auto Shapes, Styles, Library, URL, Color Mixer, Swatches, Info, Behaviors, Find) · Preferences… · Full Screen Mode / Exit Full Screen Mode. Check each item exists only in the correct context (object vs empty canvas).

---
## §6 Panels (21 `PanelId`) — controls to operate
Panel mechanics (each panel): tab click, chevron collapse/expand (`Expand/Collapse panel`), gripper drag reorder, tab menu (Close active tab, Undock to Floating Window, Pin to Primary Right Dock, Pin to Inner-Right Dock (2-Col), Pin to Left Dock, Ungroup Active Tab Below, Detach from Window Stack, Group With…, Collapse All Panels, Expand All Panels), splitter drag + double-click reset, scroll (no clipped content, no double scroll areas), dock `<<`/`>>`, Iconic strip mode.
| Panel | Key | Controls |
|---|---|---|
| Optimize | F6 | Preset combo (GIF WebSnap 128, Web 216, GIF Web 216/256, Animated GIF, JPEG Better/Smaller, PNG8/32, WebP Lossless, Custom), Format (PNG24, SVG, HTML5+Images, TIFF, BMP, …), Palette (Adaptive/WebAdaptive/Exact/Grayscale), Quality, Dither, Transparent, Matte, palette swatches, Estimated size, Export Now… |
| History | Shift+F10 | step list (click to jump), Undo, Redo, Replay, Clear, empty state |
| Align | — | Relative To Canvas/Object toggle, Align ×6, Distribute ×6, Match Width/Height/Both, Space Vertically/Horizontally + Evenly + 4/8/16/24/32 px |
| Path | — | Combine (Join, Split, Union, Intersect, Punch, Crop); Alter (Simplify, Expand Stroke +4, Inset −4, Hard/Anti-Alias Edge, Feather Edge, Convert Stroke to Fill, Reverse, Close/Open Contour, Path→Marquee, Snap to Pixel, Flatten); Edit Points (Add, Delete, Corner, Smooth, Round +6, Fillet +10, Chamfer, Break, Join Points, Align H/V, Knife, Extend, Sharpen Corner); Select Points (Inverse, All, First, Previous, Next) |
| Pages | — | list, New/Duplicate/Delete Page, rename, reorder, thumbnail |
| States | Shift+F2 | list, New/Duplicate State, delay (/100s), Onion, Tween 3x |
| Layers | F2 | Blend mode, Opacity, columns Eye·Lock·disclosure·icon·name, + Web Slice, + Layer, Delete (Web Layer cannot be deleted), Duplicate, drag reorder, inline rename, object rows |
| Styles | Ctrl+F11 | preset thumbnails apply, + New Style, delete/rename/redefine/import/export |
| Color Palette | — | swatch grid, click fill / right-click stroke |
| Color Mixer | Shift+F9 | Selector/Mixers/Blender; HLS/HSV/CMYK/RGB sliders; HEX; Fill/Stroke wells; Harmonies (Complementary, Analogous ±30°, Triad ±120°); blend ramp |
| Swatches | Ctrl+F9 | click fill, right-click stroke, add/remove |
| Info | Alt+Shift+F12 | R/G/B/A, X/Y, W/H live readout |
| Special Chars | — | glyph grid inserts into canvas/selected text |
| Image Editing | — | Magic Wand, Crop, Blur, Sharpen, Dodge/Burn, Flatten Bitmap, ADJUST COLORS (Brighten+, Darken−, Contrast+, Invert, Grayscale, Sepia), FILTERS & TRANSFORM (Blur Pass, Sharpen Pass, Flip H/V, Rot 90°) |
| Auto Shapes | — | visual shape cards insert on canvas (arrow, callout, cross, donut, gear, pie, polygon, spiral, star, …) |
| Auto Shape Props | — | Corner Radius, Sides, Inner Ratio, Stroke Width live-edit; empty state text |
| Document Library | — | symbols list, Place Instance, + Convert Selection to Symbol, empty state |
| Common Library | — | Buttons (Primary/Secondary/Pill), Forms (Checkbox, Radio, Text Input, Dropdown, Toggle), Layout (Modal Card, Progress Bar, Navigation Bar, Badge Pill) insert |
| CSS Properties | — | live CSS3 for selection, Copy CSS to Clipboard, empty state |
| URL | Alt+Shift+F10 | URL field, history, Linked Slice, assigned URL readout |
| Behaviors | Shift+F3 | + Add (Simple Rollover, Swap Image, Pop-up Menu, Nav Menu, Set Nav Bar Image, Set Text of Status Bar), − Remove, empty state, only active for Slice/Hotspot |
Extra: AI Assistant panel (Configure endpoint…, Model, MCP SERVER Copy client config / Open MCP console…, MEMORY/RAG, CHAT transcript, Clear transcript, Hide chat widget) and Start/Welcome panel (Open a Recent Item, Create New, Extend, Open…, From Template, Exchange, Command Palette, Getting Started/New Features/Resources links).

---
## §7 Dialogs (21 in `app/src/dialogs/`)
For each: open from every entry point, change every control, test Cancel, Esc, OK/Apply, reopen. 
1. **New Document** — presets, Width/Height, Resolution (ppi / Pixels/Inch), Canvas color (White/Transparent/Custom), Template: Web Hero, size readout, Cancel, Create.
2. **Canvas Size & Resolution** — Width/Height, Units, Resolution, Anchor 3×3 grid, Constrain proportions, Presets, Fit to Objects, Cancel, Apply.
3. **Image Size** — Width/Height/Resolution, Constrain, Resample Bitmaps (Bilinear), Cancel, OK.
4. **Preferences** — UI Theme, Grid Spacing, Snap to Grid/Guides, Smart Guides, Align Selection Relative to Canvas, Customize Theme Colors…, Cancel, OK. ⚑ docs/SHORTCUTS.md says Preferences ▸ Keyboard chooses a keymap set (5 sets) — verify this UI exists in the app.
5. **Image Preview** — Format (PNG32/24/8, JPEG, GIF, WebP, SVG), Quality, scale, estimated size, Cancel, Export…, Apply.
6. **HTML Setup** — HTML Style (HTML5 Semantic, XHTML 1.0 Transitional, HTML5 + CSS Grid), Extension, Include Slices & Hotspots, Center Stage, Responsive Viewport Meta, Export Document Background Color, Preview in Browser, Cancel, OK.
7. **Page Setup** — Orientation, Margins, Fit Artwork to Page, Scale, Print Guides & Slice Overlays, Print…, Cancel, OK.
8. **Custom Theme** — 19 color swatches (Background … Hotspot Overlay), Reset to Dark/Light, Apply, Cancel.
9. **AI Settings** — Endpoint, Model, Key (env var note), Test request, Done, Cancel.
10. **AI Chat widget** — Settings, MCP console, Copy MCP config, transcript, input, Send, Clear, Context toggle.
11. **Saved Commands** — list, Run, New command name, Save Step, Close.
12. **Command Palette (Ctrl+K)** — search, ↑/↓/Enter, `find:`/`replace:old->new`, categories [Action][View][Layout][Panel][Filter][Widget][Object][Cmd], Esc.
13. **Find and Replace (Ctrl+F)** — Search for, Match case, Find, Replace with, Find color, Use fill, Use stroke, Replace color, match counter, Find Next, Replace All, Close.
14. **Unsaved Changes (tab)** — Save, Don't Save, Cancel.
15. **Quit Confirm** — Save All & Quit, Discard & Quit, Cancel.
16. **File browser** (Open/Import/Save As/Export) — address bar+Go, Places, filter, search, type filter, columns (Name/Type/Size/Modified), name field, Save-as-type & Export-format combos, Quality, Transparent background, Scale, HTML options, Choose File… (wasm), Open/Import/Save/Export/Cancel, `.fw.png` stem handling, keyboard.
17. **Keyboard Shortcuts (F1)** — Filter, all sections, Close.
18. **About** — links (Project Wiki, Source & Releases), shortcuts blurb, version string equals `Cargo.toml`.
19. **Check for Updates** — Check Now, Open Releases Page, Copy Version Info, Close.
20. **MCP & Headless CLI Console** — CLI command list/copy, JSON-RPC input, Dispatch, Copy Reply, Close.
21. **Welcome overlay / startup splash** — Start Blank 1080p Canvas, Load FireCraft Demo, Don't show again (persists), splash fade ≤ 2.4 s.
Plus the Unsaved-close flows: `pending_close_*` state cleared on Esc.

---
## §8 Keyboard shortcuts
Two sources must be reconciled (see FINDING-STATIC-01 in PLAN H3-S1):
- In-app bindings shown in menus/§1 (e.g. Redo Ctrl+Y, Duplicate Ctrl+D, Clone Ctrl+Shift+D, Copy CSS Ctrl+Shift+C, Preferences Ctrl+U, Command Palette Ctrl+K).
- `docs/SHORTCUTS.md` (generated by `xtask shortcuts` from the **root-workspace** keymap; Fireworks CS6 set: Redo Ctrl+Shift+Z, Duplicate Ctrl+Alt+D, Clone Ctrl+Shift+C, Ungroup Ctrl+U, Command palette Ctrl+P, Arrange front Ctrl+F …) plus Illustrator, Photoshop, FreeHand, Web Standard sets.
Test every row in both tables on the real wasm/native app and record agree/disagree. Also: tool letter keys V A Q C M L W H Z B E N U P F T K J I G S X D, Esc, arrows nudge (Shift=10 px), Delete/Backspace, Space pan, Tab/Shift+Tab/F4/F11 panel & fullscreen modes, F2 F5 F6 F8 F12 and Ctrl+F2/F3/F9/F11 panel keys.

---
## §9 Workspace / layout modes
Expanded Mode · CS6 Dual-Column · All Panels Floating · Iconic Mode · Tablet Mode · Mobile Mode (≤ ~420 px) · Full-screen canvas · Left/right dock swap · Reset Workspace Layout · persisted layout after reload (`persistence.rs`) · persisted open tabs after reload (`fix/startup-tab-restore`) · theme Dark/Light/System · Customize Theme · font catalog (built-in + OS fonts; `FireCraft Phosphor` icon glyphs survive font selection).

---
## §10 Non-GUI surfaces (must have parity with GUI per APP-INTEGRATION-CONTRACT)
- **CLI flags** (app/src/main.rs): `--about`, `--demo`, `--new`, `--screenshot`, `--size`, `--splash`, `--state`, `--tab`. Run each; record output/exit code.
- **MCP / JSON-RPC** (app/src/mcp.rs): methods `initialize`, `tools/list`, `tools/call`, `resources/list`, `resources/read`, `ping`; tools `firecraft.apply`, `firecraft.info`, `firecraft.export`, `firecraft.undo`, `firecraft.redo`; apply-commands: `align.{left,right,top,bottom}`, `autoshape.{arrow,callout,cross,donut,gear,pie,polygon,spiral,star}`, `batch`, `document.new`, `edit.{clone,copy,cut,delete,deselect,duplicate,paste,redo,undo}`, `export`, `filter.{brighten,darken,grayscale,invert,sepia}`, `fonts.list`, `info`, `layer.add`, `mcp`, `object.{group,ungroup}`, `page.add`, `path.{crop,intersect,join,punch,split,union}`, `state.{add,duplicate}`, `theme.{dark,light,system}`. For each: call it, confirm the same effect as the GUI equivalent. ⚑ Note GUI has many operations with no MCP command (e.g. Image Size, Canvas Size, rotate/flip, arrange, live effects, text edits, slices/hotspots, behaviors, symbols, align-distribute, layers delete/reorder) — list as parity gaps.
- **SDKs** `sdk/js`, `sdk/python`: run each README example against a built app; record result.
- **Formats** (13): PNG, JPEG, GIF, WebP, TIFF, BMP, ICO, SVG, HTML, AVIF, HEIC, PSD, AI (+ native `.fw.png`): import and/or export per `docs/FEATURES.md`; record unsupported ones and that the UI states so.
- **PWA / web**: install prompt, offline reload, service worker, `index.html` loading text, wasm size & load time, WebGL (glow) fallback when unavailable, clipboard permissions, file picker.
- **Persistence**: settings, recent files, theme, workspace layout, welcome "don't show again", AI settings (key never persisted in plaintext ⚑ verify).
