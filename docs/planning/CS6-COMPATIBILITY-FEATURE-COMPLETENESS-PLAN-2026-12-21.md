# CS6 Compatibility and Feature Completeness — Execution Plan

**Branch:** work/cs6-compatibility-completeness-2026-12-21  
**Base SHA:** da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba  
**Application baseline:** FireCraft 0.4.7  
**Audit:** docs/audits/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-AUDIT-2026-12-21.md  
**Atomic ledger:** docs/tasks/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-TASKS.md

## Objective

Deliver a dependable production editor for the Fireworks CS6 workflows FireCraft claims to support. Native file interchange, path editing, snapping, gradients, Live Filters, selected-element code extraction and extension visibility must preserve user intent and document data.

This is an implementation and proof program, not a broad redesign. Fix known defects first, then close the underlying architecture and feature gaps. Keep app/ as the shipped GUI/WASM application and reuse shared crates where appropriate.

## Mandatory engineering rules

1. Fireworks CS6 is the external authority for native file acceptance and comparable behavior. FireCraft's own parser and writer are not their own compatibility oracle.
2. Preserve unknown chunks/nodes and unsupported source data wherever safe. Do not silently drop information or coerce an unsupported native feature into a misleading approximate equivalent.
3. Every bug fix needs a focused regression test. Every visible UI change needs matching build/source SHA screenshots.
4. Keep exact source SHA, fixture provenance, test commands, logs and screenshot paths in the evidence record.
5. Separate internal format tests from actual Fireworks CS6 verification.
6. Do not commit Adobe executables, proprietary sample documents, or third-party preset content without clear redistribution rights.
7. No unsafe production code; preserve Windows, Linux and wasm32 builds and the repository's existing lint rules.
8. Reuse existing document, history, command and extension authorities. Do not introduce parallel registries or duplicate implementations.
9. Avoid broad file rewrites. Use small, reviewable commits and atomic tasks.
10. Preserve the other active branches, worktrees and open issue #289. Do not force-push or discard other work.

## Phase 0 — Establish exact baseline and evidence

1. Read AGENTS.md, docs/TASKS.md, docs/README.md, the existing native interoperability plan, the CS6 parity matrix, the quality program and the canonical-model migration plan.
2. Verify branch ancestry, main SHA, current remote refs, open PRs/issues, local worktrees and any uncommitted files. The branch starts at da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba.
3. Map all relevant active work from the editor-correctness and code-quality branches without merging or rewriting them. Record overlap and ownership.
4. Build a source map for the standalone app and the shared crates. Mark every finding as current, fixed, stale documentation or externally unverified.
5. Inventory available genuine CS6 samples, their provenance, hash and coverage. Ask for additional files through issue #289 if essential. Do not fabricate CS6 evidence.
6. Record baseline test/build results before edits.

**Exit:** immutable baseline record, no lost work, reconciled source map, fixture inventory and executable test plan.

## Phase 1 — P0 editing correctness

### 1A. Subselection deletion

- Add a single delete-selection command decision point.
- Route Delete/Backspace to anchor deletion only when Subselection is active and one or more valid anchors are selected.
- If Subselection has no selected anchors, do not fall through to whole-object deletion.
- Preserve whole-object delete behavior for Pointer/Selection and other explicitly supported object-selection contexts.
- Route Path panel, canvas context menu, menu and keyboard through the same command.
- Verify closed/open minimum anchor limits; handles and indices; nested group path; path replacement; undo/redo; save/reopen; and no-op behavior.
- Test one anchor, several anchors, first/last anchor, malformed indices, handles, nested groups, open and closed paths, and minimum-count rejection.

### 1B. Unified snapping

