# Session TODO & Status Tracker — 2026-12-30

**Single source of truth** consolidating every request, regression, bug fix, UI polish item, enhancement, and hardening task from the 2026-12-30 session.

**Companion docs:**
- [SESSION-AUDIT-AND-REGRESSION-LEDGER-2026-12-30.md](../audits/SESSION-AUDIT-AND-REGRESSION-LEDGER-2026-12-30.md)
- [SESSION-POSTMORTEM-AND-FULL-REQUEST-LOG-2026-12-30.md](../audits/SESSION-POSTMORTEM-AND-FULL-REQUEST-LOG-2026-12-30.md)
- [docs/TASKS.md](../TASKS.md)
- [CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md](../planning/CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md)

> **Status key:**
> - **MERGED** — in `origin/main` (check `BUILD-INFO.txt` to confirm live GitHub Pages deploy).
> - **IN PR #N** — implemented and pushed to open PR `#N`; **NOT VERIFIED LIVE** until merged into `main`, deployed, and inspected with browser/computer-use.
> - **OPEN** — not implemented yet.
> - **PLATFORM LIMIT** — browser security restriction; requires native desktop app or proxy.
> - **EXTERNAL ISSUE** — tracked in GitHub Issues; do not close without repro/fix.

---

## 1. Regressions

| Status | Item | Location / PR |
|---|---|---|
| **IN PR #480** | Restore PR `#452` top-bar icons (`Swap`/`Hand`/`Zoom` `20×20` `menu_icon_btn`, stroke `1.1`) | `app/src/menus/menu_bar.rs` |
| **IN PR #480** | Restore PR `#452` zoom combo (`.width(56.0)`, `.small()`) | `app/src/menus/menu_bar.rs` |
| **IN PR #480** | Restore PR `#452` `Version` dropdown label (`"Version"`, `.width(72.0)`, drop version suffix) | `app/src/menus/menu_bar.rs` |
| **IN PR #480** | Restore PR `#452` flat borderless `Fullscreen` button (`.frame(false)`) | `app/src/menus/menu_bar.rs` |
| **OPEN** | Restore `pending_version_nav` and `v0.4.5` release link dropped in PR `#452` (`f1815152`) | `app/src/menus/` |
| **OPEN** | Restore **24 deleted `edit.rs` unit tests** dropped in PR `#447` (`87603b63`) | From `87603b63^:app/src/app/edit.rs` → `app/src/app/edit/tests.rs` |
| **MERGED** | Re-wire orphaned `app/src/app/object_tests.rs` (30 tests) from PR `#448` (`0aca8d38`) | PR `#442` (`f1829da6`) |
| **MERGED** | Fix `pages.yml` deploy regression (`ide/index.js`, `grep -Fq`) | PR `#473` (`21505a55`) |

---

## 2. Bug Fixes

### Merged to `main` (verify live after Pages rebuild)
| Status | Item | Location / PR |
|---|---|---|
| **MERGED** | Text-box resize wraps text (`TextStyle::wrap_width`) instead of scaling font | PR `#476` (`56260aa9`) |
| **MERGED** | AI Settings popup width clamp & outside-click reopen fix | PR `#475` (`21c9875d`) |
| **MERGED** | Missing `ColorFill` live filter | PR `#442` (`f1829da6`) |
| **MERGED** | Magic Eraser auto-trim bounding box after removing white space | PR `#442` (`f1829da6`) |
| **MERGED** | Object-to-object snapping | PR `#479` (`db71031e`) |
| **MERGED** | Knife tool Shift 45° snap & `Shape::Gradient` fill preservation | PR `#479` (`db71031e`) |
| **MERGED** | Align/Distribute/Space vertical shrink bug | PR `#479` (`db71031e`) |
| **MERGED** | Copy/paste color shift (`doc::adjust_color_for_effects`) | PR `#479` (`db71031e`) |
| **MERGED** | Duplicate closed-path stroke & zoom-in gap rendering | PR `#479` (`db71031e`) |
| **MERGED** | Double-rotation Shift snapping (absolute 15° snap) | PR `#479` (`db71031e`) |
| **MERGED** | Rounded rectangle `corner_radius` rasterization + golden `simple.png` | PR `#479` (`db71031e`) |
| **MERGED** | Eraser starburst miter-spike artifact & empty transparent bitmap removal on pointer-up | PR `#479` (`db71031e`) |

