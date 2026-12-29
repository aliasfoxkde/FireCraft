# Agent Handoff — Post-v0.4.9 Cleanup, Branch Integration & v0.4.10 Quality Pass

**Date:** 2026-12-29  
**Starting `origin/main`:** `b0474132` (20 commits ahead of published release `v0.4.9`)  
**Cleanup branch:** `chore/v0.4.10-cleanup-and-handoff` (`C:\Repos\FireCraft-wt-cleanup`)  
**Live web app:** `https://aliasfoxkde.github.io/FireCraft/app/` (Pages run `52506735204`, `success`)

---

## 1. Premise Check: `v0.4.9.2` vs SemVer

Cargo and `xtask stamp` / `.github/workflows/release.yml` enforce **3-part SemVer (`X.Y.Z`)** across `Cargo.toml`, `app/Cargo.toml`, `web/Cargo.toml`, `packaging/deb/control`, and lockfiles. Additionally, `app/src/product_copy.rs` reserves the 4th segment (e.g., `0.4.9.20`) for the git-commit patch count since the last tag.

**Valid options to confirm with the operator before tagging:**
- **`v0.4.9-patch.2`** (or `v0.4.9-r2`): valid SemVer pre-release tag, stays inside the `v0.4.9` line before `v0.4.10`.
- **`v0.4.10`**: standard SemVer bump, aligning with the Roadmap's *Code Quality Refinement & Audit Pass* once the branch cleanup/audit below lands.
- Do **not** stamp `0.4.9.2` into `Cargo.toml` — `cargo` and `xtask stamps` will reject it.

Once the operator confirms the version string:
1. Run `cargo run -p xtask -- stamp <version>`
2. Run `cargo run -p xtask -- changelog`
3. Author `docs/releases/v<version>.md` (required by `.github/workflows/release.yml` — missing notes previously broke `v0.4.8` draft release creation).
4. Verify `xtask stamps`, `cargo fmt --manifest-path app/Cargo.toml --all`, `cargo clippy`, and `git push` before creating and pushing the annotated tag `v<version>`.

---

## 2. Newly Reported Bugs & Critical Audit Items (Added 2026-12-29)

Treat these as **P0/P1 correctness & craft defects**, not cosmetic tweaks. Include an honest root-cause critique before editing.

### 2.1 Properties / Symbol Properties Tab Height Ratchet (P1)
- **Symptom:** Clicking between `Properties` and `Symbol Properties` tabs causes the bottom dock to get slightly taller and taller on each click.
- **Confirmed source anchor:** `app/src/layout/chrome.rs:768-787` (`fit_pending` auto-fit block).
  - `measured_body_h = (ui.cursor().top() - body_start_y)` is compared with `desired = (measured_body_h + 36.0).clamp(min_bottom_h, max_bottom_h)`.
  - The fixed `+ 36.0` offset overestimates actual tab header/chrome height or compounds with internal padding, so each tab click ratchets `app.bottom_height` upward.
- **Fix direction:** Compute header/chrome height from the actual rendered frame/tab bar (zero magic `+ 36.0`), measure content strictly once per tab/selection change without feeding back the padded container height, and add a regression test clicking `Properties ↔ Symbol Properties` 10× asserting `bottom_height` stays constant (within `±0.5 px`).

### 2.2 Missing Hamburger Menu (`≡`) on `Chars` & Newly Created Panel Groups (P1)
- **Symptom:** The `Chars` panel group (and any newly created/custom panel group) is missing the `≡` options dropdown menu.
- **Source anchors to inspect:** `app/src/panels/mod.rs:338-345` (tab bar menu glyph), `app/src/panels/mod.rs:1442` (`panel_group_widget`), and `app/src/panels/mod.rs:1631` (`menu_ui.menu_button("≡", ...)`).
- **Fix direction:** Verify every panel group creation path (default dock groups, `Chars` group, pop-out groups, user-created `+` groups) routes through the same shared header chrome component so `⧉`/`📌` + `≡` are always rendered and never clipped on narrow widths. Add a harness test asserting every group in `panel_groups` exposes an interactive `≡` menu.

### 2.3 Extensions Tab Gap Between Cards (P1)
- **Symptom:** There is still an unwanted gap between/around cards on the `Extensions` tab.
- **Confirmed source anchor:** `app/src/panels/code_workspace/notebook_terminal_ext.rs:427-664`.
  - Uses `ui.columns(3, ...)` (`line 639`) with default horizontal spacing plus per-card `Frame` margins (`Margin::symmetric(8, 6)`) and `gap = 8.0` / trailing `ui.add_space(6.0)`.
- **Fix direction:** Inspect rendered screenshot pixels at standard and narrow widths; unify card spacing tokens (horizontal and vertical) using a single explicit gap token, keep all 3 cards flush-aligned top and bottom with minimal dead space, and eliminate any double spacing between `ui.columns` gutter and card margins.

