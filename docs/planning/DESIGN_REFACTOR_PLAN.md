> **Historical planning snapshot — not an instruction to create a duplicate worktree.** Check the live branch and worktree state before executing this plan. Reuse the active UI workstream where it exists; do not overwrite or duplicate another agent's work. Current multi-agent integration status is tracked in [PR #288](https://github.com/aliasfoxkde/FireCraft/pull/288) and the [consolidation audit](../audits/CONSOLIDATION-AUDIT-2026-12-18.md).

# FireCraft — UI Craft, Visual Consistency & Design-System Improvement

> **Current status — 2026-12-21.** `DESIGN.md`, `taste/firecraft-current/`, project-local design skills, a phased extension plan and shared-component regressions exist. Linux native Pointer/Subselection captures at app source `f810d6f1` and release WASM screenshots at `c485bc80` show Pointer/Subselection, selected anchors, resize/rotation affordances, and real rotation/resize drags in Firefox. See [native evidence](../audits/visual/current-native-2026-12-19/README.md) and [WASM evidence](../audits/visual/current-wasm-2026-12-19/README.md). Those receipts cover a narrow set of editor states and their source SHAs predate current GitHub `main` (`6bc32ba7`). PR #320 merged the arbitrary-angle rounded-rectangle rotation fix with regression tests. A build-matched Linux WASM capture now records a 25.3° rounded-rectangle rotation and the rotation-handle hover affordance in [current evidence](../audits/visual/rounded-rect-arbitrary-rotation-2026-12-21/README.md); cross-platform/manual input evidence and wider geometry coverage remain open. Full workspace/menu/dialog/panel/field baselines, theme and mobile states, WCAG/AccessKit review, component catalog and all 99 feature receipts remain open. PRs #290–#296 and #299–#320 have merged; #297/#298 were closed as superseded. The design-token lint `missing-primary` warning is resolved by naming the source-supported interactive blue as `primary`; the app runtime continues to call this semantic role `Palette::accent`, and selection blue remains separate. Track detailed completion in [TASKS.md](../TASKS.md) and the [quality task ledger](../tasks/REPOSITORY-QUALITY-TASKS.md).

## Objective

Improve the existing FireCraft interface's visual quality, consistency, professional finish, and interaction polish.

This is a focused visual-quality workstream, not a redesign or architectural rewrite.

Preserve the Fireworks CS6-inspired desktop graphics-editor identity, existing application architecture, current functionality, and native Rust/egui + WASM implementation.

The goal is to make the existing application feel like one deliberately designed, professionally finished product instead of a collection of individually implemented UI components.

## Audited status at the initial branch checkpoint

Status below is based on checkpoint `c700293`; it is not a completion claim. The branch now has additional fixes in progress. Track exact outcomes in the [repository quality plan](REPOSITORY_QUALITY_PROGRAM.md) and [quality task ledger](../tasks/REPOSITORY-QUALITY-TASKS.md).

| Plan area | Status | Evidence / remaining gap |
|---|---|---|
| Worktree, skill installation and compatibility guidance | Complete | Dedicated branch, pinned skill copies and FireCraft-specific guidance exist. |
| Fresh visual baseline | Partial | Existing captures are supplemented by a current-build Pointer transform capture; menus/submenus, dialogs, input states, custom/system themes and WASM/browser mobile evidence are incomplete. |
| Taste canvas | Partial | Eleven pieces and current source image exist; measured/estimated values and platform/theme coverage need a documented audit. |
| `DESIGN.md` and token lint/export | Partial | DTCG export and lint pass with no warnings. The primary token names the existing interactive blue; selection blue and identity amber remain distinct. |
| Shared UI baseline implementation | In progress | Pointer mode now shows resize/rotation controls at the hit-tested bounds while retaining contour outlines; multi-object transforms, Layers selection, palette drag/reset, and a focused screenshot are covered. Menu, tool rail, panels, inspector, dialogs and cross-theme consistency still need the complete evidence-led pass. |
| Accessibility and platform compatibility | Not complete | No WCAG/AccessKit matrix, manual screen-reader review or complete native/WASM matrix is recorded. High-contrast native cursor images and a WASM-painted Pointer/Subselection/resize/rotation fallback are now implemented; build-matched browser screenshots and Windows/Linux/macOS input/cursor verification remain open. |
| Before/after verification | Partial | A build-matched Pointer transform capture and regression receipt exist for the current fix. No full matching contact sheet, browser evidence, per-change comparison or complete verification receipt exists. |

