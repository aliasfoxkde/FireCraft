# Workspace, Panel, Floating Window and Dialog Polish Audit

**Audit date:** 2026-12-21  
**Review evidence:** user-provided 2048 × 735 desktop capture showing FireCraft with its panel/window surfaces deliberately opened for inspection.  
**Scope:** shipped desktop/WASM GUI in `app/`; shared code only where the same presentation contract is genuinely shared.  
**Parent:** [UI Interaction and Visual Quality Audit](UI-INTERACTION-AND-VISUAL-QUALITY-AUDIT-2026-12-21.md)  
**Design authority:** [`docs/DESIGN.md`](../DESIGN.md).

## 1. Review intent and interpretation

The user explicitly opened the available windows and panels to expose them for review. This is an intentional diagnostic workspace state, not a request to reduce the number of panels, hide controls, collapse the interface, or judge the application as too dense.

**Panel density is not, by itself, a defect.** FireCraft is a professional graphics editor; it must support a rich, information-dense workspace. The requested work is to improve how the visible surfaces are positioned, sized, grouped, aligned, spaced, and presented so that the full workspace looks deliberate and polished.

Do not respond to this review by:
- Hiding panels or reducing the number of open windows to make the screenshot look emptier.
- Replacing useful controls with oversized cards, excessive whitespace or oversized typography.
- Removing the all-panels-visible state as a diagnostic/review configuration.
- Merging unrelated panels merely to reduce visible window count.
- Treating every small panel as wrong without checking the panel's purpose, content and intended use.
- Recreating the workspace or changing architecture before identifying concrete presentation defects.

The full panel set is intentionally visible. Preserve that review state while improving the arrangement and each component.

## 2. What the screenshot establishes

The capture is a 2048 × 735 desktop screenshot. The FireCraft workspace occupies the right-hand application region; the browser and other desktop content on the left are host-desktop context and must not be mistaken for FireCraft UI.

The FireCraft side exposes:
- Main menu and toolbar.
- Left-side tool strip and canvas.
- Several open panel surfaces and tab groups.
- The right-side dock, including color/swatches, layers, styles, auto-shapes and related tools.
- Separate floating utility/panel windows, including Info, URL/behaviors and other inspector-style surfaces.
- A bottom Properties region.
- An open Window menu.
- A centered Find and Replace dialog.

The screenshot is valuable because multiple components are visible simultaneously. It allows comparison of the overall layout rhythm, window alignment, panel chrome, title bars, gaps, edge spacing, content padding, control scale, text legibility and modal placement. It is not sufficient to prove that dragging, resizing, docking, focus, keyboard navigation or other state transitions work. Those require interactive testing on a known build.

No screenshot-only concern should be labelled a confirmed functional defect without reproducing it on an identified application build.

## 3. Source-backed layout map

The following observations are from the branch's current application source. They identify the implementation surfaces the agent must inspect; they do not pre-judge all of them as broken.

| Surface | Source owner | Existing behavior to audit |
|---|---|---|
| Main composition | `app/src/layout.rs::show` | Orders the right docks, toolbar, bottom inspector, tool rail, inner docks, floating groups, canvas and overlays. |
| Right outer dock | `app/src/layout.rs` | Expanded width defaults to 260px, min 210px, max 540px; collapsed width depends on workspace preset. |
| Inner dock | `app/src/layout.rs` | Defaults to 245px, min 210px, max 330px. |
| Bottom Properties inspector | `app/src/layout.rs`, `app/src/layout/chrome.rs` | Dock height is clamped to 92–340px; floating Properties defaults to 720px wide and a bounded height. |
| Floating panel groups | `app/src/layout.rs` | Rendered as movable egui Areas using each group's stored position and width; panel groups can be stacked, docked, split and snapped. |
| Initial workspace arrangements | `app/src/app.rs::default_panel_groups`, `dual_column_groups`, `all_panels_floating_groups` | Several initial coordinates, widths and body heights are currently hard-coded. |
| Panel header and body | `app/src/panels/mod.rs::panel_impl`, `panel_group_widget` and panel descriptors | Shared tab/header chrome, collapse state, active tabs, body heights, scroll regions and per-panel default heights. |
| Floating-window placement | `app/src/app.rs::snap_floating_pos`, `app/src/panels/geometry.rs` | Floating groups snap to viewport/dock/window boundaries and can stack. |
| Floating panel drag/drop | `app/src/layout.rs` | Uses group positions, drag ghosts, panel title rectangles, dock rectangles and drop targets. |
| Shared modal window | `app/src/dialogs/mod.rs::modal_window` | Centered, fixed-width, non-resizable modal builder. |
| Find and Replace | `app/src/dialogs/find_replace.rs` | Uses a 500px shared modal; includes mode selection, text/color forms, results and actions. |
| Other dialogs and popups | `app/src/dialogs/`, `app/src/menus.rs` | Some windows use the shared modal builder; others configure egui windows independently. |

