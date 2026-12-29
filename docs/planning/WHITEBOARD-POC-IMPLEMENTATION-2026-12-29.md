# Whiteboard Extension POC Design

**Scope:** integrate a small, opt-in Whiteboard mode into the standalone `app/` shell. The current systematic branch is the source of truth; the separate Whiteboard POC worktree was inspected read-only and contains no Whiteboard implementation to port.

## Problem and observable behavior

FireCraft has a broad tool palette and standard document model, but no focused canvas-first workspace for quick sketches, notes, shapes, and connectors. The POC needs a compact, stable window that makes those existing operations easy to reach on desktop and touch screens.

## Ownership and callers

- `CodeWorkspaceState` owns extension enablement and the transient open flag.
- `panels::whiteboard` owns only toolbar presentation; it does not own document data or undo history.
- Existing `FireCraft::set_tool`, canvas pointer handlers, and session undo/redo remain the operation authority.
- Existing document object serialization owns all Whiteboard-created objects. No new document schema or sidecar is introduced.
- Extension Manager, Window menu, Tools rail, and layout shell are launch/close adapters over the same `core.whiteboard` enablement state.

## Interface and invariants

The manifest identity is `core.whiteboard`, bundled, native/WASM-targeted, and disabled by default. Its window offers Pointer, Pencil, Rectangle, Ellipse, Line and Text tools, a small note-color palette, Undo/Redo, and Fit Board. Selecting a tool changes the existing active tool/fill. Every drawing or text edit then enters through ordinary canvas operations and the active `DocumentSession` history. Line creates a regular editable line; there is no object attachment or automatic rerouting. Text note starts ordinary editable text placement; the POC does not yet insert a composed sticky-card template.

Closing or disabling the extension closes its window. Disabling all extensions also closes it. The window must never write a second object list, history, persistence store, scripting surface, or executable plugin payload. Saved objects reopen through the existing supported document formats.

## Dependency and alternatives

All work is in-process and deterministic. No new crate or external service is justified. A separate Whiteboard document/canvas model was rejected because it would split undo, selection, save/reopen, and object editing. A separate editor shell was rejected because FireCraft already has a canvas and tool authority; a thin tool window has more behavior per interface and can be removed without migration.

## Verification and rollback

Tests will verify the manifest/default-disabled state, enable/disable close behavior, stable UI identity, actual tool selection through the window, and canonical save/reopen plus undo. If the toolbar is removed, its state and menu/rail entries can be deleted without document migration because it adds no schema.

## Security and limitations

The extension ships disabled by default and contains no executable community code. Its declared read/write capability metadata is descriptive only; the repository-wide permission broker remains a separate open task. The POC is a toolbar over the current document, not a multiplayer board or a new semantic object format.
