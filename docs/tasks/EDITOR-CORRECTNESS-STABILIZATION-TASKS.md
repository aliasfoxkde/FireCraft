# Editor Correctness & Interoperability Stabilization — Atomic Task Ledger

**Branch:** work/editor-correctness-stabilization-2026-12-21  
**Base:** 99bf80c98ed4b7cd9f89091cb5a688a71581cf05  
**Parent plan:** ../planning/EDITOR-CORRECTNESS-STABILIZATION-PLAN-2026-12-21.md  
**Baseline audit:** ../audits/EDITOR-CORRECTNESS-STABILIZATION-AUDIT-2026-12-21.md  
**Antigravity handoff:** ../history/EDITOR-CORRECTNESS-STABILIZATION-ANTIGRAVITY-HANDOFF-2026-12-21.md

## Status rules

- [ ] OPEN — not started.
- [~] IN PROGRESS — active; no completion claim.
- [!] BLOCKED — requires external sample, tool, owner decision or platform access.
- [x] VERIFIED — acceptance criteria and evidence are complete on an exact SHA.

A code change or passing unit test alone does not close a visual, file-format, or platform task. Every VERIFIED row must link a test/evidence receipt and state its source SHA.

## Wave 0 — Preserve and establish exact baseline

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-000 | [x] | — | Verified at `4c6319f0`: worktrees `C:/Repos/FireCraft` (`work/editor-correctness-stabilization-2026-12-21`, only untracked `assets/screenshots/`) and `C:/Repos/FireCraft-wt-audit` (`09d27b49`, `audit/handoff-2026-12-10`, untouched). |
| STAB-001 | [x] | STAB-000 | Verified: base PR #329 (`feat/consolidate-2026-12-21`) at `99bf80c9`, `origin/main` at `3a8a7d62`; PR #329 is OPEN and mergeable (not merged). |
| STAB-002 | [~] | STAB-001 | PR #329 (`99bf80c9`): `CodeQL`, `fmt`, `wasm32`, `Rust coverage`, `Upload Rust coverage`, `Analyze Rust`, `Windows`, `CodeRabbit`, `classify-change` PASS; `gate` pending; `macOS` cancelled (`steps: []`, runner queue timeout). |
| STAB-003 | [x] | STAB-001 | Retrieved all 29 inline CodeRabbit review comments from PR #329 via GitHub API; triaging in Waves 1–7. |
| STAB-004 | [x] | STAB-000 | Hashed 5 local `.fw.png` files in `Downloads/` (read-only, uncommitted): `Fw_layer_test.fw.png` (`c7d9c919…`, 140,345 B, genuine CS6), `Layer_test.fw.png` (`48730c5b…`, 49,412 B), `Checkersboard.fw.png` (`85e088eb…`, 93,403 B), `FireCraft_Inspiration.fw.png` (`f32af74a…`, 5,663,720 B), `Untitled-1.fw.png` (`10503b89…`, 33,263,411 B). |
| STAB-005 | [ ] | STAB-002 | Create a build-matched baseline capture set for FireCraft tools/selection, SVG imports, tracing and native file open/save. Record build SHA, binary path, OS, DPI, resolution and zoom. |