Important implementation details:
- `default_panel_groups` uses preselected group positions and widths; `dual_column_groups` has a separate set of coordinates and dimensions.
- `all_panels_floating_groups` begins from the dual-column groups and detaches selected panels into additional floating groups.
- Floating windows use persisted per-group `floating_pos`, `floating_width` and `body_height`; the actual layout renderer must be checked against the current viewport rather than assuming the initial coordinate set works equally well at every size.
- Floating group geometry and some drag/drop calculations use estimated header/body heights. Verify that the drawn frame, hit-test/drop rectangle, drag ghost and magnetic snapping rectangle remain consistent.
- Panel tab labels are measured and elided within caps. Verify that the selected tab remains identifiable and that truncation does not obscure distinctions between similarly named panels.
- The shared modal builder fixes width and disables resizing. Verify every caller against small and large viewports; a shared builder is not proof that each dialog fits or has the right proportions.

## 4. Visual direction

Keep the existing FireCraft/Fireworks-inspired dark-editor character. The aim is a more coherent, precise, professional editor rather than a web dashboard or a generic card-based application.

### Workspace composition

- Maintain the user's chosen open-window state during the review. All intended panel windows remain available and visible.
- Arrange windows with deliberate alignment: consistent column edges, baseline relationships, top offsets and gaps where surfaces belong together.
- Avoid accidental overlaps, near-misses, arbitrary offsets, uneven window edges and ambiguous stacking order.
- Make window grouping legible: related panel windows should appear related through placement, consistent widths, header treatment and shared tab behavior.
- Preserve canvas access and useful working area. Do not solve collisions by silently hiding panels.
- Make initial workspace arrangements responsive to the actual application viewport and work-area dimensions. Avoid relying on a single absolute-coordinate layout that only looks correct at one resolution.
- Define meaningful min/max sizes for each panel group. A small Info panel and a complex Layers/Library panel do not necessarily need identical body heights, but their chrome, margins and alignment should feel related.
- Keep intentional whitespace. Remove accidental whitespace caused by poor allocation, while retaining enough breathing room to separate unrelated surfaces.

### Panel and floating-window chrome

Inspect all visible panel components:
- Header/title placement and alignment.
- Tab labels, selected-tab indicators, tab overflow and active-tab affordance.
- Collapse/expand, float/dock, pin, close, overflow and drag affordances.
- Drag grip size and position, hover/focus/pressed feedback, cursor behavior and tooltip wording.
- Panel borders, background levels, separators, shadow/elevation and corner treatment.
- Content padding, section spacing, row height, label alignment and control widths.
- Scrollbar visibility, scroll ownership, clipped content and nested scroll areas.
- Empty, disabled, loading, unavailable, error and populated states.

The title bar must make the panel identity and available window actions obvious without consuming excessive space. Do not place several unrelated controls at arbitrary corners. Use a consistent layout and reserve adequate hit targets.

Floating and docked versions of the same panel must retain the same content hierarchy and control behavior. Their chrome may adapt to available space, but should remain recognizably the same component.

### Properties inspector and utility windows

