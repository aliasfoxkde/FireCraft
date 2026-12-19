# Canonical Document Model Migration Plan

- **Status:** execution plan for CT-40, CT-41, CT-31/32/52
- **Decision:** [ADR-0137](../decisions/0137-canonical-model-migration-order.md)
- **Authoritative tasks:** [two-tree task ledger](../tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md)
- **Baseline:** `0fd4831d` (`feat/canonical-model-convergence-2026-12-19`)

## Goal

Move the standalone app's persistent document state onto `crates/doc`, then
route all document edits through `crates/engine::Session` and
`CommandRegistry`. Preserve the existing `app/` UI, file compatibility,
undo/redo behavior, native Fireworks data, and WASM support. The old app model
is removed only after the app no longer imports or mutates it.

## Verified starting point

- `app/src/doc/mod.rs` defines an application document with egui `Color32` and
  `Vec2`, nested `Obj`/`Shape` values, and app-specific workspace fields.
- `app/src/session.rs::DocumentSession` owns app-model snapshots and undo/redo.
- `app/src/formats/fw_adapter.rs` converts between app and core documents for
  selected open/save paths; tests exercise selected object families only.
- `crates/doc::Document` uses a neutral model, stable registry IDs, page/layer
  cells, symbol/style registries, tile bank, and editing selection state.
- `crates/engine::Session` is already the canonical command/history/journal
  owner but is not the production app session.
- The app model contains workspace concerns (name/path, zoom/pan, active page,
  dirty status, export UI defaults) that must be classified rather than
  copied wholesale into the persistent domain model.

These facts establish the starting architecture, not full parity. The current
adapter is not proven lossless for every editable feature.

## Required inventories before the first ownership change

1. **Fields:** map every field in app `Document`, `Page`, `Layer`, `Obj`,
   `SymbolDef`, `OptimizeSettings`, `AnimationState`, and all nested shape,
   effect, text, gradient, behavior, and pixel types to exactly one owner:
   canonical document, workspace/view state, derived cache, or unsupported
   (with explicit product behavior).
2. **Operations:** map each production mutation family to canonical typed
   commands: create/edit/transform/group, text, bitmap/pixels, effects, paths,
   animation, pages/layers, slices/hotspots, symbols/styles, import/export
   metadata, and document settings.
3. **Identity:** specify how app objects and nested group children acquire
   stable `ObjectId`s and how selection, clipboard, path handles, and external
   references survive edits, undo/redo, and serialization.
4. **Persistence:** enumerate JSON-in-PNG, native Fireworks PNG, raster/SVG,
   clipboard, autosave/recovery, and browser storage paths; identify every
   adapter and unknown-field/unknown-chunk rule.
5. **Evidence:** record current tests and fixtures at exact SHAs; add
   characterization fixtures for every supported feature before replacing
   the current owner.

## Confirmed adapter gaps at baseline `0fd4831d`

These are direct source observations from `app/src/formats/fw_adapter.rs`;
they make the current converter unsafe as a general live-model bridge. This
list is an initial finding set, not a completed audit of every field.

| App data | Adapter behavior now | Migration consequence |
|---|---|---|
| App `Document.styles`, `optimize`, `urls`, `unknown_fields` | `to_core_document` builds a default core document, then maps pages and symbols; it does not map these app fields. | Document styles, optimization defaults, URL metadata, and app JSON unknown fields are not preserved by this conversion path. Define canonical owners and versioned mappings. |
| Native `UnknownBag` and opaque PNG chunks | `open_fireworks_bytes` passes the parsed model to `from_core_document` but does not retain `loaded.unknown` or `loaded.chunks`; `embed_fireworks_chunks` saves with `UnknownBag::default()` and no opaque chunks. | The standalone app's native open/save path drops unknown native data. Preserve it per document or reject edits/saves that cannot safely retain it. |
| `Obj::effects` on text, path, group and image | Group/image constructors explicitly write empty effect lists; text has no effect mapping; path conversion does not populate FireCraft effects. | Preserve typed effects in the neutral model and test every supported effect through model and file round trips before switching authority. |
| `smart_shape`, nine-slice metadata, `path_holes` | No corresponding assignment in `insert_core_object`. | These values disappear on conversion; add explicit model representation or refuse conversion until supported. |
| Fill texture, feather/edge, stroke width/position/style/edge, style reference | The adapter maps fill/stroke colors and selected gradients, but not these other object paint properties. | Add neutral paint fields and tests; do not substitute defaults silently. |
| Gradient family, axis and independent opacity stops | Only linear/radial shape is selected; other kinds fall back to linear. The app's opacity stops and axis points are not mapped. | Extend the model/converter or surface precise unsupported behavior. |
| Polygon/star parametric geometry | The `Shape::Polygon` path is generated from object bounds as a four-corner rectangle. | Exact geometry is lost; represent primitive parameters or convert to the true path geometry. |
| Bitmap display size vs source pixel size | App conversion writes pixel dimensions into the core image and does not preserve the distinct display `size`. | Scaled bitmap placement changes after conversion; model both intrinsic pixels and displayed bounds. |
| Layer opacity, blend mode, and parent relationship | Core layer conversion writes basic name/visibility/lock/web metadata; the app-only opacity/blend/parent fields are not assigned. | Neutral layer model needs these semantics or an explicit workspace mapping. |
| Slice target, format, and `WebBehavior` list | The app adapter writes URL/alt and geometric hotspot shape, but initializes behaviors empty and target/format defaults. | Web export behavior and per-slice format configuration can be lost. |
| Text paragraph alignment and underline | The adapter concatenates runs into one string and writes underline/justification as `None`. | Rich text/run formatting must be modeled before migration; string-only fixtures are insufficient. |
| Page transparent-background distinction and app export settings | Export settings are initialized absent; transparency has no explicit app mapping in the shown conversion. | Define canonical persistent settings and preserve alpha/background semantics. |
| Page/state metadata | State names are regenerated (`State 1`, etc.), `current_state`/`current_page` reset to zero on import, and app-visible page background transparency isn't explicitly mapped. | Separate active view selection from saved document state, preserve authored state names, and verify page background semantics. |
| Stable object identity | App objects are nested values without core `ObjectId`s; conversion inserts new registry entries each time. | UI selection, object references, clipboard, edits, and undo need stable identity mapping before live conversion. |