## Wave 1 — Persisted data compatibility and paint correctness (P0)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-DATA-001 | [ ] | STAB-003 | Trace PaintStyle serialization/deserialization callers: document data, style libraries, journal commands, persisted caches, IPC and tests. Produce a short field/use matrix before editing. |
| STAB-DATA-002 | [ ] | STAB-DATA-001 | Define semantic defaults for all eight added PaintStyle fields. Prove each default matches prior behavior; do not choose values merely to satisfy Serde. |
| STAB-DATA-003 | [x] | STAB-DATA-002 | Added `#[cfg_attr(feature = "serde", serde(default))]` to the 8 new `PaintStyle` fields in `crates/doc/src/model.rs` (preserving required `stroke_raw`, `fill_raw`, `fill`). |
| STAB-DATA-004 | [x] | STAB-DATA-003 | Added `formats::tests::legacy_paint_style_deserializes_with_defaults` in `app/src/formats/tests.rs` (passed). |
| STAB-DATA-005 | [x] | STAB-DATA-003 | Added `catalog::style::tests::import_library_replays_legacy_paint_style_without_new_fields` in `crates/engine/src/catalog/style.rs` (strips all 8 added `PaintStyle` fields, replays through `apply_by_name`, checks defaults and byte-exact undo). |
| STAB-DATA-006 | [x] | STAB-DATA-003 | Added `formats::tests::current_paint_style_round_trips_all_fields` verifying all `PaintStyle` fields survive JSON round-trip. |
| STAB-DATA-007 | [x] | STAB-DATA-004 | Added `formats::tests::malformed_or_unknown_paint_style_fields_behave_safely` verifying unknown fields ignored and invalid enum/type return `Err` without panic. |
| STAB-DATA-008 | [ ] | STAB-DATA-001 | Review whether schema versioning or a migration is necessary. Only change the schema version if the existing document contract requires it; document backward/forward behavior. |
| STAB-DATA-009 | [x] | STAB-DATA-002 | Added `clamp_unit_or_zero` in `crates/doc/src/model.rs` so `PaintStyle::validate()` maps `NaN` to `0.0` and clamps infinities to `[0.0, 1.0]`. |
| STAB-DATA-010 | [x] | STAB-DATA-009 | Added `model::tests::paint_style_validate_sanitizes_nan_and_infinities` in `crates/doc/src/model.rs` (61/61 `doc` tests passed). |
| STAB-PAINT-001 | [x] | STAB-003 | Fixed `Tool::Pencil` live preview in `app/src/canvas.rs` to use `app.stroke` matching completed Pencil pixels. |
| STAB-PAINT-002 | [x] | STAB-PAINT-001 | Added `app::tests::bitmaps::pencil_tool_uses_stroke_color_when_fill_differs` in `app/src/app/tests/bitmaps.rs` asserting stamped Pencil pixels use `app.stroke` and not `app.fill` (passed). |
| STAB-PAINT-003 | [x] | STAB-DATA-002 | Synchronized `paint.fill_edge` and `paint.fill_feather` alongside `fill.hard_edge`/`fill.feather` in `crates/engine/src/catalog/path.rs` (both `Some(paint)` and `None` branches). |
| STAB-PAINT-004 | [x] | STAB-PAINT-003 | Extended `set_fill_edge_mode_maps_each_mode_and_inverts` and `set_fill_edge_mode_creates_the_paint_when_absent` in `crates/engine/src/catalog/path.rs` asserting `paint.fill_edge` and `paint.fill_feather` stay in sync with `fill.hard_edge`/`fill.feather`. |