### 2.4 CRITICAL: Paint Brush / Pencil / Eraser Input Fidelity & "Clay Smoothing" Audit (P0)
- **Symptom:** When moving fast, Paint Brush / Pencil / Eraser (all drawing tools) feel like dragging around clay that smooths itself out — lacking the precision, responsiveness, and predictability of real art tools.
- **Confirmed source anchors:**
  - `app/src/panels/brush_studio.rs:21-178` — presets bake in `smoothing: 0.25..=0.55`!
  - `app/src/panels/tools.rs:1674-1715` — resets `app.stroke_smoothing = 0.35`.
  - `app/src/panels/properties.rs:3969`, `5157`, `5541`, `5796` — smoothing slider & preset mutation.
- **Required honest audit & systemic overhaul (no hacks):**
  1. **Trace the full input-to-pixel pipeline** (DOM/winit pointer events → coalesced/predicted samples → `stroke_smoothing` → dab spacing → raster stamp → dirty-rect GPU texture upload → present).
  2. **Compare directly against open-source references** (Krita `KisFreehandStrokeInfo` / stabilizer modes, GIMP brush dynamics & spacing, MyPaint dab engine). Document every shortcut, lag source, dropped sample, or fake smoothing hack found in FireCraft.
  3. **Make raw, accurate 1:1 tracking the default (`stroke_smoothing = 0.0`)** for Pencil, Brush, and Eraser. Never apply hidden exponential smoothing or delayed tail interpolation by default.
  4. **Expose explicit, opt-in smoothing modes** (like Krita): `None (Direct / Raw)` (default), `Basic` (light midpoint/Catmull-Rom curve fitting), `Weighted` (gentle lag for inking), `Stabilizer / Pulled String` (explicit radius indicator on cursor).
  5. **Fix fast-stroke accuracy & latency:** consume all coalesced pointer events per frame (on WASM `PointerEvent.getCoalescedEvents()` when available, native `winit` batched events), interpolate strictly along distance-based dab spacing (not frame-rate dependent), avoid full-canvas texture uploads on every move, and verify crisp pixel stamping at 100%, 200%, and 400% zoom.
  6. **Add reproducible stroke-fidelity tests** (fast diagonal, tight zigzag, rapid circle, single-pixel Pencil click-drag) asserting zero dropped segments, tight path error bounds in Direct mode, and bounded frame cost.

---

## 3. Architecture Q&A & Product Decisions

### Q1: Should drawing tools keep vector metadata / be easily convertible to vector graphics?
- **Recommendation:** Keep **bitmap pixel layers fast and faithful by default**, with **optional vector stroke metadata / conversion** rather than forcing every brush stroke to be a heavy vector object.
  - **Mode A — Pure Raster Layer (default for Brush/Pencil/Eraser):** fast RGBA tile/bitmap stamping with zero vector-tessellation overhead.
  - **Mode B — Optional Vector Stroke Spine / "Paint as Vector Path" (or opt-in toggle):** stores sampled `(x, y, pressure, tilt)` polyline/Bézier control points as metadata so the user can re-style width/color, scale losslessly, or click **Convert to Vector Path**.
  - **Existing bridge:** for pure bitmap layers, offer a direct action to invoke `img2svg` (`PR #431`) to trace any raster layer into vector paths on demand.

### Q2: Should we add an AutoDesk-style option to turn off History / undo tracking for performance?
- **Recommendation:** **Yes — opt-in with explicit safety rails.**
  - Add a setting in **Preferences → Performance** (and a quick toggle in the **History** panel menu): **Suspend History Tracking** (plus a configurable max undo steps / RAM cap).
  - Default remains **Enabled** (full undo safety). When suspended, display a subtle badge in the History panel (`History paused — memory saver`), offer a one-click **Snapshot** button for manual checkpoints, and never silently discard existing undo entries unless the user clicks Clear.
  - Measure real memory/frame-time savings on large bitmap documents (e.g., 4K canvas + rapid brush strokes) so the toggle is backed by data, not placebo.

### Q3: What is the "Paint Layer" that appears at the bottom-right when using drawing tools?
- **What it actually is:** When you paint with Brush/Pencil/Eraser without a bitmap object selected, FireCraft automatically creates a full-canvas raster `Shape::Bitmap` object named `"Paint Layer"` (referenced in `app/src/app/object.rs:3040`, `app/src/canvas/hit_test.rs:357`, and `app/src/doc/pixels.rs:47`) so transparent areas fall through to objects beneath and bounds calculations ignore the empty canvas area.
- **UX problem & fix direction:** It should **not** feel like a mysterious auto-spawning special widget in the bottom-right Panels area. Treat it as a standard, clearly labeled raster layer inside the **Layers** panel with full right-click **Layer Properties** (`Rename`, `Trim to Content`, `Blend Mode`, `Opacity`, `Lock`, `Convert to Mask`, `Trace to Vector`), and document clearly in the tooltip/inspector when a stroke targets an existing bitmap vs creates a new raster layer.

