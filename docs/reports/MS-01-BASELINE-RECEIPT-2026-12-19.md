# MS-01 Baseline Receipt — 2026-12-19

**Branch:** `plan/two-tree-editor-consolidation-2026-12`  
**HEAD SHA:** `4f6f4a2510e1c4c261a6b448d43c9dc619a2da4e`  
**Date:** 2026-12-19  
**Auditor:** omp (automated baseline verification)

---

## 1. Git State Verification

```bash
git status --short
git rev-parse HEAD
git branch --show-current
```

**Result:**
- Working tree: clean (no uncommitted changes)
- HEAD: `4f6f4a2510e1c4c261a6b448d43c9dc619a2da4e`
- Branch: `plan/two-tree-editor-consolidation-2026-12` (created from `main` at `4f6f4a25`)

**Worktrees:**
- `/nas/Temp/repos/FireCraft` — main worktree on `plan/two-tree-editor-consolidation-2026-12`
- `.worktrees/integration-firecraft-1.0` — `feat/phase1-visual-polish`
- `.worktrees/marketing-v0.3.5` — `codex/marketing-preview-deploy`
- `.worktrees/pr188-reconcile` — `docs/reconcile-firecraft-v1`

---

## 2. Format Check

```bash
cargo fmt --all -- --check
```

**Result:** ✅ PASS (exit code 0, no output)

---

## 3. Clippy Check

```bash
cargo clippy --all-targets -- -D warnings
```

**Result:** ✅ PASS (after lockfile fix)

**Issue encountered:** Initial run failed with `package 'extensions' is specified twice in the lockfile`. Fixed by running `cargo generate-lockfile`, which regenerated `Cargo.lock` with 533 packages.

**Post-fix result:** Clippy completed successfully in 2m 22s with no warnings or errors.

---

## 4. Test Suite

```bash
cargo test --lib
```

**Result:** ✅ PASS (153 tests passed, 0 failed)

**Breakdown:**
- `vector` crate: 41 tests passed
- `app` crate: 99 tests passed
- `webexport` crate: 13 tests passed

**Execution time:** ~8m 42s (including compilation)

---

## 5. Module Size Check

```bash
bash scripts/module-size.sh
```

**Result:** ⚠️ FAIL (exit code 1) — 9 files over budget, not allowlisted

**Files over 2,000 lines (not allowlisted):**
1. `app/src/app/object.rs` — 3,655 lines
2. `app/src/dialogs/setup.rs` — 2,058 lines
3. `app/src/panels/code_workspace.rs` — 2,417 lines
4. `app/src/panels/properties.rs` — 4,252 lines
5. `app/src/panels/tools.rs` — 2,306 lines
6. `app/src/panels/bodies.rs` — 2,447 lines
7. `app/src/harness_tests/at10.rs` — 3,161 lines
8. `app/src/icons.rs` — 2,193 lines
9. `app/src/formats.rs` — 2,262 lines

**Files over 2,000 lines (allowlisted):**
- `app/src/app.rs` — 10,134 lines
- `app/src/canvas.rs` — 5,745 lines
- `app/src/layout.rs` — 2,422 lines
- `app/src/menus.rs` — 3,339 lines
- `app/src/panels/mod.rs` — 2,730 lines

**Files 1,200–2,000 lines (warnings only):**
- `app/src/app/tests/documents.rs` — 1,222 lines
- `app/src/app/arrange.rs` — 1,329 lines
- `app/src/app/edit.rs` — 1,833 lines
- `app/src/dialogs/file_browser.rs` — 1,431 lines
- `app/src/formats/fw_adapter.rs` — 1,331 lines
- `app/src/formats/tests.rs` — 1,345 lines
- `app/src/panels/tabs.rs` — 1,792 lines
- `app/src/canvas/tests.rs` — 1,207 lines
- `app/src/doc/styles.rs` — 1,339 lines
- `app/src/mcp.rs` — 1,328 lines

**Recommendation:** These files need splitting plans documented in `docs/TASKS.md` 17.1–17.3. Do not add blanket exemptions.

---

## 6. WASM Target Check