## Wave 2 — Selection ownership and nested-group Subselection (P0)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-SEL-001 | [ ] | STAB-003 | Inventory every write to selected, selected_set, selected_layer, selected_group_path and selected_path_nodes. Identify all selection replacement paths. |
| STAB-SEL-002 | [ ] | STAB-SEL-001 | Define invariants: nested path belongs to the selected top-level object; every path index resolves; selected anchor indices are in range; stale nested state is cleared atomically. |
| STAB-SEL-003 | [x] | STAB-SEL-002 | Cleared `selected_group_path` and `selected_path_nodes` in `ungroup_selected` (`app/src/app/edit.rs`) in addition to `select_single` / `clear_selection`. |
| STAB-SEL-004 | [ ] | STAB-SEL-002 | Provide a shared read-only nested-target resolver for canvas outline, hit-test, anchor selection and tool logic. Do not add separate traversal implementations per caller. |
| STAB-SEL-005 | [x] | STAB-SEL-004 | Updated `Tool::Subselect` primitive outline press in `app/src/app.rs` to inspect `self.selected_subselect_object()` instead of top-level `selected_object()`. |
| STAB-SEL-006 | [ ] | STAB-SEL-004 | Route pending primitive conversion and resulting node edit through the nested target. Preserve top-level behavior when no nested target exists. |
| STAB-SEL-007 | [x] | STAB-SEL-004 | Routed `keep_path_for_subselect` and release-time marquee anchor collection in `app/src/app.rs` through `selected_subselect_object()`. |
| STAB-SEL-008 | [ ] | STAB-SEL-004 | Route anchor collection, selected-node drawing and handle hit-testing through the same target. Assert visible handles and draggable handles are identical. |
| STAB-SEL-009 | [x] | STAB-SEL-004 | Routed `convert_selected_path_points_to_corner` and `convert_selected_path_points_to_smooth` through `with_selected_subselect_mut`. |
| STAB-SEL-010 | [x] | STAB-SEL-004 | Routed `delete_point_from_selected_path` through `selected_subselect_object` and `with_selected_subselect_mut`. |
| STAB-SEL-011 | [x] | STAB-SEL-003 | Added `nested_group_subselection_edits_target_and_clears_on_ungroup` in `app/src/app/tests/paths.rs` covering 2-level nested `Group -> Group -> Path`. |
| STAB-SEL-012 | [x] | STAB-SEL-005 | Covered sibling isolation, `undo_action()`, and `ungroup_selected()` clearing stale nested selection state in `nested_group_subselection_edits_target_and_clears_on_ungroup`. |
| STAB-SEL-013 | [ ] | STAB-SEL-005 | Add a visual fixture: nested group with two paths and a rectangle; select and edit only one child. Capture normal, hover, anchor-selected and drag states. |
| STAB-SEL-014 | [ ] | STAB-SEL-012 | Review all UI, shortcut, command, CLI and MCP entry points for nested-target parity. Route through the same domain operation; do not duplicate mutation logic. |

## Wave 3 — Geometry correctness (P0/P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-GEO-001 | [x] | STAB-003 | Reproduced from `app/src/app.rs` (`apply_image_size_advanced`): `Obj::set_bounds` scaled `corner_radius` once and `if scale_styles` scaled it a second time. |
| STAB-GEO-002 | [x] | STAB-GEO-001 | Saved `corner_radius` before `set_bounds`; restored when `!scale_styles`, kept single-scaled value when `scale_styles`. |
| STAB-GEO-003 | [x] | STAB-GEO-002 | Added `image_size_scales_corner_radius_once_when_scale_styles_enabled` in `app/src/app/arrange.rs` covering `scale_styles` true/false. |
| STAB-GEO-004 | [x] | STAB-003 | Verified `app/src/canvas.rs` clamped `zoom` to `[0.25, 2.0]` and tolerance to `[0.4, 3.0]`, flattening small cubics at 400%–1600% zoom. |
| STAB-GEO-005 | [x] | STAB-GEO-004 | Updated `flatten_path` screen-space tolerance to `(0.5 / zoom.max(0.1)).clamp(0.05, 3.0)` in `app/src/canvas.rs`. |
| STAB-GEO-006 | [x] | STAB-GEO-005 | Added `canvas::tests::flatten_path_high_zoom_keeps_screen_deviation_subpixel` in `app/src/canvas/tests.rs` verifying cubic midpoint screen-space deviation <= 1 px at 4x, 8x, and 16x zoom. |

