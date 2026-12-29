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

## 2. Work Delivered in PRs `#424`–`#437` (All Live on GitHub Pages)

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

## 3. Systematic Execution Plan for the Next Agent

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

## 4. Guardrails & Commands (Mandatory)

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
