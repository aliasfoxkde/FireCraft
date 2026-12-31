# Session TODO & Status Tracker — 2026-12-30

**Consolidated request ledger**, refreshed 2026-12-31 after #481 merged. This status snapshot supersedes the original 2026-12-30 labels where they differ.

**Companion docs:**
- [SESSION-AUDIT-AND-REGRESSION-LEDGER-2026-12-30.md](../audits/SESSION-AUDIT-AND-REGRESSION-LEDGER-2026-12-30.md)
- [SESSION-POSTMORTEM-AND-FULL-REQUEST-LOG-2026-12-30.md](../audits/SESSION-POSTMORTEM-AND-FULL-REQUEST-LOG-2026-12-30.md)
- [docs/TASKS.md](../TASKS.md)
- [CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md](../planning/CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md)

> **Status key:**
> - **MERGED** — in `origin/main`; live Pages verification is tracked separately.
> - **IN PR #N** — implemented and pushed to open PR `#N`; **NOT VERIFIED LIVE** until merged into `main`, deployed, and inspected with browser/computer-use.
> - **OPEN** — not implemented yet.
> - **PLATFORM LIMIT** — browser security restriction; requires native desktop app or proxy.
> - **EXTERNAL ISSUE** — tracked in GitHub Issues; do not close without repro/fix.

---

## 1. Regressions

| Status | Item | Location / PR |
|---|---|---|
| **MERGED** | Restore PR `#452` top-bar icons (`Swap`/`Hand`/`Zoom` `20×20` `menu_icon_btn`, stroke `1.1`) | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Restore PR `#452` zoom combo (`.width(56.0)`, `.small()`) | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Restore PR `#452` `Version` dropdown label (`"Version"`, `.width(72.0)`, drop version suffix) | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Restore PR `#452` flat borderless `Fullscreen` button (`.frame(false)`) | PR `#480`, merged as `0a4d16be` |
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
| **MERGED** | Live Shift-constrain previews (`Pen`, `Line`, `KnifeCut`, `PolygonLasso`) | PR `#480`, merged as `0a4d16be` |
| **MERGED** | `Radial`/`Diamond` gradient centering + mesh subdivision | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Gradient stop edge hit areas (`0%`/`100%`) & track alignment | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Document thumbnail recursion into `Shape::Group` + real silhouettes | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Subselect Delete removes only selected child inside group (not whole group) | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Group fill/stroke propagation & group-only filters dropped on Ungroup | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Live Text `B`/`I`/`U`, `Monospace`, synthetic bold, inline sizing (`240px`, `wrap_width`) | PR `#480`, merged as `0a4d16be` |
| **MERGED** | `snap_selected_to_pixel` uses `obj.translate(...)` instead of `set_bounds` | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Clamp 4 remaining `.desired_width(f32::INFINITY)` dialogs | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Bottom dock height creep on `Properties`/`Symbol Properties` switch & Extensions card equal heights | PR `#480`, merged as `0a4d16be` |
| **IN PR #487** | Bottom/new panel group header `⧉` / `≡` buttons clipped at right edge (commit `0db10b98`) | `app/src/panels/mod.rs` |
| **IN PR #487** | Layers panel footer buttons cut off when resizing shorter (commit `0db10b98`) | `app/src/panels/tabs/name_cell.rs`; locally revalidated after reconciliation, Pages not verified |

