# FireCraft — Production Readiness, Editing Correctness & Fit-and-Finish

**Repository:** `aliasfoxkde/FireCraft`  
**Base:** `main`  
**Verified baseline:** `9ab5b250eaf0ee24e47424d905ea016f3f79fe4c`  
**Application version:** `0.4.2`  
**Suggested work branch:** `work/v1-production-readiness-2026-12`

## Objective

Continue FireCraft from its current v0.4.2 baseline into a dependable, polished v1.0 product.

The owner assesses the application as approximately 80% production ready. Do not interpret this as a measured feature-completion percentage. The immediate goal is to fix editing correctness, lifecycle bugs, unfinished workflows, and inconsistent UI behavior, then complete release verification and documentation.

Do not restart the architecture program or expand the product scope indiscriminately. Preserve the current product direction: a dependable Fireworks-inspired editor with modern capabilities.

## Mandatory operating rules

1. Verify the actual local worktree, branch, remotes, and exact starting SHA before making changes.
2. Do not use `git stash`, `git reset --hard`, or destructive cleanup.
3. Preserve useful work. Do not overwrite or discard local commits or uncommitted changes.
4. Keep `app/` as the canonical user-facing GUI and WASM application. Do not deepen a second GUI implementation in `crates/app`.
5. Do not create a second document model, command registry, undo engine, session authority, or persistence system.
6. Use the existing `.agents/skills/code-review`, `codebase-design`, and `app-integration-architecture` guidance.
7. No production `unsafe`, `unwrap`, `expect`, `panic!`, `unreachable!`, or `unimplemented!`. Preserve `wasm32-unknown-unknown` support.
8. Every bug fix requires a regression test. UI-facing work also requires screenshot evidence from the matching build.
9. Separate functional evidence, visual evidence, and platform evidence. Do not mark features PASS based only on implementation or unit tests.
10. Use focused commits and small PRs. Do not merge PR #250 wholesale.

## Phase 0 — Baseline and repository reconciliation

- Verify local main against remote `9ab5b250eaf0ee24e47424d905ea016f3f79fe4c`.
- Inventory local commits, worktrees, branches, and any remaining uncommitted files.
- Reconcile changes from PRs #250, #255, and #256.
- Inspect current main CI failures:
  - App formatting failure.
  - macOS matrix result was cancelled.
  - Code coverage and CodeQL had successful records.
  - GitHub Pages deployment succeeded.
