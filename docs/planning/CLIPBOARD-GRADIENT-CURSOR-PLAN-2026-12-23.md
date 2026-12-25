# Clipboard, Gradient Editor and Cursor Accuracy — Execution Plan

**Branch:** work/clipboard-gradient-cursor-polish-2026-12-23  
**Base:** main at da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba  
**Audit:** ../audits/CLIPBOARD-GRADIENT-CURSOR-AUDIT-2026-12-23.md  
**Atomic tasks:** ../tasks/CLIPBOARD-GRADIENT-CURSOR-TASKS-2026-12-23.md

## Objective

Make Copy/Paste between separate FireCraft instances preserve editable objects and gradient state, improve SVG gradient interoperability, correct cursor visual/target accuracy, and make gradient-stop editing/color selection direct and stable.

This is a focused clipboard/component workstream. Do not redesign workspace modes or overall panel arrangement.

## Non-negotiable principles

1. Cross-instance transfer cannot depend on process-local clipboard_set.
2. Raster is a fallback, not the default representation for editable vector content.
3. Publish multiple representations when supported: private FireCraft data, SVG and PNG.
4. Paste preference is FireCraft-private → SVG → image → text.
5. SVG must represent actual active stops/opacity, not only start/end.
6. Preserve all 14 FireCraft gradient kinds through the private payload, even where standard SVG cannot represent them.
7. Add double-click without breaking single-click/add/drag semantics.
8. The advanced color picker must remain bounded and must not reflow the Gradient Editor.
9. Measure cursor appearance and hit-testing independently.
10. Avoid premature dependency changes; prove native clipboard backend/platform needs first.

## Phase 0 — Baseline and reproduction

- Confirm exact source SHA, app version, platform, clipboard backend and available native/WASM targets.
- Reproduce regular Copy/Paste using two independent FireCraft instances and a multi-stop gradient object. Inspect pasted object kind and all gradient fields.
- Reproduce Copy Selection as SVG separately and inspect generated markup.
- Record clipboard MIME/types after Copy.
- Reproduce cursor artifact/precision using a path with nearby anchors/handles. Record pointer, canvas rect, viewport offset/zoom, doc coordinate and hit target.
- Reproduce color-stop click/double-click and advanced picker at multiple viewport edges.
- Capture before evidence. No product code changes before the failure paths are isolated.

Exit: exact build and reproducible baselines for all reported workflows.

## Phase 1 — Clipboard contract and multi-format transport (P0)

1. Define a versioned FireCraft-private clipboard payload. Reuse existing model/document serialization if safe. Include selected objects and symbol/resource closure needed to resolve the selection.
2. Add fail-closed validation and budgets for payload bytes, objects, nesting, finite geometry, image dimensions/pixels, IDs and references.
3. Evaluate multi-format native clipboard support on Windows/macOS/Linux. Record whether the current library can publish/read formats simultaneously. Choose maintained backend or thin adapters based on proof.
4. Publish private data, SVG and PNG together where supported.
5. Implement WASM multi-format ClipboardItem where supported. Verify permissions, MIME restrictions and browser compatibility. Never expose private JSON as ordinary text.
6. Read all available representations and prefer private data, then SVG, then image, then text. Fix native and browser paths together.
7. Preserve screenshot/image paste and ordinary text/path paste.
8. Verify selection order, relative placement, symbols, groups, gradient/effects, undo, Cut safety and stale local clipboard handling.
9. Test separate native processes and browser tabs.

Exit: FireCraft A → FireCraft B produces editable objects with exact supported gradient state. PNG-only targets still receive raster fallback.

## Phase 2 — SVG gradient serialization/import fidelity

1. Refactor object_gradient_svg to serialize active linear color stops and opacity semantics.
2. Add radial mapping only where the FireCraft representation maps faithfully.
3. Preserve axis geometry, unique IDs and multiple selected objects.
4. Ensure SVG import reconstructs all emitted color/opacity stops as editable GradientFill state.
5. Inventory 14 kinds. Exact standard mappings use SVG; FireCraft-only kinds remain exact in the private payload and receive explicit approximation/raster fallback for third-party apps.
6. Add source→SVG→FireCraft tests and browser-rendered differential captures.

