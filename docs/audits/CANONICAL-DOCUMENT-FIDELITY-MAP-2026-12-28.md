# Canonical Document Fidelity Map — 2026-12-28

**Status:** migration inventory; not a round-trip certification  
**Source:** `app/src/formats/fw_adapter.rs`, `app/src/doc/`, `app/src/session.rs`, `crates/doc/src/`, and `crates/engine/src/session.rs` at branch source `3c23253620cb724a43876dd70124a9d3f2be6cf2`.

## Purpose

The standalone release app owns `app::doc::Document` in `app::session::DocumentSession`. The root workspace owns `doc::Document` in `engine::Session`. The format adapter is useful for file I/O and tests, but it is not a safe live-session migration bridge: conversion constructs a new model, and the app-to-core path explicitly refuses some content. This map identifies the first acceptance tests required before replacing either live owner.

## Document and page fields

| Data | App model | Root model | Adapter behavior / migration risk |
|---|---|---|---|
| Canvas dimensions and resolution | `Document.width/height/dpi`; per-page width/height | `DocumentInfo.canvas`; `PageInfo.canvas` | Mapped numerically. App-to-core clamps dimensions to at least 1; root-to-app applies fallback dimensions and clamps document DPI. These are not yet exact round-trip guarantees. |
| Page order and names | `pages`, `current_page`, `Page.name` | `pages`, optional `Page.name` | Page names/order map. Current page is view/session state in app and is reset to page 0 by conversion. |
| Page background | `Page.bg_color`, `transparent_bg` | Canvas `background_raw` | Color maps; transparency is not represented by this adapter path. |
| Layers and animation states | App stores active `Page.layers` plus `Page.states`; layer has name, visibility, lock, opacity, blend, web flag, nesting | Root has layer lists, per-state cells, visibility-per-frame, special/background/url/frame-changing/display flags, shared links | Name, per-state objects, visibility and lock are converted. App-to-core writes opacity/blend defaults for layers and does not preserve app parent nesting; root-to-app layer conversion must be tested for opacity/blend semantics. Root shared-layer definitions and some layer flags have no app counterpart. |
| State selection and timing | `Page.current_state`, `AnimationState.name/delay_cs` | Cell index and `PageInfo.frame_durations` | Delays convert; names are synthesized as `State N` on root-to-app; active state is reset to zero. |
| Guides | Horizontal/vertical floats per page | Page guides and document guides | Page horizontal/vertical guides map. Document-level guides and other guide metadata do not have an app field. |
| Grid | No document/page grid in the app document model | Document and optional page `Grid` | Not represented in app model. |
| Symbols | App `SymbolDef` has id, name, string kind, objects | Root symbol definitions include number, origin, frame count, type-specific and slice settings, layers | A subset maps through a synthesized single layer. Origin, frame count and several symbol flags are not represented by app fields. |
| Styles and export defaults | App `styles`, `optimize`, `urls` | Root `styles`, `export`, page export settings | No complete mapping is present in `to_core_document`; do not claim fidelity. |
| Unknown/native material | App has flattened unknown JSON fields plus session-only native source/chunks and import warning | Root I/O keeps native unknown nodes/chunks around its typed document | Adapter conversion does not transfer the app's unknown-field/native-source state into the root document. Preserve through explicit sidecar/opaque payload ownership or reject migration for affected files. |
| Editing state | App has zoom, viewport offset, dirty flag and file path in document; session has revision/history | Root document has selections, clipboard and tile bank; engine session has journal/history/dirty state | These are not equivalent ownership boundaries. File identity, viewport, dirty/recovery state and ephemeral selections need a deliberate per-field owner and lifecycle, not blind serde conversion. |
| Semantic diagram data | App prototype has a separate transient `DiagramStudioState` in workspace state | Root document has optional `diagram_workspace` payload | Root is the accepted persistence owner. The app workspace graph must not be promoted to a second persistent document store. |

## Object coverage

The adapter maps app text, groups, slices, paths, rectangles/gradients, ellipses, bitmaps and symbol instances through the root registry, but exact fidelity varies by variant. For example, a rectangle is emitted as a path with primitive metadata; text geometry/style are reconstructed from app fields; slice export clears fields the app does not own; object conversion may return `UnsupportedFeature` for root patterns. Every `Shape` variant and every root `ObjectData` variant needs an explicit row in a generated matrix before live migration. The matrix must state one of: lossless, lossy with named field, explicitly refused, or unsupported in both directions.

## Session and mutation boundary

`app::DocumentSession` exposes mutable app document state and tracks snapshot undo/redo. `engine::Session` hides mutable document access and applies registered commands, deltas, transactions, history and journal entries. A production migration therefore requires both a model adapter and command coverage for app mutations; replacing the document type alone does not converge mutation/history authority. GUI, CLI and MCP callers must be enumerated and routed through the chosen operations before removing app snapshots.

## Required migration sequence

1. Generate the field/variant matrix from both models and adapters; add fixtures for fields that can be represented and negative tests for refused conversions.
2. Choose canonical owners for app-only document metadata, workspace preferences, viewport state, native opaque data, selections, recovery and file identity. No field may disappear as a side effect of conversion.
3. Add round-trip/property tests for supported fields and preservation tests for unknown native payloads. Compare serialized output and rendered output where those measure different behavior.
4. Inventory direct mutations and match each to an engine operation or typed adapter command. Add command-history tests for gesture coalescing, multi-page changes, autosave, undo/redo and failures before switching a production caller.
5. Migrate one vertical slice at a time behind a compatibility adapter. Keep app release and root workspace gates passing after each slice; remove duplicate model paths only after the slice's exact-SHA evidence passes.
6. Re-run native and WASM checks, app/browser lifecycle, native file round-trip, root workspace CI, and an exact-head cross-platform CI run. Only then close SE-005 and unblock permanent extension document mutations.

## Current decision

Do not switch the app's live session to `engine::Session` based on conversion tests alone. The next code acceptance gate is a complete variant matrix plus preservation tests, followed by one command-backed vertical slice. Until then, the existing app session remains its release-tree owner and root `doc`/`engine` remains the target shared owner.
