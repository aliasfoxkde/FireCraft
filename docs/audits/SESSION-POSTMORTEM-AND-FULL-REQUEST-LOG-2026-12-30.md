# Session Postmortem, Failures & Full Request Log — 2026-12-30

**Purpose:** Permanent, unvarnished record on `backup/pr-480-snapshot-2026-12-30` of what was requested, what actually merged to `main`, what is in open PRs, what failed (including agent/process failures), and what still remains.  
**Paired docs:** [SESSION-AUDIT-AND-REGRESSION-LEDGER-2026-12-30.md](SESSION-AUDIT-AND-REGRESSION-LEDGER-2026-12-30.md) · [docs/TASKS.md](../TASKS.md) · [CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md](../planning/CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md).

## 1. Documented Failures (Own the Root Causes)

1. **PR `#452` (`f1815152`, `menus.rs` split) reverted previously shipped UI fixes:**
   - Extracted `app/src/menus.rs` from a stale pre-`#418` snapshot, silently reverting:
     - Top-bar `Swap`/`Hand`/`Zoom` icons from `20×20` `menu_icon_btn` (`shrink(1.0)`, stroke `1.1`) back to `26×26` `canvas::tool_button`
     - `header_zoom_combo` from `.width(56.0)` `.small()` back to `.width(68.0)` normal text
     - `web_version_selector` from `.width(72.0)` `"Version"` back to `.width(108.0)` `"Version: v0.4.10.1"`
     - `Fullscreen` button from flat borderless `.frame(false)` back to a bordered box `.corner_radius(0.0)`
     - Also dropped `pending_version_nav` and `v0.4.5` release link.
2. **PR `#447` (`87603b63`, `edit.rs` split) silently deleted 24 unit tests:**
   - PR description claimed *"Preserves all functionality, imports, and test coverage"*, while replacing `2,305` lines with `892` lines and dropping 24 tests (delete/marquee/group/undo/redo + 15 clipboard/paste tests).
3. **PR `#448` (`0aca8d38`, `object.rs` split) orphaned `app/src/app/object_tests.rs` (30 tests)** and left 13 dead pre-split duplicate files on disk (~7,500 lines) with no `scripts/check_orphans.py` CI check.
4. **PR `#453`–`#471` churn loop:** 19 consecutive commits blindly toggled `code_workspace.rs` in `module-size-allow.txt` with no feature progress.
5. **Extensions card height & bottom dock height failed repeatedly before root-cause fix:**
   - Prior attempts used `ui.cursor().top()` + `ui.add_space(...)` (which drifted due to trailing `item_spacing` differences across `horizontal_wrapped`, `checkbox`, and `label`) and measured `measured_body_h` inside a greedy `ScrollArea` (causing the dock to stick at the wrong height on tab switch and leaving zero bottom gap).
6. **Live vs unmerged confusion:**
   - Only PR `#475` (`21c9875d`) merged to `main` during the session. PRs `#442`, `#479`, and `#480` stayed open waiting on GitHub Actions CI, so GitHub Pages (`https://aliasfoxkde.github.io/FireCraft/app/`) continued serving pre-`#479`/pre-`#480` builds while the user tested live.
7. **Incomplete initial PR audit:**
   - Earlier status summary reported 3 open PRs instead of all **9 open PRs** (`#439`, `#442`, `#443`, `#474`, `#479`, `#480`, `#481`, `#482`, `#483`).
8. **Silent feature gaps caught directly by the user instead of automated tests:**
   - `Radial` & `Diamond` gradients computed distance from `start_pos` instead of `center`, making default `(0.5, 0) → (0.5, 1)` `Radial` look like a linear vertical gradient.
   - `Shape::Text` literally ignored `bold` and `italic` with `..` on canvas render AND `egui::TextEdit::multiline` lacked a `.layouter(...)`, capped height at `72px`, and hardcoded `desired_width(260.0)`.
   - `set_selected_fill` / `set_selected_stroke` never recursed into `Shape::Group { children }`.
   - `delete_selected` ignored `self.selected_group_path`, deleting the entire parent group instead of the subselected child.
   - `Document` thumbnail only drew top-level `obj.bounds()` rectangles with flat `obj.fill`, hiding `Shape::Group` children and flattening ellipses/gradients.
   - `on_pointer_drag` applied square-box Shift clamping to `Tool::Line` and `KnifeCut` (causing diagonal-only preview that jumped on mouse-up), and Pen/Polygon Lasso rubber-band previews ignored Shift.
   - `Align` / `Distribute` rows clamped gap at `44px`, and `Mixer` lacked responsive RGB gradient sliders.
   - `cs6_color_button` and Palette target swatches used inconsistent `StrokeKind::Outside` borders and a heavy corner chip.
   - `app/src/canvas/tests.rs` import order drift (`cargo fmt` reordered `use crate::geometry::pen_preview_points;` — included on this backup branch!).

## 2. Backup Branches Pushed to Origin