- Review PR #256 and its unresolved review threads. Separate deployment workflow fixes, documentation changes, and Layers panel behavior where appropriate.
- Reassess open platform tickets (#31, #50–53, #59–64, #96) against v0.4.2 and actual platform receipts.
- Update the live task ledger with #254 and the new vector-editing defects.

**Exit:** exact-SHA baseline, clean working tree, passing formatting, and authoritative active-task list.

## Phase 1 — P0/P1 correctness

### FC-001 — Discard & Quit lifecycle

Investigate issue #254.

Acceptance:
- Discard & Quit discards the active untitled or named document.
- The discarded document does not reappear after restart.
- Save & Quit preserves the document.
- Cancel leaves the document open and unchanged.
- Verify autosave, crash recovery, workspace snapshots, and pending-close flows.
- Add regression tests for native and Web persistence where applicable.

### FC-002 — Subselect Delete routing

Current source has `delete_point_from_selected_path()`, but Delete/Backspace is routed unconditionally to `delete_selected()`.

Acceptance:
- Under Subselect with selected anchors, Delete/Backspace removes those anchors.
- Under Pointer with an object selected, Delete/Backspace deletes the object.
- Path panel Delete Points and the canvas context menu call the same operation.
- Closed paths retain at least three anchors; open paths retain at least two.
- Anchor handles are removed/reindexed consistently.
- Undo/redo and save/reopen preserve exact geometry.
- Smart shapes have an explicit, safe conversion behavior.

### FC-003 — Multi-anchor movement

Reproduce the owner's report that editing multiple points sometimes moves the entire shape.

Acceptance:
- Dragging one node moves only that node and preserves unselected nodes.
- Dragging a subset moves only that subset.
- Dragging when every node is selected moves the entire path.
- Shift-selection toggles individual anchors visibly and predictably.
- Verify Bézier handles, open/closed contours, undo, redo, and file roundtrip.
- Do not change intended all-selected behavior.

### FC-004 — Recursive fill/stroke for complex shapes

Current fill/stroke setters modify selected top-level objects. The group style-preset path recursively modifies children, but ordinary fill/stroke editing does not.

Acceptance:
- Define explicit appearance semantics for groups and nested groups.
- Apply fill/stroke to supported descendant objects in one undoable operation.
- Preserve unsupported object types and report skipped items clearly.
- Edit standalone gradient objects using gradient-aware controls.
- Do not silently flatten groups or discard effects, masks, opacity, or child geometry.
- Test single objects, nested groups, mixed selections, gradients, and exported rendering.

### FC-005 — Windows executable icon

Investigate issue #254 and inspect Windows packaging resources.

Acceptance:
- Portable executable and installer display the intended FireCraft icon.
- Verify on a clean Windows installation.
- Check taskbar, file properties, shortcut, and installed application entries.

### FC-006 — Print workflow

The original product notes report that Web Print downloads generated HTML instead of invoking a proper print workflow.

Reproduce on current v0.4.2 before changing code.

Acceptance:
- Native print behavior is correct.
- Web print invokes the intended browser print workflow or provides a clearly labeled, intentional export alternative.
- No misleading download or silent fallback.
- Document the behavior and platform limitations.

## Phase 2 — Text tool and typography

### FC-010 — Text tool flyout

The current Text tool group has only one member. Expand it using the existing ToolGroup/flyout system.

Initial tool set:
- Point Text — retain the current click-to-create workflow.
- Area/Paragraph Text — drag to create a bounded frame with wrapping and resize behavior.
- Text on Path — expose only after the whole workflow works.
- Text Editor — provide a dedicated editing surface.

Keep the Text tool keyboard behavior predictable and consistent with the other tool groups.

### FC-011 — Area Text model and frame behavior

Design before implementation.

- Inspect current `Shape::Text`, `Obj` style data, document serialization, rendering, and SVG export.
- Decide on a backward-compatible text-frame representation.
- Distinguish point text from area/paragraph text.
- Support independent frame width/height, wrapping, resizing, and overflow behavior.
- Preserve old documents without migration loss.
- Add roundtrip and visual regression fixtures.

### FC-012 — Text editing and typography

- Font family and discovery.
- Size, style, weight, bold, italic, underline, and fill color.
- Alignment, line height/leading, tracking, and paragraph properties.
- Floating contextual toolbar.
- Dedicated Edit Text action/editor.
- Correct keyboard focus and commit/cancel behavior.
- Undo/redo for all content and formatting changes.
- Consistent GUI, Web, and export rendering.

Treat WYSIWYG rich-text editing and Markdown/source editing as separate capabilities. Do not silently store Markdown syntax in ordinary text objects. Design any source-mode conversion explicitly.

## Phase 3 — Tools, panels, and UI consistency

Use `docs/planning/v1-quality-program/UI-FEATURE-AND-TASTE-CHECKLIST.md` as the starting point.

Audit every:
- Tool and tool flyout.
- Menu, submenu, shortcut, and context menu.
- Panel, tab, and dock.
- Properties inspector object-type configuration.
- Dialog, popover, notification, and confirmation flow.
- Color well, color picker, gradient editor, and style control.
- Responsive/mobile layout.

Standardize:
- Icon family, size, stroke weight, and alignment.
- Padding, spacing, control height, and hit targets.
- Typography and label hierarchy.
- Hover, selected, focused, disabled, and error states