---

## 4. Work Delivered in PRs `#424`–`#437` (All Live on GitHub Pages)

- **PR `#424`** — Sorted emoji categories in Chars + dynamic measure-and-fit sizing.
- **PR `#427`** — Align popup toggle fix, right-dock isolation fix, `All Glyphs (N)`, `AutoShapeKind::Fire`.
- **PR `#428`** — Properties panel polish, duplicate `≡` fix, bottom `+` tab button positioning.
- **PR `#429`** — Compact Fill/Stroke color pickers, HSV wheel custom column, icon-only Eyedropper + auto canvas sampling.
- **PR `#430`** — CSS panel `SVG` view + download, Rich Text / Markdown toolbar, quiet web Copy.
- **PR `#431`** — Floating Main Toolbar overlap fix, Scale / Skew / Distort / 9-Slice overhaul, `img2svg` Vectorizer Studio, Shapes drag-and-drop & Import/Export.
- **PR `#432`** — Refined CS6 Stroke/Fill swatch borders, recessed inner gutter, carets, `#HEX` tooltips, Left Rail `Colors` micro-controls.
- **PR `#433`** — Aspect-matched Document preview orientation & live miniature preview + seamless Main Toolbar tear-off drag handoff.
- **PR `#434`** — Optimize AVIF/HEIC/WebP/ICO/SVG/TIFF/BMP formats & CS6 Palette color range (`2–256`, Loss %, Transparency mode, Color Table), double-click tab collapse/expand, bottom-dock auto-fit fix, zero-ratchet Extensions cards.
- **PR `#435`** — Smart Shapes overhaul (Gear, Pinwheel, smooth Spiral, 360° Pie, all 35 dynamic amber-diamond handles verified), contextual Smart Shape Properties + Reset, expanded 35-shape Shapes panel with category filters, search, and compact grid toggle.
- **PR `#436`** — `Esc` clears active selections immediately + uniform right-aligned `50px` Optimize percentage boxes.
- **PR `#437`** — Deterministic Image Upscaler & Detail Restore Extension (`core.image-upscaler`, opt-in disabled by default), Application Bridge Working MVP, enhanced File Info dialog (estimated file size, RGBA RAM, breakdown, editable metadata, Copy Summary), and all popup/dialog windows converted from pinned `.anchor(...)` to movable `.pivot(CENTER_CENTER).default_pos(center).movable(true)`.

---

## 5. Systematic Execution Plan for the Next Agent

### Phase 0 — Critical Bugs & Honest Drawing-Tool Audit (Do First)
- Fix `Properties ↔ Symbol Properties` height ratchet (`app/src/layout/chrome.rs:768-787`) + regression test clicking 10×.
- Fix missing `≡` hamburger menu on `Chars` & newly created panel groups (`app/src/panels/mod.rs:338`, `1442`, `1631`) + harness test.
- Fix `Extensions` tab card gap/gutter alignment (`app/src/panels/code_workspace/notebook_terminal_ext.rs:427-664`).
- Complete the honest **Paint Brush / Pencil / Eraser input-to-pixel audit** (Section 2.4): default `stroke_smoothing = 0.0`, add Krita-style opt-in modes, coalesced pointer input, distance-based dab spacing, dirty-rect GPU upload, and stroke-fidelity tests.
- Clean up `"Paint Layer"` UX with proper right-click **Layer Properties** (Q3), and evaluate **Suspend History Tracking** (Q2) + optional vector stroke metadata / `img2svg` action (Q1).

### Phase 1 — Branch Reconciliation & Cleanup
Follow [BRANCH-AND-WORKTREE-AUDIT-2026-12-29.md](../audits/BRANCH-AND-WORKTREE-AUDIT-2026-12-29.md):
1. Review & merge/finalize **PR `#419`** (`origin/work/systematic-enhancements-2026-12-28`, `0/63` behind/ahead).
2. Update & merge Dependabot **PR `#422`** (`base64` `0.22.1` → `0.23.1` in `/app`).
3. Rebase/cherry-pick **quality audit** (`origin/work/v0.4.10-quality-audit-2026-12-28`) — module extractions, dead-code/clippy fixes, orphan module checker.
4. Rebase & evaluate **Orbit radial context menu** (`origin/work/orbit-context-menu-integration-2026-12-29`).
5. Cherry-pick the `at10.rs` 12-module test split from `origin/plan/two-tree-editor-consolidation-2026-12` if not superseded by step 3.
6. Audit `origin/work/mobile-experience-2026-12-26` for any unmerged responsive fixes.
7. Hold/cherry-pick selectively from `origin/work/agentic-ide-extension-2026-12-27`; do **not** merge `origin/work/simple-sculpt3d-extension-2026-12-27`.
8. Inspect and reconcile the dirty root checkout (`C:/Repos/FireCraft`, 6 modified files) and 3 stale worktrees (`wt-audit`, `wt-polish2`, `wt-textures-tools`).
9. Prune already-squash-merged and superseded remote branches (archive tag first if any unique commit exists).

