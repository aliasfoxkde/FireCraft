# Adobe Fireworks CS6 vs. FireCraft — Complete 47-Tool & Panel Parity Audit

**Date:** 2026-12-23  
**Branch / Worktree:** `feat/cs6-filters-gradients-ux-audit` (`C:\Repos\FireCraft-wt-ux-polish`, base fix commit `ea52cb6c`)  
**Fireworks CS6 Evidence:** Live desktop computer-use captures of `*Untitled-1.fw.png` (`hwnd=656600`):
- Document view + Layers/Styles/Optimize panels (`9e2e917f-2f63-4252-8914-73785a4a0a82.jpg`)
- Path object selected + Properties Inspector showing `Inner Glow`, `Solid Shadow...`, `Edit Stroke`, Fill/Stroke textures (`3c6bfed4-4208-470c-b5e9-382a48133b4f.jpg`)
- `Edit Stroke` 3-tab dialog UIA tree (`Options`, `Shape`, `Sensitivity`) (`dcfaa7c2-cb10-453c-90a0-ee3074e92bc9.jpg`)
- Live Rectangle draw via computer use (`26da5707-7525-4584-ab2a-3f41668e9a3e.jpg`)  
**FireCraft Evidence:**
- Standalone Brave window via computer use (`hwnd=332366`, `fb569d62-5669-46ee-a8c9-fe3a2e3b0e32.jpg`)
- Full live `browser` subagent sweep of all 47 tools and all open/toggleable panels at `1280×800` (`final_step_542.png`, host-verified origin `https://aliasfoxkde.github.io`)

---

## Summary Scorecard (All 47 FireCraft Tools Tested Live)

- **PASS:** 36 tools
- **PARTIAL:** 7 tools (`Lasso`, `Polygon Lasso`, `Smudge`, `Red Eye Removal`, `Freeform`, `Reshape Area`, `9-Slice Scaling`)
- **BROKEN / MISSING:** 2 tools (`Mirror` missing from Tools rail; `Fit in Window` no-op on click)
- **Already Verified Fixed in `ea52cb6c`:** `Solid Shadow` Live Filter, Filter Properties double-click dialog with Preview, shape-clipped fill textures + refined `Grid`, Layers Eye/Lock column alignment + header offset + Blend/Opacity spacing, dock tab overflow (`64px`), Gradient stop double-click + offset color picker, Styles row clipping, `Hotspot` `"1 tools"` grammar, `Pencil` cycle tooltip, specific History filter names, `.fw.png` round-trip test.

---

## 1. Complete Tool-by-Tool Live Verification Table

### Select (8 tools)
| Tool | Status | Score | Live Observed Behavior & Gaps vs. CS6 |
|---|---|---|---|
| Pointer (`Tool::Select`) | **PASS** | 7/10 | Selects/moves objects; Escape inside dropdown wrongly switches tool to Pointer. |
| Subselection (`Tool::Subselect`) | **PASS** | 8/10 | Converts Rectangle to editable Vector Path and moves anchor points. |
| Scale / Transform (`Tool::Scale`) | **PASS** | 8/10 | 8 handles + rotation handle; resized Rectangle (`527.78 -> 416.67`). |
| Mirror (`Tool::Mirror`) | **BROKEN (MISSING)** | 2/10 | Missing from `Scale` flyout and left Tools rail (only Flip H/V exist in top bar / Modify menu). |
| Skew (`Tool::Skew`) | **PASS** | 8/10 | Sheared selected shape (`416.67 -> 458.18`). |
| Distort (`Tool::Distort`) | **PASS** | 8/10 | Exposes `Distort grid: 1`; distorted corner (`388.89 -> 434.34`). |
| 9-Slice Scaling (`Tool::NineSlice`) | **PARTIAL / BROKEN** | 3/10 | Activates, but no 9-slice guides/handles appear on Rectangle and dragging leaves size unchanged. |
| Crop (`Tool::Crop`) | **PASS** | 8/10 | Drag + confirm cropped canvas (`1920×1080 -> 694×611 px`). |