The broader quality gate and every remaining design task are tracked in [REPOSITORY-QUALITY-TASKS.md](../tasks/REPOSITORY-QUALITY-TASKS.md). Do not mark this design workstream complete until its own deliverables and screenshot requirements pass.

Begin implementation now. Do not wait for future user-created mockups. Future mockups will become additional design references and refinement inputs.

## Phase 0 — Establish the worktree and install skills

1. Preserve all existing user changes, branches, and worktrees.

2. Establish the current FireCraft main HEAD and record its exact SHA.

3. Inspect `git worktree list`, local branches, remote branches, ownership, and dirty state. Reuse the existing `work/ui-craft-consistency` worktree/branch if it exists and is still the intended workstream. Create that worktree only when it does not exist and no active agent is already implementing the same scope. Never create a second overlapping worktree or branch merely because this handoff is being replayed.

4. Read:

   - `AGENTS.md`

   - `.agents/skills/README.md`

   - `docs/BRAND-AND-ASSETS.md`

   - `docs/AUDIT-AND-ATOMIC-TASKS.md`

   - `docs/TASKS.md`

   - `docs/planning/v1-quality-program/UI-FEATURE-AND-TASTE-CHECKLIST.md`

   - `docs/planning/v1-quality-program/AT10-VISUAL-EVIDENCE.md`

   - `app/src/theme.rs`

   - Relevant shared UI primitives and style implementations.

5. Install the selected ibelick skills using the project-level `npx skills` installer.

6. Preserve the existing locally authored skills and existing `skills-lock.json` entries. Do not overwrite existing skills.

7. Update `.agents/skills/README.md` with the new skill references.

8. Establish a FireCraft-specific compatibility rule:

   FireCraft is a native Rust/egui application with a WASM interface. Tailwind, React, Framer Motion, Radix, Base UI, and other web-specific instructions are not authoritative implementation requirements.

   Apply the general design principles from the skills using the existing Rust/egui architecture and actual platform capabilities.

## Phase 1 — Visual evidence and baseline

Use the current application build, not screenshots from an unrelated historical build.

Inspect existing assets:

- `docs/media/screenshots/`

- `docs/planning/v1-quality-program/evidence/`

- `docs/planning/v1-quality-program/receipts/`

- `docs/img/`

The AT-10 contact sheets are useful historical references, but their original build SHAs must not be mistaken for current-build verification.

Generate fresh visual evidence from the current branch.

Capture representative states covering:

- Main workspace and application chrome.

- Top menu bar and open menus.

- Menu submenus and context menus.

- Toolbar and left tool rail.

- Tool flyouts.

- Right-side dock headers and panels.

- Bottom properties dock.

- Input fields, dropdowns, selectors, checkboxes, and numeric controls.

- Dialogs and popups.

- Active, selected, hover, disabled, and focus states.

- Light theme and dark theme.

- System theme.

- Custom theme.

- WASM desktop and mobile-width presentation.

Use the existing native screenshot harness where appropriate and browser-driven screenshots for WASM.

Record build SHA, dimensions, platform, and capture method for each screenshot independently. Before/after captures should match viewport, theme, document/content, selection, and interaction state, but may use different builds. Record both SHAs and explain the intended change; never call cross-build screenshots same-build proof.

Do not mark an existing feature PASS based on visual evidence from a different build.

