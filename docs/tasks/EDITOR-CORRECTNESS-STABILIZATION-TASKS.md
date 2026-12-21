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
| STAB-002 | [~] | STAB-001 | PR #329 (`99bf80c9`): `fmt`, `wasm32`, `Rust coverage`, `Upload Rust coverage`, `classify-change` PASS; `gate`, `Analyze Rust`, `Windows`, `macOS`, `CodeRabbit` pending. |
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
| STAB-DATA-005 | [ ] | STAB-DATA-003 | Add a pre-change style.importLibrary journal fixture; replay it through the real journal/session path. Assert no error and equivalent prior behavior. |
| STAB-DATA-006 | [ ] | STAB-DATA-003 | Add current-schema round-trip tests. Assert serialization is stable and new paint fields survive save/load. |
| STAB-DATA-007 | [ ] | STAB-DATA-004 | Add malformed/partial fixture tests: missing optional fields, unknown fields, invalid enum, wrong type. Assert safe documented behavior and no panic. |
| STAB-DATA-008 | [ ] | STAB-DATA-001 | Review whether schema versioning or a migration is necessary. Only change the schema version if the existing document contract requires it; document backward/forward behavior. |
| STAB-DATA-009 | [x] | STAB-DATA-002 | Added `clamp_unit_or_zero` in `crates/doc/src/model.rs` so `PaintStyle::validate()` maps `NaN` to `0.0` and clamps infinities to `[0.0, 1.0]`. |
| STAB-DATA-010 | [x] | STAB-DATA-009 | Added `model::tests::paint_style_validate_sanitizes_nan_and_infinities` in `crates/doc/src/model.rs` (61/61 `doc` tests passed). |
| STAB-PAINT-001 | [ ] | STAB-003 | Fix Pencil live preview to use the same paint color as completed Pencil pixels. Verify Brush, Pencil, Vector Path and Redraw Path do not regress. |
| STAB-PAINT-002 | [ ] | STAB-PAINT-001 | Add a regression with fill != stroke; capture live Pencil drag and final pixel result. Assert preview and final stroke use stroke color. |
| STAB-PAINT-003 | [ ] | STAB-DATA-002 | Fix fill_edge/fill_feather metadata synchronization in engine path catalog for both unpainted and existing-paint paths. |
| STAB-PAINT-004 | [ ] | STAB-PAINT-003 | Test hard/soft mode and amount for new paint and existing paint. Assert both rendered fill and metadata are consistent after save/reload. |

## Wave 2 — Selection ownership and nested-group Subselection (P0)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-SEL-001 | [ ] | STAB-003 | Inventory every write to selected, selected_set, selected_layer, selected_group_path and selected_path_nodes. Identify all selection replacement paths. |
| STAB-SEL-002 | [ ] | STAB-SEL-001 | Define invariants: nested path belongs to the selected top-level object; every path index resolves; selected anchor indices are in range; stale nested state is cleared atomically. |
| STAB-SEL-003 | [ ] | STAB-SEL-002 | Fix selection replacement cleanup for ungroup, duplicate, toggle_select, set_picked_selection, undo/redo and other identified paths. Add stale-target tests. |
| STAB-SEL-004 | [ ] | STAB-SEL-002 | Provide a shared read-only nested-target resolver for canvas outline, hit-test, anchor selection and tool logic. Do not add separate traversal implementations per caller. |
| STAB-SEL-005 | [ ] | STAB-SEL-004 | Route grouped primitive outline editing through the nested target. Test rectangle, ellipse and polygon inside a group. Dragging a child handle must not translate the entire parent group or siblings. |
| STAB-SEL-006 | [ ] | STAB-SEL-004 | Route pending primitive conversion and resulting node edit through the nested target. Preserve top-level behavior when no nested target exists. |
| STAB-SEL-007 | [ ] | STAB-SEL-004 | Preserve nested path when marquee begins outside a grouped path. Box-select child anchors on release. Test crossing/window marquee semantics if supported. |
| STAB-SEL-008 | [ ] | STAB-SEL-004 | Route anchor collection, selected-node drawing and handle hit-testing through the same target. Assert visible handles and draggable handles are identical. |
| STAB-SEL-009 | [ ] | STAB-SEL-004 | Route Corner, Smooth and Sharpen Corner through the nested target. Test that only the selected child path changes. |
| STAB-SEL-010 | [ ] | STAB-SEL-004 | Route Delete Point, Subdivide and other Path panel point actions through the same nested target. Preserve minimum-anchor rules and handle alignment. |
| STAB-SEL-011 | [ ] | STAB-SEL-003 | Test nested groups two levels deep, including a Group containing another Group containing a Path. |
| STAB-SEL-012 | [ ] | STAB-SEL-005 | Test undo/redo, save/reload, duplicate, ungroup and reselect after nested edits. Siblings remain unchanged. |
| STAB-SEL-013 | [ ] | STAB-SEL-005 | Add a visual fixture: nested group with two paths and a rectangle; select and edit only one child. Capture normal, hover, anchor-selected and drag states. |
| STAB-SEL-014 | [ ] | STAB-SEL-012 | Review all UI, shortcut, command, CLI and MCP entry points for nested-target parity. Route through the same domain operation; do not duplicate mutation logic. |