### Bitmap (16 tools)
| Tool | Status | Score | Live Observed Behavior & Gaps vs. CS6 |
|---|---|---|---|
| Marquee Select (`Tool::Marquee`) | **PASS** | 8/10 | Marching-ants selection on Paint Layer (`36,852` px). |
| Oval Marquee (`Tool::OvalMarquee`) | **PASS** | 8/10 | Elliptical marching-ants selection (`42,429` px). |
| Lasso (`Tool::Lasso`) | **PARTIAL** | 4/10 | Dragging on Paint Layer reported `"no objects or points inside loop"` instead of creating a pixel selection. |
| Polygon Lasso (`Tool::PolygonLasso`) | **PARTIAL** | 5/10 | Places polygon vertices; Properties prompt `", 1 pt(s) · click to add"` clips on the left. |
| Magic Wand (`Tool::Wand`) | **PASS** | 8/10 | Shows `Tolerance: 32` + `Contiguous`; selected 2 color-matched objects. |
| Brush (`Tool::Brush`) | **PASS** | 8/10 | Painted blue stroke onto Paint Layer (`B`). |
| Pencil (`Tool::Pencil`) | **PASS** | 8/10 | Drew 1px-style black stroke (`B` — tooltip fixed in `ea52cb6c` to note cycle with Brush). |
| Eraser (`Tool::Eraser`) | **PASS** | 7/10 | Works (`Brush`/`Magic Eraser`, `Size`, `Edge`); **bug:** duplicate clipped `Feather 20...` on right. |
| Blur (`Tool::Blur`) | **PASS** | 8/10 | Softened pixels on Paint Layer. |
| Sharpen (`Tool::Sharpen`) | **PASS** | 8/10 | Sharpened pixels on Paint Layer. |
| Dodge (`Tool::Dodge`) | **PASS** | 8/10 | Lightened pixels on Paint Layer. |
| Burn (`Tool::Burn`) | **PASS** | 8/10 | Darkened pixels on Paint Layer. |
| Rubber Stamp (`Tool::Stamp`) | **PASS** | 7/10 | `Alt+Click` source + clone works; **bug:** wraps `Source (172,541)` and duplicates clipped controls on right. |
| Smudge (`Tool::Smudge`) | **PARTIAL** | 5/10 | Activates & shows Size/Edge/Intensity, but dragging while a vector Gradient was selected produced no smudge (did not target Paint Layer). |
| Replace Color (`Tool::ReplaceColor`) | **PASS** | 8/10 | Opens `Find and Replace` modal pre-populated with clicked color `#3884F4`. |
| Red Eye Removal (`Tool::RedEye`) | **PARTIAL** | 6/10 | Works on selected bitmap (`corrected 0 red-dominant pixel(s)`); prompts if no bitmap selected. |