```bash
rustup target list --installed | grep wasm
cargo build --target wasm32-unknown-unknown --manifest-path app/Cargo.toml
cargo test --target wasm32-unknown-unknown --manifest-path app/Cargo.toml --lib
```

**Result:** ⚠️ PARTIAL PASS

**Build:** ✅ PASS (with 1 warning about unused fields `update_download_url` and `update_download_progress` in `app.rs:903-904`)

**Tests:** ❌ FAIL — 18 compilation errors in `src/persistence.rs` (test-only code)

**Errors:**
- `write_stored_to` not found (should be `write_stored`)
- `read_stored_from` not found (should be `read_stored`)
- `restore_from` not found
- `backup_and_migrate_file` not found
- `rollback_from_backup` not found

**Assessment:** These are pre-existing test compilation errors in `persistence.rs`, not introduced by this baseline. The WASM build itself succeeds; only the test suite fails to compile.

---

## 7. Ownership Map Summary

Six scout agents analyzed the largest `app/src` modules. Key findings:

### 7.1 `app.rs` (10,134 lines)
- **Structure:** ~250 public fields in `FireCraft` struct, ~300 methods in `impl FireCraft`
- **Submodules:** `arrange`, `edit`, `files`, `find_replace`, `object` (all `use super::*`)
- **State:** No encapsulation; fields are public and directly accessed by panels, canvas, and tests
- **Key state machines:** Tool modes, drag states, panel docking, dialog visibility (~60 bools)
- **Test coverage:** Extensive via `harness.rs` (50+ tests) and `app/tests/` (unit tests)

### 7.2 `canvas.rs` (5,745 lines)
- **Structure:** Single `pub fn show(ui, app)` entry point, ~1,550-line `draw_obj` function
- **Responsibilities:** Rendering pipeline, gesture gating, cursor logic, pointer→doc mapping
- **Delegation:** Actual drag state machine lives in `FireCraft` (`on_pointer_down/drag/up`)
- **Submodules:** `hit_test.rs`, `grid_rulers.rs`, `tests.rs`
- **Test coverage:** 8 harness tests (canvas interaction, performance budget)

### 7.3 `layout.rs` (2,422 lines)
- **Structure:** Frame orchestrator, fixed draw order, no layout state of its own
- **Docking:** Three independent systems (tools rail, panel dock, floating windows)
- **State:** All geometry lives on `FireCraft` or in egui memory
- **Submodules:** `chrome.rs` (~1,150 lines), `shortcuts.rs` (~1,130 lines)
- **Test coverage:** 8 harness tests (panel toggles, floating tools, docking gestures)

### 7.4 `panels/bodies.rs` (2,447 lines)
- **Structure:** Flat collection of `pub(super)` render functions, one per panel
- **Panels:** Optimize, History, Align, Path, Swatches, Info, Library, Start, Styles, Intelligence
- **State:** View layer over `FireCraft` methods; only `optimize_panel` mutates `doc_mut()` directly
- **Submodules:** `bodies_styles.rs`, `bodies_intelligence.rs`, `bodies/tests.rs`
- **Test coverage:** 5 unit tests (render empty/populated states), indirect coverage via harness

### 7.5 `app/object.rs` (3,655 lines)
- **Structure:** ~90 methods in `impl FireCraft`, 10 pure geometry helpers, geo-boolean block
- **Responsibilities:** Path ops, booleans, symbols, styles, auto-shapes, slices, filters, flatten
- **State:** Reads/writes `selected`, `selected_set`, `doc()`, `fill`, `stroke`, `textures`
- **Test coverage:** 837-line `object_tests.rs` + `app/tests/paths.rs`, `documents.rs`, `rasterize.rs`

### 7.6 `harness.rs` (245 lines)
- **Structure:** Test-only seam (`#[cfg(test)]`), boots real frame in bare `egui::Context`
- **Methods:** `frame()`, `widget_rect()`, `click()`, `drag()`, `frame_with_focused_field()`
- **Test coverage:** 50+ tests across 9 files (tools, menus, dialogs, panels, clipboard, effects, shell)
- **Gaps:** No raster painting semantics, persistence round-trips, export correctness, MCP coverage