### Phase 2 — Cut the Next Desktop + Web Release
- Confirm version string with operator (`v0.4.9-patch.2` vs `v0.4.10`).
- Run `xtask stamp`, `xtask changelog`, add `docs/releases/v<version>.md`, pass CI on exact SHA, push tag, verify all release artifacts (Windows/Linux/Web, checksums, SBOM, provenance, manifest).

### Phase 3 — Coverage & Quality Floor Ratchet (`QUAL-01`)
Current state:
- Root workspace: ~80.9% lines / 77.2% functions (floors: `80%` / `77%`).
- Standalone `app/`: ~68.1% lines / 72.8% functions (floors: `0%` / `0%`).

Action items:
1. Measure current exact coverage baseline on `origin/main` after Phase 1.
2. Ratchet `app/` coverage floor from `0%` to measured baseline − 1% (e.g., `67%` lines / `71%` functions), then increment by +2–3% per PR wave.
3. Add focused unit + harness tests for recently shipped modules with minimal test coverage:
   - `app/src/app/upscale.rs` & `app/src/panels/image_upscaler.rs`
   - `app/src/panels/bridge_and_info.rs` (Application Bridge queue/import/export + File Info breakdown)
   - `app/src/panels/img2svg.rs`
   - `Scale` / `Skew` / `Distort` / `9-Slice` interaction tests
   - Movable dialog behavior & `Esc` selection clearing edge cases
4. Ensure all bundled extensions default to `enabled: false` (enforced by `panels::code_workspace::tests`).

### Phase 4 — Open User Issues & Desktop Qualification
- **Issue `#249`**: Windows file picker handling of UNC/network paths.
- **Issue `#254`**: Windows remaining minor bugs / feature request.
- **Issue `#289`**: Real-world Fireworks PNG decoding & CS6 two-way round-trip tests (blocked on reporter sample files if unavailable).
- Run a focused **Windows 11 desktop + PWA smoke pass**: detached Main Toolbar clipping in PWA, movable dialogs, Image Upscaler, Application Bridge, Smart Shapes, 9-Slice scaling.

### Phase 5 — Architecture, Modularization & CI Speed
- **Two-tree consolidation (`CON-03` / ADR-0137):** keep migrating state/command authority to `crates/engine`.
- **Module splitting (`app/src`):** continue splitting `app.rs` (~11.6k lines), `properties.rs` (~6.6k lines), and `menus.rs` (~3.5k+ lines) by cohesive responsibility toward the 2,000-line budget.
- **Image Upscaler AI slot & Bridge IPC:** wire real local/remote AI super-resolution provider behind the opt-in upscaler UI, and add real MCP/HTTP/IPC transport to Application Bridge.
- **CI `gate` throughput:** the `gate` job (`xtask ci-no-fmt`) currently takes ~45–60 min per PR. Split/parallelize steps, improve target caching, or offload heavy runs to GitForge.
- **Tooling hygiene:** wrap `cargo fmt --manifest-path app/Cargo.toml --all` inside `xtask fmt` so root and standalone `app/` formatting run in one command.

---

## 6. Guardrails & Commands (Mandatory)

- **Clean-room only:** never copy/decompile Adobe code/assets or commit from `source/`.
- **Safety:** `unsafe_code = "forbid"`; no `unwrap()`/`expect()`/`panic!()` in non-test code; never break `wasm32-unknown-unknown`.
- **Aegis PII gate:** avoid the standalone 3-letter word `p-a-n` in docs/comments (use `scroll` or `viewport drag`).
- **Git safety:** never `git push --force`, never `git stash`; always merge PRs on 100% terminal green CI using exact 40-char `--match-head-commit`.
- **Windows PowerShell 5.1:** use `;` (not `&&`), and run `cargo fmt --manifest-path app/Cargo.toml --all` explicitly.
- **MSVC test command:**
  ```powershell
  cmd /c "cd /d C:\Repos\FireCraft && `"C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat`" >nul && cargo fmt --manifest-path app/Cargo.toml --all && cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings && cargo test --offline --manifest-path app/Cargo.toml --lib"
  ```
- **Docs check:** `python scripts/check_docs.py`