## Phase 2 — Extract FireCraft's visual language

Invoke `extract-taste`.

Create:

`taste/firecraft-current/`

Use real FireCraft screenshots as the source material.

Build a measured, editable reference canvas containing 6–14 useful pieces:

1. Palette — actual colors, their proportions, and semantic roles.

2. Fonts — available font families and actual usage.

3. Type scale — menu, toolbar, panel, section, and dialog typography.

4. Signature — overall FireCraft workspace visual identity.

5. Menu components — standard rows, submenus, separators, shortcuts.

6. Tool components — buttons, icons, grouping, selected/hover states.

7. Panel components — tab headers, panel headers, section groups.

8. Properties components — labels, controls, spacing, field sizing.

9. Dialog components — common geometry, structure, and actions.

10. Interaction states — focus, disabled, active, and selected treatments.

11. Application — a representative new interface component using the established design language.

Do not recreate entire screens repeatedly. Extract individual elements and their actual characteristics.

Keep original screenshots in the designated Source reference piece only. Follow the skill's instructions for ignored source assets and comparison.

Mark measured versus visually estimated values accurately.

## Phase 3 — Establish DESIGN.md

Invoke `create-design-md` in repository mode.

Create a root-level `DESIGN.md` describing the actual FireCraft application design system.

Use the existing source code and documented design decisions as governing evidence.

Inspect:

- `app/src/theme.rs`

- Shared styling and component helpers.

- Menu and toolbar implementations.

- Panel headers and dock implementations.

- Dialog implementations.

- Font and icon usage.

- Dark, light, system, and custom theme behavior.

Reconcile the documented brand palette and actual runtime palette.

Do not blindly replace one with the other. Distinguish brand color, selection color, semantic status colors, and interactive accents.

Resolve the zero-radius versus 2 px radius discrepancy.

Document the design rules, not every isolated hard-coded value.

Use the DTCG export target because the application is not a Tailwind product.

Run the required DESIGN.md specification, lint, and export checks. Do not retain generated export artifacts.

## Phase 4 — Immediate visual improvement

Invoke `baseline-ui`, using the extracted taste canvas and DESIGN.md as the primary reference.

Begin with the highest-reach shared UI components.

### A. Application chrome

- Improve alignment and spacing consistency.

- Unify menu and toolbar geometry.

- Standardize icon sizing and optical alignment.

- Review separators, borders, and grouping.

- Ensure top-level controls have consistent visual weight.

- Maintain appropriate density for a professional graphics editor.

### B. Tool rail

- Standardize tool button sizes and alignment.

- Make selected, hovered, and disabled states consistent.

- Improve icon stroke and visual balance.

- Review group headings and spacing.

- Preserve access to every existing tool.

- Ensure accessible names and tooltips are meaningful.

### C. Panels and docks

- Standardize panel headers and tab styling.

- Normalize tab padding, heights, borders, and active states.

- Unify section heading treatments.

- Improve spacing between related controls.

- Ensure panel content does not feel cramped or inconsistently distributed.

- Preserve scrolling and resizing behavior.

### D. Properties and inspector controls

- Standardize labels, inputs, numeric controls, dropdowns, and checkboxes.

- Align labels and values consistently.

- Use consistent field heights and internal padding.

- Improve disabled and read-only presentation.

- Ensure numeric values remain easy to scan.

### E. Menus, popups, and dialogs

- Unify menu-row geometry.

- Standardize shortcut alignment.

- Improve submenu positioning and indicators.

- Normalize popup borders and visual hierarchy.

- Align dialog titles, contents, buttons, spacing, and margins.

- Preserve native keyboard navigation and dismissal behavior.

### F. Visual details

- Review tooltip timing and appearance.

- Review icon stroke consistency.

- Correct optical alignment.

- Improve muted text readability.

- Eliminate inconsistent borders and accidental spacing.

- Avoid unnecessary visual clutter.

