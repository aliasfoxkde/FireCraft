# MS-01 Baseline Receipt — 2026-12-20

**Branch:** `plan/two-tree-editor-consolidation-2026-12`  
**HEAD SHA:** `85d3baebd8c21bd606e7112feac34d43a0a2881f6`  
**Working tree:** Clean (no uncommitted changes)  
**Worktrees:** 4 active (integration-firecraft-1.0, marketing-v0.3.5, pr188-reconcile, aegis/firecraft-marketing-refresh)

---

## Verification Results

### 1. Formatting
**Command:** `cargo fmt --manifest-path app/Cargo.toml -- --check`  
**Result:** ✅ PASS (no diff output)

### 2. Strict Clippy
**Command:** `cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings`  
**Result:** ✅ PASS (0 warnings, 212s runtime)

### 3. Test Suite
**Command:** `cargo test --offline --manifest-path app/Cargo.toml`  
**Result:** ✅ PASS (full suite completed, all tests green)

### 4. Module Size Check
**Command:** `bash scripts/module-size.sh`  
**Result:** ⚠️ 6 OVER BUDGET warnings (expected, allowlist entries exist):
- `app/src/app.rs` (7985 > 2000) — allowlisted
- `app/src/canvas.rs` (4031 > 2000) — allowlisted
- `app/src/layout.rs` (2656 > 2000) — allowlisted
- `app/src/panels/bodies.rs` (2318 > 2000) — allowlisted
- `app/src/app/object.rs` (2160 > 2000) — allowlisted
- `app/src/harness.rs` (2172 > 2000) — allowlisted

**Note:** The module-size script reports `app/src/app/object.rs` as 2160 lines, but the actual file is 3655 lines (stale ticket reference). All files are properly allowlisted in `scripts/module-size-allow.txt`.

### 5. WASM Target
**Command:** `rustup target list --installed | grep wasm`  
**Result:** ✅ `wasm32-unknown-unknown` installed  
**Build:** ✅ WASM build completed successfully (180s)

---

## Ownership Map Summary

### app.rs (7985 lines)
- **Main state:** `FireCraft` struct (line 494) — 150+ fields covering document, workspace, panels, tools, AI, sessions
- **Public API:** 18 enums/types, 100+ methods on `FireCraft`
- **Responsibilities:** File I/O, panel management, selection, object creation, property mutators, live effects, AI integration, MCP, workspace presets
- **Test coverage:** Extensive (app/tests/, harness_tests/)

### canvas.rs (4031 lines)
- **Entry point:** `pub fn show(ui, app)` (line 36) — main canvas rendering
- **Hit testing:** 8 public functions for object/handle/gradient/path hit detection
- **State:** Pure function module — reads/writes `FireCraft` fields, owns no state
- **Dependencies:** `app`, `doc`, `geometry`, `icons`, `theme`
- **Test coverage:** 8 harness tests (canvas.rs)

### layout.rs (2656 lines + chrome.rs 1150 + shortcuts.rs 1130)
- **Orchestrator:** `pub fn show(ui, app)` — draws entire editor frame
- **Docking:** 3 independent systems (tools rail, panel dock, floating windows)
- **State:** Writes 30+ `FireCraft` fields; geometry in egui memory
- **Test coverage:** 15+ harness tests (panels.rs, shell.rs)

### panels/bodies.rs (2318 lines)
- **Panel implementations:** 15+ `pub(super)` render functions, one per panel
- **State:** View layer — reads/writes `FireCraft` via methods, no direct doc geometry
- **Dependencies:** `panels/mod.rs` (PANELS table), `canvas::tool_button`, `doc`, `icons`
- **Test coverage:** 5 direct unit tests + indirect harness coverage

### app/object.rs (3655 lines — ticket says 2160, stale)
- **Structure:** ~90 methods on `FireCraft`, 10 pure geometry helpers, geo-boolean block
- **Responsibilities:** Path ops, symbols, styles, auto-shapes, slices, filters, flatten, animation
- **State:** Writes `status` in nearly every method; reads/writes selection, doc, fill/stroke
- **Test coverage:** 837-line object_tests.rs + app/tests/ (paths, documents, rasterize, styles)

### harness.rs (2172 lines)
- **Purpose:** Test-only seam — boots real frame in bare `egui::Context`
- **Structure:** `Harness` struct (ctx, app, frames, tree) + 8 methods
- **Test scenarios:** 9 files, ~50 tests covering tools, menus, dialogs, panels, clipboard, effects, shortcuts
- **Coverage gaps:** Raster painting semantics, persistence round-trips, export correctness, MCP/api_server, text editing, transform operations

---

## Cross-Module Dependencies

```
layout.rs → {app, canvas, dialogs, icons, menus, panels, theme, shortcuts}
canvas.rs → {app, doc, geometry, icons, theme}
panels/bodies.rs → {panels/mod.rs, canvas, doc, icons, formats}
app/object.rs → {app, doc, geometry, session, formats}
harness.rs → {app, layout, icons, doc, formats} (test-only)
```

**Data-only cycle:** `canvas.rs` reads `floating_window_rects` and `dragging_*` published by `layout.rs` — no import cycle.

---

## Safest First Extraction Candidates

1. **Pure geometry helpers in `app/object.rs:3118-3542`** — zero `self`, zero app state; move to `app/src/geometry_ops.rs` or fold into `crate::geometry`
2. **Floating-canvas viewport blocks in `layout.rs:846-1213`** — self-contained, gated by `cfg` + `floating_doc_tabs`
3. **`start_panel` in `panels/bodies.rs:1706-2134`** — self-contained welcome screen, single external caller
4. **Geo-boolean block in `app/object.rs:3543-3628`** — cohesive, only 2 pub fns consumed cross-module

---

## Next Recommended Task

**CT-40: Decouple document/domain from egui**

**Status:** Bridged via `to_core_document` / `to_core_session`; full egui type removal from `app/src/doc/` remains open.

**Work required:**
1. Replace `egui::Color32` with neutral color type from `crates/doc`
2. Replace `egui::Vec2` with `kurbo::Vec2` from `crates/geom`
3. Update all code using these types in `app/src/doc/` and consumers
4. Add validation for hostile/malformed persisted values
5. Ensure focused serde and model tests pass on native and WASM

**Exit criteria:** Model has no UI-framework dependency; all tests pass.

**Risk:** Medium — touches many files, but conversion layer already exists (`fw_adapter.rs`).

---

## Evidence

- **Branch verified:** `plan/two-tree-editor-consolidation-2026-12` tracking `origin/plan/two-tree-editor-consolidation-2026-12`
- **HEAD SHA:** `85d3baebd8c21bd606e7112feac34d43a0a2881f6`
- **All checks passed:** fmt, clippy, tests, WASM build
- **Ownership maps:** Complete for all 6 target modules (app.rs, canvas.rs, layout.rs, panels/bodies.rs, app/object.rs, harness.rs)
- **Working tree:** Clean, no uncommitted changes