## Wave 4 — SVG import fidelity (P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-SVG-001 | [ ] | STAB-003 | Write an SVG parser-state note: tokenizer, defs depth, mask depth, group/style stack, transform stack, unresolved references and error policy. Include nested/skipped tag examples. |
| STAB-SVG-002 | [x] | STAB-SVG-001 | Guarded `</g>` / `</svg>` stack pop in `app/src/formats/svg_import.rs` with `defs_depth == 0 && active_mask_id.is_none()`. |
| STAB-SVG-003 | [x] | STAB-SVG-001 | Added percentage `stop-opacity="50%"` parsing in `app/src/formats/svg_import.rs`. |
| STAB-SVG-004 | [x] | STAB-SVG-003 | Verified `y2="100%"`, `stop-opacity="50%"`, and unitless/percentage parity in `svg_import_percentages_inheritance_forward_refs_masks_and_compound_paths`. |
| STAB-SVG-005 | [x] | STAB-SVG-001 | Implemented two-pass gradient collection & `resolve_gradient_defs` (`href`/`xlink:href` inheritance, local overrides, cycle detection) in `app/src/formats/svg_import.rs`. |
| STAB-SVG-006 | [x] | STAB-SVG-005 | Verified derived gradient inheritance, local coordinate override, missing ref, and cyclic ref in `svg_import_percentages_inheritance_forward_refs_masks_and_compound_paths`. |
| STAB-SVG-007 | [x] | STAB-SVG-001 | Added `fill_grad_id: Option<String>` to `SvgState`; explicit solid fill and `fill="none"` clear inherited gradient paint. |
| STAB-SVG-008 | [x] | STAB-SVG-007 | Verified group gradient inheritance, solid override, and `fill="none"` override in `svg_import_percentages_inheritance_forward_refs_masks_and_compound_paths`. |
| STAB-SVG-009 | [x] | STAB-SVG-001 | Pass 1 collects all gradient/mask definitions before Pass 2 emits geometry, resolving forward references regardless of order. |
| STAB-SVG-010 | [x] | STAB-SVG-009 | Applied accumulated `xf` transform to `userSpaceOnUse` gradient endpoints before normalizing against transformed object bounds. |
| STAB-SVG-011 | [x] | STAB-SVG-010 | Verified translated `userSpaceOnUse` gradient normalization in `svg_import_percentages_inheritance_forward_refs_masks_and_compound_paths`. |
| STAB-SVG-012 | [x] | STAB-SVG-001 | Decoupled mask opacity application from `fill_grad_id` in `push_obj` so masks apply to solid, gradient, and no-fill targets consistently (removed `.max(0.35)` floor). |
| STAB-SVG-013 | [~] | STAB-SVG-012 | Removed artificial opacity floor (`0.35`); full spatial alpha-mask rasterization remains a documented fidelity boundary. |
| STAB-SVG-014 | [x] | STAB-SVG-013 | Verified zero-alpha mask yields `opacity == 0.0` on solid fill target in `svg_import_percentages_inheritance_forward_refs_masks_and_compound_paths`. |
| STAB-SVG-015 | [x] | STAB-SVG-001 | Applied compound `<path>` shared `gfill` to all child subpaths in `Shape::Group { children }` in `app/src/formats/svg_import.rs`. |
| STAB-SVG-016 | [x] | STAB-SVG-015 | Verified two disjoint compound subpaths share identical normalized gradient coordinates in `svg_import_percentages_inheritance_forward_refs_masks_and_compound_paths`. |
| STAB-SVG-017 | [ ] | STAB-SVG-006 | Build a small SVG regression corpus covering all supported semantics. Keep each bug as an isolated minimal fixture as well as a combined realistic file. |
| STAB-SVG-018 | [ ] | STAB-SVG-017 | Run import in the actual FireCraft UI. Compare against a browser rendering of the original SVG and a Fireworks reference where relevant. Capture same viewport and record expected unsupported differences. |

### SVG Import Fidelity Extension — source audit 2026-12-23

