# UI Interaction and Visual Quality Audit

**Audit date:** 2026-12-21  
**Scope:** shipped standalone GUI and WASM editor in `app/`; shared `crates/` code only where the behavior is genuinely shared.  
**Parent workstream:** [CS6 compatibility and feature completeness](CS6-COMPATIBILITY-FEATURE-COMPLETENESS-AUDIT-2026-12-21.md)  
**Design authority:** [DESIGN.md](../DESIGN.md). The existing design-refactor and 99-feature quality programs remain authoritative; this audit adds execution and validation requirements rather than creating a second design system.

## Purpose

This pass adds the visual and interaction checks missing from a source-only feature audit. A control is not finished because it compiles, has a callback, or passes a unit test. The rendered interface must be discoverable, correctly positioned, visually coherent, usable at supported viewport sizes, and connected to the behavior its label promises.

The agent must proactively inspect the complete user workflow and record defects without waiting for user reports. Every new finding becomes an atomic ledger task, is fixed or explicitly blocked, and is retested on the exact resulting build.

## Evidence limitations

Two user-provided screenshots show the reusable color popover in its compact and expanded states. They demonstrate an unexpectedly large vertical expansion when the color-wheel control is toggled. The screenshots do not include the application version, platform, viewport metadata, or source SHA. Record this as **VISUAL-OBSERVED / BUILD ID UNKNOWN** until reproduced against an identified build. The screenshots are review evidence supplied in the conversation; their image files are not copied into the public repository.

## Source-backed findings

### UIX-COLOR — Expanded color picker has incorrect popup geometry

**Status:** VISUAL-OBSERVED; source-supported cause; exact-build reproduction pending.

Source: `app/src/panels/mod.rs::cs6_color_button`.

The swatch popover calculates its placement using fixed nominal heights (`274px` compact and `430px` expanded) before the popup content is rendered. The expanded branch subsequently adds egui's full `color_picker_color32` widget after the palette, preview, HEX/RGB and opacity controls. The placement calculation does not constrain the actual rendered content to the remaining viewport height or provide an explicit bounded internal scroll region. The supplied expanded screenshot shows the resulting excessive vertical footprint.

Required result:

- The expanded picker remains visually attached to its triggering swatch and has a stable, intentional size.
- Its actual rendered bounds, not a guessed constant, determine above/below placement.
- The full popup remains inside the usable application content viewport. When it cannot fit, use a bounded, usable internal scroll region or a deliberate compact/advanced presentation; do not clip fields or grow beyond the viewport.
- Toggling compact/expanded mode must not cause a large jump, overlap unrelated controls, detach from its trigger, or leave the popup partly off-screen.
- Reposition correctly after window resize, dock resize/re-dock, scroll, viewport edge changes, browser zoom and display scaling.
- Preserve palette, HEX, RGB, alpha, transparency, copy, hover preview and keyboard behavior.
- Test all reusable color-well contexts, not only one properties-panel instance.

### UIX-EYE — Eyedropper exists, but is not integrated into the color popover

**Status:** SOURCE-CONFIRMED discoverability/workflow gap; verify its visibility on the current rendered build.

The shipped `app/` source already defines `Tool::Picker`. It is present in the Colors group in `app/src/panels/tools.rs` with the label/tooltip “Color Picker / Eyedropper (I)”; `app/src/layout/shortcuts.rs` maps `I` to it; `app/src/canvas.rs` previews the sampled color and shows “Shift = Stroke”; and `app/src/app/tests/bitmaps.rs` covers bitmap sampling into Fill and Shift-to-Stroke. Therefore, do not report the eyedropper implementation as wholly absent.

The supplied color-picker screenshots do not show a direct “pick from canvas” action in the popover. A user editing a particular color must discover and switch to a separate tool, and the source review has not established a contextual picker action for every color-well target. The tool may also be difficult to discover when the Colors group is below the visible tool-rail fold.

Required result:

- Keep one authoritative sampling implementation; do not add a competing eyedropper algorithm.
- Expose an accessible, clearly labelled **Pick from Canvas** action in color-picker contexts where the target color can be updated safely.
- Preserve the exact target context (for example, the specific fill, stroke, gradient stop, filter color or matte field) rather than silently changing a different global color.
- If a context cannot be sampled safely, omit the action or state the limitation; do not silently redirect the sampled color.
- Enter sampling mode without losing the open document state; Escape/cancel restores the prior tool and focus; successful sampling returns to the prior editing context.
- Preserve existing global Picker behavior, including Fill versus Shift-to-Stroke, sampling preview and keyboard shortcut.
- Verify the tool is actually visible/discoverable in the rendered rail at normal and compact heights, and that its tooltip, icon, shortcut, cursor and status text agree.

