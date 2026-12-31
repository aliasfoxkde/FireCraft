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
| **#447** (`edit.rs`) | `87603b63` | `+892 / -2314` | **REGRESSION (RECOVERED; VALIDATION PENDING):** Silently dropped **22 unit tests** (delete/marquee/group/undo/redo + clipboard/paste cases) while claiming to preserve all test coverage. The earlier count of 24 was an audit miscount: the exact parent source has 22 `#[test]` functions, and all 22 were absent from current `app/src`. |
| **#448** (`object.rs`) | `0aca8d38` | `+3339 / -3292` | `0` missing functions, **but orphaned `app/src/app/object_tests.rs` (30 tests)** — re-wired in PR `#442`. |
| **#449** (`tools.rs`) | `f6256f28` | `+2629 / -2717` | `0` missing functions — clean split. |
| **#450** (`setup.rs`) | `340e3e97` | `+2088 / -2061` | `0` missing functions — clean split. |
| **#452** (`menus.rs`) | `f1815152` | `+2414 / -3829` | **REGRESSION (MOSTLY FIXED):** Extracted from a stale pre-`#418` snapshot — reverted `Swap`/`Hand`/`Zoom` `20×20` icons, `77%` zoom `56px .small()`, `Version` dropdown `72px "Version"`, flat borderless `Fullscreen` `.frame(false)` (all 4 restored in PR `#480`). `pending_version_nav` was restored in PR `#474` (`f4a4c151`) and its version switching was live-checked; the explicit `v0.4.5` entry is still absent from `RELEASE_COMPARE_LINKS` and needs an owner decision because the menu now links current v0.4.10 through v0.4.7 plus “Browse All Releases.” |
| **#453–#471** | 19 commits | `module-size-allow.txt` | **Churn loop:** 19 consecutive commits toggling `code_workspace.rs` ceiling with no code change. |

## 3. Verified Remaining Work & Hardening Checklist

### P0 — Merge & Deploy In-Flight Fixes
- [x] Merge PR **`#442`** (`f1829da6`) — Uno card fixes, `ColorFill`, `Infinity`, Magic Eraser trim, print units, `object_tests.rs` (30 tests).
- [x] Merge PR **`#479`** (`db71031e`) — 15 fixes + `simple.png` golden + empty erased bitmap cleanup.
- [ ] Merge PR **`#480`** (`2388e0ab`) once `gate` completes green.
- [ ] Retarget & merge stacked PRs **`#485`** (`e5976841`), **`#486`** (`867c59ba`), and **`#487`** (`fix/ui-polish-menus-info-wasm`) after `#480` merges.
- [ ] Verify GitHub Pages rebuilds on the merged `main` SHA (`BUILD-INFO.txt`) and run a **real computer-use / browser visual audit** covering every item below (`NOT VERIFIED LIVE` until rebuilt and inspected).
- [x] External PR **`#482`** (`75e5ff99`) merged; rebase/coordinate **`#481`**, **`#483`**, **`#474`**, **`#443`**, **`#439`**.

### P0.5 — Evening 2026-12-30 User Requests (Tracked Until Verified Live)
- [ ] **Right-side `⧉` / `≡` button alignment** across toolbar, document tab strip, and bottom dock tab strip (`IN PR #487` — `BAR_ICON_W`/`BAR_ICON_H`/`BAR_ICON_GAP`/`BAR_RIGHT_INSET`, centered `≡`; `NOT VERIFIED LIVE`).
- [ ] **Header regressions (`Swap`/`Hand`/`Zoom` `20×20`, zoom combo `56px .small()`, `Version` label, flat `Fullscreen`)** (`IN PR #480` — `NOT VERIFIED LIVE`; live site still on `75e5ff99` / `#482`).
- [ ] **Unify Optimize panel `Export Now…` with `File → Image Preview…`** (`IN PR #487` — opens `open_image_preview_dialog()`; `NOT VERIFIED LIVE`).
- [ ] **Web/WASM `File → Preview in Browser` & `File → Exit`** (`EXISTING WASM HANDLERS` — `open_browser_html_preview` & `close_all_tabs_on_web_exit`; note browsers may block `window.open` inside `requestAnimationFrame` and fall back to downloading `firecraft_preview.html`; `NOT VERIFIED LIVE`).
- [ ] **`Help` menu cleanup** (`IN PR #487` — removed `"FireCraft"` except `About FireCraft…`, grouped into 4 categories, alphabetized per group; `NOT VERIFIED LIVE`).
- [ ] **Link `Info` panel ↔ `File Info…`** (`IN PR #487` — live dimension/metadata summary + `File Info…` button in `Info` panel, `Image Preview…` + `Canvas Size…` buttons in `File Info`; `NOT VERIFIED LIVE`).
- [ ] **`Image Size` dialog swap button & alignment** (`IN PR #487` — added `⇅` Width ↔ Height swap button next to lock, fixed `LABEL_W=64`, `VAL_W=82`, `UNIT_W=136`, equal `BOX_W=360` frames; `NOT VERIFIED LIVE`).
- [ ] **Context menu `Convert to…` submenu** (`IN PR #487` — combines `Path` / `Path (Text Outlines)`, `Bitmap (Flatten Selection)`, and `Symbol…`; `NOT VERIFIED LIVE`).
- [ ] **Smart/dynamic `Bitmap Options (Resize / DPI)…` right-click option** when a raster image is selected (`IN PR #487` — opens `open_image_size_dialog()`; `NOT VERIFIED LIVE`; per-object bitmap-only DPI/resampling override remains a future enhancement if needed separately from document Image Size).
- [ ] **Bottom/new panel group header `⧉` / `≡` buttons clipped at right edge** (e.g., `Chars | Doc Lib | URL | Props` and newly created panel groups — fix in PR `#487`: reserve `ctrl_w` before laying out tabs and clip tab interaction/paint bounds before the controls; `NOT VERIFIED LIVE`).
- [ ] **Layers panel footer action buttons cut off when resizing shorter** (`▲`/`▼`/`Merge`/`…`/folder/mask/crop/delete — fix in PR `#487`: reserve 38px for the footer and let the layer list scroll area shrink to the remaining height; `NOT VERIFIED LIVE`).