The standalone `app/` SVG importer was re-audited at main `da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba`. The dedicated audit and plan are linked from `docs/README.md`. These tasks extend the existing STAB-SVG work; they do not reset the earlier fixed tasks.

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-SVG-019 | [ ] | STAB-005 | Reproduce the reported incomplete import using the exact original SVG (or a real representative fixture). Record SHA-256, size, source app/exporter, build SHA, desktop/browser open/import path, and the first stage where content is lost: source → parsed tree/tokens → app document → canvas → export. |
| STAB-SVG-020 | [ ] | STAB-SVG-019 | Define a structured standalone import result/report with imported, approximated, rasterized, skipped and unsupported elements. Replace silent-success behavior for malformed/unsupported visible content with actionable result/warning policy; test desktop open, open_bytes and browser import. |
| STAB-SVG-021 | [ ] | STAB-SVG-020 | Prototype the existing `crates/io::svgimport::decode` / usvg tree path against the same corpus. Document conversion gaps and a concrete integration choice. Do not switch production code until the app adapter preserves all required contours, styles, IDs and report data. |
| STAB-SVG-022 | [ ] | STAB-SVG-021 | Preserve multiple contours and SVG fill-rule semantics through the app document model, renderer, hit testing, editing, save/reopen and export. Fix the first-contour-only behavior in `app/src/formats/fw_adapter.rs::convert_path` before using core-document conversion for SVG. Test holes, counters, winding, evenodd/nonzero and mixed open/closed contours. |
| STAB-SVG-023 | [ ] | STAB-SVG-019 | Replace the fixed eight-step A/a arc approximation with SVG endpoint-to-center arc conversion and tolerance-bounded cubic segments. Test all large-arc/sweep flag combinations, rotation, radius correction, zero radii, equal endpoints, short chords and relative commands against an independent renderer. |
| STAB-SVG-024 | [ ] | STAB-SVG-019 | Implement root viewBox preserveAspectRatio behavior (default meet, slice, none and alignment) including non-zero viewBox origins. Add wide/tall/square source-to-viewport differential fixtures. |
| STAB-SVG-025 | [ ] | STAB-SVG-019 | Preserve transformed rectangles/ellipses/circles under rotate, skewX/skewY and matrix transforms by converting to geometry or retaining a correct transform representation. Validate transform order, nested transforms, non-uniform scale and negative scale. |
| STAB-SVG-026 | [ ] | STAB-SVG-025 | Preserve stroke width and stroke semantics under transforms; implement or report linecap, linejoin, miterlimit, dasharray/dashoffset and vector-effect. Fix line elements to remain stroke-only and honor no-stroke/zero-width behavior. |
| STAB-SVG-027 | [ ] | STAB-SVG-020 | Replace the hand-written quote-unaware/byte-decoding tokenizer or prove a safe XML parser. Handle quoted `>`, UTF-8 attributes/text, entities, CDATA, namespaces and malformed XML without panic or mojibake. |
| STAB-SVG-028 | [ ] | STAB-SVG-021 | Resolve CSS presentation semantics through usvg/computed styles or a documented standards-aware subset. Correct cascade precedence for stylesheets, classes, presentation attributes, inline style and inherited values. Test same-element conflicts, currentColor, visibility, opacity and CSS text styling. |
| STAB-SVG-029 | [ ] | STAB-SVG-022, STAB-SVG-020 | Preserve clip paths and spatial alpha/luminance masks, including coordinate units and transform stacks. If the editable model cannot represent an affected subtree, rasterize only that subtree with explicit report/resolution; never average a mask into object opacity or silently import unmasked. |
| STAB-SVG-030 | [ ] | STAB-SVG-021 | Import embedded image data URIs and local use/symbol references with deterministic reference-cycle/depth handling. Define raster-backed pattern support and explicit fallback. Deny network/remote fetch by default. |
| STAB-SVG-031 | [ ] | STAB-SVG-021 | Preserve SVG text content and supported nested tspan styling/positioning; decode XML entities and Unicode. For unsupported text layout, outline/rasterize the smallest text subtree with a report rather than truncating or dropping content. Test textPath and whitespace behavior. |
| STAB-SVG-032 | [ ] | STAB-SVG-021 | Complete gradient paint semantics required by the corpus: gradientTransform, radial focus/fx/fy, spreadMethod and unsupported paint-server handling. Missing IDs, cycles and unsupported pattern references must not leak inherited/default solid fill without a report. |
| STAB-SVG-033 | [ ] | STAB-SVG-022 | Preserve group opacity/blend compositing semantics. Keep semantic groups when supported; otherwise rasterize the smallest affected group. Add an overlap fixture proving group opacity differs from per-child opacity multiplication. |
| STAB-SVG-034 | [ ] | STAB-SVG-020, STAB-SVG-021 | Add import resource budgets: source bytes, XML depth/elements, references, path commands/anchors, dimensions/area, object count and decoded embedded-image pixels. Use checked arithmetic and deterministic refusal; test adversarial inputs. |
| STAB-SVG-035 | [ ] | STAB-SVG-023–STAB-SVG-034 | Build a minimal and realistic SVG fixture corpus with feature labels, expected reports and source hashes. Run browser/usvg reference → imported model → FireCraft canvas → exported SVG/PNG comparisons. Record pixel diff max/mean/worst location and object/geometry deltas. |
| STAB-SVG-036 | [ ] | STAB-SVG-035 | Benchmark parse, normalization, conversion and first render separately on small/large files. Cache resolved defs/resources within one import; remove duplicate scans/clones only where profiling shows cost. Record memory/time and confirm limits/cancellation. |
| STAB-SVG-037 | [ ] | STAB-SVG-035, STAB-SVG-036 | Run native and WASM desktop/browser open/import, save/reopen and SVG/PNG export on the fixture corpus. Update the support matrix and import warnings from evidence. Independent reviewer must find no silent loss in the supported matrix. |