## Wave 3 — Geometry correctness (P0/P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-GEO-001 | [ ] | STAB-003 | Reproduce radius double-scaling through Image Size. Start with corner radius 10 and resize uniformly 2× with scale-styles enabled; record current result. |
| STAB-GEO-002 | [ ] | STAB-GEO-001 | Fix the Image Size caller/operation contract so corner radius scales exactly once when scale-styles is enabled and according to documented behavior when disabled. Ordinary object resize must still scale radius. |
| STAB-GEO-003 | [ ] | STAB-GEO-002 | Add tests for 2× uniform, 2× non-uniform, downscale, scale-styles on/off, grouped rounded rectangles and undo/redo. |
| STAB-GEO-004 | [ ] | STAB-003 | Reproduce high-zoom flatten_path loss with a small cubic whose control offsets are 0.3 document units. Test at 100%, 400%, 800% and 1600%. |
| STAB-GEO-005 | [ ] | STAB-GEO-004 | Set flattening tolerance using a screen-space error bound and audit every call site (including the reviewed sibling calls). Preserve performance at normal zoom. |
| STAB-GEO-006 | [ ] | STAB-GEO-005 | Add geometric tests for curve deviation in screen pixels and visual captures at high zoom. Do not assert only segment counts. |

## Wave 4 — SVG import fidelity (P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-SVG-001 | [ ] | STAB-003 | Write an SVG parser-state note: tokenizer, defs depth, mask depth, group/style stack, transform stack, unresolved references and error policy. Include nested/skipped tag examples. |
| STAB-SVG-002 | [ ] | STAB-SVG-001 | Fix skipped defs/mask group balancing so close tags cannot pop a live drawing group. Test nested defs, mask groups and following drawable sibling transforms/styles. |
| STAB-SVG-003 | [ ] | STAB-SVG-001 | Add parsers for normalized SVG lengths/coordinates. Support percentages for x1/y1/x2/y2/cx/cy/r and stop-opacity where the coordinate context is known. Preserve unitless behavior. |
| STAB-SVG-004 | [ ] | STAB-SVG-003 | Test y2="100%" vertical gradient, radial cx/cy/r percentages, stop-opacity="50%", and equivalent unitless inputs. Compare endpoint and midpoint colors/alpha. |
| STAB-SVG-005 | [ ] | STAB-SVG-001 | Collect gradient definitions and href/xlink:href references before resolving. Implement inherited attributes/stops and local overrides; detect cycles and missing targets. |
| STAB-SVG-006 | [ ] | STAB-SVG-005 | Test base gradient + derived gradient with inherited stops, local stop override, local coordinate override, missing reference and cyclic reference. |
| STAB-SVG-007 | [ ] | STAB-SVG-001 | Carry inherited gradient paint through SvgState group nesting. Explicit solid fill and fill="none" must clear inherited gradient paint. |
| STAB-SVG-008 | [ ] | STAB-SVG-007 | Test gradient on parent group, child inheriting it, child overriding with solid fill, child fill="none", nested groups and a later sibling. |
| STAB-SVG-009 | [ ] | STAB-SVG-001 | Resolve forward references where drawable shapes appear before gradient or mask definitions. Test both definition orders. |
| STAB-SVG-010 | [ ] | STAB-SVG-009 | Apply the complete element transform/viewBox transform to userSpaceOnUse gradient endpoints before normalizing against transformed object bounds. |
| STAB-SVG-011 | [ ] | STAB-SVG-010 | Test viewBox scaling, translated groups, nested transforms, negative coordinates and non-square scale; compare expected color positions. |
| STAB-SVG-012 | [ ] | STAB-SVG-001 | Decouple mask application from gradient fill. A mask must affect solid, gradient and no-fill targets consistently. |
| STAB-SVG-013 | [ ] | STAB-SVG-012 | Decide how spatial alpha masks map to the current document/render model. Prefer exact representation if supported; otherwise use an explicit fidelity fallback/warning. No averaging or artificial alpha floor. |
| STAB-SVG-014 | [ ] | STAB-SVG-013 | Test zero-alpha, full-alpha, linear fade and radial/partial mask cases. Verify opposite ends differ when the source mask differs. |
| STAB-SVG-015 | [ ] | STAB-SVG-001 | Apply compound-path gradient paint to rendered child paths using one shared coordinate system. |
| STAB-SVG-016 | [ ] | STAB-SVG-015 | Test two disjoint subpaths with a shared gradient; assert continuity across the compound geometry and matching child rendering. |
| STAB-SVG-017 | [ ] | STAB-SVG-006 | Build a small SVG regression corpus covering all supported semantics. Keep each bug as an isolated minimal fixture as well as a combined realistic file. |
| STAB-SVG-018 | [ ] | STAB-SVG-017 | Run import in the actual FireCraft UI. Compare against a browser rendering of the original SVG and a Fireworks reference where relevant. Capture same viewport and record expected unsupported differences. |

