# 0135 — Canonical Session, Command Registry, and Gesture Lifecycle (CT-12)

- **Status:** Accepted
- **Baseline:** `plan/two-tree-editor-consolidation-2026-12` (`b6a6a4a`)

## Decision

1. **Single Session Authority:** Eliminate `FireCraft.doc` vs `open_docs[active_doc]` dual state and global `undo`/`redo`. Each open tab owns one `DocumentSession` holding the sole live `Document`, its per-document `History` (`undo`/`redo` `Delta`s), `dirty` revision counter, and recovery identity.
2. **Unified `CommandRegistry`:** Every document-mutating action across menus, shortcuts, Command Palette (`Ctrl+K`), panels, canvas tools, CLI, MCP, and WebOS `postMessage` dispatches through one typed `CommandRegistry` (`id`, typed JSON/struct args, `Result<CommandOutcome, EngineError>`). UI-only chrome commands (panel dock/collapse, theme, modal toggles) stay separate from document history.
3. **Explicit Gesture Lifecycle:** Interactive canvas tools (move, scale, rotate, pen/node drag, brush/retouch stroke, marquee, slice/hotspot drag) follow a uniform state machine:
   - `Begin` -> captures pre-gesture snapshot/bounds.
   - `Preview` -> renders transient overlay or live preview without pushing multiple undo entries.
   - `Commit` -> folds the gesture into **one** atomic undoable `Transaction` in `DocumentSession`.
   - `Cancel` (e.g., `Escape`, focus loss, window blur) -> restores pre-gesture state cleanly with zero history pollution.
4. **Invariants:**
   - A failed or cancelled command leaves `Document` and `History` untouched.
   - Switching, closing, or reverting a tab never leaks undo steps or dirty state into another tab.
