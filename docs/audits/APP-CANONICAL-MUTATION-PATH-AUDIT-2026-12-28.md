# Standalone App Canonical Mutation Path Audit — 2026-12-28

**Audit source:** branch `work/systematic-enhancements-2026-12-28`, source tree at `3a769937ca813365e567096d085c7393d7403ff6`  
**Scope:** document ownership, mutation, undo, automation entry points and persistence in `app/`, compared with root `crates/doc` and `crates/engine`.

## Findings

### The standalone app has one live session owner per document

- `app/src/app.rs` stores open documents as `Vec<app::session::DocumentSession>`.
- `app/src/session.rs` owns the app document, revision/dirty state, and undo/redo snapshots.
- Drawing, inspector and direct manipulation paths call the app's session undo helpers before changing its document. App menus and shortcuts route named actions through `app/src/commands.rs` and `mcp::execute_catalog_command`; those mutations still land on the active app session.
- `app/src/persistence.rs` serializes the app document list and workspace preferences. It is the standalone app's one snapshot store, with native and browser adapters.

This confirms one document/session/history authority inside the standalone app tree. It does not confirm the requested repository-wide single model.

### The repository still has two editor/domain implementations

- Root `crates/doc` defines a separate document model and `crates/engine::Session` owns a separate history/command path.
- `app/src/formats/fw_adapter.rs` converts between the app model and root document model for I/O. Its conversion layer explicitly reports unsupported features and also contains format-specific preservation behavior.
- `app/src/session.rs::to_core_session` is test-only. It constructs an engine session snapshot; no live app mutation is delegated to root `engine::Session`.
- The standalone app's command registry is therefore an app adapter, not the root engine registry, even though its module docs describe the two surfaces as bridged.

The two trees cannot be called one canonical repository model today. Replacing the app owner with root `doc`/engine types without a proven lossless capability map risks dropping fields and changing undo behavior. Existing architecture decisions 0133–0137 set convergence direction and migration gates.

## Required next work

1. Build a field-by-field app-document/root-document mapping, including unknown native payloads, pages/states, layers, bitmap storage, effects, symbols, text, guides and selection-independent metadata.
2. Add generated round-trip proofs for every supported field and explicit tests for every refused or lossy field.
3. Trace all app mutation entry points and record which use session undo, which use engine commands, and which intentionally mutate only UI chrome. Add a regression test for each newly discovered bypass.
4. Choose a migration order that keeps the release app functional at every step; then move app UI/CLI/MCP adapters to the one approved owner and remove conversion-only duplicate paths.
5. Re-run native/WASM, standalone app and root workspace exact-SHA gates before closing SE-005.

## Gate

SE-005 remains open until production callers share one document model and one mutation/history authority, or the owner-approved convergence decision explicitly narrows that requirement. This audit is an inventory, not certification.
