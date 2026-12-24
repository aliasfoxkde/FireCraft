# Diagram Studio shared-core design

Date: 2026-12-24
Decision baseline: `616c777d3f80bbf3713287a8d650f0c3e21e5f8f`
Related decisions: [ADR-0134](../decisions/0134-canonical-document-model-and-format-convergence.md), [ADR-0135](../decisions/0135-canonical-session-command-registry-and-gesture-lifecycle.md), [ADR-0137](../decisions/0137-canonical-model-migration-order.md), [ADR-0139](../decisions/0139-diagram-semantic-core-ownership-and-persistence.md)

## Problem and observable behavior

The pilot graph and algorithms live in `app/src/panels/diagram_studio.rs`. They use app-local `egui` geometry, are not part of the canonical document, and do not survive save/reopen. Directly adding persistence there would create a second diagram store inside the legacy app document and would continue to use the transitional `app::DocumentSession` rather than the canonical root engine.

The shared behavior must be deterministic and platform-neutral. A valid edit must change one canonical document, use one `engine::Session` transaction/history entry, become dirty, serialize and reopen with semantic IDs and relationships intact, and preserve opaque fields the current model does not understand. An invalid or rejected edit must leave both document and history unchanged.

## Current owners and callers

- Canonical persistent data: `crates/doc::Document` (`crates/doc/src/model.rs`), as required by ADR-0134 and ADR-0137.
- Canonical mutation/history: `crates/engine::Session` and `CommandRegistry` (`crates/engine/src/session.rs`, `registry.rs`), as required by ADR-0135 and ADR-0137.
- Product shell and currently shipped pilot: standalone `app/`, especially `app/src/panels/diagram_studio.rs`, `app/src/doc/`, `app/src/session.rs`, and `app/src/formats.rs`.
- Root native/WASM consumers: `crates/app`, `crates/app-cli`, and `web/`.
- File adapters: `crates/io`/`crates/fwpng` for canonical root document data; `app/src/formats.rs` and `app/src/formats/fw_adapter.rs` remain a separate transitional path until CT-40, CT-41, and CT-52 pass.

## Candidate interfaces

### Option A — place all semantic types and algorithms in `crates/doc`

`doc::Document` directly owns a typed `DiagramDocument`; validation, layouts and diagram operations are modules inside `doc`.

- **Depth:** strong typed ownership and no serialization bridge.
- **Locality:** graph schema is near document storage, but specialized layout/rule knowledge joins a general domain crate.
- **Leverage:** all consumers of `doc` receive the types; algorithms are harder to use without importing the entire model layer.
- **Errors:** one crate can express typed invariants directly; hostile input still needs explicit limits.
- **Migration:** simpler field wiring, but the document crate becomes responsible for multiple diagram-family algorithms and UI-independent behavior.
- **Tests:** straightforward save/load tests, with less isolation between model and computation.

### Option B — `crates/diagram` owns the graph model and pure algorithms; `crates/doc` owns a namespaced opaque payload slot

`crates/diagram` defines versioned semantic documents and deterministic operations, with no `egui`/`eframe` dependency. `doc::Document` stores extension payloads under stable package IDs (including `core.diagram-studio`) as serializable opaque JSON values. The diagram adapter decodes, validates and re-encodes only its own namespace. `engine` operations mutate this payload inside the canonical session.

- **Depth:** diagram callers learn one typed graph interface; document callers only need the extension namespace and preservation invariant.
- **Locality:** schema, migration, validation and layouts stay together; document serialization remains independent of diagram releases.
- **Leverage:** root native/WASM consumers share the same core; the standalone shell can add a path dependency once its canonical session adapter exists.
- **Errors:** malformed schema returns stable errors before the document is mutated; the opaque slot retains unknown data when a newer core cannot decode it.
- **Migration:** one additive document extension map and one new root crate; the existing pilot requires an explicit adapter after the canonical model/session migration.
- **Tests:** core tests run without a UI; engine tests cross the serialized payload boundary and prove undo/reopen/unknown-data behavior.