- Extract a single document-space snap candidate/resolution layer. The canvas should render guides from the same result that mutates geometry.
- Support guides, grid, page edges/center, other object bounds/centers, true outline vertices, segment midpoints, path anchors and explicitly supported self-snap targets such as the active object's geometric center.
- Exclude the active anchor itself, all moved nodes and selected objects from inappropriate targets.
- Correct independent toggle semantics: canvas center must work with Snap to Guides disabled; Snap to Objects must be effective for node movement.
- Convert screen-pixel tolerance to document space using effective zoom; include DPI and viewport zoom handling.
- Use deterministic candidate priority and tie-breaking; expose clear Smart Guide line feedback.
- Prove the exact square-to-triangle workflow plus open path, transformed path, nested group, multiple selected anchors and multi-object movement.

### 1C. Cursor state

- Route Select to the custom Pointer image/overlay.
- Reconcile native custom cursor images and WASM painted overlays through one cursor-state decision.
- Keep hotspot anchored at the pointer; account for HiDPI, browser zoom and overlay coordinates.
- Verify hover, active drag, cursor exit, focus loss, modal state, tool switch, pan and selection changes.
- Keep cursor appearance consistent with the actual target/hit-test state.

**Exit:** no data loss or wrong mutation in the reported path workflows; anchor delete and snap regressions pass; cursor state has matching native and WASM screenshot evidence.

## Phase 2 — Native Fireworks PNG correctness and external acceptance

### 2A. Container-level audit

- Read the current format implementation and existing format dictionary.
- Verify file signature, PNG chunk sequence, length bounds, CRC behavior, unknown critical/ancillary chunks, compressed payload boundaries, zlib failure paths and resource limits.
- Verify Fireworks chunks relative to IHDR, IDAT and IEND, including mkBF and any version/header fields.
- Verify that the embedded FireCraft payload and native tree cannot silently become inconsistent after external edits.
- Check no-op save, modified save, Save As, reopen and crash/interrupted save behavior.
- Harden malformed and adversarial inputs: truncated chunk, oversized length, invalid CRC, broken compression, malformed node lengths, duplicate nodes, unknown node kinds, excessive nesting and non-finite values.

### 2B. Node and document mapping audit

Create a field-by-field bidirectional mapping table for:
- Header/version/revision and page dimensions/background/transparency.
- Pages, states, layers, visibility/locking/order and metadata.
- Objects: identity, names, bounds, transforms, opacity, blend and visibility.
- Rectangles, ellipses, polygons, paths, multiple contours and holes.
- Fills, strokes, texture/pattern fills and all gradient families.
- Color stops, opacity stops, gradient transform/geometry and interpolation where encoded.
- Text style, paragraph attributes, multiple text runs, font fallback and text paths.
- Live Filters, native type IDs, original parameter values, order, enablement and opaque payload.
- Bitmaps, pixel dimensions, display bounds, color profiles and masks.
- Groups, symbols, instances, slices, hotspots, behaviors and linked assets.
- Unknown chunks/nodes and unsupported features.

For every field, record native tag/type, source struct, decode function, encode function, defaulting policy, unknown-data preservation, tests and current fidelity status.

### 2C. Round-trip and Adobe validation

Build a legal fixture corpus with manifest, source hash and expected feature coverage. Cover simple and complex files, multiple pages/layers, text, native filters, all gradient families available in CS6, masks, groups, paths/holes, symbols, slices, bitmaps and unsupported features.

Internal acceptance:
- Parse → model → write → parse retains all modeled fields.
- Unknown/unmodeled payload is preserved where required.
- No-op saves do not mutate native data unnecessarily.
- FireCraft edit saves do not leave stale private metadata overriding the edited native tree.

External acceptance:
- Fireworks CS6 opens genuine samples in FireCraft.
- Fireworks CS6 opens FireCraft-created/edited outputs without errors.
- Object editability and visual appearance survive.
- Fireworks edits and saves can be reopened in FireCraft without loss.
- Record per-feature results and exact software/build/sample identity.

**Exit:** all internally supported fields have tests and every unsupported field has a documented policy; issue #289 is closed only after the external gate passes or is explicitly split into remaining blocked cases.

## Phase 3 — Fireworks Live Filters parity