Use shared styling helpers and established components where appropriate. Do not introduce a competing component system.

## Phase 5 — Theme and accessibility consistency

Invoke `fixing-accessibility` and `fixing-motion-performance` where relevant.

Explicitly verify:

- Dark and Light theme presentation.

- System theme detection on Windows, Linux, macOS, and WASM where supported.

- Custom theme persistence and application.

- Accessible names for icon-only controls.

- Keyboard focus visibility.

- Keyboard navigation through menus and dialogs.

- Contrast of secondary and disabled text.

- Consistent state presentation.

- Reduced-motion behavior where applicable.

The default System Theme must remain available and follow the operating system's preference where supported.

Do not regress existing keyboard shortcuts or accessibility functionality.

## Design constraints

Preserve:

- Fireworks CS6-inspired dense desktop-editor layout.

- Professional, compact controls.

- Existing tool and panel organization.

- Existing canvas workspace proportions and behavior.

- Crisp surfaces and low-radius geometry.

- Existing brand identity and approved FireCraft marks.

- Separate semantic treatment for brand amber and selection blue.

- Dark, light, system, and custom themes.

Avoid:

- Generic SaaS dashboard aesthetics.

- Excessive cards and nested containers.

- Large rounded corners.

- Purple or multicolor gradients.

- Glassmorphism.

- Gratuitous shadows and glows.

- Oversized typography.

- Excessive whitespace that compromises editor density.

- Decorative animation.

- Inconsistent icon libraries or Unicode substitutes for proper icons.

Terminal, Notebooks, Markdown/Rich Text editing, and Debugging Console are optional future capabilities. Do not make them part of the baseline workspace or expand their surface during this pass.

## Phase 6 — Implementation rules

1. Keep changes visually scoped and atomic.

2. Prefer correcting shared components over fixing identical defects individually.

3. Preserve the existing Rust/egui architecture.

4. Avoid unrelated engine changes.

5. Do not introduce UI framework dependencies.

6. Do not change actual editing behavior to achieve a visual effect.

7. Do not remove existing functionality.

8. Maintain native and WASM compatibility.

9. Add regression tests for reusable styling changes where practical.

10. Keep each implementation batch small enough to review independently.

Use `improve-ui` for a read-only, evidence-backed audit of a selected surface when useful. Do not treat its findings as permission to invent new design rules.

## Phase 7 — Verification and visual comparison

After each implementation batch:

- Rebuild the native application.

- Run relevant application tests.

- Run formatting and Clippy checks.

- Build the WASM application.

- Run browser smoke tests.

- Capture fresh screenshots matching the original baseline dimensions.

- Compare before/after contact sheets.

- Inspect both dark and light appearances.

- Check that no panels, menus, labels, or controls have become clipped.

- Check that icon and text alignment has not regressed.

- Verify keyboard interactions and focus states.

Run the repository-prescribed checks without weakening existing CI gates.

Do not claim a visual improvement was verified solely because compilation succeeded.

## Deliverables

1. Installed project-local skills and updated skill index.

2. `taste/firecraft-current/` visual reference canvas.

3. Root `DESIGN.md`.

4. Baseline screenshot contact sheet.

5. Before/after screenshot comparisons.

6. Documented design-token discrepancies and their resolution.

7. An atomic implementation task ledger.

8. Actual UI improvements committed to the work branch.

9. Regression tests and verification receipts.

10. Final report containing:

    - What changed.

    - Files modified.

    - Screenshots captured.

    - Tests and builds performed.

    - Issues discovered but not fixed.

    - Remaining visual inconsistencies.

    - Untested platform limitations.

Do not stop after creating the design canvas or DESIGN.md. Complete an initial implementation wave in this same workstream.

Keep changes reviewable. Follow current authorization for branch pushes; merge only through the repository's required review and protection gates. A feature branch is not a release/deployment source unless the protected release workflow explicitly accepts it.