The Properties inspector is a primary editing surface, not a miscellaneous drawer. Review:
- Its relationship to the canvas and right docks.
- Header and tab alignment.
- Fill/stroke and color control placement.
- Export/canvas/image/state property rows.
- Horizontal space use, labels, field widths and alignment.
- Docked and floating behavior, minimum size, persistence and restore behavior.
- Whether narrow layouts produce clipped labels, compressed fields or unusable rows.

Review all utility windows (Info, URL, behaviors, Auto Shape properties, CSS, libraries, etc.) as a family. Keep each panel's functionality, but normalize shared chrome and the presentation of its content.

### Dialogs and transient windows

Review Find and Replace and every other dialog independently:
- Width and height relative to content and viewport.
- Header, title, subtitle, close control and body spacing.
- Label-to-input alignment and consistent input widths.
- Form grouping, sections and explanatory text.
- Result count, feedback, progress, warnings and errors.
- Primary/secondary/destructive action placement and button hierarchy.
- Cancel/close semantics, keyboard focus, Escape, Tab order, Enter activation and focus restoration.
- Window center/anchor relative to the application viewport, not the host desktop or a stale position.
- Small-window behavior: scroll content rather than clip controls; ensure footer actions remain reachable.
- Large-window behavior: avoid a narrow, stranded form in an oversized surface.

Do not assume all dialogs should have identical widths. Use consistent layout rules and choose dimensions based on content, task complexity and viewport. Prefer shared primitives where the visual and behavioral contract is genuinely the same.

### Typography and iconography

- Keep small labels legible at the supported display scale; do not rely on a full-desktop screenshot being zoomed in to decipher critical labels.
- Use a clear hierarchy between window title, panel tab, section label, field label, value and helper/status text.
- Use consistent icon size, stroke weight, visual center and alignment.
- Make each icon-only control discoverable through a correct accessible name and tooltip.
- Avoid inconsistent Unicode glyphs or icon styles in the same title bar.
- Preserve compact controls, but do not make important hit targets too small.

## 5. Concrete audit scenarios

### Scenario A — All panels intentionally visible

1. Apply the all-panels-visible/floating diagnostic workspace.
2. Capture the complete application viewport without hiding or closing any panels.
3. Record the actual rectangle for each window: x/y/width/height, title/header rectangle, tab strip and content rectangle.
4. Check alignment, gaps, edges, grouping and overlap using those measured rectangles.
5. Check every panel's title and controls remain visible and readable.
6. Verify the complete set remains accessible at smaller and larger viewports.
7. Change one panel's size/position and confirm that unrelated windows do not jump or lose their saved placement.
8. Save/restart/restore the workspace and compare every group position, width, height, tab and collapse state.
9. Repeat with the intended docked and dual-column arrangements as separate workspace presets.

Acceptance: the deliberately opened panel set remains present, fully reachable, correctly placed and visually coherent. No panel is hidden to make the layout look cleaner.

### Scenario B — Floating window interaction

1. Drag a floating panel by its intended grip/header.
2. Resize where supported.
3. Snap against another floating panel and against dock/canvas edges.
4. Stack above and below another group.
5. Move a tab between groups, tear one out, dock one back and restore the original grouping.
6. Test selected tab changes, collapse/expand, close/focus and reopen.
7. Verify visible frame, pointer hit targets, drop target, ghost and snap geometry agree.
8. Repeat near all four viewport edges and after viewport resize.

Acceptance: no overlap or off-screen placement is introduced unexpectedly; magnetic snapping is predictable; the pointer does not activate panel content during a window drag; saved workspace state restores accurately.

### Scenario C — Properties and utility surfaces

1. Inspect docked Properties at minimum, typical and maximum useful height.
2. Float Properties and inspect sizing, title bar, move/resize, close and redock.
3. Exercise every Properties tab and each color/gradient/field control.
4. Open each utility panel and inspect it at default and narrow widths.
5. Check that related utility windows have consistent chrome and aligned content without forcing identical content layouts.

Acceptance: no clipped values, labels or buttons; content remains usable; docked and floating presentations behave consistently.

### Scenario D — Find and Replace and dialog family