## Decision

Choose Option B. The root document owns one namespaced extension map. `crates/diagram` owns the versioned semantic representation and pure graph behavior. `crates/engine` is the only mutation/undo authority and exposes typed diagram commands through its existing command registry. There will be no diagram-local history, app-only permanent graph store, or new runtime dependency.

The standalone UI must not grow a persistence or history path in parallel. Its current pilot remains bundled and disabled by default. Binding the UI to the new core and canonical session depends on the documented CT-40/CT-41/CT-52 migration gates; DIA-024 remains blocked until production dispatch reaches `engine::Session`.

## Interface invariants and error behavior

- The payload namespace is `core.diagram-studio`; one document may own zero or one root diagram collection for that namespace.
- Schema version and stable identifiers are required. Display order is not identity.
- Coordinates, dimensions, transforms and units are explicit. Non-finite values and non-positive extents are rejected.
- Node/edge/port/page/layer/container references are validated before a command commits.
- Unknown JSON fields and unknown namespace payloads remain opaque and round-trip unchanged. A destructive rewrite is refused if preservation cannot be proved.
- Parse, version, validation, operation and resource-limit failures are typed errors and produce no document or history change.
- Every successful engine command joins or creates one explicit transaction; one user operation becomes one undo step.
- Limits on bytes, pages, nodes, edges, metadata depth and route points are checked before allocation-heavy work.

## Dependency classification and adapters

Diagram validation, layout and graph mutation are **in-process deterministic** behavior. No service seam or external provider is justified. The UI converts gestures and inspector input to typed operations. File adapters preserve the namespaced payload in canonical save/reopen paths. CLI/MCP may expose those same engine operations later; they do not get private graph rules.

## Call flow

Before:

`egui callback → app-local DiagramModel mutation → app snapshot undo → vector group only`

Target:

`UI intent → typed diagram operation → engine::Session / CommandRegistry → canonical doc extension payload → history delta + dirty state → shared layout/validation result → UI render`

The root editor exposes `Editor::set_diagram_workspace` as the canonical adapter entry point. It is a programmatic surface for an extension adapter, not a default-visible editor feature; the standalone app UI remains gated by CT-40/41/52.

## Cross-interface tests

- Schema-v1 parse/serialize round trip, migration, stable IDs, hostile-input limits and unknown fields.
- Invalid operation does not change the `doc::Document`, history, journal or dirty state.
- Create/edit/connect/delete/layout operations share one `engine::Session`; undo and redo restore semantic payload exactly.
- Save/reopen, recovery, copy and duplicate preserve payload namespace, IDs, relationships and opaque fields.
- Native and WASM compile and run the same pure core fixtures.
- Existing pilot tests remain until the canonical UI adapter has equivalent coverage; remove the in-memory duplicate after the migration passes.

## Rollback and deletion test

The document field is additive and defaults empty. Older files without the namespace remain valid. If a schema or adapter fails, preserve the original opaque payload and refuse edits that cannot round-trip; do not emit a partial save. Rollback removes the namespace field and core adapter while retaining source bytes/backups.

Deleting `crates/diagram` would move schema migration, layout, validation and hostile-input policy into app/UI callers, forcing root native, WASM and future CLI/MCP users to duplicate them. The crate therefore has independent reuse and test value; it is not a file-count extraction.

## Rejected alternatives

- **App-local extension state or sidecar:** rejected because it keeps a second persistent model, complicates copy/recovery/move behavior and cannot satisfy one canonical undo authority.
- **A second diagram session/history:** rejected by ADR-0135 and the task ledger.
- **Visio/SVG codecs or executable widget runtime during core work:** rejected by dependency order and security gates.
- **External layout dependency:** deferred until native deterministic layouts and benchmark/license/WASM evidence justify one.
