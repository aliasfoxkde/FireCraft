# `app/src` Modularization & Consolidation Plan (2026-12)

> **Goal:** Eliminate context bloat and monolithic coupling in `app/src/` by splitting files >800 lines along cohesive Rust module boundaries (`mod.rs` / submodule directories), aligned with Gate 4 (`CT-31`–`CT-36`) and Gate 5 (`CT-37`–`CT-42`) of [TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md](TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md).

## 1. Baseline Line-Count Audit (Observed 2026-12-07)

| Rank | File | Lines | Target Max | Primary Responsibility Overload |
|---:|---|---:|---:|---|
| 1 | `app/src/app.rs` | 7,624 | <= 700 / module | State, pointer/drag gestures, AI chat, export, symbols/styles, tests |
| 2 | `app/src/canvas.rs` | 3,919 | <= 600 / module | Viewport layout, grid/rulers/guides, shape rendering, overlays, context menu, tests |
| 3 | `app/src/layout.rs` | 2,594 | <= 600 / module | Dock layout, keyboard shortcuts, welcome splash, floating viewports |
| 4 | `app/src/panels/bodies.rs` | 2,253 | <= 400 / module | All right/bottom panel UI bodies in one file |
| 5 | `app/src/app/object.rs` | 2,072 | <= 500 / module | Vector path ops, bitmap filters, auto-shapes, tweening, tests |
| 6 | `app/src/harness.rs` | 2,011 | <= 500 / module | Headless UI test harness + integration scenarios |
| 7 | `app/src/icons.rs` | 1,980 | <= 500 / module | Icon enum/catalog, Phosphor glyph mapping, vector fallback painter |
| 8 | `app/src/formats.rs` | 1,711 | <= 500 / module | Format detection, SVG/HTML/PNG/JPEG/TIFF/ICO export, rasterizer |
| 9 | `app/src/doc.rs` | 1,632 | <= 500 / module | `Shape`, `Obj`, `LiveEffect`, `StylePreset`, `Page`, `Document` |
| 10 | `app/src/panels/mod.rs` | 1,631 | <= 500 / module | Panel registry, dock geometry, tab state, tests |
| 11 | `app/src/menus.rs` | 1,597 | <= 500 / module | Menu bar, dropdowns, navigation state, command dispatch |
| 12 | `app/src/panels/properties.rs` | 1,396 | <= 500 / module | Context-sensitive Property Inspector sections |
| 13 | `app/src/panels/tools.rs` | 1,322 | <= 500 / module | CS6 Tools rail, grouped flyouts, footer color wells |
| 14 | `app/src/dialogs/file_browser.rs` | 1,281 | <= 500 / module | Native/WASM file browser dialog, directory/recent state |
| 15 | `app/src/mcp.rs` | 1,005 | <= 500 / module | JSON-RPC 2.0 server, tools/resources catalog, script runner |

## 2. Rust SDLC / Architecture Principles

1. **Cohesive module seams, not arbitrary line-slicing:** Split by owned state and responsibility (e.g., gesture state machine, viewport renderer, command executor), never `part1.rs`/`part2.rs`.
2. **One authoritative path:** Every split routes mutations through `DocumentSession` (`app/src/session.rs`) and `CommandRegistry` (`CT-31`/`CT-32`), never duplicating state.
3. **Keep tests adjacent or in submodules:** Move large `#[cfg(test)]` blocks (>300 lines) into `<module>/tests.rs` (like `formats/tests.rs` and `panels/bodies/tests.rs`).
4. **Preserve zero-warning `clippy -D warnings`, `rustfmt`, `wasm32`, and full test green on every step:** Each phase below is one self-contained, testable commit.

## 3. Step-by-Step Execution Plan

### Phase A — `app/src/app.rs` & Core Engine Convergence (`CT-31`–`CT-33`)
1. **A1 (`app/src/commands.rs` — `CT-31`/`CT-32`):** Extract typed `CommandId` / `CommandRegistry` + unified mutation/undo/dirty/cache executor shared by menus, shortcuts, palette, CLI, and MCP.
2. **A2 (`app/src/app/gesture.rs` — `CT-33`):** Extract pointer drag/gesture state machine (`Drag`, `Begin`/`Preview`/`Commit`/`Cancel`, marquee, node edit, slice/crop, brush/eraser, snapping) out of `app.rs`.
3. **A3 (`app/src/app/ai.rs`):** Extract AI Intelligence panel state, context builder, provider requests, and tool execution (~500 lines) out of `app.rs`.
4. **A4 (`app/src/app/export.rs` & `app/src/app/tests.rs`):** Extract export estimation/triggers and move `app.rs` unit tests into `app/src/app/tests.rs`. Target `app.rs` < 1,200 lines.

### Phase B — `app/src/canvas.rs` (`CT-34`, `CT-38`)
1. **B1 (`app/src/canvas/grid_rulers.rs`):** Extract `draw_grid`, `draw_guides`, `draw_rulers`, `paint_viewport_badge`, and ruler unit math.
2. **B2 (`app/src/canvas/render.rs`):** Extract `render_viewport`, shape/effect/bitmap/slice/symbol painting, and `TextureCache` helpers.
3. **B3 (`app/src/canvas/hit_test.rs` & `app/src/canvas/context_menu.rs`):** Extract headless document-space hit-testing (`CT-34`) and right-click context menu. Move `canvas` unit tests to `app/src/canvas/tests.rs`.

### Phase C — `app/src/layout.rs`, `panels/bodies.rs`, `panels/mod.rs`, `menus.rs`
1. **C1 (`app/src/layout/shortcuts.rs` & `app/src/layout/floating.rs`):** Extract keyboard shortcut handling and floating canvas windows/viewports out of `layout.rs`.
2. **C2 (`app/src/panels/bodies/*.rs`):** Split `panels/bodies.rs` by domain (`layers.rs`, `history_styles.rs`, `optimize_export.rs`, `intelligence.rs`, `library_info.rs`).
3. **C3 (`app/src/menus/` & `app/src/icons/`):** Split `menus.rs` per menu group (`file_edit.rs`, `view_modify.rs`, `filters_web.rs`) and separate `icons/glyphs.rs` vs `icons/fallback.rs`.

### Phase D — `app/src/doc.rs`, `formats.rs`, `app/object.rs`, `harness.rs` (`CT-39`–`CT-42`)
1. **D1 (`app/src/doc/`):** Split `doc.rs` into `shape.rs`, `effects.rs`, `styles.rs`, `page.rs`, decoupling domain types from `egui::Color32`/`Vec2` (`CT-41`).
2. **D2 (`app/src/formats/`):** Move SVG import/export (`svg_io.rs`), HTML/CSS export (`html_export.rs`), and rasterization (`rasterize.rs`) out of `formats.rs`.
3. **D3 (`app/src/app/object/`):** Split `object.rs` into `path_ops.rs`, `bitmap_filters.rs`, `symbols_tweens.rs`, and `tests.rs`.
4. **D4 (`app/src/harness/`):** Split `harness.rs` into `mod.rs` (core headless runner) + focused test modules (`tabs_menus.rs`, `canvas_tools.rs`, `v1_audit.rs`).

## 4. Verification Gate per Step
- `cargo fmt --all`
- `cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings`
- `cargo test --offline --manifest-path app/Cargo.toml`
- Update `docs/tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md` checkboxes as each `CT-*` item completes.