1. Open Find and Replace from the menu and its shortcut/command route.
2. Exercise text mode and color mode, including long text, empty query, match-case, selection-derived colors, results and no-results.
3. Check both actions and Cancel/close; verify keyboard navigation and focus restoration.
4. Repeat at the smallest supported editor viewport and standard/large desktop sizes.
5. Inventory every other dialog and compare its frame/header/body/footer patterns.
6. Check whether a fixed-width, non-resizable modal remains within the viewport and whether the body or footer can be clipped.

Acceptance: correct content hierarchy, clear form alignment, stable modal placement, useful feedback and reachable actions at all supported sizes.

### Scenario E — Whole-window consistency review

Compare the open menu, floating utility panels, docked panels, Properties, canvas overlays and dialogs in one session:
- Do title bars, panel headers and action controls appear to belong to the same product?
- Are margins and gaps consistent where components share the same role?
- Are panel boundaries and floating elevations clear against the canvas?
- Can users identify which window owns a control and which window has focus?
- Are the active panel and selected tab apparent?
- Do popup/dialog layers obscure only what they need to, and do they dismiss predictably?
- Are content rows visually balanced and aligned rather than merely packed tighter?

Record concrete differences with before/after captures. Avoid subjective task descriptions such as “make it prettier” without measurable acceptance.

## 6. Responsive and evidence matrix

At minimum, inspect these application viewport sizes (CSS/logical pixels where applicable):
- 1280 × 720: compact desktop / reduced height.
- 1440 × 900: common desktop.
- 1920 × 1080: large desktop.
- The user's supplied capture: 2048 × 735 host desktop, with the FireCraft viewport recorded separately when captured directly.

Also test:
- Native Windows and Linux; supported WASM browsers.
- 100% scaling and at least one elevated OS display scale.
- WASM browser zoom at 100% and one elevated zoom.
- Dark, light, system and custom themes where supported.
- All-panels-visible, single-dock, dual-column, floating and compact workspace presets.
- Mouse-only, keyboard-only and mixed input; focus changes; Escape; resize; drag/drop.
- First-run defaults and restored saved workspace state.

Each screenshot receipt must state exact source SHA, app build/profile, runtime/platform/browser, application viewport, host display size, OS DPI/browser zoom, theme, workspace preset, open panel set and capture method.

## 7. Finding classification

Do not mark every visual difference as a bug. Use:
- **CONFIRMED:** reproduced functional or layout failure on an identified build.
- **VISUAL-OBSERVED:** visible in the supplied capture, but exact build metadata or reproducibility is incomplete.
- **REVIEW REQUIRED:** a source-level implementation detail or visual choice that needs a real interaction/build check.
- **NOT A DEFECT:** intentional state confirmed by user intent; retain it.
- **FIXED:** regression and exact-build visual/interacting evidence pass.
- **BLOCKED:** a named platform/device or external prerequisite is unavailable.

Initial classification from this review:
- The all-panels-visible state is **NOT A DEFECT**; the user intentionally opened all windows for review.
- Overall panel/window placement, spacing, chrome and hierarchy are **REVIEW REQUIRED**; this screenshot is a broad visual review target, not enough to label each window as broken.
- Hard-coded workspace seed coordinates and dimensions are **REVIEW REQUIRED** for viewport responsiveness and restored layout behavior.
- Find and Replace layout is **REVIEW REQUIRED** at supported viewports; the screenshot does not prove clipping or interaction failure.
- No global instruction to reduce panel density, hide panels or decrease the number of visible windows is authorized.

## 8. Exit criteria

- All intended panel/window surfaces remain available in the review state.
- All-panels-visible, docked and dual-column workspace states have build-matched visual receipts.
- Floating panel positions, sizes, gaps, stacking, docking and drop geometry are internally consistent and viewport-aware.
- Shared panel title bars, tabs, controls, typography, borders, spacing and state treatments are cohesive.
- Properties, utility windows and dialogs have legible, well-aligned content with no clipping or unreachable actions.
- Workspace state (positions, sizes, grouping, active tabs, collapse state) persists and restores correctly.
- Any remaining P1/P2 findings have owners and explicit evidence-backed disposition.
- The independent reviewer repeats all scenarios without assistance from the implementation author.
