# 0139 — Diagram Semantic Core Ownership and Persistence

- **Status:** Accepted for implementation (2026-12-24)
- **Baseline:** `feature/diagram-studio-extension` at `616c777d3f80bbf3713287a8d650f0c3e21e5f8f`
- **Related:** ADR-0134, ADR-0135, ADR-0137; [shared-core design](../planning/DIAGRAM-STUDIO-CORE-DESIGN-2026-12-24.md)

## Context

The Diagram Studio pilot stores its graph in an app-local transient model. FireCraft’s accepted architecture names `crates/doc::Document` as the persistent authority and `crates/engine::Session` as the only production mutation/history authority. The app-local document/session bridge and production dispatch remain migration work under CT-40, CT-41 and CT-52.

## Decision

1. Implement the reusable, versioned, UI-independent graph schema and pure algorithms in a root-workspace `crates/diagram` crate.
2. Store the typed Diagram Studio workspace in the canonical `crates/doc::Document` under the stable `core.diagram-studio` namespace. The `diagram` crate owns the schema, bounded codec and validation; flattened unknown fields remain part of the workspace so forward data can round-trip.
3. Route semantic diagram mutations through `crates/engine::Session` and its existing command registry. A successful user operation is one transaction/undo step. Rejected operations leave document, history, journal and dirty state unchanged.
4. Preserve unknown namespace payloads and unknown schema fields exactly through parse/save/reopen. If this cannot be guaranteed, refuse destructive save or edit.
5. Keep the standalone pilot bundled and disabled by default. Do not add an app-local permanent graph store or diagram-specific history. Production UI binding remains gated by CT-40/CT-41/CT-52.
6. Add no third-party diagram, layout, Visio, SVG or executable-widget dependencies in this phase.

## Alternatives considered

- Put all schema and algorithms inside `crates/doc`: rejected because it couples specialized layout/rule behavior to the general document model and weakens independent reuse/testing.
- Keep data in `app/src/panels/diagram_studio.rs` or a sidecar: rejected because it creates a second persistent owner and lacks the canonical document/session guarantees.
- Add a second diagram session or undo stack: rejected by ADR-0135.

## Consequences and gates

The document gets an additive optional workspace field; absent payloads remain backward compatible. Native file mapping and save/reopen support are still required. The shared crate must compile for the root native and WASM targets. Root engine commands can be built and tested independently of the legacy shell. The app UI must not claim persistent semantic editing until CT-40/41/52 provide its canonical document/session adapter.

This decision resolves DIA-087. It does not itself complete DIA-020 through DIA-025, CT-40, CT-41 or CT-52. Each remains implementation work with exact-SHA save/reopen, undo, recovery, unknown-field and platform evidence.
