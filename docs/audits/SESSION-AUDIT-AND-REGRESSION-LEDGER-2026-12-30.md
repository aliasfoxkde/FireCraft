# Session Audit, Regression Ledger & Hardening Plan — 2026-12-30

**Base audited:** `origin/main` at `21c9875d` (includes `v0.4.10` bump `e09f02f1`, PR `#473`, `#475`, `#476`, `#477`, `#478`).  
**Companion docs:** [docs/TASKS.md](../TASKS.md) · [CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md](../planning/CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md).

> **Verification rule:** An item is marked `[x]` only with build-matched test/CI receipts. Items in open PRs are marked **IN PR** until merged into `main` and rebuilt on GitHub Pages.

## 1. Active PR Matrix (9 Open PRs)

| PR | Branch | HEAD | Mergeable | Scope & Notes |
|---|---|---|---|---|
| **#442** | `fix/uno-card-text-filters-trim` | `561f7826` | `MERGEABLE` | Uno card fixes: `AutoShapeKind::Infinity`, `ColorFill`, Magic Eraser auto-trim, New Document print units, native Print Properties, `Intelligence` bottom gap, re-wired `app/src/app/object_tests.rs` (30 tests). `gate` in progress; all other jobs green. |
| **#479** | `fix/object-snapping` | `a33bdfd4` | `MERGEABLE` | 15 fixes + regenerated `app/tests/golden/simple.png` (`288 -> 340` bytes for `corner_radius` fix): object-to-object snapping, Knife Shift 45° & gradient fill preservation, 5 `"×"` search clear buttons, Fire shape, Layers single-row header, shared color picker Transparent button, Optimize format-gated color count, Palette CS6 Transparent button, Align/Distribute/Space shrink fix, copy/paste color shift (`adjust_color_for_effects`), duplicate closed-path stroke removal, absolute 15° Shift rotation snap, rounded-rect `corner_radius`, Eraser starburst fix + empty transparent bitmap removal on pointer-up. |
| **#480** | `feat/app-defaults-presets` | `c2d4f7ec` | `MERGEABLE` | Preferences -> Defaults & 5 starter presets (`Transparent`, `White`, `Black`, `Match Workspace`, `Custom Color`, size/DPI/export format), **all 4 PR `#452` header regressions restored**, Extensions equal-height cards + deterministic bottom dock heights, live Shift-constrain previews (`Pen`/`Line`/`Knife`/`PolygonLasso`), `Radial`/`Diamond` gradient centering + mesh subdivision, Gradient stop edge hit areas + alignment, Document thumbnail `Shape::Group` recursion, Subselect group-member Delete, responsive `Align` & `Mixer`, and #8 Procedural Pattern/Spiral/Texture Generator roadmap entry. |
| **#481** | `fix/coverage-floor-and-clippy-2026-12-31` | external | `MERGEABLE` | Ratchets `app/` coverage floor and fixes `field_reassign` lint. |
| **#482** | `refactor/extract-panel-management-2026-12-31` | external | `MERGEABLE` | Extracts panel management to `app/panels.rs` (rebase after `#479`/`#480` to avoid `app.rs` conflict). |
| **#483** | `refactor/extract-canvas-transform-box-2026-12-31` | external | `MERGEABLE` | Extracts `draw_transform_box` to `canvas/transform_box.rs` (rebase after `#479`/`#480` to avoid `canvas.rs` conflict). |
| **#474** | `work/extensions-marketplace-settings-2026-12-30` | draft | `MERGEABLE` | Extensions marketplace & preferences improvements. |
| **#443** | `work/systematic-enhancements-2026-12-28` | draft | `UNKNOWN` | Systematic enhancements program. |
| **#439** | `audit/perf-and-windows-triage-2026-12-29` | open | `UNKNOWN` | Docs audit for brush, baseline, and Windows triage. |

**Already merged this session:**
- [x] **PR `#473`** (`21505a55`) — `pages.yml` fixed (`ide/index.js`, `grep -Fq`), unblocking GitHub Pages deploys.
- [x] **PR `#476`** (`56260aa9`) — text-box word wrapping & resize (`TextStyle::wrap_width`, preserving font size).
- [x] **PR `#475`** (`21c9875d`) — AI Settings width clamp, popup outside-click reopen fix, zero-config Memory & RAG.

## 2. Commit-History Audit of Split Refactors (`#447`–`#452`) & Churn (`#453`–`#471`)

