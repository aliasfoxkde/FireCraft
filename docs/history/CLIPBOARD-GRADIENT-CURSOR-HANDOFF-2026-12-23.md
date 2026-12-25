# Agent Handoff — Clipboard, Gradient Editor and Cursor Polish

**Repository:** aliasfoxkde/FireCraft  
**Branch:** work/clipboard-gradient-cursor-polish-2026-12-23  
**Base:** main at da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba.

## Current continuation state — 2026-12-24

- Use the dedicated worktree `/nas/Temp/worktrees/firecraft-clipboard-pr` and branch `work/clipboard-gradient-cursor-polish-2026-12-23`. Do not work from the separate main checkout.
- Current source before this closeout documentation: `3dbe74db88269feb67109a092b6e2743c56ee6a0` (includes `cd54d80d`, adapter/test/editor conversion fixes). Re-run automated checks at the final documentation/code SHA; older receipts in the ledger are historical and not exact-head proof.
- Origin points at `3dbe74db`. GitForge fetch was unavailable at `the local GitForge service port`; its known branch tip remains `4445529511e9097af0c0f603c08a6f02cf32a549`. No GitForge push is recorded.
- The previous source/worktree interruption is resolved: `/nas` is writable and this dedicated branch worktree is clean before current documentation changes. The main checkout is separate and clean.
- Automated work to finish here: current-head app tests, strict Clippy, fmt, docs links, root CI/coverage, native/WASM build or an explicit named platform block; fix failures without suppressing thresholds. Record command, exact SHA and output in the atomic ledger.
- Antigravity owns real UI evidence: two independent app instances/tabs; editable multi-object 3+ stop gradient and complete gradient fields; SVG export/import render and edit; stop single/double click (no duplicate), drag/add/delete; advanced HSV/RGBA overlay at viewport edges; cursor target identity at 25/50/100/200/400% and elevated scale; undo/redo and save/reopen; native/WASM screenshots and runtime console evidence. Enter each result and limitation in the ledger, do not mark an item verified from a unit or API-only test.
- Do not open a PR or claim production readiness until GUI acceptance, independent review, exact-head required checks and release artifact/install/deployment gates pass.

## Read first

1. AGENTS.md
2. docs/audits/CLIPBOARD-GRADIENT-CURSOR-AUDIT-2026-12-23.md
3. docs/planning/CLIPBOARD-GRADIENT-CURSOR-PLAN-2026-12-23.md
4. docs/tasks/CLIPBOARD-GRADIENT-CURSOR-TASKS-2026-12-23.md
5. docs/research/FIREWORKS-CLIPBOARD-INTEROPERABILITY.md
6. docs/DESIGN.md
7. app/src/app/edit.rs, app/src/app/files.rs, app/src/lib.rs, app/src/formats.rs, app/src/doc/gradient.rs, app/src/panels/properties.rs, app/src/panels/mod.rs, app/src/cursor.rs and app/src/canvas.rs.

## Assignment

Implement all five reported workflows:

1. Copy/paste between separate FireCraft instances must preserve editable objects and complete gradient settings, not only a flattened bitmap.
2. SVG clipboard/export must preserve actual linear/radial gradient stops and alpha. Do not silently claim non-standard FireCraft gradient types have standard SVG equivalents.
3. Subselection cursor must be visually clean and align to the real pointer; hit-testing must remain precise across zoom and scaling.
4. Double-clicking a color-stop pointer must select that exact stop and open its color editor.
5. HSV/RGBA advanced picker must be contained; it must not reflow the Gradient Editor or appear as a badly positioned popup below it.

Audit adjacent issues in these code paths. Do not stop after fixing exactly the five examples.

## Required execution order