CM-01 must expand and verify this table from every type/field and both
conversion directions. No production ownership switch is allowed based on
this initial list alone.

## Execution sequence and exit criteria

### CM-01 — Build parity matrix and loss report

- Record field/type/operation ownership with source references.
- Exercise both adapter directions for every supported feature family.
- Mark each mapping exact, intentionally view-only, lossless opaque payload,
  explicit unsupported result, or known lossy defect.
- **Exit:** zero undocumented silent drops or default substitutions for
  supported workflows; unresolved cases have scoped task IDs.

### CM-02 — Complete the neutral shared model

- Add only required FireCraft domain values using `color`/`geom` and stable
  IDs; put app-only viewport/session preferences in workspace state.
- Preserve format-specific unknown data and version serialized additions.
- Add validation for hostile or malformed persisted values.
- **Exit:** model has no UI-framework dependency; focused serde and model tests
  pass on native and WASM.

### CM-03 — Make conversion explicit and loss-aware

- Replace infallible/lossy conversion with typed `Result` mappings and
  actionable capability errors where the canonical model cannot represent a
  supported feature yet.
- Preserve stable object/group identity and effect/text/pixel semantics.
- **Exit:** fixture round trips compare semantic document state, not just
  counts or rendering; every unsupported mapping is visible to the user.

### CM-04 — Move format and persistence entry points

- Open each supported format into canonical `doc::Document`.
- Save through `crates/io`/`crates/fwpng` or an explicit versioned standalone
  migration adapter; keep atomic writes, backup, quota handling and recovery.
- **Exit:** exact fixtures reopen without loss; failed/unsupported saves leave
  source bytes and dirty state unchanged.

### CM-05 — Replace app snapshot session

- Make each open tab own `engine::Session` and workspace-only view state.
- Port close/switch/revert/save/autosave/recovery and dirty indicators.
- Remove the test-only conversion bridge after production ownership moves.
- **Exit:** same per-tab undo/redo, transaction, cancel, revision, dirty, and
  recovery invariants pass through the actual GUI session path.

### CM-06 — Unify production command dispatch

- Replace app-local document command catalog with `engine::CommandRegistry`.
- Keep UI-only chrome events outside document history.
- Route menus, shortcuts, tools/gestures, panels, CLI, MCP, and WebOS through
  the same typed operations and errors.
- **Exit:** production call-site audit finds no direct document mutation
  bypass; cross-surface conformance tests pass at an exact SHA.

### CM-07 — Reopen extension SDK work

- Define stable extension operations over the canonical session/registry.
- Add grant checks at every dispatch, revocation/cancel lifecycle, and
  first-party template example.
- **Exit:** denied/revoked operations cannot mutate or read data; undo,
  accessibility, WASM, and offline behavior pass; template uses no private app
  state.

## Stop conditions

Stop a migration slice if it silently drops content, destabilizes IDs, changes
rendering without a reviewed tolerance, bypasses the session, breaks native or
WASM builds, or changes the supported file contract without fixtures and
versioned recovery. Keep the old adapter until the equivalent canonical path
passes the same evidence bar. This plan does not authorize a shell deletion,
format retirement, remote listener, or marketplace download path.