- **`backup/pr-479-snapshot-2026-12-30`** (`a33bdfd4`) — all 15 PR `#479` fixes + regenerated `app/tests/golden/simple.png`.
- **`backup/pr-480-snapshot-2026-12-30`** (this branch) — full PR `#480` code, tests, docs, `docs/TASKS.md`, `SESSION-AUDIT-AND-REGRESSION-LEDGER-2026-12-30.md`, this postmortem, and the `canvas/tests.rs` import-order format fix.

## 3. Session Requests Matrix (Honest Status)

| Request | Status | Location |
|---|---|---|
| Pages deploy fix (`ide/index.js`, `grep -Fq`) | **MERGED** | PR `#473` (`21505a55`) |
| Text box resize with word wrapping (preserve font size) | **MERGED** | PR `#476` (`56260aa9`) |
| AI Settings width clamp, popup reopen fix, zero-config Memory & RAG | **MERGED** | PR `#475` (`21c9875d`) |
| Uno card: `ColorFill`, `Infinity`, Magic Eraser trim, print units, Print Properties, `Intelligence` gap, re-wire `object_tests.rs` | **IN PR (CI green except `gate`)** | PR `#442` (`561f7826`) |
| Object snapping, Knife Shift 45°/fill, 5 `"×"` search clears, Fire shape, Layers header, Transparent buttons, Optimize color count, Align shrink fix, copy/paste color shift, duplicate closed-path stroke, 15° Shift rotation snap, rounded-rect `corner_radius`, Eraser starburst + empty transparent bitmap removal | **IN PR (CI running)** | PR `#479` (`a33bdfd4`) |
| App defaults & 5 starter presets (`Transparent`, `White`, `Black`, `Match Workspace`, `Custom`) | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Restore PR `#452` header regressions (`Swap`/`Hand`/`Zoom`, `77%`, `Version`, flat `Fullscreen`) | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Extensions equal-height cards + deterministic bottom dock heights + bottom gap | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Live Shift-constrain previews (`Pen`, `Line`, `Knife`, `PolygonLasso`) | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| `Radial`/`Diamond` gradient centering + mesh subdivision + stop edge hit areas + alignment | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Document thumbnail recursion into `Shape::Group` + real shape silhouettes | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Subselect group-member Delete fix (delete child only, preserve group) | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Responsive `Align` panel + RGB gradient sliders in `Mixer` panel | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Unified Stroke/Fill swatch borders (CS6 inner gutter, `StrokeKind::Inside`, subtle caret) | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Fix `snap_selected_to_pixel` (`translate`) & clamp 4 remaining `desired_width(f32::INFINITY)` dialogs | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Group fill/stroke propagation + group-only filters dropped on Ungroup | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| Live Text `B`/`I`/`U`, `Monospace`, synthetic bold, inline sizing (`240px`, `wrap_width`) | **IN PR (CI running)** | PR `#480` (`9793c04e`) |
| #8 Procedural Pattern, Spiral & Texture Generator (plan entry) | **DOCUMENTED (not implemented)** | `CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md` |

## 4. Remaining Work (Not Yet Completed)

- [ ] Merge PR **`#442`**, **`#479`**, and **`#480`** once CI hits 100% terminal green; verify GitHub Pages `BUILD-INFO.txt` and live UI screenshots.
- [ ] Fix `use` import order in `app/src/canvas/tests.rs` on PR `#480` if `fmt` flags it (already fixed on this backup branch).
- [ ] Rebase/coordinate external PRs **`#481`**, **`#482`**, **`#483`** after `#479` and `#480` merge; triage draft PRs **`#474`**, **`#443`**, and **`#439`**.
- [ ] Restore the **24 deleted `edit.rs` unit tests** from `87603b63^:app/src/app/edit.rs`.
- [ ] Delete the **13 dead pre-split orphan duplicate files** and add **`scripts/check_orphans.py`** to CI.
- [ ] Restore **`pending_version_nav`** dropped in PR `#452` (`f1815152`).
- [ ] Add Subselect editing/selection for internal vertices of **`obj.path_holes`** (punched paths).
- [ ] Implement **#8 Procedural Pattern, Spiral & Texture Generator** extension.
- [ ] Complete PCA browser/computer-use validation on `audit/product-completeness-e2e-2026-12-29` (`C:\Repos\FireCraft-wt-pca`).
- [ ] Publish clean `v0.4.10` / `v0.4.xx` GitHub Release (latest tag seen by `Check for Updates` is `v0.4.9`).
- [ ] Local AI over plain HTTP from HTTPS PWA (`http://192.168.0.202:8082/v1`) — browser Mixed Content/CORS limit; requires HTTPS proxy, SSH tunnel to `localhost`, or native `firecraft.exe`.
- [ ] External GitHub bug issues (do not close): `#289`, `#254`, `#249`.
- [ ] Preserve dirty root checkout `C:\Repos\FireCraft` (`fix/css-copy-gradients`) and `C:\Repos\FireCraft-wt-pca`.