1. Inspect git status, worktrees, branches and current main SHA. Preserve other agent work.
2. Execute CGC-001–005. Reproduce using two independent FireCraft instances. Record clipboard formats, pasted object type and complete gradient values.
3. Define a versioned FireCraft-private clipboard payload using existing document/model serialization where safe. Preserve objects, symbols/resources, gradients, paths, groups, effects and relative placement.
4. Validate untrusted clipboard data and resource limits.
5. Verify native simultaneous-format support on Windows/macOS/Linux before choosing a backend. Current native regular Copy calls only arboard::set_image; WASM writes only image/png.
6. Publish private data, SVG and PNG together where supported. Change native and browser Paste precedence to private → SVG → image → text. Do not allow PNG to win just because it is also present.
7. Fix SVG gradient export/import. Current object_gradient_svg writes only a two-stop linearGradient and ignores stop arrays, opacity ramp and kind.
8. Reconcile cursor geometry/hotspot across native CustomCursorImage and WASM overlay. Prove cursor tip, document transform and selected hit target agree.
9. Add color-stop double-click while preserving click-to-add and drag behavior. The second click must not create another stop.
10. Refactor advanced picker into a bounded anchored overlay/subview; it must not change the parent Gradient Editor dimensions or push its controls below it.
11. Complete all tests, real native/browser workflows and independent review. Update task ledger and evidence at every atomic task.

## Acceptance

- Instance A → instance B: copy a multi-stop gradient and paste into a different FireCraft process/tab. It remains an editable vector; inspect GradientFill kind, color stops, opacity stops, axis, effects and symbol references. Editing stops in B works. No Bitmap is produced by the structured path.
- Fallback: screenshots/PNG remain Bitmap. Valid external SVG imports as vectors where supported. Unfaithful/unsupported SVG falls back with an honest status.
- SVG: standard linear/radial export preserves all represented stops/positions/alpha, with unique IDs across selections. Private payload preserves all FireCraft-only gradient settings.
- Cursor: no artifacts/trails/ragged edges; visible tip is the exact hit point across 25%, 50%, 100%, 200%, 400% zoom and elevated OS/browser scale.
- Gradient Editor: click selects, double-click opens the exact stop color editor, empty-track click adds, drag moves and drag-off deletes. Double-click never adds another stop.
- Picker: advanced HSV/RGBA is bounded and anchored. It does not resize/reflow the parent editor, obscure required controls, clip, or leave focus in the wrong popup. Escape/outside click close in the correct order.
- Undo/redo and save/reopen preserve edits and one-step operation boundaries.
- Every receipt records exact SHA/build/platform/viewport/scale/zoom, clipboard flavors, object/gradient values, tests and screenshot paths.

## Restrictions

- Do not rely on process-local clipboard_set as proof of cross-instance behavior.
- Do not assume arboard supports simultaneous clipboard flavors.
- Do not add a dependency before proving native platform requirements.
- Do not switch regular Copy to SVG without fixing its gradient serializer.
- Do not expose a private marker as ordinary plain text.
- Do not remove PNG fallback.
- Do not enlarge hit targets to hide a cursor hotspot error.
- Do not make advanced color picker content push the parent layout.
- Do not redesign workspace modes or overall window arrangement.
- Do not mark tasks VERIFIED without exact-SHA cross-instance and platform evidence.

## Suggested regression coverage

- clipboard_multiformat_round_trip_preserves_gradient_fill
- clipboard_paste_prefers_firecraft_payload_over_png
- clipboard_paste_falls_back_to_svg_then_png
- svg_gradient_export_preserves_all_color_and_opacity_stops
- svg_gradient_round_trip_preserves_linear_stop_offsets_and_alpha
- gradient_color_stop_double_click_opens_selected_stop_editor
- gradient_stop_double_click_does_not_add_duplicate_stop
- gradient_color_picker_advanced_mode_stays_within_viewport
- subselection_cursor_hotspot_matches_pointer_and_hit_test
- wasm_cursor_geometry_matches_native_cursor_geometry

Complete Waves 0–5, update exact SHA/evidence, and have an independent reviewer repeat the workflows. Open a PR only after all required gates pass. Do not merge as part of this assignment.