1. Build a CS6 Live Filter catalog from the official manual, existing CS6 captures, native node dictionary and verified source behavior.
2. Reconcile that catalog with the current LiveEffect enum, UI menus, native EFLv mapping, renderers and exporters.
3. For each filter record:
   - CS6 name and category.
   - Native identifier and parameter schema.
   - Applicable object types (vector, bitmap, text, group/mask where supported).
   - Editable parameters, color controls and defaults.
   - Stack order, enable/disable, duplicate, remove and undo behavior.
   - Canvas renderer, raster/SVG/HTML export support and limitations.
   - Native read/write support and fixture evidence.
4. Implement missing effect types one at a time. Do not add a menu label until the action and output are real.
5. Route parameter updates, enablement, reorder and removal through one undoable command path. No redundant snapshots for no-op changes.
6. Use deterministic pixel/geometry tests and screenshot comparisons for each claimed object type and effect.
7. Confirm that unsupported effects survive native import/export as opaque metadata when possible and visibly identify their unsupported rendering/editability state.

Important: Fireworks Live Filters can apply to vector objects, bitmap images and text; they can be edited, reordered, enabled/disabled or removed. Matching a filter name is not enough. The actual effect, parameters, object-type coverage and export behavior must be tested.

**Exit:** every visible filter has a truthful support matrix and regression evidence; the CS6 catalog contains no silently missing or fake-enabled rows.

## Phase 4 — Gradient editor and preset system

### 4A. Correct the model and evidence

- Update docs/features/gradients.md from the actual current implementation.
- Build a behavior matrix for Linear, Radial, Rectangle, Cone, Contour, Satin, Starburst, Folds, Ellipse, Bars, Ripples, Waves, Reflected and Diamond.
- Mark approximation versus CS6 parity for every kind.
- Verify stop normalization, sorting, min/max counts, color/opacity stop independence, alpha interpolation, reverse, degenerate axes, transforms and undo.
- Verify one sampler is used consistently by canvas, SVG, CSS, PNG and native import/export paths where applicable.
- Add golden renders for every supported gradient family at multiple transforms and stop combinations.

### 4B. Improve the gradient UI and presets

Organize the gradient picker as a searchable preset browser, not a long undifferentiated list. Use category filters and compact swatches with clear labels and hover previews.

Suggested original categories:
- Basics: black/white, neutral, warm/cool, primary/secondary.
- UI and product: subtle surface, border, highlight, button and focus ramps.
- Metals: silver, chrome, steel, gold, copper and bronze.
- Nature: sky, ocean, foliage, earth, sunset and aurora.
- Effects: glass, glossy, satin, neon, spotlight, reflected and multicolor.
- Transparency: fade-in, fade-out, center fade, edge fade and alpha masks.
- Legacy web: carefully labeled classic web/Fireworks-inspired ramps.

Provide:
- Original FireCraft-authored preset library with provenance and preview assets.
- Save current gradient as user preset; rename, duplicate, delete and restore defaults.
- Search, favorites/recent and category navigation.
- Import CSS linear/radial gradients, including multi-stop colors and alpha.
- Export CSS with direction/position, standard color formats and explicit unsupported-type warnings.
- Import a gradient image only as a bounded sampling workflow with preview, alpha retention and user confirmation.
- HSL adjustments and reverse, with undoable results.
- Optional shareable serialized preset string/URI only after a stable schema exists.

Use ColorZilla as a capability and interaction reference, not as a source to copy its preset database, code, artwork or UI verbatim. The public page describes more than 135 presets, multiple color stops, independent opacity stops, CSS and image import, RGB/HEX/HSL output, reverse/HSL adjustment, Sass and persistent user presets. FireCraft should implement the product-relevant workflow in its own design and with original preset values.

**Exit:** each displayed gradient option has verified rendering and serialization behavior; user presets persist; import/export fidelity is tested; documentation matches the release.

## Phase 5 — Selected-element HTML/CSS extraction