### In Open PRs (`NOT VERIFIED LIVE`)
| Status | Item | Location / PR |
|---|---|---|
| **IN PR #480** | Live Shift-constrain previews (`Pen`, `Line`, `KnifeCut`, `PolygonLasso`) | `app/src/geometry.rs`, `app/src/canvas.rs`, `app/src/app.rs` |
| **IN PR #480** | `Radial`/`Diamond` gradient centering + mesh subdivision | `crates/doc`, `app/src/formats/svg_import.rs`, `app/src/canvas.rs` |
| **IN PR #480** | Gradient stop edge hit areas (`0%`/`100%`) & track alignment | `app/src/panels/properties.rs` |
| **IN PR #480** | Document thumbnail recursion into `Shape::Group` + real silhouettes | `app/src/panels/geometry.rs`, `app/src/panels/properties.rs` |
| **IN PR #480** | Subselect Delete removes only selected child inside group (not whole group) | `app/src/app/edit/edit_ops.rs` |
| **IN PR #480** | Group fill/stroke propagation & group-only filters dropped on Ungroup | `app/src/app.rs`, `app/src/panels/properties.rs` |
| **IN PR #480** | Live Text `B`/`I`/`U`, `Monospace`, synthetic bold, inline sizing (`240px`, `wrap_width`) | `app/src/canvas.rs`, `app/src/canvas/text.rs` |
| **IN PR #480** | `snap_selected_to_pixel` uses `obj.translate(...)` instead of `set_bounds` | `app/src/app/object/path/remaining.rs` |
| **IN PR #480** | Clamp 4 remaining `.desired_width(f32::INFINITY)` dialogs | `commands.rs`, `file_browser.rs`, `mcp_cli.rs`, `prefs_preview.rs` |
| **IN PR #480** | Bottom dock height creep on `Properties`/`Symbol Properties` switch & Extensions card equal heights | `app/src/layout/chrome.rs`, `notebook_terminal_ext.rs` |
| **IN PR #487** | Bottom/new panel group header `⧉` / `≡` buttons clipped at right edge (commit `0db10b98`) | `app/src/panels/mod.rs` |
| **IN PR #487** | Layers panel footer buttons cut off when resizing shorter (commit `0db10b98`) | `app/src/panels/bodies.rs` |

### Open / Platform Limits
| Status | Item | Notes |
|---|---|---|
| **OPEN** | Subselect selection/editing for **internal vertices of `obj.path_holes`** (punched paths) | Not implemented |
| **OPEN** | Fast-stroke brush/pencil lag & Krita-style stabilizer | Deferred; audit default smoothing |
| **OPEN** | Web/WASM `File → Preview in Browser` & `File → Exit` live verification | Handlers exist (`open_browser_html_preview`, `close_all_tabs_on_web_exit`); browsers may block `window.open` from `requestAnimationFrame` and fall back to download |
| **OPEN** | `Check for Updates` shows "ahead of latest release `v0.4.9`" | Publish clean `v0.4.10` / `v0.4.xx` GitHub Release or align comparison |
| **PLATFORM LIMIT** | Local AI over plain HTTP from HTTPS PWA | Mixed Content/CORS browser limit; requires HTTPS proxy, tunnel, or native desktop build |

---

## 3. UI / UX Polish & Cleanup

