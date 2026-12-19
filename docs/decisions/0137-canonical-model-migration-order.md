# 0137 — Canonical Document Model Migration Order (CT-40, CT-41, CT-52)

- **Status:** Accepted (2026-12-19; follows owner-approved ADR-0134/0135 under the continuation request)
- **Baseline:** `feat/canonical-model-convergence-2026-12-19` (`0fd4831d`)
- **Related decisions:** [ADR-0134](0134-canonical-document-model-and-format-convergence.md), [ADR-0135](0135-canonical-session-command-registry-and-gesture-lifecycle.md)

## Context

The standalone `app/` currently owns an egui-based persistent document model in
`app/src/doc/`, an app-local snapshot history in `app/src/session.rs`, and a
production command catalog in `app/src/commands.rs`. Shared crates already
provide a neutral `doc::Document`, the `engine::Session`, history/deltas, and
`engine::CommandRegistry`. `app/src/formats/fw_adapter.rs` converts between the
two document representations at file boundaries, but that conversion is not a
production mutation path and is not a lossless substitute for model ownership.

ADR-0134 already names `crates/doc` the sole canonical domain model and requires
UI-neutral persistent data. CT-52 still described the migration order as an
open choice. This decision makes the required order explicit so extension and
integration work can depend on one authoritative state model.

## Options considered

1. **Keep the app model authoritative and adapt engine commands to it.** This
   would minimize near-term UI changes, but would require a second engine
   adapter/history path, keep persistent egui types, and conflict with
   ADR-0134. Rejected.
2. **Make `crates/doc` authoritative, then migrate session and production
   dispatch.** Expand its neutral model only for FireCraft behavior that has a
   written requirement, move view-only metadata out of the document, preserve
   existing readers/writers through explicit adapters, and route edits through
   `engine::Session`. Chosen because it follows ADR-0134/0135 and gives all
   surfaces one document and mutation authority.

## Decision

1. `crates/doc::Document` is the sole persistent document authority. The app
   must not keep a second mutable `app::doc::Document` synchronized with it.
2. Persistent domain data uses neutral `color` and `geom` types and stable
   `ObjectId` identity. Egui values, viewport zoom and scroll offset, selection
   chrome, active panel state, file-dialog state and other view/session preferences
   stay in app workspace/view state unless the format or product requirements
   explicitly make them document data.
3. Before switching production ownership, complete a field/variant parity
   inventory and close every loss path for currently supported editing and
   file workflows. Unsupported conversion must return an explicit error; it
   must not silently flatten, drop, or regenerate user content.
4. Preserve the app JSON-in-PNG format as a versioned read/migration adapter.
   Keep the native Fireworks adapter and opaque unknown-node/chunk preservation
   intact. Saving a migrated document remains atomic and rollback-safe.
5. Migrate in this order: (a) parity inventory and characterization fixtures;
   (b) neutral model support and explicit conversions; (c) open/save/import/
   export over canonical documents; (d) production session/history ownership;
   (e) production command dispatch through `engine::CommandRegistry`; (f)
   CLI/MCP/WebOS parity and extension SDK review. Do not add a new app-local
   command/session abstraction during this work.
6. Keep the user-facing `app/` shell and both editor trees. This decision does
   not authorize retiring a shell or changing the canonical repository.
7. Extension code loading, document operations, and capability grants remain
   blocked until steps (d) and (e) pass their exact-SHA behavioral gates.

## Consequences

The accepted sequence resolves CT-52's owner-decision blocker. CT-40 and CT-41
remain implementation tasks; a plan or this ADR is not completion evidence.
The adapter must be audited against FireCraft-only features, including live
effects, smart shapes, nested groups/layers, text styles, slices/hotspots,
animation states, symbols, export settings, and unknown metadata. Current
format round-trip tests cover selected examples and do not establish complete
field parity. Every migration slice must include fixtures that prove content,
identity, undo, dirty-state, and save/reopen behavior at the authoritative
boundary.
