# Agent Handoff — CS6 Compatibility and Feature Completeness

Work only on branch **work/cs6-compatibility-completeness-2026-12-21**.

Read these in order:
1. AGENTS.md.
2. docs/audits/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-AUDIT-2026-12-21.md.
3. docs/planning/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-PLAN-2026-12-21.md.
4. docs/tasks/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-TASKS.md.
5. docs/research/COLORZILLA-GRADIENT-EDITOR-REFERENCE-2026-12-21.md.
6. [UI interaction and visual quality audit](../audits/UI-INTERACTION-AND-VISUAL-QUALITY-AUDIT-2026-12-21.md).
7. Existing native interoperability, CS6 parity, quality and canonical-model migration references linked from those files.

Execute Waves 0–10 in dependency order: baseline; editing correctness; native format; Live Filters; gradients; HTML/CSS; extension state; GUI/UX; broad audit; independent validation; final release gates and PR. The GUI/UX wave is mandatory: inspect every visible surface, fix popup geometry, add contextual eyedropper access and capture build-matched screenshots. Do not skip tasks because similar code or unit tests exist; verify the actual user workflow and exact source SHA.

Before changing panel/window components, read [Individual Panel, Window and Dialog Component Polish Audit](../audits/WORKSPACE-PANEL-WINDOW-DIALOG-POLISH-AUDIT-2026-12-21.md).

The workspace modes and overall arrangement are already working well. The user intentionally opened all windows in the supplied screenshot to review the individual components. Do not redesign workspace modes, change overall positioning, hide panels, reduce controls or treat panel density as a defect. Improve each panel/window itself: header/title bar, controls, tabs, body hierarchy, spacing, alignment, field sizing, typography and interaction states. Give special attention to dynamic bottom Properties states as selection/tool context changes.

Priority defects to reproduce and fix:
- Delete/Backspace under Subselection must delete selected anchor points, not the whole object.
- Moving a path anchor must snap to object geometry and its own geometric center; use one shared snap system with visible Smart Guides.
- Select must display the intended custom Pointer cursor on native and WASM.
- Edit → Copy HTML Code must copy HTML; add a distinct Copy CSS action.
- Extension-backed Tools widget buttons must be hidden while their provider extension is disabled. Never auto-enable an extension when its button is clicked.
- Bring gradient documentation in line with the actual model and finish renderer/native/export verification.
- Fix the expanded color popover's oversized/incorrectly placed geometry.
- Add contextual Pick from Canvas access while preserving the existing global eyedropper and its I/Shift behavior.
- Audit the whole GUI visually and behaviorally; do not wait for the user to find omissions.

Use actual CS6 files for compatibility tests. Coordinate through issue #289 if sample documents are needed. Never label FireCraft-generated fixtures as Adobe CS6 evidence. Preserve unknown native chunks/nodes and document every unsupported field. Do not check proprietary CS6 documents into the public repository.

Use the official ColorZilla page as a feature reference, not a source for copied presets/code/assets. Create original FireCraft presets with clear provenance and license.

Do not touch or force-update the other active branches, PRs or worktrees. Keep app/ as the released GUI/WASM source of truth. Share reusable logic through crates only where appropriate. Avoid a duplicate document model, command registry, extension registry or undo implementation.

For each task: add focused regression tests, run the feature-specific workflow, capture build-matched screenshots for UI changes, update the ledger with commit SHA and environment metadata, then run complete validation. Use a fresh independent reviewer for the final visible-product pass. Feed its findings back into the ledger and rerun affected workflows. Never mark complete from source presence alone.

Required gates include full UI/interaction evidence; standalone app tests; strict app Clippy; root xtask CI; formatting; docs-link checks; native Windows/Linux builds; wasm32 release build; real browser workflow; independent validation; and the genuine Fireworks CS6 open/edit/save/reopen sequence. Record any unavailable Adobe/platform prerequisite as BLOCKED with its evidence; do not claim full parity without it.

Work in small, reviewable commits. Keep the branch self-contained with all research and receipts. Open a PR against main only when the atomic ledger and release gates are complete; do not merge until review and required CI are green.