1. Correct Edit → Copy HTML Code so it generates HTML, not CSS.
2. Add an explicit Copy CSS action and consistent shortcut/menu/context behavior.
3. Define a selected-element code model that can serialize one object, multiple selected objects and supported group hierarchies.
4. Generate semantic, escaped HTML with deterministic unique names and a predictable wrapper structure.
5. Generate CSS for geometry, layout, solid/gradient fill, stroke, typography, opacity, blend and supported effects.
6. Include required markup and styles for assets where possible; avoid broken relative paths and hidden external dependencies.
7. For unsupported Fireworks-specific features, return a warning/manifest or use an explicit fallback; never silently omit important appearance.
8. Test HTML parsing, CSS parsing, hostile/odd object names, Unicode, quotes, angle brackets, duplicate names, nested groups, multiple selections, no selection and clipboard failure.
9. Compare the generated snippet in an actual browser against the editor appearance at documented viewport sizes.

**Exit:** menu label equals actual output; snippets are syntactically valid, stable, secure and visually faithful within the documented capability matrix.

## Phase 6 — Extension-aware Tools widget and command consistency

1. Create a single provider mapping for every extension-backed tool button.
2. Assign Notebook, Terminal, Intelligence/AI Chat/Memory/AI Image Tools and Markdown Editor to explicit extension IDs.
3. Register Markdown Editor as its own opt-in bundled extension if it remains a separate feature; otherwise place it under a deliberate existing extension provider.
4. Render no extension-backed Tools widget buttons for disabled/missing extensions.
5. Remove click handlers that silently call set_extension_enabled(true). A button cannot grant itself permission/enablement.
6. Hide or disable associated menu rows, shortcuts, command palette entries and automation actions according to the same provider state.
7. On extension disablement, close flyouts, close its dock/split pane, clear extension-specific active state and select a valid core tool.
8. Test startup defaults, explicit enable, explicit disable, reload/persistence, stale shortcut/action, manifest-only extension and unsupported platform.

**Exit:** all extension surfaces are derived from the same enabled/provider registry, and disabled extension features are not exposed or callable.

## Phase 7 — GUI/UX, interaction and visual quality audit

This phase is mandatory. The current source audit and unit suite are not sufficient to establish that the editor is visually coherent or usable. Use the standalone `app/` application and real native/WASM builds. Follow `docs/DESIGN.md` as the only design-token/component authority and extend the dedicated [UI interaction and visual quality audit](../audits/UI-INTERACTION-AND-VISUAL-QUALITY-AUDIT-2026-12-21.md).

1. Inventory every user-facing surface: application chrome, menus, tool rail/flyouts, docks, panels, properties, color wells, gradients, popovers, dialogs, context menus, status areas and import/export workflows. Map each to its `app/` implementation, shared owner and tests.
2. Review every visible control as a contract: label/icon/tooltip/shortcut, actual callback, model target, enablement/prerequisite, success/error feedback, undo/dirty-state, persistence, focus and accessibility.
3. Capture fresh build-matched baseline screenshots for the full workspace and representative hover, focus, selected, disabled, expanded, empty and error states. Include dark/light/system/custom themes where supported, small/common/large viewports, compact/default docks and native/WASM.
4. Audit all overlays and floating surfaces for actual rendered size, anchor, viewport clamping, above/below/left/right placement, z-order, outside click, Escape, focus return, scroll, window resize and dock resize. Any content that exceeds the available rectangle must have a deliberate bounded scroll or compact layout.
5. Reproduce and fix CFC-COLOR in every reusable color-well context. The HSV/RGBA toggle must not create an unexpectedly tall or off-screen popup. Base placement on measured or constrained content, not an assumed fixed height.
6. Close the CFC-EYE workflow gap. Reuse the existing `Tool::Picker`; add a direct Pick from Canvas action for supported color-well contexts, target the exact field that opened the popover, and restore the previous tool/focus on cancel or completion. Verify the existing global Picker tool and I/Shift semantics remain intact.
7. Review every color workflow end to end: palette, HEX, RGB, HSV/RGBA, alpha, transparency, clipboard, hover preview, eyedropper, gradient stops, effect colors and all other color fields. Verify model updates, history, dirty state and save/reopen.
8. Compare actual spacing, density, alignment, type hierarchy, iconography, borders, state colors and component sizes with `docs/DESIGN.md`. Correct inconsistent or low-quality controls without introducing a new design system or a broad redesign.
9. Run representative pairwise platform/viewport/theme/input checks. Include popup triggers near every viewport edge, OS DPI, browser zoom, dock resizing, keyboard-only navigation and focus loss. Record any unavailable platform as a named blocker.
10. Turn every finding into an atomic task, regression test and screenshot receipt. Fix P0/P1 findings before proceeding; record P2/P3 findings as fixed, justified deferrals or linked issues.