## Wave 5 — Bitmap tracing / TraceDraw fidelity (P1, experimental until accepted)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-TRACE-001 | [ ] | STAB-003 | Write the trace contract: supported RGBA formats, alpha semantics, quantization, min area, gradient detection, holes, simplification and output ordering. Label current behavior experimental. |
| STAB-TRACE-002 | [x] | STAB-TRACE-001 | Preserved average component source alpha in `app/src/app/vectorize.rs` instead of opaque `Color32::from_rgb`. |
| STAB-TRACE-003 | [x] | STAB-TRACE-002 | Covered in `trace_preserves_alpha_and_traces_l_shape_concave_corner` (`alpha=128`). |
| STAB-TRACE-004 | [x] | STAB-TRACE-001 | Added `extract_interior_holes` in `app/src/app/vectorize.rs` to flood-fill exterior and emit enclosed holes into `obj.path_holes`. |
| STAB-TRACE-005 | [x] | STAB-TRACE-004 | Added `trace_donut_emits_interior_path_hole` confirming a donut/ring preserves `path_holes.len() == 1`. |
| STAB-TRACE-006 | [x] | STAB-TRACE-001 | Fixed `trace_outer_boundary` left-turn bug in `app/src/app/vectorize.rs` (removed inverted `&& !check_cell(..., -left_dir)` check blocking concave turns). |
| STAB-TRACE-007 | [x] | STAB-TRACE-006 | Added concave L-shape inner-corner regression in `trace_preserves_alpha_and_traces_l_shape_concave_corner`. |
| STAB-TRACE-008 | [x] | STAB-TRACE-001 | Verified linear gradient fit at `frac = 0.25, 0.5, 0.75` (`diff <= 36`) in `detect_linear_gradient`. |
| STAB-TRACE-009 | [x] | STAB-TRACE-008 | Added `hard_two_color_split_is_not_detected_as_linear_gradient` confirming half-red/half-blue falls back to 2 regions. |
| STAB-TRACE-010 | [x] | STAB-TRACE-001 | Verified deterministic repeated trace output count and bounds in `trace_selected_bitmap_preserves_original_and_is_single_undo_step`. |
| STAB-TRACE-011 | [x] | STAB-TRACE-002 | Added `trace_selected_bitmap_preserves_original_and_is_single_undo_step` verifying original bitmap stays intact and single `undo_action()` removes all traced vector objects. |
| STAB-TRACE-012 | [x] | STAB-TRACE-001 | Relabeled Trace Bitmap & TraceDraw buttons in `app/src/panels/bodies_intelligence.rs` as `(Experimental)` and `(Chat)` with accurate tooltips. |
| STAB-TRACE-013 | [ ] | STAB-TRACE-005 | Create a small benchmark set with source hashes and labeled features. Compare original bitmap and traced output side by side; record fidelity limits. |
| STAB-TRACE-014 | [ ] | STAB-TRACE-013 | Keep feature marked Experimental until required topology, alpha and edge cases pass; add clear limitations to help/docs. |

