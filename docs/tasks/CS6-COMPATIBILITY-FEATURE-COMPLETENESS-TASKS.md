# CS6 Compatibility and Feature Completeness — Atomic Task Ledger

**Branch:** work/cs6-compatibility-completeness-2026-12-21  
**Baseline:** da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba  
**Audit:** ../audits/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-AUDIT-2026-12-21.md  
**Plan:** ../planning/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-PLAN-2026-12-21.md

## Status policy

- [ ] NOT STARTED
- [~] IN PROGRESS
- [x] VERIFIED COMPLETE — code, tests and required evidence exist at the recorded SHA
- [!] BLOCKED — name the external prerequisite and evidence needed

Never mark complete from code presence alone. Update the proof column with commit SHA, commands, test names and evidence locations.

## Wave 0 — Baseline and ownership

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| CFC-000 | [ ] | — | Verify exact branch/base SHA, remotes, open PRs/issues, worktrees, existing branch work and clean-room constraints. Record immutable baseline and preserve all active work. |
| CFC-001 | [ ] | CFC-000 | Build source ownership map for app/, crates/, formats, document adapters, renderers, exporters, panels, commands, extension state and tests. Mark released GUI source of truth. |
| CFC-002 | [ ] | CFC-000 | Reconcile current audit/plan/status docs with docs/CS6-PARITY.md, docs/TASKS.md, docs/features/native-fireworks-interop.md, existing quality ledger and canonical-model migration plan. Mark stale statements, do not blindly merge duplicated tasks. |
| CFC-003 | [ ] | CFC-000 | Establish baseline app tests, root CI, clippy, formatting, docs links, WASM build and browser smoke result. Record exact commands and failures without fixing unrelated issues in this task. |
| CFC-004 | [ ] | CFC-001 | Inventory the existing 99-feature receipt matrix and map every feature to current source, tests, UI entry point, known limitation and required proof. |

## Wave 1 — P0 geometry, snapping and cursor

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| GEO-001 | [ ] | CFC-003 | Reproduce the supplied Delete Point failure on exact release build. Capture tool state, anchor selection, object geometry before/after, key event and undo state. |
| GEO-002 | [ ] | GEO-001 | Route Delete/Backspace under Subselection with valid selected_path_nodes to delete_point_from_selected_path. Do not fall through to object deletion when Subselection has no selected anchors. Preserve Pointer whole-object delete. |
| GEO-003 | [ ] | GEO-002 | Add key-dispatch tests for Delete and Backspace under Pointer, Subselection with one/multiple anchors, Subselection without selected anchors, text editing focus and modal focus. |
| GEO-004 | [ ] | GEO-002 | Test deletion of first/middle/last/multiple nodes, open/closed min counts, handles, nested groups, stale/out-of-range indices, undo/redo and save/reopen. Verify one undo record per operation. |
| GEO-005 | [ ] | GEO-002 | Route Path panel and canvas context menu delete-point actions through the same command and status/error semantics. |
| SNAP-001 | [ ] | CFC-001 | Inventory and specify candidate sources, toggle semantics, tolerance, priority, tie-breaking and Smart Guide visuals for every geometry gesture. |
| SNAP-002 | [ ] | SNAP-001 | Extract/reuse one deterministic document-space snap candidate/resolution path for object and path-node movement. Avoid two subtly different snap implementations. |
| SNAP-003 | [ ] | SNAP-002 | Add candidates for guides, grid, page edges/center, visible other-object bounds/centers, vertices, anchors and edge midpoints. Exclude moved selections and self-node. |
| SNAP-004 | [ ] | SNAP-003 | Add self-snap candidate for active path/object geometric center and supported non-active anchors. Prove a square corner can snap to its own center to create the screenshot's triangle. |
| SNAP-005 | [ ] | SNAP-003 | Fix independent snap toggles; center snap must work with guide snapping disabled, and object snap must work during node movement. |
| SNAP-006 | [ ] | SNAP-002 | Render Smart Guide indicators from the selected snap result; prove guide position and snapped coordinates agree. Test tie/no-target and snap release behavior. |
| SNAP-007 | [ ] | SNAP-004 | Add deterministic tests for zoom 0.25–8x, tolerance edges, grid, guide, center, object, self-anchor, transformed path, nested group and multi-node drags. |
| CUR-001 | [ ] | CFC-003 | Reproduce supplied cursor icon issue on current native and WASM builds; inventory actual hover/drag cursor state and expected state. |
| CUR-002 | [ ] | CUR-001 | Connect Select to the custom Pointer cursor on native and WASM; reconcile image and overlay routing with a single cursor-state decision. |
| CUR-003 | [ ] | CUR-002 | Verify hotspot, DPI/browser zoom, canvas offset, rulers, 2-Up/4-Up, pointer exit, focus loss, modal, tool switch and drag-release cleanup. Capture build-matched cursor screenshots. |