| Status | Item | Location / PR |
|---|---|---|
| **MERGED** | `"×"` clear buttons on all 5 search/filter boxes (Shapes, Common Library, Marketplace, Extension Manager, Font) | PR `#479` (`db71031e`) |
| **MERGED** | Refined Fire auto-shape contour | PR `#479` (`db71031e`) |
| **MERGED** | Layers panel single-row header with right-aligned `Opacity` | PR `#479` (`db71031e`) |
| **MERGED** | Shared color picker Transparent `[/]` button + Palette CS6 Transparent button | PR `#479` (`db71031e`) |
| **MERGED** | Optimize format-gated color count | PR `#479` (`db71031e`) |
| **MERGED** | `Intelligence` tab bottom gap | PR `#442` (`f1829da6`) |
| **IN PR #480** | Responsive `Align` panel (no `44px` cap) & RGB gradient sliders in `Mixer` | `app/src/panels/bodies.rs`, `app/src/panels/color_mixer.rs` |
| **IN PR #480** | Unified Stroke/Fill swatch borders (CS6 inner gutter, `StrokeKind::Inside`, subtle caret) | `app/src/panels/color.rs`, `app/src/panels/color_tools.rs` |
| **IN PR #486** | Replace last 4 raw `egui::color_picker` popups with shared `cs6_color_popup_body` | `app/src/tools/` |
| **IN PR #486** | `Mixer` panel mockup match (inline `#HEX` next to swatches + `Dec/Hex` toggle) | `app/src/panels/color_mixer.rs` |
| **IN PR #487** | Align right-side `⧉` / `≡` button pairs across toolbar, document tab strip, and bottom dock | `app/src/layout/toolbar.rs`, `app/src/layout/chrome.rs` |
| **IN PR #487** | Unify Optimize panel `Export Now…` with `File → Image Preview…` | `app/src/panels/bodies.rs` |
| **IN PR #487** | `Help` menu cleanup: remove `"FireCraft"` (except `About FireCraft…`), 4 groups, alphabetical per group | `app/src/menus/help.rs` |
| **IN PR #487** | Link `Info` panel ↔ `File Info…` dialog (`File Info…`, `Image Preview…`, `Canvas Size…`) | `app/src/panels/bodies.rs`, `app/src/panels/bridge_and_info.rs` |
| **IN PR #487** | `Image Size` dialog: add `⇅` Width ↔ Height swap button & align both boxes/columns | `app/src/dialogs/setup/image_size.rs` |
| **IN PR #487** | Context menu `Convert to…` submenu (`Path` / `Path (Text Outlines)`, `Bitmap (Flatten Selection)`, `Symbol…`) | `app/src/canvas.rs` |

---

## 4. Enhancements & Features

| Status | Item | Location / PR |
|---|---|---|
| **MERGED** | Zero-config built-in Memory & RAG docs | PR `#475` (`21c9875d`) |
| **MERGED** | `AutoShapeKind::Infinity` shape | PR `#442` (`f1829da6`) |
| **MERGED** | New Document print units (in / mm / cm) & native Print Properties | PR `#442` (`f1829da6`) |
| **IN PR #480** | Preferences → Defaults tab & 5 starter presets (`Transparent`, `White`, `Black`, `Match Workspace`, `Custom`) | `app/src/app_defaults.rs`, `prefs_preview.rs`, `new_document.rs` |
| **IN PR #485** | Floating text toolbar drag-to-move grip (`⋮⋮`) & `⋯` More Options menu | `app/src/canvas.rs`, `app/src/canvas/text.rs` |
| **IN PR #487** | Smart/dynamic `Bitmap Options (Resize / DPI)…` right-click option when raster image is selected | `app/src/canvas.rs` |
| **OPEN** | Per-object bitmap-only DPI/resampling override (separate from document Image Size) | Future enhancement |
| **OPEN** | Implement **#8 Procedural Pattern, Spiral & Texture Generator** | Planned in `CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md` |
| **OPEN** | Vector stroke metadata / convert drawing strokes to editable vectors | Design follow-up |
| **OPEN** | Optional history/tracking suspension toggle for performance | Design follow-up |

---

## 5. Hardening, Verification, Releases & External Issues

| Status | Item | Notes |
|---|---|---|
| **OPEN** | Merge PR `#480` (`ab357e6d`) once CI is 100% green | Required before `#485`–`#487` |
| **OPEN** | Retarget/rebase & merge stacked PRs `#485`, `#486`, `#487` onto `main`, then delete their branches | After `#480` |
| **OPEN** | Verify live GitHub Pages (`BUILD-INFO.txt`) & run real `computer-use` / browser audit on every `IN PR` item above | Mark `[x]` only with live evidence |
| **OPEN** | Delete **13 dead pre-split orphan duplicate files** (~7,500 lines) & add `scripts/check_orphans.py` to CI | Listed in `SESSION-AUDIT-AND-REGRESSION-LEDGER-2026-12-30.md` |
| **OPEN** | Rebase/triage external PRs: `#483`, `#481`, `#474` (draft), `#443` (draft), `#439` | After `#480` |
| **OPEN** | Complete PCA browser/computer-use validation on `audit/product-completeness-e2e-2026-12-29` | Preserve worktree |
| **EXTERNAL ISSUE** | `#289` Decoding Fireworks PNGs errors | Do not close |
| **EXTERNAL ISSUE** | `#254` Windows: Two minor bugs and a request | Do not close |
| **EXTERNAL ISSUE** | `#249` File Picker on Windows doesn't like network paths | Do not close |
