# FireCraft Improvement Plan

**Date:** 2026-12-08  
**Branch:** `plan/two-tree-editor-consolidation-2026-12`  
**HEAD:** `866eb4648d260434b899f4dcf1a3ac00727ef9af`

## Current State

FireCraft is a raster/vector graphics editor with:
- 337 passing tests (310 lib + 12 CLI + 5 hygiene + 10 MCP)
- 54 source files, ~21,000 lines in top 6 modules
- CS6-inspired UI with 35 tools, 21 panels, 15+ dialogs
- Multi-tab document support with per-document undo/redo
- WASM target for browser deployment
- CLI and MCP automation surfaces

## Immediate Priorities (Next 2 Weeks)

### 1. Complete CT-31: Engine Integration
**Status:** In progress  
**Goal:** Wire `app/` to `crates/engine::CommandRegistry`  
**Tasks:**
- ✅ Add `engine` dependency to `app/Cargo.toml`
- ✅ Create `app/src/engine_adapter.rs` with tests
- ⏳ Register module in `app/src/main.rs`
- ⏳ Create bridge between `DocumentSession` and `engine::Session`
- ⏳ Prove same command works from UI/CLI/MCP

**Proof:** `cargo test --manifest-path app/Cargo.toml engine_adapter` passes

### 2. Fix Module-Size Gate Failures
**Status:** 3 files over 2,000 lines not allowlisted  
**Goal:** Either extract or document exemptions  
**Tasks:**
- Extract polygon geometry helpers from `app/object.rs` → `app/geometry.rs`
- Group `panels/bodies.rs` by workflow domain (styles, align, paths)
- Separate `harness.rs` support from test scenarios

**Proof:** `bash scripts/module-size.sh` passes or allowlist updated with reasons

### 3. Fix WASM Warnings
**Status:** 2 warnings  
**Goal:** Clean WASM build  
**Tasks:**
- Fix unused variable `ctx` in `toggle_fullscreen` (line 5695)
- Remove or use dead code `parse_semver_tuple` (line 5612)

**Proof:** `cargo check --target wasm32-unknown-unknown` has 0 warnings

## Short-Term Goals (Next Month)

### 4. Complete CT-32: Unify Mutation Path
**Goal:** All mutations go through engine session  
**Tasks:**
- Replace `DocumentSession.push_undo()` with `engine::Session::apply()`
- Route menus, panels, shortcuts through command registry
- Add mutation parity tests

### 5. Improve Test Coverage
**Gaps:**
- `panels/bodies.rs`: 0 embedded tests
- `layout.rs`: only 2 tests
- `canvas.rs`: 17 tests (good, but could add more)

**Tasks:**
- Add unit tests for panel renderers
- Add layout composition tests
- Add canvas rendering tests

### 6. Performance Optimization
**Targets:**
- Frame budget: <16ms at 1920x1080 with 500 objects
- Startup time: <2s to first frame
- Memory: <500MB for 100MB document

**Tasks:**
- Profile with 500+ object documents
- Optimize texture cache invalidation
- Reduce allocation in hot paths

## Medium-Term Goals (Next Quarter)

### 7. Feature Parity with CS6
**Missing features:**
- Advanced blend modes (beyond current set)
- Pattern fills and strokes
- Advanced text on path
- 3D transforms
- Advanced masking (clipping masks, vector masks)

### 8. Collaboration Features
- Real-time collaboration (CRDT-based)
- Comment/annotation system
- Version history with branching
- Asset library sharing

### 9. Plugin System
- Extension API for custom tools
- Scripting support (Lua/Python)
- Plugin marketplace
- Sandboxed execution

## Long-Term Vision (Next Year)

### 10. AI-Assisted Design
- Smart object removal
- Content-aware fill
- Style transfer
- Automated layout suggestions
- Text-to-image generation

### 11. Cloud Integration
- Cloud document storage
- Team workspaces
- Asset management
- Version control integration

### 12. Mobile Support
- Touch-optimized UI
- Offline editing
- Cloud sync
- Cross-device continuity

## Audit Methodology

### Feature Inventory
1. **Menus:** Extract from `menus.rs` (1,637 lines)
2. **Tools:** Extract from `app.rs` Tool enum (35 tools)
3. **Panels:** Extract from `panels/mod.rs` PanelId enum (21 panels)
4. **Dialogs:** Extract from `dialogs/` directory (15+ dialogs)
5. **Shortcuts:** Extract from `layout.rs` Shortcut enum (40+ shortcuts)
6. **Commands:** Extract from `mcp.rs` and CLI handlers

### Quality Metrics
- **Test coverage:** Run `cargo tarpaulin` for line coverage
- **Performance:** Profile with `perf` or `valgrind`
- **Accessibility:** Test with screen readers
- **Responsiveness:** Test at 800x600, 1920x1080, 4K

### Improvement Tracking
- Each improvement gets a ticket in `docs/tasks/`
- Each ticket has acceptance criteria
- Each ticket has a proof (test, screenshot, benchmark)
- Progress tracked in `docs/PROGRESS.md`

## Next Steps

1. **Complete CT-31** (engine integration) — 2 days
2. **Fix module-size gate** — 3 days
3. **Fix WASM warnings** — 1 hour
4. **Start CT-32** (unify mutation path) — 1 week
5. **Add test coverage** — ongoing
6. **Performance profiling** — 1 week

## Success Metrics

- ✅ All tests pass (337+ tests)
- ✅ Module-size gate passes
- ✅ WASM build has 0 warnings
- ✅ Frame budget met (<16ms)
- ✅ Startup time <2s
- ✅ Memory usage <500MB for large documents
- ✅ 80%+ test coverage
- ✅ All CS6 features implemented or documented as out-of-scope