## Wave 2 — Native Fireworks PNG format

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| FW-001 | [ ] | CFC-001 | Read every current native format design/source doc and map actual parser/writer/adapters and canonical document types. List conflicting or stale sources of truth. |
| FW-002 | [ ] | FW-001 | Establish approved genuine CS6 sample inventory and fixture manifest: provenance, SHA-256, feature coverage, open/save direction and storage location. Coordinate missing samples through issue #289. |
| FW-003 | [ ] | FW-001 | Audit PNG/Fireworks chunk reader: bounds, length, ordering, CRC, unknown chunks, IDAT relationship, malformed/truncated/compressed payload handling and allocation limits. |
| FW-004 | [ ] | FW-003 | Audit Fireworks header/version fields and mkBF, mkTS, mkBS, mkBT, iTXt/FireCraft metadata and save ordering against genuine sample bytes and official PNG rules. |
| FW-005 | [ ] | FW-001 | Build a node dictionary with native tag, payload schema, source model field, parser, writer, unknown preservation, defaults and evidence. Include every known node, not just implemented nodes. |
| FW-006 | [ ] | FW-005 | Map pages, states, layers, object identity/order/visibility/locking, dimensions, background, metadata and unknown nodes in both directions. Add fixtures/tests. |
| FW-007 | [ ] | FW-005 | Map rect/ellipse/polygon/line/path geometry, multiple contours, holes, Bezier handles and transforms in both directions. Add geometry and native-byte tests. |
| FW-008 | [ ] | FW-005 | Map fills, strokes, textures/patterns, all gradient families, stops, alpha, interpolation and geometry. Preserve unsupported values without silent coercion. |
| FW-009 | [ ] | FW-005 | Map Live Filters including native type IDs, parameter payloads, stack order and enabled state. Preserve unsupported raw EFLv data. |
| FW-010 | [ ] | FW-005 | Map text runs, character styles, paragraph styles, font fallback, text-on-path and text geometry. Detect/record flattening rather than silently claiming lossless roundtrip. |
| FW-011 | [ ] | FW-005 | Map bitmap dimensions, pixel-size/display-size distinction, alpha, masks, color profile, symbols/instances, groups, slices, hotspots, behaviors and linked assets. |
| FW-012 | [ ] | FW-006 | Add independent golden fixture tests for no-op read/write, FireCraft edits, metadata freshness, unknown-node retention and deterministic repeated saves. |
| FW-013 | [ ] | FW-003 | Add malformed-input, fuzz/property and resource-limit tests for lengths, nesting, duplicate nodes, CRC, compression, numeric values and unsupported chunks. |
| FW-014 | [ ] | FW-002, FW-007, FW-008, FW-009, FW-010, FW-011 | Run genuine CS6 → FireCraft → CS6 roundtrip with screenshots, exact app SHA, fixture hashes, native tree diff and editability checks. |
| FW-015 | [ ] | FW-014 | Run FireCraft-created/edited → Fireworks CS6 open/edit/save → FireCraft reopen. Close or update issue #289 only from this evidence. |