Exit: standard SVG-compatible gradients round-trip; private data retains all FireCraft-specific gradient state; external approximations are explicit.

## Phase 3 — Cursor and pointer accuracy

1. Capture exact-SHA native/WASM cursor baselines.
2. Reconcile native cursor and WASM overlay from one geometry definition and hotspot.
3. Inspect triangulation/rasterization and correct visible artifacts. Add geometry/pixel regressions.
4. Trace screen pointer → canvas → document → hit-test target for normal, split and floating canvases.
5. Keep anchor/handle hit tolerance stable in screen pixels across zoom and display scale.
6. Verify only one cursor is displayed and cursor restoration works through tool/focus transitions.
7. Precompute static overlay mesh data to remove repeated allocation/triangulation.
8. Capture close-up native/WASM evidence and test real hover/click target identity.

Exit: cursor tip maps to the actual pointer; hover/click targets agree across zoom/scale; no artifacts or per-frame triangulation.

## Phase 4 — Gradient stop UX and picker containment

1. Double-click a color-stop pin to select that stop and open/focus its color editor. Ensure second click cannot add a stop.
2. Define opacity-pin double-click behavior to select/focus opacity controls.
3. Preserve single-click, click-to-add, drag-move, drag-delete, stop identity and undo semantics.
4. Refactor the reusable picker so compact palette and advanced HSV/RGBA remain in a bounded surface.
5. In the Gradient Editor, advanced picker overlays/sidecars the editor rather than adding inline height or pushing controls below it.
6. Use actual viewport constraints, all-edge placement, bounded scrolling, deterministic Escape/outside-click and focus return.
7. Unify picker behavior across toolbar, Properties and Gradient Editor without redesigning the general workspace.
8. Polish stop tracks, marker hit areas, selected states, alignment, tooltips and keyboard accessibility.

Exit: stop editing is discoverable and the advanced picker never breaks parent geometry or layout.

## Phase 5 — Independent validation and release evidence

- Add model, serializer, clipboard negotiation, SVG-gradient, stop-event, cursor geometry and popup-layout regressions.
- Run standalone app tests, strict Clippy, root CI, native build and WASM release/browser tests.
- Exercise native clipboard backends on Windows/Linux/macOS where available; record blockers honestly.
- Exercise browser clipboard behavior/permissions in supported browsers.
- Compare SVG export in a browser renderer; compare private payload object/gradient values exactly.
- Capture cursor, gradient-editor and double-click/picker screenshots at exact builds.
- Profile cursor and picker paths before additional optimization.
- An independent reviewer repeats cross-instance paste, SVG gradient round-trip, pointer hit accuracy and stop/color picker interactions.

Exit: no P0/P1 issue remains open without a named blocker; all claims have exact-SHA evidence.

## Do not

- Use clipboard_set as proof of cross-instance behavior.
- Publish only PNG for normal object Copy.
- Switch regular Copy to SVG without fixing its gradient export.
- Prioritize PNG over valid FireCraft/SVG data on Paste.
- Claim all 14 FireCraft gradient kinds have standard SVG equivalents.
- Reuse two ordinary clicks for double-click without preventing click-to-add side effects.
- Let the advanced picker resize/reflow the parent Gradient Editor.
- Weaken hit-test tolerance to conceal a cursor hotspot error.
- Redesign workspace modes, panel arrangement or unrelated UI.

## Recommended implementation order

1. Reproduce and add tests.
2. Implement private multi-format clipboard and receiver precedence.
3. Fix SVG gradient export/import.
4. Fix double-click and advanced picker containment.
5. Fix cursor hotspot/artifact and screen-space hit precision.
6. Run cross-platform clipboard, visual and performance validation.
# Current execution status — 2026-12-24

Implementation has advanced through the code and focused regression work, but Waves 0–5 are not accepted. Source `3dbe74db88269feb67109a092b6e2743c56ee6a0` is the latest known pre-documentation source; exact-head test/build/CI receipts must be added after rerunning them. Antigravity is responsible for the remaining computer-use workflows and visual receipts. The task ledger is authoritative for per-task status and evidence; do not mark GUI-dependent tasks verified from unit tests or Clipboard API smoke tests.