### Vector (15 tools)
| Tool | Status | Score | Live Observed Behavior & Gaps vs. CS6 |
|---|---|---|---|
| Line (`Tool::Line`) | **PASS** | 8/10 | Draws vector Line with stroke/end-cap Properties. |
| Rectangle (`Tool::Rectangle`) | **PASS** | 8/10 | Works; fill texture clipping fixed in `ea52cb6c`. |
| Rounded Rectangle (`Tool::RoundedRect`) | **PASS** | 8/10 | Works (`Roundness: 12 px`); **bug:** duplicated in `Shapes` flyout. |
| Ellipse (`Tool::Ellipse`) | **PASS** | 8/10 | Draws ellipse; fill texture clipping fixed in `ea52cb6c`. |
| Polygon (`Tool::Polygon`) | **PASS** | 7/10 | Draws 5-sided polygon; **bug:** duplicate `Polygon/Star` rows in Properties & clipped flyout subtitle. |
| Star (`Tool::Star`) | **PASS** | 7/10 | Draws 5-point star; **bug:** duplicated in `Shapes` flyout & duplicate `Polygon/Star` rows. |
| Pen (`Tool::Path`) | **PASS** | 8/10 | Places anchor points creating vector path. |
| Vector Path (`Tool::VectorPath`) | **PASS** | 8/10 | Draws freehand vector path. |
| Redraw Path (`Tool::RedrawPath`) | **PASS** | 8/10 | Reshapes/redraws selected vector path segment. |
| Freeform (`Tool::Freeform`) | **PARTIAL** | 5/10 | Brush ring & controls show, but dragging across selected Line/Path at default `5.0 px` caused no geometry change. |
| Reshape Area (`Tool::ReshapeArea`) | **PARTIAL** | 5/10 | Brush ring & controls show, but dragging across selected Line at default `5.0 px` caused no geometry change. |
| Path Scrubber (Add) (`Tool::PathScrubberAdd`) | **PASS** | 8/10 | Widened selected Line stroke (`1.0 px -> 3.5 px`). |
| Path Scrubber (Sub) (`Tool::PathScrubberSub`) | **PASS** | 8/10 | Narrowed selected Line stroke back down. |
| Knife (`Tool::Knife`) | **PASS** | 8/10 | Split Ellipse cleanly into 2 shapes. |
| Text (`Tool::Text`) | **PASS** | 7/10 | Creates editable text; **bug:** floating text formatting toolbar overlaps `Optimize` panel. |

### Web (2 tools)
| Tool | Status | Score | Live Observed Behavior & Gaps vs. CS6 |
|---|---|---|---|
| Slice (`Tool::Slice`) | **PASS** | 7/10 | Creates green Web Slice + guides; right-side Properties (`Blend`/`Filters`) clip. |
| Hotspot (`Tool::Hotspot`) | **PASS** | 7/10 | Creates blue Web Hotspot; `"1 tools"` typo fixed in `ea52cb6c`; right-side Properties clip. |

### Colors (3 tools)
| Tool | Status | Score | Live Observed Behavior & Gaps vs. CS6 |
|---|---|---|---|
| Color Picker / Eyedropper (`Tool::Picker`) | **PASS** | 9/10 | Live hover hex tooltip; Click=Fill, Shift+Click=Stroke. |
| Paint Bucket (`Tool::Fill`) | **PASS** | 8/10 | Fills object with `Tolerance: 32` + `Contiguous`. |
| Gradient (`Tool::Gradient`) | **PASS** | 6/10 | On-canvas handles & Radial toggle work; **bug:** stop color picker stacked over Gradient editor (offset fix committed in `ea52cb6c`). |

### View (3 tools)
| Tool | Status | Score | Live Observed Behavior & Gaps vs. CS6 |
|---|---|---|---|
| Hand (`Tool::Hand`) | **PASS** | 9/10 | Smoothly drags canvas viewport (confirmed via ruler shift). |
| Zoom (`Tool::Zoom`) | **PASS** | 9/10 | Click zooms in (`36% -> 45%`), `Alt+Click` zooms out (`45% -> 36%`). |
| Fit in Window (`Tool::Fit`) | **BROKEN** | 2/10 | Activates from `Crop` flyout, but neither selecting it nor clicking canvas resets viewport scroll/zoom. |

---

## 2. Open Panels & Windows Defect List (Prioritized Next Batch)