## Wave 3 — Fireworks Live Filters

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| FIL-001 | [ ] | FW-005 | Build a verified CS6 Live Filter inventory from official manual, reference captures, native node dictionary and actual CS6 behavior. |
| FIL-002 | [ ] | FIL-001 | Crosswalk each CS6 filter to LiveEffect, native ID, UI menu, parameters, supported object types, renderer and exporter. Mark missing/partial/unsupported. |
| FIL-003 | [ ] | FIL-002 | Fix filter menu labels and action handlers so every enabled row produces the named effect or is explicitly disabled with reason. |
| FIL-004 | [ ] | FIL-002 | Standardize compact filter rows: toggle, name, summary, parameter disclosure, color well, reorder and remove. |
| FIL-005 | [ ] | FIL-004 | Route parameter/toggle/reorder/remove through one undoable command seam; prevent redundant undo snapshots and dirty-state changes for no-op values. |
| FIL-006 | [ ] | FIL-002 | Implement missing native filter decoding/encoding or preserve unknown payloads explicitly. Do not discard unknown parameter data. |
| FIL-007 | [ ] | FIL-002 | Implement missing vector, bitmap and text renderer paths one filter at a time with deterministic output tests. |
| FIL-008 | [ ] | FIL-007 | Verify effect order, zoom, clipping, alpha, blend, transforms, nested groups, undo/redo and cancellation. |
| FIL-009 | [ ] | FIL-007 | Verify canvas/SVG/HTML/PNG export parity and define explicit unsupported exporter fallbacks. |
| FIL-010 | [ ] | FIL-001–FIL-009 | Produce filter support matrix with functional and visual receipts for every CS6 catalog entry and every FireCraft extra. |

## Wave 4 — Gradients and ColorZilla-inspired workflow

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| GRA-001 | [ ] | CFC-001 | Correct docs/features/gradients.md to match current source; identify every kind as verified, approximate, partial or unsupported. |
| GRA-002 | [ ] | GRA-001, FW-008 | Test all 14 current GradientKind samplers, invalid/degenerate axes, stop ordering, color/opacity independence, alpha interpolation, reverse and bounds/transforms. |
| GRA-003 | [ ] | GRA-002 | Verify the same gradient sampler/model feeds editor render, PNG export, SVG/CSS export and native serialization where supported. |
| GRA-004 | [ ] | GRA-001 | Design a searchable, categorized, compact preset browser with visual swatches, hover preview, favorites/recent and clear group labels. |
| GRA-005 | [ ] | GRA-004 | Add original, FireCraft-authored preset groups (basics, UI, metals, nature, effects, transparency and legacy web). Record data provenance and license. |
| GRA-006 | [ ] | GRA-005 | Add save/rename/duplicate/delete/restore-default user presets with versioned persistence and corruption-safe migration. |
| GRA-007 | [ ] | GRA-002 | Add CSS linear/radial gradient import for multi-stop color/alpha syntax, robust parsing and clear unsupported-syntax diagnostics. |
| GRA-008 | [ ] | GRA-003 | Add CSS gradient export with direction/position, alpha, configurable color formats and explicit fallbacks for non-CSS Fireworks gradient families. |
| GRA-009 | [ ] | GRA-002 | Add HSL adjustment, reverse, orientation/direction controls and single undoable transformations. |
| GRA-010 | [ ] | GRA-002 | Add optional image-gradient sampling with local file only, bounded dimensions, transparency preservation, preview and user confirmation. |
| GRA-011 | [ ] | GRA-006 | Add preset and import/export tests, screenshots, keyboard/focus and high-DPI checks; update guide and release notes. |

## Wave 5 — Element HTML/CSS extraction

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| WEB-001 | [ ] | CFC-001 | Trace Copy HTML Code through menu, shortcut, context menu and command registry. Correct the existing CSS-only dispatch mismatch. |
| WEB-002 | [ ] | WEB-001 | Define selected-element serialization contract for one object, multi-selection, groups and nested groups. |
| WEB-003 | [ ] | WEB-002 | Implement valid HTML markup with proper escaping, deterministic unique names and stable wrapper structure. |
| WEB-004 | [ ] | WEB-002 | Expand CSS generation for geometry, solid/gradient fills, strokes, typography, opacity, supported effects and asset references. |
| WEB-005 | [ ] | WEB-003, WEB-004 | Add separate Copy HTML and Copy CSS menu/context actions and consistent shortcuts/command names. |
| WEB-006 | [ ] | WEB-003, WEB-004 | Add unsupported-feature warnings/fallback manifest; never silently omit unsupported visual semantics. |
| WEB-007 | [ ] | WEB-005 | Add tests for Unicode, escaping, hostile names, duplicate names, groups, multi-selection, empty selection, clipboard errors and parse validity. |
| WEB-008 | [ ] | WEB-007 | Run browser visual comparison of copied snippets against source canvas for supported object types and effects. |

