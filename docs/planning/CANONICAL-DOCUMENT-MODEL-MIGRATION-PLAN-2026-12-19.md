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
| Gradient stop capacity | Conversion clamps app gradient stops to six although `GradientFill` stores up to twelve; reverse conversion also reads at most six. | Preserve all authored stops or explicitly limit supported editing with user-visible loss handling. |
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

## App-model type inventory

The current app model's directly declared fields are enumerated here so the
parity audit can close them one by one. This is an ownership inventory, not a
claim that the shared model already represents the data.

| Type | App fields / variants | Required owner or representation |
|---|---|---|
| `Document` | `name`, `width`, `height`, `dpi`, `pages`, `current_page`, `zoom`, `pan`, `dirty`, `symbols`, `styles`, `optimize`, `urls`, `file_path`, `unknown_fields` | Canvas/page content, symbols, styles, export defaults, URLs, and unknown data need document or persistence representation. File name/path, active page, zoom/pan, dirty/revision belong to session/workspace state, not duplicated document content. |
| `Page` | `name`, `width`, `height`, `bg_color`, `transparent_bg`, `layers`, `states`, `current_state`, `guides_h`, `guides_v` | Page values and authored states/guides are document data; selected page/state is workspace state unless required as file metadata. |
| `Layer` | `name`, `visible`, `locked`, `opacity`, `blend_mode`, `is_web_layer`, `objects`, `parent` | All except nested object values need explicit neutral layer fields; preserve hierarchy and state-specific content. |
| `AnimationState` | `name`, `delay_cs`, `layers` | Preserve names, frame delays, order, and per-frame layer content. |
| `Obj` common fields | `kind`, `fill`, `gradient`, `fill_edge`, `fill_feather`, `fill_texture`, `fill_texture_amount`, `fill_texture_transparent`, `stroke`, `width`, `stroke_position`, `stroke_style`, `stroke_edge`, `style_name`, `opacity`, `blend_mode`, `name`, `visible`, `locked`, `effects`, `smart_shape`, `text_style`, `nine_slice`, `path_holes`, `path_triangulation_cache` | All authored properties except `path_triangulation_cache` must survive; the cache is derived and rebuilt. Replace egui colors/vectors with neutral color/geometry types. |
| `Shape` | `Rect(min,max,corner_radius,filled)`, `Ellipse(center,radius,filled)`, `Line(a,b)`, `Polygon(center,radius,sides,star_inner,angle_rad)`, `Path(points,closed,handles)`, `Text(at,text,size,bold,italic,font_family)`, `Gradient(min,max,from,to,radial)`, `Bitmap(at,pixels,size,pixel_size)`, `Slice(min,max,url,alt,target,format,is_hotspot,hotspot_shape,behaviors)`, `SymbolInstance(symbol_id,at,scale,size)`, `Group(children)` | Preserve each supported semantic shape, not merely its current raster/path approximation. Registry IDs must be stable across edits and group nesting. |
| `LiveEffect` | `DropShadow`, `InnerShadow`, `Glow`, `Bevel`, `GaussianBlur`, `ColorAdjust`, `Levels`, `Curves`, `AddNoise`, `Median`, `Sharpen`, `FindEdges`, `ConvertToAlpha`, `MotionBlur`, `TextOnPath`, `MaskGroup` with their parameters/enabled flags | Typed effect parameters and enabled state must be stored in neutral model objects and retained for all object kinds that support them. |
| `GradientFill` | start/end colors, normalized axis, 14 kinds, up to 12 color stops, up to 8 opacity stops and counts | Preserve kind, axis, independent color/opacity ramps, stop order and counts. |
| `SmartShapeParams` | auto-shape kind, center, half-size, param1, param2 | Preserve parametric source and controls in addition to generated path geometry. |
| `TextStyle` / `TextAlign` | alignment, underline; text shape also has font, size, bold, italic | Preserve paragraph and run-level formatting; avoid flattening multiple runs to one string. |
| `WebBehavior` / `HotspotShape` | behavior event/action/info; rectangle/circle/polygon | Preserve behavior order, payloads, target/format and hotspot geometry. |
| `SymbolDef` | id, name, kind, objects | Preserve stable identity, symbol kind, definitions, animation/down-state properties, and instances. |
| `StylePreset` | name, fill, gradient end, stroke, stroke width, effects | Preserve full style semantics and library membership, not only built-in defaults. |
| `OptimizeSettings` | format, palette, quality, dither, transparency, matte | Persist as document export defaults or an explicitly versioned per-workspace profile; document which is intended. |
| `PathHandles`, gradient stops, opacity stops | relative cubic handles; stop offset/color; stop offset/opacity | Move to neutral geometry/color scalars and preserve exact ordering/values. |
| `Snapshot` | label, page, layers, width, height, optional pages | Transitional app undo record; remove when canonical `engine::Session` owns deltas/history. |
| `CowPixels` | copy-on-write RGBA bytes | Use shared raster tile/pixel representation without changing pixel values, display bounds, or copy-on-write behavior. |