### Open / Platform Limits
| Status | Item | Notes |
|---|---|---|
| **OPEN** | Subselect selection/editing for **internal vertices of `obj.path_holes`** (punched paths) | Not implemented |
| **OPEN** | Fast-stroke brush/pencil lag & Krita-style stabilizer | Deferred; audit default smoothing |
| **OPEN** | Web/WASM `File → Preview in Browser` & `File → Exit` live verification | Handlers exist (`open_browser_html_preview`, `close_all_tabs_on_web_exit`); browsers may block `window.open` from `requestAnimationFrame` and fall back to download |
| **OPEN** | Verify `Check for Updates` against the published `v0.4.10` release | Release is live; validate displayed latest version and comparison behavior |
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
| **MERGED** | Replace last 4 raw `egui::color_picker` popups with shared `cs6_color_popup_body` | PR `#486`, merged as `f24c1568`; shared popup opened in local Chromium |
| **MERGED** | `Mixer` panel mockup match (inline `#HEX` next to swatches + `Dec/Hex` toggle) | PR `#486`, merged as `f24c1568`; hex values and Dec toggle checked in local Chromium |
| **IN PR #487** | Align right-side `⧉` / `≡` button pairs across toolbar, document tab strip, and bottom dock | `app/src/layout/toolbar.rs`, `app/src/layout/chrome.rs` |
| **IN PR #487** | Rename Optimize panel action to `Image Preview…` and open `File → Image Preview…` | Verified in a local wasm browser run at 1360×860; live Pages still unverified |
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
| **MERGED** | Floating text toolbar drag-to-move grip (`⋮⋮`) & `⋯` More Options menu | PR `#485`, merge `d1e9e049`; gate passed after merge (early merge recorded in postmortem) |
| **IN PR #487** | Smart/dynamic `Bitmap Options (Resize / DPI)…` right-click option when raster image is selected | `app/src/canvas.rs` |
| **OPEN** | Per-object bitmap-only DPI/resampling override (separate from document Image Size) | Future enhancement |
| **OPEN** | Implement **#8 Procedural Pattern, Spiral & Texture Generator** | Planned in `CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md` |
| **OPEN** | Vector stroke metadata / convert drawing strokes to editable vectors | Design follow-up |
| **OPEN** | Optional history/tracking suspension toggle for performance | Design follow-up |

---

## 5. Hardening, Verification, Releases & External Issues

| Status | Item | Notes |
|---|---|---|
| **MERGED** | Merge PR `#480` (`ab357e6d`) after its gate was green | Merged as `0a4d16be` |
| **MERGED** | Merge PR `#485` | Merged as `d1e9e049`; gate later passed, but early auto-merge violated the green-before-merge rule |
| **MERGED** | Reconcile color popup branch onto current main | Merged as `f24c1568`; required checks passed and branches/worktree cleaned |
| **IN PR #487** | Reconcile UI polish branch and refresh session records | Local branch now includes #481, #486, and #488 via merge commit `ba859930`; fmt/module-size, Clippy, docs links, app tests, and Aegis pass (863 unit, 12 CLI, 5 hygiene, 10 MCP; 2 ignored); removed the one stale Aegis key identified by the read-only report; local Chromium receipts are recorded above; merge requires pushing this head and a terminal green required gate |
| **OPEN** | Delete merged branches/worktrees after preserving needed user data | Verify branch/worktree ownership before cleanup |
| **OPEN** | Verify live GitHub Pages (`BUILD-INFO.txt`) & run real `computer-use` / browser audit on every `IN PR` item above | Mark `[x]` only with live evidence |
| **OPEN** | Delete **13 dead pre-split orphan duplicate files** (~7,500 lines) & add `scripts/check_orphans.py` to CI | Listed in `SESSION-AUDIT-AND-REGRESSION-LEDGER-2026-12-30.md` |
| **MERGED** | PR `#488` Shapes tab extraction | Merged as `4d7f262b`; 10 checks passed |
| **MERGED** | PR `#481` coverage floor and Clippy fix | Merged as `8aabddc0`; #487 has the merge locally |
| **OPEN** | Rebase and locally validate PR `#483` | Old head is cleanly mergeable and historical checks passed; reconcile current `main` before merge |
| **IN PR #439** | Resolve PR `#439` Aegis scan findings | Removed source line-number ranges that triggered eight false `zip-code` findings; local Aegis and docs link checks pass; fix pushed as `198a7ea`; PR checks pending |
| **OPEN** | Triage draft PRs `#474` and `#443` | Preserve unique changes, reconcile current `main`, validate locally, then merge or close with recorded disposition |
| **OPEN** | Complete PCA browser/computer-use validation on `audit/product-completeness-e2e-2026-12-29` | Preserve worktree |
| **EXTERNAL ISSUE** | `#289` Decoding Fireworks PNGs errors | Do not close |
| **EXTERNAL ISSUE** | `#254` Windows: Two minor bugs and a request | Do not close |
| **EXTERNAL ISSUE** | `#249` File Picker on Windows doesn't like network paths | Do not close |