## Wave 6 — Extension-aware Tools widget

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| EXT-001 | [ ] | CFC-001 | Inventory each control in the Tools widget's Code and AI sections and map it to an extension provider or classify it as core UI. |
| EXT-002 | [ ] | EXT-001 | Add explicit provider mapping for Notebook, Markdown Editor, AI Chat, Memory, AI Image Tools and Terminal. Register a disabled-by-default core.markdown entry if Markdown remains a bundled extension. |
| EXT-003 | [ ] | EXT-002 | Render provider-backed buttons only when provider is installed, enabled and available. Disabled controls must be absent, not greyed out. |
| EXT-004 | [ ] | EXT-003 | Remove automatic set_extension_enabled(true) behavior from button clicks. Explicit enablement remains in Extensions Manager or install workflow. |
| EXT-005 | [ ] | EXT-003 | On disable/uninstall, close dependent split/dock panels and flyouts, clear stale active controls and restore a valid core tool/focus state. |
| EXT-006 | [ ] | EXT-003 | Gate keyboard shortcuts, context menus, menus, command palette and MCP/scripting actions with the same provider authority. |
| EXT-007 | [ ] | EXT-003 | Test fresh defaults (no extension buttons visible), explicit enable (buttons appear), disable (buttons disappear), restart/persistence, stale actions and unsupported platforms. |

## Wave 7 — GUI/UX, visual consistency and interaction polish

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| UIX-001 | [ ] | CFC-001 | Inventory every shipped `app/` UI surface and map its source owner, reusable component, model/command target, current tests and evidence. Do not use `crates/app` as the released GUI source of truth. |
| UIX-002 | [ ] | UIX-001 | Capture a fresh visual baseline for chrome, tools, docks, panels, Properties, menus, dialogs, context menus, popovers and status/error states. Record exact SHA, build, platform, viewport, scale and theme. |
| UIX-003 | [ ] | UIX-001 | Audit the visible-control contract for each surface: label/icon/tooltip/shortcut, actual action, enablement, model target, status/error, undo/dirty-state, persistence, focus and accessibility. Turn each mismatch into an atomic task. |
| UIX-004 | [ ] | UIX-002 | Audit popovers, menus, tooltips, dropdowns and floating windows for actual geometry, anchor, viewport clamp, z-order, scroll, Escape/outside-click, focus return, resize and dock movement. Add reusable geometry/interaction regressions. |
| UIX-005 | [ ] | UIX-004 | Reproduce and fix CFC-COLOR in `cs6_color_button`: size from measured or explicitly constrained content; keep compact/expanded states anchored and inside the viewport; add a bounded scroll/compact fallback; test all call sites and four viewport edges. |
| UIX-006 | [ ] | UIX-005 | Add a contextual Pick from Canvas action to supported color wells using the existing `Tool::Picker` sampling path. Preserve the exact target field, previous tool/focus and Escape/cancel behavior; do not create a second eyedropper implementation. |
| UIX-007 | [ ] | UIX-006 | Verify global eyedropper visibility/discoverability, I shortcut, Shift-to-Stroke, sampled preview, bitmap/vector/composited samples, alpha policy, native/WASM and rail compact/scroll states. Preserve existing tests and semantics. |
| UIX-008 | [ ] | UIX-003 | Audit every reusable color control and its workflow: palette, HEX, RGB, HSV/RGBA, alpha, transparency, copy, gradients/stops, filter colors, matte and any additional color wells. Verify bound target, dirty/history and persistence. |
| UIX-009 | [ ] | UIX-003 | Compare typography, spacing, density, alignment, icons, borders, radii and all interactive states with `docs/DESIGN.md`. Fix inconsistency without creating a competing design system or broad aesthetic rewrite. |
| UIX-010 | [ ] | UIX-002, UIX-004, UIX-009 | Run representative pairwise viewport/theme/scale/platform/input checks. Include small/common/large viewport, compact/default docks, dark/light/system/custom themes, native/WASM, elevated DPI/browser zoom and keyboard-only workflows. |
| UIX-011 | [ ] | UIX-005–UIX-010 | Add build-matched screenshots and UI harness/E2E regressions for every changed workflow. Verify before/after captures use recorded environment metadata and the exact tested SHA. |
| UIX-012 | [ ] | UIX-001–UIX-011 | Close the UI survey: every finding is fixed, explicitly deferred with rationale, or tracked with an owner/severity; no P0/P1 visual or interaction issue remains. |

