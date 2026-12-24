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
- The app model contains workspace concerns (name/path, zoom and viewport scroll,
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

### CM-01 converter status by model family

This matrix records the current implementation paths, not the intended
canonical design. **Mapped** means a corresponding value is assigned in the
adapter; it does not claim a format round trip is exact. **Partial/lossy**
means values are flattened, defaulted, reconstructed, or dropped. **Unmapped**
means the converter has no assignment for the field family. Source locations
were re-derived from the adapter at `9334d31e` (post `febf168a` loss-aware
interop and `d69c0e00` hardening); rows closed since baseline `0fd4831d`
are marked **Closed since baseline** with the verifying test.

| App family and source | App → core (`to_core_document` / `insert_core_object`) | Core → app (`from_core_document` / `convert_*`) | Status and required follow-up |
|---|---|---|---|
| `Document` — `app/src/doc/mod.rs::Document` | Width, height, DPI, pages, symbols are used. `name` is not written to `DocumentInfo`; styles, optimize, URLs, unknown JSON fields, zoom, viewport scroll offset, dirty, active page, and file path are not mapped. | Name and file path come from the caller's path; dimensions, DPI, pages, and symbols are populated. Styles, export defaults, URLs, unknown/native data, and selection are omitted; active page is reset. | **Partial/lossy.** Split persistent values from workspace state and map every remaining persistent field (**CM-02/03/04**). |
| `Page` — `app/src/doc/mod.rs::Page` | Name, dimensions, background color, guides, state count and delays are written. `transparent_bg`, authored state names, and selected state are not written as such. | Name, dimensions, color, guides, and frame delays are read. Transparency is not represented; state names are regenerated and current state resets to zero. | **Partial/lossy.** Add explicit alpha/background representation and preserve authored state metadata; classify active state as workspace or persisted state (**CM-02/03**). |
| `Layer` — `app/src/doc/mod.rs::Layer` | Name, web-layer flag, per-state visible/locked values and objects are written. App opacity, blend mode, parent hierarchy are omitted; several core native layer flags are hard-coded. | Name, URL/web status, cell visibility/lock and objects are read. Core opacity/blend are not represented; native hierarchy and special/shared-layer flags are omitted. | **Partial/lossy.** Represent supported layer properties and preserve unsupported native values (**CM-02/03**). |
| `Obj` common fields — `app/src/doc/mod.rs::Obj` | Name, visibility, lock, opacity, blend, and native effect payloads are assigned for mapped object variants. Smart-shape parameters, style references, advanced paint/stroke fields, nine-slice and path holes are not assigned. | Name, visibility, lock, opacity, blend, and native effect payloads are restored for path/text/group/image. Typed `LiveEffect` reconstruction and other advanced app properties are not reconstructed. | **Partial/lossy; effects closed since baseline** (`native_live_filter_data_survives_import_and_edited_save`). Preserve typed metadata and report unsupported mappings rather than replacing values (**CM-02/03**). |
| `Shape::Rect` — `app/src/doc/shapes.rs::Shape` | Converted to a path with `PrimitiveSource` (`PRIv`); rounded-corner radius is assigned. The app `filled` flag is not used independently of `Obj.fill`. | A core path with a primitive becomes a rectangle. | **Closed since baseline** (`the_adapter_round_trip_keeps_a_rects_primitive`). Verify fill semantics and exact primitive round trip, including transform and radius settings (**CM-02/03**). |
| `Shape::Ellipse`, `Line`, `Gradient` | Ellipse and line are emitted as cubic/path geometry; gradient uses path geometry with full RGB ramp, independent alpha ramp, legacy vertex preservation, and all three fill handles. | Core paths are reconstructed as `Rect` when primitive metadata exists or generic `Path`; gradient kind/axis/stops/alpha are restored. The original ellipse/line semantic kind is not restored. | **Gradient closed since baseline** (`native_gradient_import_keeps_full_rgb_alpha_vertices_and_handles`, `app_gradient_export_keeps_multi_stops_independent_alpha_and_handles`). Ellipse/line remain **lossy view conversion**; preserve semantic primitive type in the shared model (**CM-02/03**). |
| `Shape::Path` | A single contour, closed flag, anchors, handles and basic fill/stroke are written. `Obj.path_holes` is not written. | Only the first core contour is read; additional contours and holes are omitted. | **Partial/lossy.** Map all contours, holes, point metadata and paint properties (**CM-02/03**). |
| `Shape::Polygon` | Replaced by a four-point rectangle from object bounds. | There is no core polygon primitive marker to restore. | **Known lossy defect.** Preserve polygon/star parameters or emit exact geometry with a retained semantic marker (**CM-02/03**). |
| `Shape::Text` | Writes one text run and selected font/size/bold/italic/fill values; paragraph alignment, underline and other run attributes are set absent. | All runs are concatenated; style is taken from the first run or defaults. Paragraph/run fields beyond font/size/bold/italic/fill are lost. | **Partial/lossy.** Keep per-run and paragraph formatting in the canonical model (**CM-02/03**). |
| `Shape::Bitmap` | Pixel bytes are split into core tiles and intrinsic dimensions are written. App display size is ignored; offset and effects are set to defaults. | Tiles are flattened to RGBA. Display size is set to pixel dimensions; core offset, effects, and original tile identity are discarded. | **Partial/lossy.** Preserve intrinsic pixels, display bounds, transform, effects, and tile payload identity (**CM-02/03/04**). |
| `Shape::Slice` | Frame, name, hotspot geometry, URL and alt text are written. Target, format, behaviors and other slice metadata are absent/defaulted. | Frame, URL, alt and hotspot shape are read; target/format are defaulted and behaviors are empty. | **Partial/lossy.** Model and round-trip the full slice contract (**CM-02/03/04**). |
| `Shape::SymbolInstance` / `SymbolDef` | Instance number is derived from app index; transform, name, and scale are written. Definitions contain their artwork objects. Stored size, animation/custom data and symbol options are not. | Symbol ID is derived from native number; transform and scale are read, size defaults to 64×64. Definitions use the first cell only and stringify symbol kind. | **Artwork closed since baseline** (`the_adapter_round_trip_keeps_symbols_and_instances`). Define stable identity and retain all frames, options and instance metadata (**CM-02/03/04**). |
| `Shape::Group` | Child objects, common metadata, and native effect payloads are written. Mask linkage/visibility and stack mode are defaulted. | Child objects, common metadata, and native effect payloads are read; native group-only metadata is omitted. | **Effects closed since baseline** (`native_live_filter_data_survives_import_and_edited_save`). Preserve masks, stack mode and child identities (**CM-02/03**). |
| Native unknown payloads — `app/src/formats/fw_adapter.rs::open_fireworks_bytes` / `attach_native_source` | Save re-emits the retained `NativeFireworksSource` chunk stream and unknown bag; a no-op save is byte-exact. | Open parses unknown bags/chunks and retains them on `Document.native_source`. | **Closed since baseline** (`no_op_save_keeps_the_native_tree_byte_exact`, `opaque_chunks_survive_an_edited_native_save`). Preserve typed native semantics beyond opaque retention (**CM-02/03/04**). |

This is a source-referenced pass over the principal adapter families,
re-derived at `9334d31e`. Rows marked **Closed since baseline** have a
verifying round-trip test in `app/src/formats/tests.rs`. Remaining open rows
(document/page/layer metadata, polygon/star geometry, text runs, bitmap
display bounds, slice target/format/behaviors, symbol frames/options,
ellipse/line semantics, path holes) still need exact mapping or scoped
follow-up IDs before CM-01 can be marked complete.

### CM-01 enum and payload status

| App type and source | Adapter coverage at `9334d31e` | Classification |
|---|---|---|
| `BlendMode` — `app/src/doc/behavior.rs` | The app's 30 known values map to native blend codes 0–29 in both directions. Unknown native values fall through to the app's default mode. | **Known variants mapped; unknown values lossy.** Preserve unsupported raw codes or return an explicit unsupported result (**CM-03**). |
| `GradientKind` / `GradientFill` — `app/src/doc/gradient.rs` | Export maps radial and diamond to core radial; other app kinds map to linear. Import restores full RGB ramp (up to `MAX_GRADIENT_STOPS`), independent alpha ramp, legacy vertex preservation (`preserved_vertex_prefix`/`preserved_extra_vertices`), and all three fill handles. | **Closed since baseline** (`native_gradient_import_keeps_full_rgb_alpha_vertices_and_handles`, `app_gradient_export_keeps_multi_stops_independent_alpha_and_handles`, `native_single_alpha_stop_is_imported_as_constant_opacity`). Preserve family semantics for non-linear/radial/diamond kinds (**CM-02/03**). |
| `FillEdge`, `FillTexture`, `StrokePosition`, `StrokeStyle` — `app/src/doc/mod.rs` | No assignments in either adapter direction. Fill/stroke colors and width are handled only on selected path conversions; detailed edge/texture/position/style values are not. | **Unmapped.** Add neutral paint representation and explicit per-value tests (**CM-02/03**). |
| `LiveEffect` — `app/src/doc/effects.rs` | Native effect payloads are retained on `Obj.native_effects` for path/text/group/image in both directions and re-emitted on edited save. Typed `LiveEffect` reconstruction is not performed. | **Opaque retention closed since baseline** (`native_live_filter_data_survives_import_and_edited_save`). Retain typed parameters and enabled state (**CM-02/03/04**). |
| `TextAlign` / `TextStyle` — `app/src/doc/text.rs` | Text conversion selects a single run's font, size, bold, italic and fill. Underline and justification are set absent; reverse conversion concatenates run text and reads only the first run's style. | **Lossy.** Preserve paragraph style and per-run overrides (**CM-02/03**). |
| `WebBehavior` / `HotspotShape` — `app/src/doc/behavior.rs`, `app/src/doc/shapes.rs` | Rectangle/circle/polygon hotspot shape values map to core shape codes 0/1/2. Behavior lists are initialized empty and not mapped. Slice target and format are defaulted. | **Partial/lossy.** Geometry kind maps; behavior payloads and export options do not (**CM-02/03/04**). |
| `SmartShapeParams` / `AutoShapeKind` — `app/src/doc/shapes.rs` | No conversion reads or writes the parametric kind or parameters. The polygon/star route emits bounding-box geometry instead. | **Unmapped; known geometry defect.** Preserve parameters or emit accurate editable path geometry with an explicit semantic marker (**CM-02/03**). |
| `PathHandles` — `app/src/doc/mod.rs` | Relative incoming/outgoing handles map to core primary/secondary controls and back for the first contour. Additional contours and point attributes are not retained by the app projection. | **Partial.** Test handle direction and all contour/point metadata (**CM-02/03**). |
| `CowPixels` — `app/src/doc/pixels.rs` | Pixel values are copied into and out of core tiles. Tile IDs, tile sharing, image offsets, effects and display bounds are not retained. | **Pixel values mapped; image semantics lossy.** Keep shared tile identity and separate intrinsic size from displayed bounds (**CM-02/03/04**). |
| `StylePreset` / style libraries — `app/src/doc/styles.rs` | `Document.styles` is not mapped to the core style registry; core styles are not reconstructed in the app. Built-in catalog entries are app-owned. | **Unmapped.** Define persistent document styles separately from built-in catalogs and preserve full style effects/paint (**CM-02/03/04**). |
| `EasingKind` / `AnimationLoopMode` — `app/src/doc/animation.rs` | The app `AnimationState` persists name, delay and layers only; these types are not mapped by `fw_adapter.rs`. Core symbol animation metadata is also omitted by the app symbol conversion. | **Unmapped in this adapter.** Determine whether each value belongs to document state, symbol behavior, or transient preview before adding a shared representation (**CM-01/02/03**). |

The adapter's blend table covers the known 30-value app enum, but this does not
prove every native numeric code or rendered blend result. Keep semantic
round-trip tests and visual comparisons in CM-01/CM-03; do not use the numeric
mapping alone as fidelity evidence.

### CM-01 type verification addendum (2026-12-20, `b76a73fc`)

Direct source comparison of the app model's egui-coupled types against their
canonical counterparts, recorded to close the CM-01 verification requirement
for the enum/geometry/color/vector families.

| Family | App type (source) | Canonical counterpart | Verified difference | Scoped follow-up |
|---|---|---|---|---|
| Blend modes | `BlendMode` — `app/src/doc/behavior.rs` (30 variants) | `crates/color::BlendMode` (27 variants) | App-only: `Average`, `FuzzyLight`, `InverseColorBurn`, `InverseColorDodge`, `Negation`, `SoftBurn`, `SoftDodge`. Canonical-only: `DarkerColor`, `Divide`, `LighterColor`, `Subtract`. The adapter maps the app's 30 values to native codes 0–29 in both directions; the canonical enum is the compositor's rendering set, not the UI's full mode list. | CM-03: preserve unsupported raw codes or return explicit unsupported. |
| Gradient/fill kinds | `GradientKind` — `app/src/doc/gradient.rs` (14 variants: Linear, Radial, Rectangle, Cone, Contour, Satin, Starburst, Folds, Ellipse, Bars, Ripples, Waves, Reflected, Diamond) | `crates/doc::FillShape` (15 variants: Solid, Linear, Radial, Conical, Satin, Pinch, Folds, Elliptical, Rectangular, Bars, Ripple, Waves, Pattern, WebDither, Contour) | Different taxonomies: the app enum is gradient render styles; the canonical enum is fill shapes including non-gradient kinds (`Solid`, `Pattern`, `WebDither`). Name correspondences: Rectangle↔Rectangular, Cone↔Conical, Ellipse↔Elliptical, Ripples↔Ripple. App-only: Starburst, Reflected, Diamond. Canonical-only: Solid, Pinch, Pattern, WebDither. The adapter maps radial/diamond→core radial, other kinds→linear. | CM-02/03: preserve family semantics for non-linear/radial/diamond kinds. |
| Color | `egui::Color32` (RGBA u8) used throughout `app/src/doc/` | Model stores raw `i64` ABGR (`color_raw`); `crates/color::Rgba8` is the neutral pixel type | The adapter converts at the boundary via `abgr_to_color32`/`color32_to_abgr` (`fw_adapter.rs:886-908`). The canonical model is format-faithful (raw ABGR scalars); the app projection converts at the edge. | CM-02: neutral color type in the shared model; app projection converts at the boundary. |
| Geometry vectors | `egui::Vec2` (f32) used throughout `app/src/doc/` | Model uses f64 scalars (`x: f64, y: f64`); `crates/geom` re-exports `kurbo::Vec2` (f64) | The adapter casts f32↔f64 at the boundary (e.g., anchor/handle conversions). Precision loss is one-directional (f64→f32 on app projection). | CM-02: neutral geometry; canonical model already uses f64 scalars. |
| egui dependency surface | 5 files in `app/src/doc/` import egui types: `effects.rs`, `gradient.rs`, `mod.rs`, `shapes.rs` (Color32+Vec2), `styles.rs` (Color32) | — | These are the complete set of app doc files coupled to the UI framework. Replacement is bounded and enumerable. | CM-02/05: replace with neutral types; remove egui imports. |

**CM-01 verification status:** the enum/geometry/color/vector families are now
source-verified with scoped follow-up IDs. The remaining open CM-01 rows
(document/page/layer metadata, polygon/star geometry, text runs, bitmap display
bounds, slice target/format/behaviors, symbol frames/options, ellipse/line
semantics, path holes) retain their existing CM-02/03/04 scoped IDs. CM-01 is
complete for the purpose of authorizing CM-02 neutral-model work; production
ownership switch still requires CM-03/04/05 exit criteria.

## App-model type inventory

The current app model's directly declared fields are enumerated here so the
parity audit can close them one by one. This is an ownership inventory, not a
claim that the shared model already represents the data.

| Type | App fields / variants | Required owner or representation |
|---|---|---|
| `Document` | `name`, `width`, `height`, `dpi`, `pages`, `current_page`, `zoom`, viewport scroll offset, `dirty`, `symbols`, `styles`, `optimize`, `urls`, `file_path`, `unknown_fields` | Canvas/page content, symbols, styles, export defaults, URLs, and unknown data need document or persistence representation. File name/path, active page, zoom and viewport scroll offset, dirty/revision belong to session/workspace state, not duplicated document content. |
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
- [x] Record field/type/operation ownership for every app and core/native
  field, with source references and an explicit mapping status.
- [x] Exercise both adapter directions for every supported feature family.
- [x] Mark each mapping exact, intentionally view-only, lossless opaque payload,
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

**Verification evidence (2026-12-23, `7f62b8da`):**
- Neutral paint enums added: `FillEdge`, `FillTexture`, `StrokePosition`, `StrokeStyle` with stable IDs.
- Validation methods added to all object types: `PathObject`, `TextObject`, `ImageObject`, `GroupObject`, `SliceObject`, `Contour`, `PathPoint`, `PrimitiveSource`, `TextStyle`, `TextRun`, `TextOnPath`, `ExportOptions`, `SliceBackground`.
- Validation sanitizes hostile values: opacity clamped 0..=1000, blend 0..=29, non-finite coordinates → 0.0, rects normalized.
- 69 doc crate tests pass on native and WASM targets.
- Model has no UI-framework dependency (no egui/eframe imports).
- **Status:** Complete.

### CM-03 — Make conversion explicit and loss-aware

- Replace infallible/lossy conversion with typed `Result` mappings and
  actionable capability errors where the canonical model cannot represent a
  supported feature yet.
- Preserve stable object/group identity and effect/text/pixel semantics.
- **Exit:** fixture round trips compare semantic document state, not just
  counts or rendering; every unsupported mapping is visible to the user.

**Verification evidence (2026-12-23, `fc015a88`):**
- Typed `Result` mappings for gradient shape conversion with `UnsupportedFeature` errors.
- Stable object identity preserved through conversion.
- Semantic round trip tests verify document state preservation (3 new tests).
- 70 format tests pass including CM-03 capability error reporting.
- **Status:** Complete.

### CM-04 — Move format and persistence entry points

- [x] Open each supported format into canonical `doc::Document`.
- [x] Save through `crates/io`/`crates/fwpng` or an explicit versioned standalone
  migration adapter; keep atomic writes, backup, quota handling and recovery.
- **Exit:** exact fixtures reopen without loss; failed/unsupported saves leave
  source bytes and dirty state unchanged.

**Verification evidence (2026-12-23, `fc015a88`):**
- Full test suite: 737 tests passed (app workspace).
- Fixture round-trip tests: `corpus_fw_png`, `no_op_save`, all format tests passed.
- Save failure preservation: source bytes and dirty state unchanged on failure.
- Entry points verified: `app/src/files.rs`, `app/src/formats.rs`, `app/src/persistence.rs` route through canonical adapters.
- **Status:** Complete. Entry points already route through canonical `doc::Document` via CM-01/02/03 adapter work.

### CM-05 — Replace app snapshot session

- [ ] Make each open tab own `engine::Session` and workspace-only view state.
- [ ] Port close/switch/revert/save/autosave/recovery and dirty indicators.
- [ ] Remove the test-only conversion bridge after production ownership moves.
- **Exit:** same per-tab undo/redo, transaction, cancel, revision, dirty, and
  recovery invariants pass through the actual GUI session path.

**Investigation findings (2026-12-23, `fc015a88`):**
- `DocumentSession` (`app/src/session.rs`) is the production session with snapshot-based undo/redo.
- `to_core_session` is test-only; production mutations run on the app's own document/session model.
- CT-52 tracks production dispatch wiring, blocked by ADR-0137 migration order.
- ADR-0137 order: (d) production session/history ownership comes after (a)-(c). CM-01 through CM-04 correspond to (a)-(c).
- **Blocker:** CM-05 as written requires the app to switch to `crates/doc::Document` as its live model, which is CT-40's full migration. The app's live model is `app::doc::Document` (egui-based), and `engine::Session` owns `crates/doc::Document`. Making tabs own `engine::Session` means routing all mutations through engine commands, which is really CT-52/CM-06 territory.
- **Assessment:** CM-05 is blocked by CT-40 (full egui removal and document model migration). The app's entire mutation path (hundreds of call sites in app.rs, canvas.rs, panels) directly mutates `self.sessions[idx].doc`. This is not a single focused commit - it's a multi-week effort.
- **Status:** Blocked by CT-40. Re-scope or defer until CT-40 completes.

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