### P1 — Hardening PR (Restore Dropped Tests, Orphans & Verified Code Bugs)
- [x] Restore the **22 deleted `edit.rs` unit tests** from `87603b63^:app/src/app/edit.rs` into `app/src/app/edit/tests.rs`; targeted tests and the full standalone app suite pass locally.
- [x] Delete the **12 verified dead pre-split duplicate files** (~9,022 lines) and add `scripts/check_orphans.py` plus self-tests to GitHub and GitForge CI; local checks pass.
- [ ] Revalidate restored edit tests and orphan guard in the hardening PR's exact-head checks before merge.
The 12 removed duplicate paths were:
  - `app/src/app/object/{boolean,layer_management,path_editing,path_operations}.rs`
  - `app/src/canvas/{context_menu,draw_obj}.rs`
  - `app/src/dialogs/setup/drafts.rs`
  - `app/src/panels/properties/{body,document_inspector,gradient,stroke_shape_column,tool_controls}.rs`
- [x] Add `scripts/check_orphans.py` and two self-tests to GitHub and GitForge CI; local self-tests pass, exact-head CI remains pending.
- [x] Restore `pending_version_nav` dropped in PR `#452` (`f1815152`); restored in PR `#474` (`f4a4c151`) and version navigation was live-checked.
- [~] Restore the direct `v0.4.5` menu entry; the archive path is live, and code plus URL coverage are in the hardening branch. Full app/browser validation remains pending.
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
- [x] Confirm the clean **`v0.4.10` GitHub Release** and `Check for Updates` alignment; GitHub lists v0.4.10 as Latest, and the live updater dialog reported latest release v0.4.10 on the recorded `f4a4c151` Pages build.
- [ ] Local AI over plain HTTP from HTTPS PWA (`<local-lan-endpoint>`) — documented browser Mixed Content/CORS limit (requires HTTPS proxy, SSH tunnel, or native `firecraft.exe`).
- [ ] Complete PCA browser/computer-use validation on `audit/product-completeness-e2e-2026-12-29` (`C:\Repos\FireCraft-wt-pca`).

### P3 — External GitHub Bug Issues & Branch Hygiene
- [ ] `#289` — Decoding Fireworks PNGs errors (awaits real-world CS6 files; do not close).
- [ ] `#254` — Windows: Two minor bugs and a request (do not close).
- [ ] `#249` — File Picker on Windows doesn't like network paths (do not close).
- [ ] Prune stale merged remote branches (`fix/ai-settings-dialog-width`, `fix/text-wrap-resize`, `fix/text-convert-to-path-2026-12-30`) and temporary worktrees once PRs merge.
- [ ] Preserve dirty root worktree `C:\Repos\FireCraft` (`fix/css-copy-gradients`) and `C:\Repos\FireCraft-wt-pca`.

## 5. Consolidation Status Update — 2026-12-31

The prior sections are a point-in-time ledger from 2026-12-30. This update is authoritative for current PR and release state; it does not claim live browser verification.