## Workspace/panel screenshot interpretation

A later user-provided 2048 × 735 desktop capture shows the workspace with all intended windows/panels deliberately opened for review. This is intentional test setup, not evidence that panel count or information density is inherently wrong.

**Do not hide panels, collapse the workspace, reduce the available controls, or force unrelated panels together to make the screenshot less dense.** The follow-up [Workspace, Panel, Floating Window and Dialog Polish Audit](WORKSPACE-PANEL-WINDOW-DIALOG-POLISH-AUDIT-2026-12-21.md) defines the correct scope: inspect window placement, size, grouping, alignment, spacing, chrome, title bars, tab affordances, content layout, dialog proportions and behavior while retaining the full panel set.

The full visible workspace must remain a first-class review state. The user asked for better positioning and spacing, not fewer panels. Distinguish intentional open-window arrangements from actual overlap, clipping, misalignment or poor hierarchy.

## Required product-wide audit

Inspect the live application, not only source code. The audit covers every visible and interactive surface in the shipped `app/` tree:

| Surface | Required review |
|---|---|
| Application chrome | Menus, toolbar, document tabs, status bar, canvas controls and workspace layout |
| Tool rail | Tool presence, grouping, flyout behavior, selected/hover/focus states, labels, shortcuts, scroll visibility and compact mode |
| Panels and docks | Headers, tabs, selection rows, resize/collapse, empty/loading/disabled states, scroll ownership and dock/floating layouts |
| Properties inspector | Every control, numeric field, color well, picker, selector, enablement rule, undo behavior and live model update |
| Popovers and menus | Anchor, size, placement, viewport clamping, z-order, outside click, Escape, focus return, scrolling and resize behavior |
| Dialogs and workflows | Initial state, validation, error/success feedback, Cancel, keyboard navigation, persistence and destructive-action confirmation |
| Canvas interactions | Cursors, handles, guides, hit targets, selection feedback, hover previews, drag lifecycle, pan/zoom and focus loss |
| Color and gradient workflows | Swatches, HEX/RGB/HSV/RGBA, alpha/transparency, eyedropper, gradients/stops, presets, reverse, copy and undo |
| Import/export and clipboard | Progress, disabled states, file errors, unsupported-feature warnings, output correctness and user-visible completion status |
| Extensions | Enabled state, discoverability, availability, disable/uninstall cleanup and stale command paths |

For every user-facing control, check the complete contract:

1. Its visible name, icon, tooltip, shortcut and documentation describe the same action.
2. The enabled/disabled/hidden state reflects actual prerequisites and platform support.
3. Activation changes the intended model value or performs the advertised action.
4. No-op, success and failure are distinguishable; errors are visible and actionable.
5. Undo/redo, dirty-state, Cancel and persistence behavior are correct.
6. Keyboard focus, accessible name, hit target and pointer/cursor feedback are usable.
7. The result remains correct after save/reopen and in applicable exports.

## Visual quality criteria

Use the existing [DESIGN.md](../DESIGN.md) as the single design-token and component authority. Do not invent parallel palettes, typography scales or component rules.

- Preserve the dense, professional Fireworks-inspired workspace and keep the canvas dominant.
- Align labels, controls, repeated columns, panel headers, tabs and numeric values.
- Use consistent spacing, control heights, borders, radii, icon treatment and typography.
- Keep list rows compact and line-selectable where appropriate; avoid redundant subtitle rows, excess padding and decorative separators that do not improve scanning.
- Make active, selected, hover, focus, pressed, disabled, warning and error states visually distinct and semantically correct.
- Ensure icon-only actions have useful accessible names and tooltips.
- Avoid clipped text, controls that expand unexpectedly, unexplained blank space, inconsistent popover sizes, overlapping hit targets and scroll traps.
- Preserve platform-native behavior where it improves accessibility or usability. Do not force web-specific component conventions into egui.
- Do not restyle components merely for novelty. Fix inconsistencies and workflow friction with the smallest coherent change.

