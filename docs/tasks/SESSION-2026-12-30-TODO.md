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
| **MERGED** | Restore `pending_version_nav` dropped in PR `#452` (`f1815152`) | PR `#474` (`f4a4c151`); live version switching verified |
| **VERIFIED LOCAL** | Restore the direct `v0.4.5` menu entry | URL test passes; local WASM menu visibly shows “v0.4.5 — Archived release”; archive BUILD-INFO returned HTTP 200. Current Pages has not received this branch. |
| **VERIFIED LOCAL** | Restore the **22 verified missing `edit.rs` unit tests** dropped in PR `#447` (`87603b63`) | Restored from `87603b63^:app/src/app/edit.rs` → `app/src/app/edit/tests.rs`; 22 targeted and full app tests pass |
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
| **MERGED** | Bottom/new panel group header `⧉` / `≡` buttons clipped at right edge (fix commit `0db10b98`) | PR `#487`, merged as `ebc418a3`; live-checked on Pages build `f4a4c151` |
| **MERGED** | Layers panel footer buttons cut off when resizing shorter (fix commit `0db10b98`) | PR `#487`, merged as `ebc418a3`; live-checked on Pages build `f4a4c151` |

### Open / Platform Limits
| Status | Item | Notes |
|---|---|---|
| **OPEN** | Subselect selection/editing for **internal vertices of `obj.path_holes`** (punched paths) | Not implemented |
| **OPEN** | Fast-stroke brush/pencil lag & Krita-style stabilizer | Deferred; audit default smoothing |
| **VERIFIED LOCAL** | Web/WASM `File → Preview in Browser` & `File → Exit` | Chromium local WASM: Preview opened a second FireCraft Preview tab for the blank 1920×1080 document; Exit closed the document, returned to Welcome, and reported “close the browser tab to exit.” Zero console errors; this is local, not live Pages evidence. |
| **VERIFIED LIVE** | Verify `Check for Updates` against the published `v0.4.10` release | Updater dialog reported latest release v0.4.10 on Pages build `f4a4c151` |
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
| **MERGED** | Responsive `Align` panel (no `44px` cap) & RGB gradient sliders in `Mixer` | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Unified Stroke/Fill swatch borders (CS6 inner gutter, `StrokeKind::Inside`, subtle caret) | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Replace last 4 raw `egui::color_picker` popups with shared `cs6_color_popup_body` | PR `#486`, merged as `f24c1568`; shared popup opened in local Chromium |
| **MERGED** | `Mixer` panel mockup match (inline `#HEX` next to swatches + `Dec/Hex` toggle) | PR `#486`, merged as `f24c1568`; hex values and Dec toggle checked in local Chromium |
| **MERGED** | Align right-side `⧉` / `≡` button pairs across toolbar, document tab strip, and bottom dock | PR `#487`, merged as `ebc418a3`; live visual evidence is limited to panel group headers |
| **MERGED** | Rename Optimize panel action to `Image Preview…` and open `File → Image Preview…` | PR `#487`, merged as `ebc418a3`; locally verified in wasm browser at 1360×860 |
| **MERGED** | `Help` menu cleanup: remove `"FireCraft"` (except `About FireCraft…`), 4 groups, alphabetical per group | PR `#487`, merged as `ebc418a3`; locally visually checked |
| **MERGED** | Link `Info` panel ↔ `File Info…` dialog (`File Info…`, `Image Preview…`, `Canvas Size…`) | PR `#487`, merged as `ebc418a3` |
| **MERGED** | `Image Size` dialog: add `⇅` Width ↔ Height swap button & align both boxes/columns | PR `#487`, merged as `ebc418a3`; locally visually checked |
| **MERGED** | Context menu `Convert to…` submenu (`Path` / `Path (Text Outlines)`, `Bitmap (Flatten Selection)`, `Symbol…`) | PR `#487`, merged as `ebc418a3` |

---

## 4. Enhancements & Features

| Status | Item | Location / PR |
|---|---|---|
| **MERGED** | Zero-config built-in Memory & RAG docs | PR `#475` (`21c9875d`) |
| **MERGED** | `AutoShapeKind::Infinity` shape | PR `#442` (`f1829da6`) |
| **MERGED** | New Document print units (in / mm / cm) & native Print Properties | PR `#442` (`f1829da6`) |
| **MERGED** | Preferences → Defaults tab & 5 starter presets (`Transparent`, `White`, `Black`, `Match Workspace`, `Custom`) | PR `#480`, merged as `0a4d16be` |
| **MERGED** | Floating text toolbar drag-to-move grip (`⋮⋮`) & `⋯` More Options menu | PR `#485`, merge `d1e9e049`; gate passed after merge (early merge recorded in postmortem) |
| **MERGED** | Smart/dynamic `Bitmap Options (Resize / DPI)…` right-click option when raster image is selected | PR `#487`, merged as `ebc418a3` |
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
| **MERGED** | PR `#487` UI polish and panel clipping fixes | Merged in the subsequent panel extraction/current-main history; its Help, Image Preview, Mixer, color popup, Image Size, group-header and Layers footer evidence is recorded in the postmortem and live receipts |
| **IN PROGRESS** | Delete merged branches/worktrees after preserving needed user data | Closed local merged refs for #472/#491 and a redundant module-size branch; removed duplicate detached Agentic IDE worktree. GitForge has no #480–#491 branch refs. Retain dirty baseline/whiteboard worktrees and triage the remaining unique branches before removal. |
| **OPEN** | Verify live GitHub Pages (`BUILD-INFO.txt`) & run real `computer-use` / browser audit on every `IN PR` item above | Mark `[x]` only with live evidence |
| **VERIFIED LOCAL** | Delete 12 verified dead pre-split duplicate files and add `scripts/check_orphans.py` to CI | Files removed; active `panels/properties/symbol.rs` retained; script and two self-tests wired into GitHub and GitForge CI; local guard tests pass, combined exact-head gate pending |
| **MERGED** | PR `#488` Shapes tab extraction | Merged as `4d7f262b`; 10 checks passed |
| **MERGED** | PR `#481` coverage floor and Clippy fix | Merged as `8aabddc0`; #487 has the merge locally |
| **MERGED** | PR `#483` canvas transform-box extraction | Merged to `main` as `f9df0f21` |
| **MERGED** | Resolve PR `#439` Aegis scan findings | Removed source line-number ranges that triggered eight false `zip-code` findings; merged as `43208eab` |
| **MERGED** | Reconcile and merge systematic-enhancements PR | PR `#443` merged as `cce1324c` after all required exact-head checks passed; feature branch and worktree are being closed out |
| **OPEN** | Complete PCA browser/computer-use validation on `audit/product-completeness-e2e-2026-12-29` | Preserve worktree |
| **EXTERNAL ISSUE** | `#289` Decoding Fireworks PNGs errors | Do not close |
| **EXTERNAL ISSUE** | `#254` Windows: Two minor bugs and a request | Do not close |
| **EXTERNAL ISSUE** | `#249` File Picker on Windows doesn't like network paths | Do not close |