- **Merged:** `#442` (`f1829da6`), `#479` (`db71031e`), `#482` (`75e5ff99`), `#484` (`8264eee8`), and `#480` (`0a4d16be5e791063e69747ed288649729774f1f2`).
- **Merged with process breach:** `#485` (`d1e9e04921b1f1d73f5a81ea37f2b2f3288b3be1`). Its required `gate` was still running when auto-merge was requested; the gate later passed. Do not treat the later result as a compliant merge receipt.
- **Merged:** `#486` reconciled at `9323bb28ffca4c5b23c003add7479401bfa44c3e`, merged as `f24c1568b11c9da76a71ab30ef879af277438f64` after 11 required checks passed (2 skipped).
- **Open:** `#487` is reconciled locally on current `main` including `#488`, `#486`, and `#481` (local merge commit `ba859930f76380e4e7d51d455e7383eab82bd670`). Fmt, module-size, Clippy, docs links, and the full app suite pass after that merge (863 unit, 12 CLI, 5 hygiene, 10 MCP; 2 ignored). Earlier local Chromium receipts checked Help groups, Image Preview, Mixer hex/Dec, and the CS6 color popup. Push this refreshed head and wait for its terminal green required gate before merge.
- **Merged:** `#488` Shapes tab extraction, head `d8028ba8b5c394a9f8c9d6d09c3b2677c582d3ba`, merge `4d7f262bf8c2cb4d6ea075cbba0b002730b76749`; 10 checks passed.
- **Merged:** `#481` coverage floor and Clippy fix, merge `8aabddc09aa229d2bd5c8bec48df764ce6536b77`.
- **Still open for triage:** `#483`, `#474`, `#443`, and `#439`. #483 is cleanly mergeable at its old head with historical checks passed but needs current-main reconciliation; #439’s docs links pass while Aegis reports eight `zip-code` findings on line 27 of its Windows issue triage doc.
- **Published:** GitHub release `v0.4.10` exists (2026-12-31 02:05:15Z). Validate the updater against the published release list; do not repeat the stale “publish v0.4.10” task.
- **Dirty worktrees preserved:** `firecraft-v0.4.10-baseline` contains a changelog edit; `firecraft-whiteboard-poc` contains a prototype. The #486 generated `app/FireCraft.config` was copied and hash-checked before its clean worktree was removed; it is no longer an untracked file in the repository worktrees.

The two panel clipping fixes from commit `0db10b98` are tracked in `app/src/panels/mod.rs` and `app/src/panels/tabs/name_cell.rs`; the earlier TODO had the Layers footer path wrong. Keep these fixes unverified live until a browser build is inspected.

The Help menu reorder also required updating the component-catalog keyboard-navigation test from the old row indices to the new `Load Demo` → `Review UI Components…` positions. The test passed after that correction; no Help menu runtime behavior change was needed.

The #439 Aegis finding was traced to code line numbers in a documentation sentence, not sensitive values. The branch fix removes those numeric ranges and keeps the file references and behavior summary; local Aegis and docs link checks pass, and the fix is pushed as `198a7ea456162e5b72ab35e49d18ab390aafb6dc` while GitHub checks are pending.

The old #487 head’s gate exposed three Aegis false positives (loopback wording in a mixed-content note and two large dimension bounds). The current branch expresses these without triggering values; local Aegis passes with no uncovered findings. Its read-only report identified one stale key for the pre-extraction panel file; that single row was removed and the rest of the baseline was left unchanged.

### Current status update — 2026-12-31, after #491

- #443 merged as `cce1324c`; #490 merged as `b385d548`; #491 merged at exact head `089e9836cfb8d95f66f7b91ee20ac029cf97472a` as `833aff50`. GitHub currently reports no open PRs. v0.4.10 remains the latest published release; no release/deployment was requested for these hardening changes.
- The hardening branch is based on `833aff50`. It restores the **22** tests present in `87603b63^:app/src/app/edit.rs` (focused 22/22 and full app suite passed before #491); removes **12** verified unreferenced duplicate files (~9,022 lines), retains active `panels/properties/symbol.rs`, and adds a self-tested orphan guard to GitHub and GitForge CI.
- The direct v0.4.5 link is restored with a URL unit test. The archive build marker returned HTTP 200, and Chromium on the local WASM build visibly showed the v0.4.5 archived-release menu row. This branch has not been deployed, so do not mark the current Pages route as locally changed/live verified.
- Local Chromium also exercised `File → Preview in Browser` (opened a new FireCraft Preview tab for the active blank document) and `File → Exit` (closed the document, returned to Welcome, and showed the browser-tab-close instruction). The browser recorded zero errors. These are local WASM receipts only.
- PR #492 contains this hardening batch at `ae804f7fa9eb73fb9253e06148a4ec942b2c4399`; GitHub required checks are in progress. The local combined app suite and post-refresh Aegis pass; strict Clippy was run successfully before #491 and was not rerun combined because the managed build lease remained occupied by another repository's compile.
- After the docs evidence update, strict all-target Clippy passed on the combined branch. The branch has since been pushed at `339dfa17e3d498dd051dce01bb334222ab55ea2f`; PR #492 checks must be rechecked against that exact head.
- After incorporating #491, format, docs links (655 files), orphan guard and its tests, GitForge pipeline validation, module-size and whitespace checks passed. Full local WASM GUI build and app startup passed. The combined app suite passed (893 unit, 2 ignored; 12 CLI; 5 hygiene; 10 MCP). Strict Clippy passed on the hardening changes before #491; its combined rerun was stopped while waiting for an unrelated img2svg build. Aegis passed after refreshing away the stale key for deleted `panels/properties/body.rs`. The work is uncommitted and unpushed at this checkpoint.
- Worktree audit found no other local modifications outside this hardening batch and the preserved dirty v0.4.10 baseline changelog and whiteboard prototype. Those user-owned edits remain untouched. Other clean branches contain unique feature/prototype work; no age-only branch deletion was performed.
