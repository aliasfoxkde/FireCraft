# MS-01 Ownership Map — FireCraft App Source Modularization

**Date:** 2026-12-24  
**Branch:** `main` @ `340ef991`  
**Purpose:** Baseline function/state/import ownership map for modularization planning

## File Inventory

| File | Lines | Functions/Structs/Enums | Status |
|------|-------|-------------------------|--------|
| `app/src/app.rs` | 10,268 | 28 | Allowlisted (monolithic) |
| `app/src/canvas.rs` | 6,167 | 39 | Allowlisted (monolithic) |
| `app/src/layout.rs` | 2,463 | 12 | Allowlisted |
| `app/src/panels/bodies.rs` | 2,502 | 2 | Over budget |
| `app/src/app/object.rs` | 3,045 | 5 | Over budget |
| `app/src/harness.rs` | 277 | 1 | OK |

## Key Responsibilities

### `app/src/app.rs` (10,268 lines)
**Primary responsibility:** Application state, session management, command dispatch, AI chat, find/replace, file operations

**Key structures:**
- `FileMode` — file operation modes
- `AiChatRole`, `AiChatTurn`, `AiContextScope` — AI chat state
- `FindReplaceMode` — find/replace state

**Dependencies:** Imports from `object`, `files`, `canvas`, `layout`, `panels`, `doc`, `formats`

**Modularization candidates:**
- AI chat state and logic → `app/ai_chat.rs`
- Find/replace logic → `app/find_replace.rs`
- File operation orchestration → `app/files.rs` (already exists)

### `app/src/canvas.rs` (6,167 lines)
**Primary responsibility:** Canvas rendering, tool interactions, selection, transforms, zoom/viewport drag

**Key functions:**
- `show()` — main canvas rendering entry point
- `elide_to_width()` — text rendering helper

**Dependencies:** Imports from `app`, `doc`, `panels`, `icons`

**Modularization candidates:**
- Tool-specific rendering → `canvas/tools/` subdirectory
- Selection and transform logic → `canvas/selection.rs`
- Zoom/viewport-drag state → `canvas/viewport.rs`

### `app/src/layout.rs` (2,463 lines)
**Primary responsibility:** Panel layout, docking, resizing, workspace management

**Dependencies:** Imports from `app`, `panels`

**Modularization candidates:**
- Panel docking logic → `layout/docking.rs`
- Workspace presets → `layout/presets.rs`

### `app/src/panels/bodies.rs` (2,502 lines)
**Primary responsibility:** Panel body rendering (Properties, Layers, Shapes, etc.)

**Dependencies:** Imports from `app`, `doc`, `panels`

**Modularization candidates:**
- Split by panel type → `panels/bodies/properties.rs`, `panels/bodies/layers.rs`, etc.

### `app/src/app/object.rs` (3,045 lines)
**Primary responsibility:** Object manipulation, transforms, grouping, z-order, styles

**Key functions:**
- `symbol_union_bounds()` — symbol bounds calculation

**Dependencies:** Imports from `doc`, `app`

**Modularization candidates:**
- Transform operations → `app/object/transforms.rs`
- Grouping logic → `app/object/grouping.rs`
- Style application → `app/object/styles.rs`

### `app/src/harness.rs` (277 lines)
**Primary responsibility:** Test harness utilities, document setup, assertion helpers

**Dependencies:** Imports from `app`, `doc`

**Status:** OK — no modularization needed

## Cross-Module Dependencies

```
app.rs ──┬──> object.rs
         ├──> files.rs
         ├──> canvas.rs ──> panels/
         ├──> layout.rs ──> panels/
         └──> doc/
              └──> formats/
```

## Test Coverage

- **Unit tests:** 742 tests in `app/src/`
- **Integration tests:** 12 tests in `app/tests/`
- **Hygiene tests:** 5 tests
- **MCP tests:** 10 tests
- **Total:** 769 tests (all passing)

## Recommended First Extraction

**Priority:** `app/src/app.rs` AI chat logic

**Rationale:**
1. AI chat state (`AiChatRole`, `AiChatTurn`, `AiContextScope`) is self-contained
2. Clear boundaries — chat history, context scope, role management
3. Low risk — AI features are opt-in and don't affect core editing
4. High value — reduces monolithic `app.rs` by ~500-800 lines

**Extraction plan:**
1. Create `app/src/app/ai_chat.rs`
2. Move `AiChatRole`, `AiChatTurn`, `AiContextScope` structs
3. Move chat history management functions
4. Move context scope logic
5. Update imports in `app.rs`
6. Run tests to verify no regressions

## Next Steps

1. **CT-31:** Extract AI chat logic from `app.rs` → `app/ai_chat.rs`
2. **CT-32:** Extract find/replace logic from `app.rs` → `app/find_replace.rs`
3. **CT-33:** Split `panels/bodies.rs` by panel type
4. **CT-34:** Modularize `canvas.rs` tool rendering
5. **CT-35:** Extract object transform operations from `app/object.rs`

## Verification Evidence

- **Module-size audit:** `bash scripts/module-size.sh` — 12 files over budget, 5 allowlisted
- **WASM target:** `wasm32-unknown-unknown` installed and building
- **Test suite:** 769 tests passing (exit 0)
- **CI status:** All critical checks passing on merged PRs

---

**Baseline SHA:** `340ef9912c78340775e6a7653035ab26b7d260a8`  
**Next task:** CT-31 — Extract AI chat logic from `app.rs`