**Exit:** every visible surface has been inspected; all high-severity issues are fixed or explicitly blocked; popovers and tool discoverability pass the acceptance matrix; color workflows are verified end to end; all screenshots carry the exact build/environment metadata. No obvious UI issue is deferred for the user to discover.

### Individual panels, windows, Properties and dialogs (mandatory scope within Phase 7)

The all-panels-open screenshot is a deliberate component showcase. Workspace modes, overall panel arrangement and docking/floating mode behavior are already working well and are out of scope for redesign. Follow the [Individual Panel, Window and Dialog Component Polish Audit](../audits/WORKSPACE-PANEL-WINDOW-DIALOG-POLISH-AUDIT-2026-12-21.md).

1. Keep the existing workspace modes, window arrangement and all-panels-visible review state. Do not hide panels, reduce available controls or redesign how windows are arranged.
2. Inspect every registered panel individually, including the actual body controls and each tab. Review title/header controls, tab labels/active state, iconography, spacing, alignment, field sizing, typography, borders and content hierarchy.
3. Improve shared panel/window chrome only where a concrete inconsistency exists. Preserve all existing actions and their behavior.
4. Inspect individual panel content at its useful minimum and normal size; fix clipping, awkward empty space, inconsistent row alignment, nested-scroll problems and controls that are too cramped or poorly grouped.
5. Audit docked and floating instances as presentations of the same panel component; preserve current docking/floating mechanics and workspace modes.
6. Audit the bottom Properties inspector through no-selection, single-object, different object-type, path, text, bitmap, group, symbol, web-object, multi-selection, mixed-value, tool-context and extension states. Verify that the right fields appear, stale values never leak across selection changes, and edits target the correct object(s).
7. Audit Find and Replace and every other dialog individually for title/header, content hierarchy, form/input alignment, status/results, action hierarchy, focus, keyboard navigation and usable sizing. Do not force identical dimensions on dissimilar dialogs.
8. Add focused regression and UI harness/E2E coverage for selection-driven Properties transitions and panel-specific controls. Capture close-up, build-matched screenshots at readable scale, not only a full-workspace image.
9. Have an independent reviewer repeat the component workflows. Record every finding and resolve P0/P1 defects; explicitly track lower-priority refinements.

## Phase 8 — Broader product and codebase audit

Audit all 99 current feature inventory entries, plus every menu, command, tool, property, panel, dialog, exporter and format:
- Visible control label versus actual callback/result.
- Enabled/disabled state versus real support and prerequisites.
- Undo/redo, cancel, dirty-state and persistence semantics.
- Single, multi and nested selection behavior.
- Canvas/export parity and cross-format loss.
- Keyboard-only operation, focus order, screen-reader name and hit-target usability.
- Responsive layout, dark/light/system themes, DPI scaling and browser zoom.
- Performance with large documents, deep groups, many filters/stops, high-resolution bitmaps and repeated undo.
- Security and robustness for malformed files, external SVG/HTML, clipboard content and extension manifests.
- Duplicate algorithms, stale comments/docs, redundant model copies, dead code, overgrown modules and unnecessary dependencies.

Prefer the existing document/session/command model and the modularization program. Refactor only when it reduces real duplication or clarifies ownership; do not rewrite large files for aesthetics.

## Phase 9 — Independent validation and defect sweep