## Wave 5 — Bitmap tracing / TraceDraw fidelity (P1, experimental until accepted)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-TRACE-001 | [ ] | STAB-003 | Write the trace contract: supported RGBA formats, alpha semantics, quantization, min area, gradient detection, holes, simplification and output ordering. Label current behavior experimental. |
| STAB-TRACE-002 | [ ] | STAB-TRACE-001 | Preserve source alpha through palette/region extraction and vector output. Do not convert semitransparent pixels to opaque RGB. |
| STAB-TRACE-003 | [ ] | STAB-TRACE-002 | Test fully opaque, 50% alpha, mixed alpha edge and transparent background. Compare final vector render against source alpha. |
| STAB-TRACE-004 | [ ] | STAB-TRACE-001 | Extend topology tracing to emit interior contours/holes or use an existing representation capable of representing them. Preserve winding/fill rules correctly. |
| STAB-TRACE-005 | [ ] | STAB-TRACE-004 | Add donut, ring, O, C, L, islands, narrow-channel and nested-hole tests. Verify holes remain transparent after render/export/reload. |
| STAB-TRACE-006 | [ ] | STAB-TRACE-001 | Fix boundary walk's adjacent-cell turn logic. Verify every emitted edge separates a filled cell from an empty cell and contours close without self-crossing. |
| STAB-TRACE-007 | [ ] | STAB-TRACE-006 | Add L-shape and concave-boundary regressions, including the top-half/left-half union case. |
| STAB-TRACE-008 | [ ] | STAB-TRACE-001 | Validate candidate gradients against sampled pixels using a documented reconstruction metric and threshold. Hard two-color boundaries must fall back to separate traced regions. |
| STAB-TRACE-009 | [ ] | STAB-TRACE-008 | Test smooth horizontal/vertical gradients, sharp half-red/half-blue split, bands, noisy gradients and transparent pixels. Record metric and decision. |
| STAB-TRACE-010 | [ ] | STAB-TRACE-001 | Test curve simplification at multiple source sizes and document zoom levels. Ensure simplification does not collapse narrow features or self-intersect. |
| STAB-TRACE-011 | [ ] | STAB-TRACE-002 | Preserve original bitmap, insert traced objects in one undo transaction, and verify undo/redo. Deterministic output ordering/naming required. |
| STAB-TRACE-012 | [ ] | STAB-TRACE-001 | Correct TraceDraw/Intelligence labels and tooltips to state whether the result is chat text, copied SVG, imported SVG or canvas artwork. Never promise automatic insertion unless implemented. |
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
| STAB-UI-001 | [ ] | STAB-003 | Keep Freeform/Reshape Area Tool Size and Intensity controls visible while an object/path is selected. Preserve selection and existing inspector controls. |
| STAB-UI-002 | [ ] | STAB-UI-001 | Test tool controls with no selection, one selected path, multi-selection, tool switch and dock resize. Capture each relevant state. |
| STAB-DOC-001 | [ ] | STAB-003 | Correct visual capture handoff to launch the binary under the same explicit CARGO_TARGET_DIR used for build. Fail if that binary is absent; do not silently use stale app/target/debug. |
| STAB-DOC-002 | [ ] | STAB-DOC-001 | Correct handoff commands to use subshells for app-specific Cargo invocations so root scripts still run from repository root. Execute every copied command. |
| STAB-DOC-003 | [ ] | STAB-DOC-001 | Correct CS6 verification launch to use cargo run --manifest-path app/Cargo.toml, not cargo run -p app, when verifying the standalone application adapter. |
| STAB-DOC-004 | [ ] | STAB-DOC-001 | Review all new/changed handoff docs for unavailable CLAUDE.md references, wrong paths, stale branch/SHA and unsupported claims. |

## Wave 8 — Cross-platform and release gates (P0/P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| STAB-CI-001 | [ ] | STAB-002 | Record complete exact-head CI for the stabilization branch. Resolve failures at source; do not disable jobs. |
| STAB-CI-002 | [ ] | STAB-CI-001 | Run root formatting, strict Clippy and workspace tests. Save complete logs and exact SHA. |
| STAB-CI-003 | [ ] | STAB-CI-001 | Run standalone app formatting, strict Clippy and app tests. Save complete logs and exact SHA. |
| STAB-CI-004 | [ ] | STAB-CI-001 | Run full xtask CI, Aegis, dependency/license audit and docs validation. Preserve existing baselines; adjudicate findings individually. |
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