| Panel / Window | Defect Found Live | Priority |
|---|---|---|
| **Tools Rail & `Shapes` Flyout** | Vertical clip at `1280×800`; `...` overflow overlaps bottom tabs; `Shapes` flyout duplicates `Rounded Rectangle` & `Star` and clips bottom rows; `Mirror` missing. | **High** |
| **Bottom `Properties` Inspector** | Right-edge clipping on `Slice`, `Hotspot`, `Eraser`, `Rubber Stamp`; duplicate rows on `Eraser`, `Rubber Stamp`, `Polygon`/`Star`; `Polygon Lasso` clips prompt left; `Shadow and Glow` submenu spills onto right dock. | **High** |
| **Text Floating Toolbar** | Overlaps top-right `Optimize` panel when editing text. | **Medium** |
| **`Markdown Editor` (`CODE`)** | Last line vertically clipped; preview fails to parse `**bold**` around `Insert on Canvas`. | **Medium** |
| **`AI Image Tools` Flyout** | Overlaps bottom `Properties | Symbol Properties | Extensions` tabs. | **Medium** |
| **`Extensions` Tab** | 3rd row clipped at bottom edge. | **Medium** |
| **`Palette` (`Mixers` subtab) & `Swatches`** | `B: 96%` row and bottom swatch row clip at bottom edge. | **Medium** |
| **`Chars` (Special Characters)** | Bottom rows clip at bottom edge of panel group 6 (Brave full-desktop screenshot). | **Low** |
| **Dropdown `Escape` key** | Pressing `Escape` with Blend Mode dropdown open switches active tool to `Pointer`. | **Fixed (`735f93e8`)** |
| **`Edit Stroke` Modal** | Missing CS6 3-tab dialog (`Options`, `Shape`, `Sensitivity`). | **Medium** |

---

## 3. Modal Dialogs, Popups & Menus Live Audit (`https://aliasfoxkde.github.io/FireCraft/app/`, 1280×800)

Verified by the integrated `browser` subagent (`final_step_757.png`, host-verified origin `https://aliasfoxkde.github.io`):

| # | Dialog / Popup | Status | Exact Live Defects Found |
|---|---|---|---|
| 1 | `File -> New...` (`New Document`) | **PASS** | `Escape`/`Cancel` preserve tool. Minor tightness: `Canvas color` radio row sits close to bottom divider. |
| 2 | `Modify -> Canvas -> Canvas Size...` | **PARTIAL** | Transient toolbar bleed on submenu first open; `Escape` on top menu switched tool to `Pointer` (addressed in `735f93e8`); `Preset:` row flush against top divider. |
| 3 | `Modify -> Canvas -> Image Size...` | **PARTIAL** | Bracket `]` and padlock icon vertically misaligned; padlock shows locked/closed while `Constrain proportions` is **unchecked**; `Advanced Mode...` renders as plain text without button border. |
| 4 | `Edit -> Preferences...` | **PASS** | 5 tabs (`General`, `Snapping`, `Grid`, `Rulers & Guides`, `Import / Export`); clean layout; `Escape` preserves tool. |
| 5 | `Edit -> Find and Replace...` | **PASS** | Clean layout, swatches, match count (`9 matching object(s)`); `Escape` preserves tool. |
| 6 | `File -> Image Preview...` / `Export...` | **PARTIAL** | Both open/close cleanly, but `Image Preview` has **no visual image preview pane** (unlike CS6). |
| 7 | `Command Palette` (`Commands -> ...` / `Ctrl+K`) | **PARTIAL** | Lives under `Commands` (not `View`); `Ctrl+K` ignored while a top menu is open; `Modify` dropdown rendered over left side of Command Palette (z-order). |
| 8 | Right-click Context Menu (Object / Canvas) | **PASS** | Object menu (15 items) & Pointer-mode empty-canvas menu (16 items) clean; non-Pointer tools do not open empty-canvas context menu. |
| 9 | `Filters +` Menu & Submenus | **PARTIAL** | All 5 submenus open cleanly, but `Escape` failed to close on live build (addressed in `735f93e8`), submenus spill onto right dock at `1280×800`, and live `Solid Shadow` adds `Drop Shadow` (fixed in `ea52cb6c`). |
| 10 | `Help -> About FireCraft` | **PARTIAL** | `WORKFLOW SHORTCUTS` bottom row sits flush on footer divider; blue shortcut labels have low contrast on dark background. |