### Core/native data that the reverse adapter also discards

`from_core_document` is likewise a lossy view conversion. The core format model
contains native information the app does not currently model. Unless the app
retains this information as an opaque sidecar, merely opening and saving such
a file can rewrite or omit it.

| Core data | Current app conversion | Required decision |
|---|---|---|
| Document `shared_layers`, `grid`, `guides`, `export`, native metadata | Shared layers are used only when the document has no pages; document grid/export/native scalars are not represented in the app model. | Preserve through canonical ownership or a per-document native sidecar. |
| Page `is_master`, `is_linked`, `page_id`, last export location/name, grid, export options | App `Page` has no corresponding fields; conversion builds pages from name/canvas/guides/cells only. | Add neutral fields or preserve opaquely; do not silently erase native semantics. |
| Page info frame count duplicates, request id, onion-skin values, canvas origin/resolution unit | Only canvas dimensions, rounded DPI, background color, and frame durations are used. | Preserve typed metadata where edited or keep the original native node data. |
| Layer background/special/frame-changing/display/nesting/visibility-per-frame/shared-link flags | Only web-layer, name, and cell visibility/lock are mapped. | Preserve layer behavior and shared-layer references without flattening. |
| Text runs, paragraph layout, vertical/orientation flags, text-on-path and unrecognized text fields | Runs are concatenated; app text stores one font/size/bold/italic style and does not model all core text flags. | Keep richer core text authoritative and present a loss-aware editing projection. |
| Image transform/offset, tile references, object effects and metadata | Pixels are flattened to RGBA; `offset` is ignored; app bitmap has only location/display size/pixels. | Preserve the canonical image payload and transform; avoid a flattening conversion for routine edits. |
| Symbol definitions with multiple frames, animation, down-state/auto-slice settings and custom data | App stores one `kind` string and object list; conversion uses the first cell and creates default native symbol options on write. | Preserve full definitions/opaque properties or disable unsupported edits with explicit status. |
| Object registry IDs and object data not expressible by app `Shape` | App rebuilds nested values and a new registry on each conversion; some native object payloads have no app variant. | Keep IDs and full `ObjectData` in the canonical model; UI should reference IDs and render adapters. |

The app model also contains enums whose exact variants are part of the
compatibility surface: `BlendMode` (30 values), `FillEdge`, `FillTexture`,
`StrokePosition`, `StrokeStyle`, `GradientKind` (14 values), `HotspotShape`,
`AutoShapeKind` (26 values), `EasingKind`, `AnimationLoopMode`, and the style
library catalog. CM-01 must
record the representation and round-trip status for every variant, including
the cases currently collapsed to defaults.

## Execution sequence and exit criteria

### CM-01 — Build parity matrix and loss report

- [x] Enumerate app document/session types, fields, shape/effect variants and
  initial confirmed lossy conversions in this plan.
- [ ] Record field/type/operation ownership for every app and core/native
  field, with source references and an explicit mapping status.
- [ ] Exercise both adapter directions for every supported feature family.
- [ ] Mark each mapping exact, intentionally view-only, lossless opaque payload,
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