## Visual and interaction test matrix

Use representative pairwise coverage instead of attempting every possible combination. Record the actual supported range and never claim an untested combination.

| Dimension | Minimum coverage |
|---|---|
| Build | Exact commit SHA and release/debug profile for every evidence set |
| Platform | Linux native, Windows native and supported WASM browsers; record unavailable environments as BLOCKED |
| Viewport | Smallest supported editor viewport, common desktop viewport and large desktop viewport |
| Scaling | 100% and at least one elevated OS DPI/display scale; WASM at 100% and elevated browser zoom |
| Theme | Dark, light, system and custom theme where enabled |
| Dock state | Default layout, compact/narrow rail, resized panels, floating panel and docked panel |
| Popup anchor | Near each viewport edge, near top/bottom, after window resize and after dock resize |
| Input | Mouse, keyboard-only, focus change, Escape, outside click and pointer leaving the canvas |
| State | Empty document, representative document, selected object, multi-selection, nested group and disabled/unavailable feature |

At minimum, every reusable popup/overlay component must be exercised in compact and expanded states with its trigger near all four viewport edges. Test its true rendered rectangle, not just its intended size.

## Color picker acceptance workflow

Run this full workflow against each supported color-well context:

1. Open the color well and capture compact mode.
2. Select a palette cell and verify the preview and bound model value.
3. Enter HEX and RGB values, copy the value, and verify validation and clipboard feedback.
4. Change alpha/transparency and verify checkerboard, preview and stored alpha.
5. Toggle the full HSV/RGBA selector on and off repeatedly. Confirm stable anchoring and correct geometry.
6. Resize the app, resize/re-dock the parent panel, and repeat with the trigger near the top, bottom, left and right viewport edges.
7. Activate Pick from Canvas, sample a bitmap and vector/composited color, and verify the intended target field.
8. Hold Shift where the global Picker contract specifies stroke sampling; verify the existing behavior remains unchanged.
9. Cancel with Escape and verify the prior tool/focus/target is restored.
10. Undo/redo where the operation is document-affecting; verify normal color-field edits do not create spurious document history.
11. Save/reopen and verify the final color and alpha values.
12. Repeat in native and WASM builds and in dark/light themes.

Acceptance: no unexpected expansion, clipping, off-screen controls, loss of context, wrong-target sampling or unexplained tool switching. The eyedropper action is discoverable without relying on a user to know the `I` shortcut.

## Evidence protocol

Each visual finding and fix must have:

- Finding/task ID and severity.
- Exact source commit SHA, app version and build profile.
- Platform, browser/runtime, viewport, DPI/display scale, browser zoom and theme.
- Reproduction steps and expected versus actual result.
- Before/after screenshots captured from the stated builds.
- Related UI harness/E2E test and focused unit/regression test names.
- Results for the affected workflow and any adjacent regression surface.
- Remaining limitations or external blockers.

Never compare screenshots from different builds as though they were one build. A screenshot proves only the visible state it captures. A source reference or passing unit test does not prove the interaction is usable.

## Autonomous defect loop

1. Inspect every surface in the audit scope and record findings before large-scale restyling.
2. Give each finding a stable ID, severity, source path, reproduction and expected behavior.
3. Add an atomic task and a focused failing regression before fixing the behavior where practical.
4. Fix the smallest coherent surface; preserve shared command/model/undo authority.
5. Run focused tests, then the full impacted interaction workflow.
6. Capture before/after evidence against exact SHAs and update the audit/task ledger.
7. Have an independent reviewer repeat the user workflow without relying on the implementer's source-level explanation.
8. Feed every newly found issue back into the ledger and repeat. Do not leave obvious layout, discoverability or interaction problems for the user to discover.

## Exit criteria

- Every UI surface in scope has a source owner, visual evidence and a completed contract review or a named blocker.
- The color popover passes the complete workflow and the eyedropper is directly discoverable in the relevant contexts.
- No P0/P1 visual or interaction defect remains open.
- Every P2/P3 finding is fixed, explicitly deferred with rationale, or linked to a tracked issue.
- Native and WASM screenshots match the exact tested build and cover the supported platform/viewport/theme matrix.
- A reviewer who did not implement the changes independently passes the core workflows.
- The existing design guide and feature documentation match the final, evidenced behavior.