This is a separate acceptance phase, not a repeat of the implementer's unit tests. Use a fresh reviewer session or an agent that did not implement the fixes. Give it the task ledger, expected behaviors and candidate build, but require it to exercise the visible product instead of accepting source-level explanations.

1. Freeze and record one candidate source SHA. Build the exact standalone native and WASM artifacts from it. Do not mix screenshots or logs from other SHAs.
2. Have the independent reviewer execute the reported workflows from the UI: Subselection Delete/Backspace; path-node self/object snapping; Select cursor; Copy HTML versus Copy CSS; extension enable/disable; gradient editing; color popover compact/expanded; and contextual/global eyedropper.
3. Run a fresh visual sweep of the tool rail, dock panels, Properties inspector, menus, context menus, popovers, dialogs and status/error states. Inspect actual rectangles and interactions at the documented viewport/theme/scale matrix.
4. Verify each visible action against its label and status. Check empty, disabled, error, success, cancellation, keyboard/focus, undo/redo and persistence states. Attempt stale shortcuts/menu/command routes after a feature is disabled.
5. Inspect all 99 feature receipts. A row with source code but no required functional/visual evidence remains unverified. Identify misleading PASS labels, stale docs, inconsistent names and undocumented limitations.
6. Record every new issue as an atomic task with severity, exact SHA, reproduction, owner and proof. Feed findings back to the appropriate implementation phase; fix and rerun all affected workflows until the independent pass is clean.
7. Produce a final validation report with exact source/build SHAs, platforms, commands, screenshots, test outcomes, remaining blockers and the reason each blocker cannot be removed in this branch.

**Exit:** an independent reviewer passes every P0 workflow, no P0/P1 issue remains, visual evidence matches the candidate SHA, all 99 feature statuses are evidence-backed, and every remaining limitation is explicit. If the source changes after this pass, rerun the affected independent checks and final gates.

## Phase 10 — Release validation

Run the standalone app and root workspace gates, Windows/Linux native builds, wasm32 release build and real browser workflow. Run focused tests, complete app tests, strict Clippy, docs checks, security/dependency gates and applicable accessibility checks. Capture build-matched screenshots and test logs.

Required end-to-end flows:
- Create, edit, save, close and reopen FireCraft native files.
- Open and edit genuine CS6 files; export to Fireworks and reopen both directions.
- Edit points, delete points, snap node to center/object/guide/grid, undo/redo and save/reopen.
- Apply/reorder/toggle/remove every claimed filter and export.
- Create/change every claimed gradient kind, stops and alpha; save/reopen/export.
- Copy HTML/CSS for one object, multiple objects and a nested group; validate in browser.
- Enable/disable each extension and verify left Tools widget, dock panels, shortcuts and commands track state.
- Export SVG, PNG and all claimed target formats and compare results with canvas.

Do not merge or release on a red/unknown gate. Record exact SHA and mark remaining platform or Adobe blockers explicitly. Open a PR against main only after the independent validation and final release gates pass; merge only after review and all required CI checks are green.

## Definition of done

- Every reported defect is reproduced or marked NOT REPRODUCED against an exact build.
- Every user-facing UI surface has a completed visual/interaction audit; high-severity issues are fixed and have exact-SHA evidence.
- Expanded color picker geometry and contextual eyedropper workflows pass native and WASM end-to-end tests.
- An independent reviewer has completed the validation phase without relying on the implementer's source-level claims.
- P0 data-integrity and editing defects have tests and visual receipts.
- Native file support is independently demonstrated with real CS6 files in both directions.
- All advertised filters and gradient types have a truthful, tested support matrix.
- Copy HTML and Copy CSS produce the correct, validated output.
- Disabled extension-backed controls do not appear or execute.
- All 99 quality inventory rows are audited; unsupported/incomplete rows are labeled honestly.
- Full app/root tests, strict lints, security checks, platform builds and browser journeys pass or have explicit approved blockers.
- Documentation, roadmap, changelog and release notes reflect what is actually proven.