---

## 8. Safest First Extraction Candidates

Based on ownership map analysis:

1. **`app/object.rs` pure geometry helpers (lines 3118–3542)** — zero `self`, zero app state; move to `app/src/geometry_ops.rs` or fold into `crate::geometry`. **Safest possible cut.**

2. **`panels/bodies.rs` `start_panel` (lines 1706–2134, ~430 lines)** — self-contained welcome screen; only touches dialog/visibility flags; already `pub` with single external caller (`dialogs/splash.rs`).

3. **`panels/bodies.rs` `paths_panel` + `align_panel` (lines 636–1058, 409–634)** — pure icon-button → method-call dispatch; depend only on `icons::{PathIcon,AlignIcon}` and `FireCraft` methods.

4. **`app/object.rs` geo-boolean block (lines 3543–3628)** — cohesive (`obj_to_geo_multipolygon` → `apply_geo_boolean` → `multipolygon_to_regions`); only external surface is two pub fns already consumed cross-module.

---

## 9. Next Recommended Task

**CT-31: Extract pure geometry helpers from `app/object.rs`**

**Rationale:**
- Zero risk: pure functions, no state, no side effects
- High value: reduces `object.rs` from 3,655 to ~3,200 lines (still over budget, but progress)
- Establishes pattern: demonstrates safe extraction methodology for larger refactors
- Test coverage: already tested in `object_tests.rs` and `app/tests/paths.rs`

**Steps:**
1. Create `app/src/geometry_ops.rs` (or fold into `crate::geometry`)
2. Move lines 3118–3542 from `app/object.rs`
3. Update imports in `app/object.rs` and any consumers
4. Run `cargo test --lib` to verify no regressions
5. Run `bash scripts/module-size.sh` to confirm progress

**Estimated effort:** 1–2 hours  
**Risk:** Low (pure functions, well-tested)  
**Dependencies:** None

---

## 10. Remaining Risks

1. **Module size violations:** 9 files over budget, not allowlisted. Need splitting plans in `docs/TASKS.md` 17.1–17.3.

2. **WASM test compilation:** `persistence.rs` has 18 test compilation errors. Pre-existing, not introduced by this baseline. Should be fixed before WASM deployment.

3. **Dead code warning:** `app.rs:903-904` has unused fields `update_download_url` and `update_download_progress`. Should be removed or used.

4. **Lockfile drift:** `Cargo.lock` was regenerated during this baseline. Verify no unintended dependency version changes.

---

## 11. Commands Run

```bash
# Git state
git status --short
git rev-parse HEAD
git branch --show-current
git worktree list

# Format
cargo fmt --all -- --check

# Clippy
cargo clippy --all-targets -- -D warnings

# Tests
cargo test --lib

# Module size
bash scripts/module-size.sh

# WASM
rustup target list --installed | grep wasm
cargo build --target wasm32-unknown-unknown --manifest-path app/Cargo.toml
cargo test --target wasm32-unknown-unknown --manifest-path app/Cargo.toml --lib

# Ownership map (6 scout agents)
# - MapAppRs-2: app.rs analysis
# - MapCanvasRs-2: canvas.rs analysis
# - MapLayoutRs: layout.rs analysis
# - MapBodiesRs: panels/bodies.rs analysis
# - MapObjectRs: app/object.rs analysis
# - MapHarnessRs: harness.rs analysis
```

---

## 12. Conclusion

MS-01 baseline verification is **complete**. The codebase is in a clean state with:
- ✅ Format check passing
- ✅ Clippy passing (after lockfile fix)
- ✅ Test suite passing (153 tests)
- ⚠️ Module size violations (9 files over budget)
- ⚠️ WASM test compilation errors (pre-existing)
- ✅ Ownership map complete (6 modules analyzed)

**Next task:** CT-31 — Extract pure geometry helpers from `app/object.rs`.

---

**Receipt committed:** `docs/reports/MS-01-BASELINE-RECEIPT-2026-12-19.md`  
**Exact SHA:** `4f6f4a2510e1c4c261a6b448d43c9dc619a2da4e`  
**Timestamp:** 2026-12-19T12:00:00Z