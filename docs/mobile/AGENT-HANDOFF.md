# Agent Handoff — FireCraft Mobile and Adaptive Workspace

Copy/paste the prompt below into the implementation agent after checking out the planning branch.

---

## Copy/paste prompt

You are implementing the FireCraft Mobile and Adaptive Workspace project. Start by reading the planning package below. This is a documentation/architecture-first task; do not jump directly into coding.

### Repositories

**Destination/community repository:**  
https://github.com/aliasfoxkde/FireCraft

**Planning branch:**  
plan/mobile-adaptive-workspace

**Current richer implementation reference:**  
https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment

**Separate host/integration repository:**  
https://github.com/aliasfoxkde/ArtCraft-WebOS

Read in this order:

1. AGENTS.md
2. docs/mobile/README.md
3. docs/mobile/CODEBASE-AUDIT.md
4. docs/mobile/PRODUCT-SPEC.md
5. docs/mobile/RESPONSIVE-UX.md
6. docs/mobile/CANVAS-ZOOM-AND-PRESENTATION.md
7. docs/mobile/INPUT-AND-CONTEXT-MENU.md
8. docs/mobile/STYLUS-AND-TEXT-INPUT.md
9. docs/mobile/PWA-AND-WEBOS.md
10. docs/mobile/IMPLEMENTATION-ROADMAP.md
11. docs/mobile/TESTING-AND-ACCEPTANCE.md
12. docs/mobile/TASKS.md

### Product requirements

The editor must be equally capable and high quality on desktop, tablet, phone and PWA. Do not create a reduced mobile editor or second document model. Desktop remains the quality baseline and must not regress.

Phone default:
- All permanent desktop docks/panel bodies collapsed/hidden.
- Canvas gets the remaining usable viewport.
- Compact top action bar.
- Grouped tool-family navigation.
- Panel navigator/sheets for all existing panels.
- Grouped, scrollable File menu.
- Radial context menu is default; List menu remains a preference.
- Multitouch pan/pinch.
- Long-press opens context menu without committing a brush dot/path node.
- Canvas Focused and Immersive modes with exact prior-state restoration.

PWA:
- Standalone display where supported.
- Flexible orientation.
- Safe-area/VisualViewport handling.
- Offline application-shell launch.
- Version-consistent JS/WASM cache.
- Safe update and document recovery.

WebOS:
- Keep WebOS source separate.
- WebOS owns host shell, app lifecycle, app-private storage and permissions.
- FireCraft owns editor/document state and responsive behavior inside the host viewport.
- Do not update WebOS package pins before shared protocol/compatibility tests pass.

### Critical Fit in Window requirement

Do not hard-code initial zoom to 50% or use a mobile-specific zoom formula.

The current experiment implementation has:
- app/src/canvas.rs measuring the actual canvas rect into app.canvas_size.
- app/src/app.rs fit_in_window(), apply_fit_from_canvas() and apply_fit().
- apply_fit() computes a fit with a 90% margin in both dimensions using the actual page and canvas sizes.
- app.pending_fit triggers first-frame fit after canvas size is known.

Reuse that existing Fit in Window algorithm as the only fit calculation. Replace the fixed initial 0.50 behavior with a pending first-frame fit after responsive layout has determined the canvas rectangle.

Do not use Fit Canvas to Contents for responsive zoom. That command changes document dimensions and object positions; it is a document edit.

On orientation/profile changes:
- Refit only if the user's view policy is Fit.
- If the user manually zoomed/panned, preserve zoom/focal point as far as possible.
- Never rotate or resize the document automatically.

### Required first action: Phase 0 audit

Before implementation:

1. Fetch latest main/PR/branch states for all three repositories.
2. Re-read current AGENTS.md, docs/TASKS.md, docs/NEXT.md, docs/HANDOFF.md and decisions in FireCraft.
3. Verify current merged consolidation state. Do not rely on stale task-board wording or assume PR #189 is still in flight.
4. Inspect actual current FireCraft target source paths under crates/ and web/.
5. Compare them with the experiment source under app/src/.
6. Produce a file/module crosswalk showing where the editor, workspace, canvas input, menus, panels, WASM startup, PWA shell, command registry and tests live after migration.
7. Confirm which experiment UI behavior has already landed in the destination and which gaps remain.
8. Run existing CI, desktop tests, WASM build and browser smoke before any edits.
9. Record exact source SHA and test commands/results.
10. Update docs/mobile/CODEBASE-AUDIT.md if the verified source differs from the 2026-12-01 snapshot.

Do not rewrite or duplicate the document engine. Do not start mobile UI implementation until the crosswalk is reviewed and the target architecture is confirmed.

### Implementation order

Follow docs/mobile/IMPLEMENTATION-ROADMAP.md and docs/mobile/TASKS.md:

1. Migration/baseline.
2. Responsive profiles and Fit in Window.
3. Phone shell.
4. Gesture arbitration and multitouch.
5. Shared context action model plus radial/list renderers.
6. Tablet layout.
7. Stylus/text input.
8. PWA lifecycle/offline/recovery.
9. Joint WebOS contract and integration.
10. Physical-device certification/performance/accessibility.

Small vertical slices only. Each code change needs a narrow regression test and updated root docs/TASKS.md task status. The repository's root task board remains the single live execution ledger; docs/mobile/TASKS.md is the proposed decomposition.

### Non-negotiable constraints

- No React rewrite of editor.
- No duplicate mobile document model/serializer.
- No reduced feature set based solely on device size.
- No static initial zoom.
- No automatic document orientation/size changes.
- No destructive full-screen toggle that loses prior workspace.
- No long-press input that creates stray document edits.
- No list/radial action duplication.
- No blind copy of PhotoCraft pen adapter without checking version/API/license.
- No new FireCraft/WebOS protocol until jointly agreed and tested.
- No wildcard transfer of document bytes/private data.
- No claims of PWA/mobile/stylus support without exact device evidence.
- Preserve existing desktop workflows, keyboard shortcuts, CI gates and release policy.

### Verification

Use:
- Existing Rust/egui unit and harness tests.
- Desktop build/test.
- WASM build.
- Browser E2E against exact built artifact.
- Responsive viewport matrix in docs/mobile/TESTING-AND-ACCEPTANCE.md.
- Physical Android/iOS phone/tablet tests for actual input and PWA behavior.
- Exact WebOS host tests from separate repository.

Do not weaken coverage, lint, docs, security or release gates to get green status. If device or browser infrastructure is unavailable, mark the item BLOCKED/UNVERIFIED and provide a reproducible test recipe.

### Handoff and reporting

At each phase:
- Update root docs/TASKS.md and detailed ticket files in the same PR.
- Record exact source SHA, gates and failures.
- Update docs/mobile baseline/spec only when source evidence changes.
- Preserve screenshots/test receipts.
- Keep mobile and WebOS PRs separate.
- Do not merge unless explicitly requested; leave reviewable PRs and a concise next-step handoff.

Begin with Phase 0 only. Report the source crosswalk, existing feature coverage, current gaps, test baseline and any conflicts before implementation.

---

## Operator commands

~~~bash
git fetch origin
git checkout plan/mobile-adaptive-workspace
git status --short --branch
~~~

The branch is documentation-only at creation. Keep the initial source crosswalk and any approved plan updates on this branch until reviewed. Do not force-push or overwrite other work.
