> **Planning snapshot — not current branch status.** This document preserves design direction and historical context from the original UI workstream. Its branch SHA, commit count, CI findings, and worktree assumptions are historical. The active multi-agent integration is [PR #288](https://github.com/aliasfoxkde/FireCraft/pull/288); inspect the live branch/worktree state before assigning or creating work. Use the current [consolidation audit](../audits/CONSOLIDATION-AUDIT-2026-12-18.md) and [task ledger](../TASKS.md) for present status.
>
> Before/after evidence must keep viewport dimensions, theme, document/content, selected objects, and interaction state comparable. The captures may come from different builds; record the exact build SHA, platform, and dimensions separately for each image, and state what changed between builds. Never label cross-build screenshots as same-build proof.

# FireCraft — UI Craft, Compact Widgets, Smart Shapes & Production Readiness

**Repository:** `aliasfoxkde/FireCraft`\
**Application:** `app/`\
**Current main:** `532a98ef8a815b3a09e8c281ad563633ee84f303`\
**Existing work branch:** `work/ui-craft-consistency`\
**Current work-branch HEAD:** `f1dfb243d1a160c5049f3ea593086a2f7bf98b1d`\
**Application version:** `0.4.5`\
**Branch state:** 14 commits ahead of main, no PR currently opened.

## Objective

Bring the existing FireCraft interface to a consistently professional, polished state while preserving its Adobe Fireworks CS6-inspired identity.

This is an evidence-led refinement and production-readiness workstream, not a redesign.

The guiding principle is:

**Reduce unnecessary interface chrome and wasted space while preserving functionality, discoverability, information density, and professional visual quality.**

The application should feel like a carefully designed graphics editor, not a generic SaaS dashboard or a collection of oversized widgets.

Prioritize:

1. Reproducing and resolving actual application bugs.
2. Streamlining properties, lists, filter stacks, panels, and other widgets.
3. Improving smart-shape editing and geometry controls.
4. Making panel organization and workspace behavior coherent.
5. Establishing consistent visual and interaction rules.
6. Completing functional, visual, and platform verification.

## 1. Branch and worktree strategy

### Reuse the existing workstream

Continue from `work/ui-craft-consistency`.

Do not create another overlapping branch such as `work/ui-shapes-fit-finish-2026-12` unless the owner explicitly decides to split work into independent branches.

The existing branch already contains useful groundwork:

- `DESIGN.md`
- `docs/planning/DESIGN_REFACTOR_PLAN.md`
- `docs/tasks/DESIGN-REFACTOR-FOLLOWUPS.md`
- `docs/planning/REPOSITORY_QUALITY_PROGRAM.md`
- `docs/tasks/REPOSITORY-QUALITY-TASKS.md`
- Project-local UI skills and design tooling.
- UI selection/transform improvements.
- Accessibility and test-harness fixes.
- Visual evidence and quality receipts.

Continue these documents and ledgers. Do not create competing design systems, quality programs, or task authorities.

### Initial branch verification

Before changing anything:

1. Inspect the local repository, all worktrees, the branch, remotes, and uncommitted changes.
2. Confirm that the local branch corresponds to remote HEAD `f1dfb243d1a160c5049f3ea593086a2f7bf98b1d`.
3. Verify that the branch still has the expected main ancestry.
4. Preserve all existing commits and user changes.
5. Inspect outstanding PR #280 and its two unresolved review findings before changing dock behavior.
6. Reconcile PR #279 and PR #281 with existing work.

Never reset, clean, overwrite, or rebase user work without first understanding its state.

### Existing quality gate

The branch currently has an unresolved repository-wide Aegis/CI gate.

The recorded GitHub run has successful change classification, formatting, and WASM jobs, but the overall gate fails during `xtask ci-no-fmt` at the Aegis scan.

The quality program documents the broader findings and required adjudication. Do not bypass the security gate, re-bless findings blindly, or describe the branch as fully CI-green.

The app's recorded local verification and the GitHub workflow result must remain separate evidence.

## 2. Design direction — preserve Fireworks' character

Use the following as authoritative visual references:

- The user's supplied FireCraft dark-theme application screenshot.
- The supplied Adobe Fireworks CS6 all-panels screenshot.
- The supplied compact live-filter screenshot.
- Existing `DESIGN.md` and the current FireCraft theme implementation.

The generated assistant mockup from the earlier iteration is **not an implementation specification or visual target**. Do not use its styling, component proportions, or invented layout as the basis of the implementation.

### Desired characteristics

- Compact, professional desktop-editor controls.
- Dense but readable information hierarchy.
- Crisp surfaces and restrained borders.
- Consistent alignment and spacing.
- Small, useful icons with consistent optical weight.
- Subtle selection and focus indicators.
- Minimal redundant labels, separators, and containers.
- Controls that use available space intelligently.
- Clear contextual interactions without permanently displaying every action.

Keep the central canvas prominent and preserve the general Fireworks workbench arrangement.

### Explicitly avoid

- Generic SaaS dashboard styling.
- Oversized cards or nested card containers.
- Excessive rounded corners.
- Large modern pill controls.
- Childlike or playful icon treatments.
- Emoji or arbitrary Unicode symbols as substitutes for application icons.
- Gratuitous shadows, glows, gradients, and decorative effects.
- Oversized typography.
- Excessive whitespace that compromises editing density.
- Removing labels or functions merely to make a screenshot look cleaner.

Use the established FireCraft graphite theme and existing icon infrastructure. Preserve the distinction between FireCraft brand amber, selection blue, and semantic status colors.

Do not import React, Tailwind, Radix, or other web-specific component conventions into the Rust/egui application.

## 3. FC-WIDGET-001 — Compact live-filter stack

**Priority: P1 — first concrete widget-refinement target.**

Relevant implementation:

`app/src/panels/properties.rs`

The current implementation uses:

- A fixed `FILTER_BOX_W` of 242 px.
- A filter list maximum height of 66 px.
- A 14×18 px drag-grip allocation on each row.
- A checkbox with the effect label.
- A permanent remove (`×`) control.
- A permanent settings (`⚙`) menu on each row.
- A separate recessed container around the list.

This is functional groundwork, but the layout is unnecessarily constrained and exposes too many individual controls on every row.

### A. Header

Keep the filter header compact and on one line.

It should provide:

- A clearly identifiable Filters label.
- A single Add (`+`) action that exposes the available filter categories.
- A compact stack-level overflow/options menu.

Do not introduce a second header row for actions that can fit into the existing header.

Preserve all currently supported filter categories and stack-wide operations.

### B. Individual filter rows

Each effect must occupy one compact line.

Recommended structure:

`[enabled]  Effect Name`

The selected state should be indicated on the complete row, not only by the checkbox.

Requirements:

- Clicking the label or unused row area selects the entire effect.
- Clicking the enable checkbox toggles only enabled state.
- The row has a restrained selected background.
- Hover feedback is subtle.
- Disabled effects remain visible but visually muted.
- The full effect name remains readable.
- Effect descriptions belong in tooltips or contextual details, not a permanently allocated second row.
- Remove redundant nested frames and per-row decoration.

Do not retain a permanent settings gear and remove X on every effect row.

The row itself should be the primary interaction surface.

### C. Contextual interaction

Right-clicking anywhere on a filter row must select that effect and display its context menu.

Provide applicable actions:

- Edit Settings.
- Enable / Disable.
- Duplicate, when safely supported.
- Move Up / Move Down, where appropriate.
- Remove.

Double-clicking a row should provide a direct route to Edit Settings.

Use the existing egui interaction and popup patterns. Preserve keyboard accessibility, including an accessible context-menu keyboard path such as Shift+F10 where appropriate.

Deletion must operate on the selected effect, not an inferred last effect.

### D. Reordering

Preserve the existing drag-reordering functionality.

Remove the permanently prominent drag-grip treatment if it is no longer needed.

The row should remain selectable with a normal click, and dragging must require an actual drag gesture rather than a small pointer movement.

Use a subtle drag cue or insertion marker while a reorder operation is active.

If whole-row drag conflicts with selection, implement an unobtrusive hover-only grip or retain an accessible Move Up / Move Down contextual action.

Do not sacrifice one interaction to implement another.

### E. Compact settings editing

Effect settings should not permanently consume a second line in the stack.

Use an anchored compact editor/popover for straightforward parameter sets. More complex settings may use an existing appropriate editor surface.

The settings interface must:

- Be clearly associated with its effect.
- Use consistent labels and numeric controls.
- Remain within the application window.
- Preserve undo behavior.
- Commit changes correctly.
- Not obscure the selected effect or create an oversized floating card.

### F. Adaptive list dimensions

Remove the arbitrary 66 px height ceiling.

The filter list should use the remaining space available in its Properties column, subject to the actual dock viewport and sensible layout constraints.

Expected behavior:

- A short list stays compact.
- A longer list uses available dock height.
- Increasing the bottom Properties dock height reveals more filter rows.
- Reducing dock height constrains the list and introduces scrolling as needed.
- Horizontal sizing follows the available inspector column.
- No control is clipped or pushed outside the dock.

Remove duplicate fixed-width constraints where appropriate. Do not simply replace one hard-coded number with another.

Inspect the existing outer `ScrollArea::both()` and inner vertical filter `ScrollArea` before changing layout. Avoid confusing nested scrolling or unbounded content measurement. Keep scroll ownership and wheel behavior deterministic.

### G. Verification

Test with:

- Zero filters.
- One filter.
- Four filters.
- Eight filters.
- Twenty filters.

Test at minimum, normal, and maximum Properties dock heights.

Verify:

- Full-row selection.
- Independent enable/disable.
- Right-click selection and context menu.
- Double-click settings.
- Reordering.
- Duplicate and removal behavior where implemented.
- Undo and redo.
- Correct settings persistence.
- No accidental deletion or selection changes.

Capture before/after screenshots with the same viewport dimensions, theme, document/content, selection, and UI state. They may come from different builds; record the exact build SHA separately for each capture and explain the intended difference. Never label cross-build images as same-build proof.

## 4. FC-WIDGET-002 — General compact-list interaction pattern

Apply the successful filter-list pattern to other widgets after examining their actual semantics.

Potential targets:

- Layers.
- History.
- Pages and States.
- Styles.
- Common Library and Document Library.
- Other asset and effect lists.

Do not force every list into an identical design. Each should retain the operations appropriate to its content.

### Shared design principles

1. The whole row should be selectable when selection is meaningful.
2. Primary state controls should remain directly accessible.
3. Secondary actions should be contextual.
4. Right-click should operate on the row under the pointer, selecting it first when necessary.
5. Double-click should perform the natural primary action where appropriate.
6. Rows should use one primary line wherever practical.
7. Additional details should appear in tooltips, contextual editors, or inspectors rather than wasting permanent vertical space.
8. Focus, hover, selected, disabled, and drag states must be clear.
9. Keyboard access must remain available.
10. Context menus must not become the only way to access essential actions.

Use a consistent row height and visual language where practical, but do not compromise specific widget needs.

### Specific review examples

**Layers**

- Clear selected-layer highlight.
- Direct selection on the row.
- Visibility and locking controls remain independently operable.
- Contextual rename, duplicate, delete, grouping, and ordering operations.
- Do not make icons compete visually with layer names.

**History**

- One compact entry per operation.
- Clear current history position.
- Selectable entries and appropriate context actions.
- No redundant per-entry buttons.

**Styles and Libraries**

- Appropriate compact rows or thumbnails depending on content.
- Contextual apply, edit, rename, duplicate, export, and delete operations.
- Do not remove useful previews where the image itself communicates the asset.

## 5. FC-SHAPE-001 — Smart-shape system audit and expansion

Relevant source:

- `app/src/doc/shapes.rs`
- `app/src/panels/properties.rs`
- `app/src/app/object.rs`
- `app/src/canvas.rs`

The existing system supports 26 `AutoShapeKind` variants, `SmartShapeParams`, on-canvas handles, shape-specific geometry generation, and conversion to editable paths.

Its limitations include the generic `param1` / `param2` parameter design and incomplete shape-specific controls.

Do not mistake the current implementation for a complete smart-shape editing system.

### A. Rectangle geometry

Improve ordinary and smart rectangles:

- Uniform corner radius.
- Linked/unlinked corner controls.
- Independent four-corner radii.
- Pixel and percentage units.
- Numeric input and sliders.
- Useful presets.
- Proper radius clamping.
- Predictable resize behavior.
- Rounded, cut/chamfered, beveled, and smooth styles where supported.

### B. Shape-specific geometry

Prioritize meaningful parameters:

| Shape | Parameters |
|---|---|
| Polygon | Side count, rotation, radius, corner rounding |
| Star | Point count, inner radius, outer radius, rotation, point rounding |
| Gear | Tooth count, tooth depth, hub/hole size, tooth profile |
| Arrow | Head length, head width, shaft thickness |
| Arrow Line | Start/end arrowheads, head size, shaft thickness |
| Donut | Inner radius and ring thickness |
| Pie | Start angle, sweep angle, direction |
| Callout | Tail position, length, width, attachment edge |
| Spiral | Turns, spacing, inner radius, direction |

Audit every supported AutoShapeKind. Do not leave generic Ratio controls where a shape has a meaningful geometric parameter.

### C. Data model

Evaluate replacing generic parameter interpretation with named, strongly typed shape-specific parameters.

Preserve:

- Existing document loading.
- Existing geometry.
- Serialization compatibility.
- Editable smart-shape state.
- Undo/redo.
- Copy/paste.
- Conversion to Bezier paths.
- Native and WASM rendering.

Do not perform a destructive document-model migration merely to improve the inspector. Design and test serialization migration before changing persisted data structures.

### D. Editing experience

Provide synchronized controls:

- Canvas handles.
- Numeric inspector values.
- Sliders.
- Presets.
- Reset/default values.

The same underlying shape state must drive all of them.

The inspector should use small, aligned, professional controls, grouped into logical parameter sections rather than an unstructured row of buttons and sliders.

## 6. FC-UI-001 — Panel and workspace refinement

The application currently has five right-dock panel groups and a bottom Properties dock.

Keep the existing flexible docking model.

Review the proposed groupings as candidates, not final requirements.

Potential Essentials organization:

1. Document: Layers, Pages, States.
2. Vector: Path, Align, Auto Shape Properties.
3. Appearance: Color Palette, Color Mixer, Swatches, Styles.
4. Workflow: Optimize, History, Info.
5. Resources: Auto Shapes, Common Library, Document Library, Special Characters.

Web-specific panels may belong in a Web workspace or optional group.

Do not permanently change default panel groupings until the candidate arrangement has been tested visually in the actual application.

Preserve the ability to customize, collapse, resize, reorder, float, dock, and save workspaces.

Review PR #280's unresolved floating-group and header drag issues before adding further panel behavior.

### Panel consistency requirements

- Consistent header height.
- Consistent tab height and padding.
- Clear active-tab state.
- Consistent collapse and pop-out controls.
- Consistent separators.
- Correct icon sizing and alignment.
- No redundant nested frames.
- No unnecessary empty header rows.
- Reliable scrolling.
- No clipping or overlapping content.
- Appropriate width and height at common desktop resolutions.

## 7. FC-UI-002 — Design-system refinement

Use existing `DESIGN.md` as the current design-system starting point.

Do not create a second design token set.

Review the actual running application against the supplied screenshots and current theme implementation.

Keep the compact typography scale and graphite palette unless measured evidence shows a real problem.

Use the existing application icon infrastructure consistently.

Avoid replacing proper icons with emoji, arbitrary Unicode glyphs, or a new unrelated icon library.

Focus on:

- Optical alignment.
- Consistent icon weight.
- Control density.
- Label alignment.
- Numeric-field sizing.
- Menu geometry.
- Popup placement.
- Border and separator consistency.
- Muted text readability.
- Selected and focused state treatment.
- Consistent spacing between sections and controls.

The standard should be polished professional software, not visual novelty.

## 8. P0 — Actual application bugs and release correctness

Continue the bug inventory against real released binaries and current source.

For every reported bug, record:

- Exact application release/build.
- Commit SHA when known.
- Operating system and architecture.
- Reproduction steps.
- Expected behavior.
- Actual behavior.
- Whether it reproduces in current main.
- Regression test or documented manual verification.

Do not assume that a fix in source proves a released executable is fixed.

Prioritize:

- File open/save/export behavior.
- Document close, discard, recovery, and persistence.
- Selection and Subselection.
- Vector anchor and handle movement.
- Object/group appearance editing.
- Filter application and persistence.
- Text editing.
- Import/export.
- Print behavior.
- Native and WASM differences.

The four failing tests in the earlier main coverage run must be reconciled with later branch fixes and current test results:

- `at10_mobile_version_switcher_lists_versions_through_the_ui`
- `at10_menu_bar_actions_are_wired`
- `at10_shortcut_editor_rebinds_through_the_ui`
- `at10_typing_into_the_inline_text_editor_changes_the_object`

Do not silently exclude tests or lower gates to obtain a green result.

## 9. Visual evidence and acceptance

Use the existing taste canvas and quality program.

Update:

- `taste/firecraft-current/`
- `docs/planning/DESIGN_REFACTOR_PLAN.md`
- `docs/tasks/DESIGN-REFACTOR-FOLLOWUPS.md`
- `docs/planning/REPOSITORY_QUALITY_PROGRAM.md`
- `docs/tasks/REPOSITORY-QUALITY-TASKS.md`
- `docs/planning/v1-quality-program/AT10-VISUAL-EVIDENCE.md`
- `docs/planning/v1-quality-program/UI-FEATURE-AND-TASTE-CHECKLIST.md`

Do not create another task ledger.

### Screenshot requirements

Capture the actual application, not a conceptual replacement.

For each significant widget change, capture:

- Before and after.
- Same viewport dimensions.
- Same theme.
- Same selection/content.
- Exact application build SHA.
- Relevant expanded, collapsed, selected, and contextual states.

For the filter list, specifically capture:

- Empty state.
- Several filters.
- Long filter list.
- Selected row.
- Disabled row.
- Context menu.
- Settings editor.
- Expanded Properties dock.
- Compact Properties dock.

Verify dark, light, and system theme behavior where supported.

A screenshot of the general workspace does not prove every widget is finished.

## 10. Implementation order

### Wave A — Baseline and bug correctness

- Verify the existing branch and local worktree.
- Reconcile open PRs.
- Review outstanding CI failures.
- Reproduce current release bugs.
- Establish current-build native and WASM screenshots.

### Wave B — Compact widget refinement

- Complete the live-filter stack.
- Implement full-row selection.
- Add contextual operations.
- Remove redundant per-row icons/actions.
- Make list height adaptive.
- Verify resizing and scrolling.
- Establish the reusable compact-list pattern.

### Wave C — Smart shapes

- Audit every shape family.
- Improve rectangle corner editing.
- Design typed parameters and persistence compatibility.
- Add shape-specific controls.
- Verify on-canvas handle and inspector consistency.

### Wave D — Broader UI consistency

- Review Layers, History, Styles, Pages, States, and libraries.
- Standardize panel and control layouts.
- Refine the left tool rail, menus, popups, dialogs, and bottom inspector.
- Prototype panel grouping without prematurely locking the default.

### Wave E — Verification and production readiness

- Native tests.
- WASM build and browser checks.
- Cross-platform evidence.
- AT-10 functional/visual coverage.
- CI and security gate reconciliation.
- Documentation and release checks.

## 11. Engineering rules

- Use `app/` as the canonical shipped GUI.
- Reuse existing document, command, undo, persistence, and session authorities.
- Do not duplicate state or introduce competing UI systems.
- Preserve native and WASM compatibility.
- Keep PRs small and cohesive.
- Add regression tests for behavior changes.
- Avoid unrelated architectural changes.
- Do not remove existing capabilities to make widgets visually simpler.
- Use the applicable existing project skills, but treat the actual Rust/egui code and FireCraft design rules as authoritative.
- No broad refactors solely to reduce file length.
- No false PASS receipts.
- No merges, issue closures, or releases without owner approval.

## Definition of success

FireCraft should retain the character of Fireworks while feeling considerably more refined:

- Controls are compact without being cramped.
- Lists use space intelligently.
- Rows are selectable and support contextual actions.
- Unnecessary buttons, icons, and duplicate lines are removed.
- Important actions remain discoverable and keyboard accessible.
- Panels expand and scroll naturally.
- Smart shapes are substantially more expressive and easier to edit.
- Icons look consistent and professional.
- The canvas remains the main focus.
- Bugs are reproduced and fixed rather than assumed resolved.
- Screenshots and tests substantiate every meaningful quality claim.