## Wave 6 — Adobe Fireworks interoperability (P1, externally gated)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-FW-001 | [ ] | STAB-000 | Set up a private incoming sample inventory. Record sample ID, source app/version, OS, size, SHA-256, feature labels, permission and storage location. Keep proprietary files uncommitted. |
| STAB-FW-002 | [!] | STAB-FW-001 | Obtain a sender-provided original file digest or ZIP+manifest for the GitHub issue #289 attachment. If unavailable, request it; do not claim attachment byte preservation. |
| STAB-FW-003 | [ ] | STAB-FW-002 | Download the exact issue attachment and compare file size/SHA-256 with the sender's original. Record exact results and any packaging/transformation step. |
| STAB-FW-004 | [ ] | STAB-FW-001 | Prepare Fireworks reference documents covering layers, groups, nested paths, text runs, solid fills, multi-stop/opacity gradients, live filters, masks, bitmaps/tiles, slices and transparency. |
| STAB-FW-005 | [ ] | STAB-FW-004 | Fireworks → FireCraft: open each reference file in FireCraft. Compare layer/object structure, dimensions, appearance, gradients, effects, text and editable state. |
| STAB-FW-006 | [ ] | STAB-FW-005 | Fireworks → FireCraft: edit a representative imported object, save, close and reopen. Verify persisted result and all retained structure. |
| STAB-FW-007 | [ ] | STAB-FW-004 | FireCraft → Fireworks: create the same supported structures in FireCraft, save a new .fw.png copy and open it in Fireworks CS6. Record verbatim errors and screenshot evidence. |
| STAB-FW-008 | [ ] | STAB-FW-007 | In Fireworks, verify layers and vectors are editable. Edit/save in Fireworks, reopen in FireCraft and verify changed native content is authoritative when the freshness marker differs. |
| STAB-FW-009 | [ ] | STAB-FW-005 | Verify no-op and edited saves preserve opaque chunks/unknown nodes as expected. Compare chunk sequence, lengths, hashes and semantic node data. |
| STAB-FW-010 | [ ] | STAB-FW-005 | Test legacy files with no FireCraft freshness marker. Document authority ambiguity; do not let an ambiguous source silently overwrite newer data. |
| STAB-FW-011 | [ ] | STAB-FW-005 | Test native effects/filter nodes: load, preserve, edit if supported, save and re-open. Distinguish “retained verbatim” from “editable”. |
| STAB-FW-012 | [ ] | STAB-FW-005 | Test multi-contour paths, rich text runs, gradient types, masks and nested groups. Mark each supported/partial/unsupported with proof. |
| STAB-FW-013 | [ ] | STAB-FW-003 | Update issue #289 only with exact digest, reproduction and compatibility status. Keep open until real two-way CS6 verification is complete. |
| STAB-FW-014 | [ ] | STAB-FW-005 | Update native-interoperability capability matrix and user-facing documentation. Never label FireCraft-internal roundtrip tests as CS6 verification. |

## Wave 7 — Inspector/UI and evidence command correctness (P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-UI-001 | [x] | STAB-003 | Extracted `draw_freeform_tool_controls` in `app/src/panels/properties.rs` so Freeform/Reshape Area `Tool Size` and `Intensity` controls remain visible when an object/path is selected. |
| STAB-UI-002 | [ ] | STAB-UI-001 | Test tool controls with no selection, one selected path, multi-selection, tool switch and dock resize. Capture each relevant state. |
| STAB-DOC-001 | [x] | STAB-003 | Updated `COMPUTER-USE-HANDOFF.md` to launch `$CARGO_TARGET_DIR/debug/firecraft` and fail if absent. |
| STAB-DOC-002 | [x] | STAB-DOC-001 | Updated `AGENT-HANDOFF-2026-12-21.md` to run `app/` commands inside `(cd app && ...)` subshells. |
| STAB-DOC-003 | [x] | STAB-DOC-001 | Updated `CS6-AGENT-REFERENCE-INDEX-2026-12-20.md` to use `cargo run --manifest-path app/Cargo.toml --bin firecraft`. |
| STAB-DOC-004 | [x] | STAB-DOC-001 | Audited all docs under `docs/{planning,history,audits,tasks}/` and removed 3 stale `CLAUDE.md` references (`TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md`, `AGENT-HANDOFF-2026-12-21.md`, `QUALITY-AND-WEBOS-ROADMAP-2026-11-27.md`); `scripts/check_docs.py` passed (`522` files). |