| UIX-013 | [ ] | UIX-001, UIX-002 | Retain the all-panels-open screenshot as a component inventory. Create one review record per individual panel/window/dialog; do not treat the intentionally open panel count or workspace arrangement as a defect. |
| UIX-014 | [ ] | UIX-013 | Inspect every registered panel and tab individually. Record renderer, purpose, visible controls, empty/populated/disabled/error states, shared chrome, current visual issues and regression coverage. |
| UIX-015 | [ ] | UIX-013, UIX-014 | Polish individual panel/window header chrome: title hierarchy, collapse/close/float/pin/overflow controls, icon alignment, hover/focus/pressed states and useful hit targets. Preserve existing functionality. |
| UIX-016 | [ ] | UIX-014, UIX-015 | Polish panel tabs and body presentation: active-tab visibility, label clarity, internal grouping, label/value alignment, field widths, row/section spacing, typography, borders, padding and scroll behavior. Follow `docs/DESIGN.md`; preserve compact professional density. |
| UIX-017 | [ ] | UIX-014–UIX-016 | Check docked and floating instances of each affected panel for consistent component design and content behavior. Do not redesign workspace modes, overall window arrangement, docking, grouping or floating mechanics; only fix component-level regressions. |
| UIX-018 | [ ] | UIX-013, UIX-014 | Audit bottom Properties tabs and dynamic states: no selection/document; single vector/path/text/bitmap/group/symbol/slice/hotspot; multi-selection aggregate controls; tool-specific controls; and enabled extension tabs. Verify the multi-selection count across layers, mixed values, selection/tool transitions, stale-value prevention, correct edit targets, undo and persistence. |
| UIX-019 | [ ] | UIX-014, UIX-015, UIX-016 | Polish the individual utility panels (Info, URL, Behaviors, Auto Shape Properties, CSS, libraries, color, swatches, layers, history and others) with purpose-specific hierarchy and shared chrome; do not force identical content layouts. |
| UIX-020 | [ ] | UIX-013 | Audit each dialog/popup window individually, including Find and Replace text/color modes: header, form grouping, label/input alignment, field sizing, result/error feedback, action hierarchy, keyboard/focus/cancel and content fit. Use content-appropriate dimensions. |
| UIX-021 | [ ] | UIX-014–UIX-020 | Capture close-up, build-matched screenshots for each panel family and all important dynamic Properties states at readable scale. Include exact SHA, platform, viewport, scale/zoom, theme, active tab, selection and tool context. Keep one full-panel overview as a cross-component reference. |
| UIX-022 | [ ] | UIX-017–UIX-021 | Have an independent reviewer inspect each individual panel/window/dialog and repeat dynamic Properties transitions. Resolve P0/P1 component-level issues; explicitly track remaining refinements. Preserve the working workspace modes and arrangement. |

## Wave 8 — Complete audit, evidence and technical validation

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| QA-001 | [ ] | CFC-004 | Audit every menu, submenu, context menu, shortcut and command for label/action/enablement/status/undo agreement. |
| QA-002 | [ ] | CFC-004 | Audit every tool, flyout, property and panel for live model effects, keyboard accessibility, disabled states and undo/persistence. |
| QA-003 | [ ] | CFC-004 | Audit every importer/exporter for supported features, roundtrip fidelity, visual parity and honest failure messages. |
| QA-004 | [ ] | QA-001–QA-003 | Audit duplication, redundant data paths, dead code, stale comments/docs, oversized source modules, dependencies and API ownership. Refactor only with tests. |
| QA-005 | [ ] | QA-001–QA-004 | Test large documents, large bitmaps, deep groups, many filters/stops, long undo stacks, browser responsiveness and memory limits. |
| QA-006 | [ ] | QA-001–QA-004 | Run accessibility checks for keyboard/focus, accessible names, target size, contrast, zoom and screen reader behavior. |
| QA-007 | [ ] | QA-001–QA-006, UIX-001–UIX-012 | Complete source-backed 99-feature matrix with functional and visual receipts; no unsupported row may be marked PASS. |
| QA-008 | [ ] | all P0/P1 | Run Linux/Windows native checks, wasm32 release build and browser E2E; verify supported platform/zoom/DPI combinations. |
| QA-009 | [ ] | all implementation tasks | Run app tests, root xtask CI, strict Clippy, format, docs link checks, security/dependency and artifact checks at one immutable SHA. |
| QA-010 | [ ] | QA-007–QA-009 | Update CS6 parity, feature guides, docs index, roadmap, changelog, known limitations and release notes to match evidence. |

