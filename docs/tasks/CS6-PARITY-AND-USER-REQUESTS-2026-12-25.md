# CS6 Parity & User Request Master Ledger (2026-12-25)

**Live web build verified:** `dcde5aaa` (`https://aliasfoxkde.github.io/FireCraft/app/?v=dcde5aaa`)
**Source-of-truth rubric:** [CS6-1TO1-PARITY-RUBRIC-2026-12-24.md](../audits/CS6-1TO1-PARITY-RUBRIC-2026-12-24.md)
**GitHub issue:** [#359 — img2svg integration and full SVG import/edit/save audit](https://github.com/aliasfoxkde/FireCraft/issues/359) · [#289 — Fireworks PNG decoding / real-world compatibility](https://github.com/aliasfoxkde/FireCraft/issues/289)

This document records every user request, bug report, enhancement demand, shipped PR, live verification receipt, and remaining open item so nothing is dropped across sessions.

---

## 1. Shipped & Live-Verified Requests (PRs #356–#364)

| # | User Request / Defect | Status | PR / Commit | Live Verification |
|---|---|---|---|---|
| 1 | Filter double-click did not open Filter Properties | **DONE** | #356 (`3fae8ec1`) | Live verified |
| 2 | Solid Shadow added Drop Shadow / was not a real 3D extruded shadow | **DONE** | #356 (`3fae8ec1`) | Live verified + unit test |
| 3 | Filter list had redundant per-row `×` buttons despite top `−` button | **DONE** | #356 (`3fae8ec1`) | Live verified |
| 4 | Gradient rainbow hex stop icon did nothing; color wheel clipped | **DONE** | #356 (`3fae8ec1`) | Live verified |
| 5 | Knife was grouped inside Text tool group | **DONE** | #356 (`3fae8ec1`) | Ungrouped & expanded (4 Text, 4 Knife) |
| 6 | Check for Updates hung / broken in web build | **DONE** | #356 (`3fae8ec1`) | Live `BUILD-INFO.txt` SHA check |
| 7 | Textures applied to bounding box, broke on dark fills, lacked variety | **DONE** | #357 (`99509dd0`), #358 (`22f01edb`) | 40 categorized textures (`+ None = 41`), GPU-clipped mesh, live verified (`Brick`) |
| 8 | Right-click context menus on History, Document Library, CSS Properties | **DONE** | #357 (`99509dd0`) | Merged & deployed |
| 9 | Image Preview dialog live preview upgrade | **DONE** | #357 (`99509dd0`) | 2-column CS6 dialog with live raster preview |
| 10 | Pages served 10-min stale WASM after deploy | **DONE** | #358 (`22f01edb`) | Commit-SHA `?v=<sha>` cache-busting on `firecraft.js`, `firecraft_bg.wasm`, `sw.js` |
| 11 | `Edit Stroke` missing on some vectors / narrow Properties clipping | **DONE** | #358 (`22f01edb`) | Live verified (`Edit Stroke` visible) |
| 12 | Floating panel `≡ -> Close Panel` froze the app | **DONE** | #358 (`22f01edb`) | Fixed popup/drag cleanup + live `gid` lookup |
| 13 | Subselect cursor invisible on canvas | **DONE** | #358 (`22f01edb`) | Mesh translated directly against `content_rect()` |
| 14 | `Alt+F` -> `Edit -> Insert` keyboard trap | **DONE** | #358 (`22f01edb`), #360 (`77389024`) | `ArrowDown` explicitly enters dropdown |
| 15 | Filter color picker collapsed parent menu; list had no bottom border; dialog overlapped poorly | **DONE** | #358 (`22f01edb`) | Inline popup-free picker + closed bottom border live verified |
| 16 | Color pickers need an Eyedropper button | **DONE** | #358 (`22f01edb`) | Live verified inside Fill color picker |
| 17 | Textured & 3D Solid Shadow Style presets | **DONE** | #358 (`22f01edb`) | Unit tested + merged |
| 18 | Web/WASM Version Selector dropdown | **DONE** | #358 (`22f01edb`) | Live verified (`v0.4.7.1 ▾` top-right) |
| 19 | Condensed `Extensions` tab + full-screen responsive Store Marketplace | **DONE** | #358 (`22f01edb`), #362 (`cf7cc87c`), #363 (`b63b138f`) | Live verified centered, category filter chips, readable wrapped cards |
| 20 | Hide left-rail `CODE` & `AI` sections when extensions are disabled | **DONE** | #360 (`77389024`) | `CODE` hidden by default; see open item `EXT-DEF-01` for `AI` |
| 21 | `Symbol Properties` tab must match CS6 `Name | Value` 2-col grid | **DONE** | #360 (`77389024`) | Live verified |
| 22 | Gradient direction must rotate with rotated object | **DONE** | #360 (`77389024`) | World-space rotation + unit test |
| 23 | Duplicate `*Untitled-1.fw.png` tabs on restore | **DONE** | #360 (`77389024`) | Deduplicated in `persistence.rs` + unit test |
| 24 | Floating popped-out `Properties` window grew infinitely | **DONE** | #360 (`77389024`), #363 (`b63b138f`) | Live verified stable at ~980px, Col 4 unclipped |
| 25 | Polish FireCraft showcase demo & templates | **DONE** | #360 (`77389024`) | Categorized textures, gradients, 3D Solid Shadow |
| 26 | Right-dock `Align` & `Styles` spacing polish | **DONE** | #360 (`77389024`) | Updated spacing & 6-column swatch grid |
| 27 | WASM startup panic (`parking_lot_core: Parking not supported`) | **DONE** | #361 (`d7b6dc85`) | Decoupled `ctx.load_texture` from `ctx.data_mut`, live verified 0 errors |
| 28 | Overhaul Markdown Editor (larger edit area, better Edit menu, rich preview) | **DONE** | #362 (`cf7cc87c`) | Live verified (full-height edit/preview, `Edit ▾`/`Insert ▾`, status footer) |
| 29 | Audit & revamp Notebook Editor | **DONE** | #362 (`cf7cc87c`) | Live verified (status rails, `Snippets ▾`, `Run All`, `Clear Out`, Output `Copy`) |
| 30 | Interactive ruler guides (click/drag from ruler, snap, move, right-click remove) | **DONE** | #364 (`7b7575f1`) | Live verified 7/7 pass |
| 31 | GitHub issue for `img2svg` + full SVG import/edit/save audit | **DONE** | Issue #359 | Filed and tracked |
| 32 | Audit old branches for lost/overwritten work | **DONE** | Verified via `git branch -r --no-merged origin/main` | Zero unmerged features lost |
| 33 | Bidirectional Mermaid chart/code/markup editor & codec in Diagram Studio | **DONE** | #370 (`fcc4abe6`) | Live verified |
| 34 | Diagram Studio overhaul (title bar, menu bar, Inspector, connector removal, UML Sequence) | **DONE** | #371 (`4f114010`) | Live verified |
| 35 | Extensions Marketplace draggable/minimizable/maximizable + simplified 3-card dashboard | **DONE** | #372 (`c5ab53d8`), #374 (`a35f752b`), #377 (`f111c2a4`) | Live verified (opaque bg, Restore btn) |
| 36 | Focus `Properties` on canvas click, lock Diagram Studio floating size, Version dropdown label | **DONE** | #373 (`2f6f85cc`) | Live verified |
| 37 | Unclip floating Tools rail, HSV Color Wheel picker, smooth Pencil/Brush splines | **DONE** | #374 (`a35f752b`) | Live verified |
| 38 | Dedicated `VectorPath` icon, 10 brush presets & pressure toggles, bg undo | **DONE** | #375 (`11ffbb62`), #377 (`f111c2a4`) | Live verified (`Ctrl+Z`/`Ctrl+Y` bg undo) |
| 39 | Soft text shadow blur, CS6 back-to-front filter order, uniform Eraser alpha, grid color | **DONE** | #376 (`5186dad7`) | Live verified |
| 40 | Web `File -> Exit` closes tabs, `Save As Template` feedback, Marketplace `Restore` button | **DONE** | #377 (`f111c2a4`) | Live verified |
| 41 | Polish `Export Artwork` dialog, Color Dialog framing, PWA install modal, 5 panel spacing items | **DONE** | #378 (`498ef208`), #379 (`7f5f53ba`) | Live verified (`Layers` 2-row footer unclipped) |
| 42 | Color-picker Eyedropper preserves selection & applies directly to Fill/Stroke/Canvas Bg | **DONE** | #380 (`0b960cb1`) | Live verified (`final_step_2049.png`) |
| 43 | Preserve unmultiplied RGB across `Opacity:` slider drags (fix black collapse) | **DONE** | #381 (`db56d320`) | Live verified (`final_step_2063.png`) |
| 44 | Preserve transparency under `Solid Shadow` (scale by fill alpha + 2-quad Rect extrusion) | **DONE** | #382 (`dcde5aaa`) | Live verified (`final_step_2084.png`) |

---

## 2. Open Requests, Known Minor Defects & Roadmap

| ID | Priority | Item | Status | Next Concrete Action |
|---|---|---|---|---|
| **CS6-LIVE-01** | P0 | Side-by-side live `Fireworks.exe` verification & `>= 9/10` sign-off on all rubric rows | **IN PROGRESS** | Host Computer Use unlocked and verified (`Fireworks.exe` baselines captured). Continue systematic tool-by-tool sign-off against [rubric](../audits/CS6-1TO1-PARITY-RUBRIC-2026-12-24.md). |
| **RLS-048** | P0 | Publish `v0.4.8` release (binaries, DEB, web bundle, SBOM, checksums) | **OPEN** | Bump versions across root workspace & `app/Cargo.toml`, regenerate changelog via `xtask changelog`, tag & push `v0.4.8`, verify `.github/workflows/release.yml`. |
| **EXT-DEF-01** | P1 | Confirm whether `Intelligence` extension should start **disabled** by default so the `AI` rail is hidden out of the box | **OPEN** | Decide default state; currently `Intelligence` starts active (`1/13 active`), keeping the `AI` section visible. |
| **UI-PROP-05** | P2 | Floating `Properties` Col 5 (`No Style`) slightly clips at default ~980px width on 1280px viewport | **FIXED (pending PR)** | Raised floating width cap 980→1160px via `floating_properties_default_width` (`layout.rs`); unit test `floating_properties_default_width_fits_column_five_at_1280`. Awaiting build-matched visual confirmation + PR. |
| **MD-01** | P2 | Inline formatting inside `# Heading` lines + verify `Edit -> Clear Document` clears active buffer reliably | **FIXED (pending PR)** | Extracted pure `markdown_inline_job` parser; `#`/`##`/`###` headings now route through `render_markdown_inline` so `**bold**`/`*italic*`/`` `code` `` render as formatting. `Clear Document` verified correct (`content.clear()` + status). Tests `markdown_inline_job_strips_markers_and_applies_formats`, `markdown_heading_inline_markup_does_not_leak_markers`. Awaiting PR. |
| **SVG-359** | P1 | `img2svg` integration & full SVG import/edit/save vector compatibility audit | **OPEN** | Tracked in [#359](https://github.com/aliasfoxkde/FireCraft/issues/359) and `SVG-01`. |
| **FW-289** | P1 | Full `.fw.png` two-way Adobe Fireworks CS6 round-trip verification (encoding, filters, textures, gradients) | **OPEN** | Tracked in [#289](https://github.com/aliasfoxkde/FireCraft/issues/289). Requires CS6 reference open/edit/save/reopen evidence. |
| **BRUSH-KRITA** | P2 | Deeper Krita-inspired paintbrush dynamics (tilt, velocity/pressure curves, custom brush tip library, touch support) | **OPEN** | Audit current Krita dynamics preset options in `panels/properties.rs` & `app/brush` and expand with tests. |
| **CSS-GRAD** | P2 | Expand editable CSS Properties panel with full multi-stop gradient CSS/HTML copy & live round-trip | **OPEN** | Verify and expand `panels/bodies.rs` CSS panel for multi-stop linear/radial gradients and HTML snippet output. |
| **EXT-MKT-ESC** | P3 | Pressing `Escape` inside Store Marketplace does not always dismiss it when a widget holds focus | **FIXED (pending PR)** | Root cause: global `shortcuts_with_deferred_close` consumed Escape before the marketplace window ran, resetting the tool behind the catalog. Added a marketplace-priority Escape guard in `layout/shortcuts.rs` that closes the catalog first. Test `marketplace_escape_closes_catalog_without_resetting_the_tool`. Awaiting PR. |
| **AT-10** | P1 | Build-matched functional + visual receipt audit for all 99 features in `docs/planning/v1-quality-program/` | **OPEN** | Tracked in [TASKS.md](../TASKS.md). |
---

## 3. Parity Closeout Receipt (2026-12-27, `work/parity-closeout-2026-12-27`, PR #392)

Build SHA under test: `09ed792c` (fixes in `150ec3ac`). Captures via `scripts/gui-shot.sh` (app `--screenshot` path, Xvfb, software GL, throwaway XDG home).

| Task | Commit | Regression tests | Visual evidence | Gate |
|---|---|---|---|---|
| UI-PROP-05 | `150ec3ac` | `floating_properties_default_width_fits_column_five_at_1280` | `docs/planning/v1-quality-program/evidence/parity-closeout-2026-12-27/ui-prop-05-floating-properties-1280.png` (1280×800, dark, `--state properties-floating`; Col 5 Combine/No Style unclipped) | fmt/clippy clean; app lib 792 passed / 0 failed |
| MD-01 | `150ec3ac` | `markdown_inline_job_strips_markers_and_applies_formats`, `markdown_heading_inline_markup_does_not_leak_markers` | `…/md-01-markdown-heading-inline.png` (1360×860, `--state markdown-headings`; heading preview shows bold/italic/code, no literal markers) | same |
| EXT-MKT-ESC | `150ec3ac` | `marketplace_escape_closes_catalog_without_resetting_the_tool` | `…/ext-mkt-esc-marketplace-open.png` (1360×860, `--state marketplace`; catalog foreground) | same |

CI on PR #392 head `09ed792c`: fmt, wasm32, gate, Windows, Rust coverage, Analyze Rust, CodeQL, classify-change all SUCCESS.

Independent review (reviewer agent, 2026-12-27): no blockers. Two minor findings fixed in the review commit:
- Marketplace Escape guard now skips the minimized pill state (`!marketplace_minimized`) so Escape reaches the editor when only the corner pill shows.
- Floating Properties window id bumped `v2`→`v3` so egui's persisted ~980px size cannot shadow the new 1160px default; width test doc-comment now states it guards the constant, not the rendered layout.
- Heading routing extracted into pure `markdown_heading_line` (longest-prefix-first) and pinned by `markdown_heading_line_routes_every_level_to_the_inline_parser`.
- Nit accepted as-is: marketplace guard stays ahead of menu/flyout Escape consumers because the catalog is the foreground surface.

Post-review gate: fmt clean, clippy `-D warnings` clean, focused tests 5/5 pass, full app lib suite 793 passed / 0 failed / 2 ignored. Evidence PNGs recaptured at the post-review build.

CI on the review-fix head `27110eb7`: fmt, wasm32, gate, Windows, Rust coverage, Analyze Rust, CodeQL, classify-change all SUCCESS; PR mergeable. **Not merged** — held for the concurrent GUI session per owner instruction.