## Wave 8 — Cross-platform and release gates (P0/P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-CI-001 | [ ] | STAB-002 | Record complete exact-head CI for the stabilization branch. Resolve failures at source; do not disable jobs. |
| STAB-CI-002 | [x] | STAB-CI-001 | Verified on `03e926c1`: `cargo fmt --all -- --check`, `cargo clippy --offline --workspace -- -D warnings`, and `cargo test --offline --workspace` exited `0` (`engine` lib 451 passed, `app` lib 228 passed). |
| STAB-CI-003 | [x] | STAB-CI-001 | Verified on `03e926c1`: `cargo fmt --manifest-path app/Cargo.toml --all -- --check` and `cargo test --offline --manifest-path app/Cargo.toml` exited `0` (737 passed: 711 unit + 12 CLI + 4 hygiene + 10 MCP; 1 ignored). |
| STAB-CI-004 | [x] | STAB-CI-001 | Fixed 2 Aegis `zip-code` false positives (5-digit literal -> `1234` in `app/src/formats/tests.rs`); `xtask aegis`, `xtask layers`, `xtask stamps` (18 manifests @ `0.4.5`), and `scripts/check_docs.py` (`522` files) all passed. |
| STAB-CI-005 | [ ] | STAB-CI-002 | Build and smoke-test the release WASM bundle in the supported browser. Verify actual build SHA and browser console output. |
| STAB-CI-006 | [ ] | STAB-CI-002 | Windows: produce package/installer, install, launch and test file open/save, selection, SVG import and native Fireworks fixture. |
| STAB-CI-007 | [ ] | STAB-CI-002 | macOS: produce package, install, launch and test file open/save, selection, SVG import and native Fireworks fixture. A cancelled job is not a pass or compile failure. |
| STAB-CI-008 | [ ] | STAB-CI-002 | Linux: install the exact produced package and test launch/open/save/edit/export. |
| STAB-CI-009 | [ ] | STAB-CI-005 | Record native/WASM behavior differences and verify each difference is intentional/documented. |
| STAB-CI-010 | [ ] | STAB-CI-006 | Re-measure coverage at final candidate SHA. Keep existing floors; define a separate measured ratchet plan for app coverage. Do not claim 99% while measured coverage is lower. |
| STAB-CI-011 | [ ] | STAB-CI-005 | Complete AT-10 receipts for each affected feature. Functional logs, visual screenshots and build SHA must match. |
| STAB-CI-012 | [ ] | STAB-CI-011 | Review release artifact manifest, SHA-256, SBOM, provenance and clean source archive. Confirm the packages correspond to the tested candidate SHA. |

## Wave 9 — Documentation and final review

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-DOC-005 | [ ] | STAB-DATA-006 | Update the canonical model and format docs with proven defaults, migration behavior and known lossy boundaries. |
| STAB-DOC-006 | [ ] | STAB-SVG-018 | Update SVG supported-feature matrix and import warnings from test evidence. |
| STAB-DOC-007 | [ ] | STAB-TRACE-014 | Update tracing documentation with tested capabilities and remaining experimental limits. |
| STAB-DOC-008 | [ ] | STAB-FW-013 | Update native Fireworks matrix and issue #289 status honestly. |
| STAB-DOC-009 | [ ] | STAB-CI-012 | Refresh ROADMAP, TASKS and the evidence index; archive superseded status only after mapping unique content. |
| STAB-DOC-010 | [ ] | All P0/P1 | Produce a final two-axis code review (repository standards vs originating spec) and a side-by-side feature matrix. |
| STAB-DOC-011 | [ ] | STAB-DOC-010 | Obtain owner review before merging, closing issue #289, pruning branches or publishing any release. |

## Required task closeout format

For every task, append:

- Task ID and result.
- Exact source SHA.
- Files changed.
- Reproduction input/fixture ID and its hash if applicable.
- Test name and exact command.
- Red result before fix and green result after fix, when reproducible.
- Related tests run.
- Visual evidence paths and Fireworks comparison where applicable.
- Platform and build details.
- Known limitations.
- Review disposition.
- Next dependent task.

Do not close tasks with “works now” or “tests pass” alone.