## Wave 9 — Independent validation and defect sweep

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| VLD-001 | [ ] | All implementation tasks in Waves 1–7 and QA-001–QA-010 | Freeze one candidate SHA and build matching native/WASM artifacts. Record exact commands, environment and source provenance. |
| VLD-002 | [ ] | VLD-001 | Assign a fresh reviewer/session that did not implement the fixes. Execute every P0 workflow from the visible UI without accepting source-only claims as proof. |
| VLD-003 | [ ] | VLD-002 | Independently run all reported workflows: anchor deletion, path-node snapping, cursor, HTML/CSS copy, extension state, gradients, color-picker geometry and contextual/global eyedropper. |
| VLD-004 | [ ] | VLD-002 | Independently inspect the tool rail, docks, Properties, menus, popovers, dialogs and status/error states across the documented viewport/theme/scale matrix. |
| VLD-005 | [ ] | VLD-003, VLD-004 | Review all 99 feature receipts and the CS6 parity matrix. Reject PASS claims without current source, functional proof and required visual/native evidence. |
| VLD-006 | [ ] | VLD-003–VLD-005 | Convert all newly found issues into tasks; resolve all P0/P1 findings and rerun affected flows. Any source change invalidates affected evidence and requires a rerun. |
| VLD-007 | [ ] | VLD-006 | Publish a final independent validation receipt: exact SHA, builds, platforms, commands, workflows, screenshot paths, pass/fail/blockers and known limitations. No P0/P1 issue may remain open. |

## Wave 10 — Final release validation and PR

| ID | Status | Depends on | Atomic deliverable and acceptance |
|---|---|---|---|
| REL-001 | [ ] | VLD-007 | Freeze the post-validation source SHA. Confirm the branch contains only intended work, all worktrees/branches are preserved, and the evidence manifest points to this exact SHA. |
| REL-002 | [ ] | REL-001 | Run final standalone app tests, strict Clippy, formatting, root `xtask ci`, docs/link checks, security/dependency checks and artifact validation at the frozen SHA. |
| REL-003 | [ ] | REL-001 | Run final Linux/Windows native builds, wasm32 release build and real-browser E2E. Record unsupported platform access as BLOCKED rather than inferred PASS. |
| REL-004 | [ ] | REL-002, REL-003 | Reconcile the CS6 parity matrix, all 99 feature receipts, guides, roadmap, task ledger, changelog, release notes and known limitations with actual evidence. Keep genuine Fireworks CS6 validation explicitly PASS or BLOCKED under #289. |
| REL-005 | [ ] | REL-004 | Open the PR against main only after every required gate is green or an explicitly approved external blocker is documented. Resolve review and CI findings; merge only after required checks pass. |

## Current initial defect state

| Finding | Initial status | Source basis |
|---|---|---|
| Delete key removes object in Subselection | CONFIRMED | shortcuts dispatch Shortcut::Delete to edit.delete; anchor method exists separately |
| Path-node object/center snap missing | CONFIRMED | MoveNode uses snap_pos; snap_pos lacks object candidates and nests canvas center under guides |
| Select custom Pointer absent from active route | CONFIRMED | cursor overlay implements Pointer; Select branch sets Default |
| Copy HTML action copies CSS | CONFIRMED | menu action calls copy_selected_css |
| Extension rail buttons ignore enabled state | CONFIRMED | Notebook/Markdown/AI rows render unconditionally; handlers auto-enable selected IDs |
| Gradient guide stale | CONFIRMED | source has kinds/multi-stops; guide describes old two-stop limitation |
| Adobe CS6 two-way compatibility | NOT ASSESSED / EXTERNAL GATE OPEN | issue #289 remains open; current docs explicitly say external verification pending |
| Expanded color picker geometry | VISUAL-OBSERVED / BUILD ID UNKNOWN | supplied compact/expanded screenshots plus hard-coded 274/430px placement estimate in app/src/panels/mod.rs |
| Contextual eyedropper | SOURCE-CONFIRMED discoverability gap | global Tool::Picker exists and is tested; color popover has no direct Pick from Canvas action |

## Proof log

Append one line per completed task with:
- Task ID and status.
- Commit SHA.
- Focused regression test names.
- Full gate command/result.
- UI screenshot/evidence paths and build SHA. For visual work include viewport, theme, DPI/browser zoom and interaction state.
- External Fireworks version and sample manifest when applicable.
- Remaining limitation and owner.