| PR | SHA | Line Delta | Verified Finding |
|---|---|---|---|
| **#447** (`edit.rs`) | `87603b63` | `+892 / -2314` | **REGRESSION (OPEN):** Silently dropped **24 unit tests** (delete/marquee/group/undo/redo + 15 clipboard/paste tests) while claiming to preserve all test coverage. |
| **#448** (`object.rs`) | `0aca8d38` | `+3339 / -3292` | `0` missing functions, **but orphaned `app/src/app/object_tests.rs` (30 tests)** — re-wired in PR `#442`. |
| **#449** (`tools.rs`) | `f6256f28` | `+2629 / -2717` | `0` missing functions — clean split. |
| **#450** (`setup.rs`) | `340e3e97` | `+2088 / -2061` | `0` missing functions — clean split. |
| **#452** (`menus.rs`) | `f1815152` | `+2414 / -3829` | **REGRESSION (MOSTLY IN PR `#480`):** Extracted from a stale pre-`#418` snapshot — reverted `Swap`/`Hand`/`Zoom` `20×20` icons, `77%` zoom `56px .small()`, `Version` dropdown `72px "Version"`, flat borderless `Fullscreen` `.frame(false)` (all 4 restored in PR `#480`), plus dropped `pending_version_nav` and `v0.4.5` link (still open). |
| **#453–#471** | 19 commits | `module-size-allow.txt` | **Churn loop:** 19 consecutive commits toggling `code_workspace.rs` ceiling with no code change. |

## 3. Verified Remaining Work & Hardening Checklist

### P0 — Merge & Deploy In-Flight Fixes
- [ ] Merge PR **`#442`** (`561f7826`) once `gate` completes green.
- [ ] Merge PR **`#479`** (`a33bdfd4`) once all checks complete green.
- [ ] Merge PR **`#480`** (`c2d4f7ec`) once all checks complete green.
- [ ] Verify GitHub Pages rebuilds on the merged `main` SHA (`BUILD-INFO.txt`) and visually check header icons, `Version` dropdown, Extensions cards, Radial gradient, Gradient stops, Document thumbnail, Align/Mixer panels.
- [ ] Coordinate/rebase external PRs **`#481`**, **`#482`**, and **`#483`** after `#479` and `#480` land.

### P1 — Hardening PR (Restore Dropped Tests, Orphans & Verified Code Bugs)
- [ ] Restore the **24 deleted `edit.rs` unit tests** from `87603b63^:app/src/app/edit.rs` into `app/src/app/edit/tests.rs`.
- [ ] Delete the **13 dead pre-split orphan duplicate files** (~7,500 lines) verified on disk:
  - `app/src/app/object/{boolean,layer_management,path_editing,path_operations}.rs`
  - `app/src/canvas/{context_menu,draw_obj}.rs`
  - `app/src/dialogs/setup/drafts.rs`
  - `app/src/panels/properties/{body,document_inspector,gradient,stroke_shape_column,symbol,tool_controls}.rs`
- [ ] Add `scripts/check_orphans.py` to `main` and wire it into CI so future refactors cannot orphan modules or tests.
- [ ] Restore **`pending_version_nav`** dropped in PR `#452` (`f1815152`).
- [x] Fix **`snap_selected_to_pixel`** (`app/src/app/object/path/remaining.rs:269`): replaced `obj.set_bounds(...)` with `obj.translate(...)` (in PR `#480`).
- [x] Clamp the **4 remaining `.desired_width(f32::INFINITY)` dialogs** (in PR `#480`):
  - `app/src/dialogs/commands.rs:58`
  - `app/src/dialogs/file_browser.rs:508`
  - `app/src/dialogs/mcp_cli.rs:201`
  - `app/src/dialogs/setup/prefs_preview.rs:231`

### P2 — Features, UX & Platform Gaps
- [ ] Add Subselect vertex selection/editing for **internal vertices of `obj.path_holes`** (punched paths).
- [ ] Implement **#8 Procedural Pattern, Spiral & Texture Generator** (planned in `CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md`).
- [ ] Audit remaining tools for fast-stroke / zoom-in vector rendering quality gaps (Krita-style stabilizer deferred).
- [ ] Publish clean **`v0.4.10` / `v0.4.xx` GitHub Release** (or align `Check for Updates` comparison against the latest published tag — currently `v0.4.9`).
- [ ] Local AI over plain HTTP from HTTPS PWA (`http://192.168.0.202:8082/v1`) — documented browser Mixed Content/CORS limit (requires HTTPS proxy, SSH tunnel to `localhost`, or native `firecraft.exe`).
- [ ] Complete PCA browser/computer-use validation on `audit/product-completeness-e2e-2026-12-29` (`C:\Repos\FireCraft-wt-pca`).

### P3 — External GitHub Bug Issues & Branch Hygiene
- [ ] `#289` — Decoding Fireworks PNGs errors (awaits real-world CS6 files; do not close).
- [ ] `#254` — Windows: Two minor bugs and a request (do not close).
- [ ] `#249` — File Picker on Windows doesn't like network paths (do not close).
- [ ] Prune stale merged remote branches (`fix/ai-settings-dialog-width`, `fix/text-wrap-resize`, `fix/text-convert-to-path-2026-12-30`) and temporary worktrees once PRs merge.
- [ ] Preserve dirty root worktree `C:\Repos\FireCraft` (`fix/css-copy-gradients`) and `C:\Repos\FireCraft-wt-pca`.
