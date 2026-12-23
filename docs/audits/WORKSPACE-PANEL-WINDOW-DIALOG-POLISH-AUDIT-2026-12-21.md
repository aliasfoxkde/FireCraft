# Individual Panel, Window and Dialog Component Polish Audit

**Audit date:** 2026-12-21  
**Review evidence:** user-provided 2048 × 735 desktop capture with all panel/window surfaces deliberately opened for inspection.  
**Implementation scope:** shipped standalone GUI and WASM editor in `app/`; shared code only where presentation behavior is genuinely shared.  
**Parent audit:** [UI Interaction and Visual Quality Audit](UI-INTERACTION-AND-VISUAL-QUALITY-AUDIT-2026-12-21.md)  
**Design authority:** [`docs/DESIGN.md`](../DESIGN.md).

## 1. User intent and scope

The user intentionally opened all available panels and windows so their individual visual design and functionality could be reviewed together. The available workspace modes and the way panels are arranged as a whole are already working well.

**Do not redesign workspace modes or the overall panel arrangement.** Do not change panel count, hide panels, collapse sections, reflow the workspace, alter dock/float mode behavior, or reposition every window as a response to this screenshot.

The request is to improve the **individual panels and windows**:
- Their header/title-bar design and controls.
- Tab presentation and active/inactive states.
- Internal layout, alignment, spacing and grouping.
- Labels, input widths, value columns, buttons, iconography and typography.
- Use of available space within each panel.
- Selected, unselected, multi-selected, disabled, empty, error and tool-context states.
- The bottom Properties inspector as its contents dynamically change with the current selection or active tool.
- Standalone dialogs and transient popup windows as individual components.

Panel density is not inherently a defect. Maintain the compact, information-rich character expected of a professional graphics editor. Improve the visual organization and usability of the information that is already there. Do not add broad empty padding or oversized dashboard-style cards.

## 2. What the screenshot establishes

The full application view is useful as a **component inventory and side-by-side visual comparison**. It exposes many individual surfaces in one build, including:
- Docked panel groups and their tab strips.
- Separate floating utility/panel windows.
- Color Palette, Layers, Styles, Auto Shapes, Pages and History surfaces.
- Info, URL/Behaviors and other inspector-style panels.
- The bottom Properties inspector.
- The Find and Replace dialog.
- The menu and editor chrome surrounding those components.

The screenshot does not establish that every panel's internal controls are fully exercised. Nor is it evidence that workspace modes or window arrangement are defective. Treat it as a catalogue of components to inspect individually.

The bottom Properties area is a particularly important review target. Its content is dynamic: no selection shows document/canvas properties; selecting different objects changes which fields and controls are shown; multi-selection has its own aggregate state; and active tools can expose tool-specific options. The reference image shows only one of those states. Capture and validate the other states deliberately.

## 3. Source-backed implementation map

Use these source locations as entry points. Follow the live call graph and current implementation rather than assuming these are the only files involved.

| Component | Source owner | Review target |
|---|---|---|
| Shared dock-panel header/content | `app/src/panels/mod.rs::panel_impl` | Header height, tab sizing, chevron, grip, title, borders, body inset and scrolling. |
| Panel-group window | `app/src/panels/mod.rs::panel_group_widget` | Per-window title/header controls, tab row, collapse affordance, body start, active tab, drag affordance and shared chrome. |
| Panel registry | `app/src/panels/mod.rs::PANELS`, `PanelDescriptor` | Individual panel identities, default content heights and render functions. |
| Individual panel bodies | `app/src/panels/bodies.rs`, `app/src/panels/properties.rs`, `app/src/panels/code_workspace.rs` and panel modules | Consistency, hierarchy, content alignment, action placement, scrolling and live behavior. |
| Bottom Properties tabs | `app/src/layout/chrome.rs::bottom_properties_dock` | Properties, Symbol Properties, Extensions and provider-gated extension tabs; tab/header layout and resize affordance. |
| Dynamic Properties content | `app/src/panels/properties.rs::properties_panel`, `properties_body` | No-selection/document state, tool-specific state, single-object properties, multi-selection and object-type-specific controls. |
| Shared dialog chrome | `app/src/dialogs/mod.rs::modal_window`, `dialog_header`, `dialog_action_bar` | Title, explanation, modal frame, sizing policy, focus/navigation and footer actions. |
| Find and Replace | `app/src/dialogs/find_replace.rs` | Form layout, field sizing, mode-dependent content, result feedback and action placement. |
| Other dialog/window surfaces | `app/src/dialogs/`, `app/src/menus.rs` | Consistency and quality of each concrete dialog/window; do not force identical layouts where content differs. |
| Design system | `docs/DESIGN.md`, `app/src/theme.rs` | Existing color, typography, spacing, borders, surfaces and state tokens. |

### Dynamic Properties implementation details to verify

Current source in `app/src/panels/properties.rs` establishes several concrete states:

- With no selected object, the inspector shows document/canvas-level properties.
- A single selected object gets an identity/thumbnail and geometry fields, followed by appearance and shape/object-specific sections. The supported branches include text, slices/hotspots, groups and bitmap-specific controls among other shape families.
- When at least two objects are selected across the primary and extra-layer selection sets, the inspector switches to an aggregate block. It currently exposes Group, Duplicate, Delete, Align Selection, fill/stroke, opacity and a shadow action, then returns rather than rendering the single-object inspector.
- The aggregate branch's activation condition includes `selected_set` and `selected_extra_layers`, while its visible “Objects Selected” label is currently derived from `selected_set.len()`. Explicitly verify the reported count when selections span layers; do not assume the label is correct from the branch condition alone.
- Tool-specific controls can render before the multi-selection/single-selection split. Verify which active-tool options remain relevant and whether they are clearly distinguished from object properties.
- Symbol-specific information is in the separate Symbol Properties tab. Confirm selection changes between symbol/non-symbol instances update the tab content and action availability correctly.

This is a source-backed test map, not a claim that these states are currently broken. Record the exact expected controls for each state and create regressions for selection cardinality/type transitions.

### Current implementation details to verify

- The dock panel group uses a 22px header in `panel_group_widget`; the related `panel_impl` container uses a 20px bar. Audit whether their visual roles justify the difference or whether the same header hierarchy should be shared.
- `panel_impl` uses an outer frame, small inner margin, hand-drawn tab strip and optional bounded body scroll region. Review the actual spacing and hit areas as rendered.
- The panel registry contains distinct renderers and default heights. Inspect every registered panel, not just the most visible ones.
- The bottom Properties dock creates tabs for Properties, Symbol Properties and Extensions, then adds extension-owned tabs only when enabled. Inspect every state and make tab contents visually coherent.
- `properties_panel` first handles tool-context controls and then selection/document properties. Verify that state transitions are intuitive and that switching selection/tool never leaves stale or misleading controls visible.
- The current shared `modal_window` is centered, fixed-width and non-resizable. Review whether each caller's own content and supported viewport justify that policy; a shared helper does not imply every dialog needs the same size.
- Find and Replace uses a 500px shared modal and contains text and color modes with different controls. Audit both modes rather than only the initially visible form.

These are source-backed review targets, not automatic defect claims. Only change implementation details after inspecting the visible component and its actual workflow.

## 4. Individual component design requirements

### Panel/window header and title bar

Review every docked and floating panel window as its own component.

- Give the panel a clear, consistently aligned identity.
- Make collapse, close, pin/float/dock, overflow and drag affordances distinguishable where those actions exist.
- Align icon centers, labels and action groups; avoid controls that drift vertically or collide with titles.
- Maintain useful hit targets and hover/focus/pressed/disabled feedback.
- Use a consistent hierarchy for the panel title, tabs, and content.
- Do not use arbitrary glyphs or inconsistent icon styles where the project icon system has an appropriate icon.
- Ensure the header does not consume more vertical space than its role requires, but do not shrink controls below usable size.
- Do not remove functionality to simplify the header.

### Tabs and panel content

- Make active tabs immediately identifiable without overpowering the panel.
- Ensure long or similar tab names remain distinguishable; truncation must not make two controls ambiguous.
- Align tab baselines, padding, selected underlines/fills, separators and overflow affordances.
- Organize each panel's content into meaningful visual groups.
- Align labels and controls into consistent rows/columns; numeric fields should line up.
- Use compact spacing deliberately. Avoid both cramped control collisions and unexplained excess gaps.
- Use section headings and separators only where they improve scanning.
- Keep scroll ownership predictable. Avoid nested scroll areas that fight each other.
- Do not clip fields or hide actions at the panel's normal supported size.
- Empty, unavailable, loading, disabled and error states must explain what is happening and what the user can do next.

### Panel-specific content

Review each registered panel independently:
- Optimize, History, Align, Path.
- Pages, States, Layers, Behaviors.
- Styles, Color Palette, Color Mixer, Swatches, Info.
- Special Characters, Image Editing, Auto Shapes, Auto Shape Properties.
- Document Library, Common Library, CSS Properties and URL.
- Extension-backed panels such as Intelligence, Notebook, Terminal and Debug when enabled.

Do not merely standardize all panels into identical bodies. Their controls and content differ. Standardize the shared component language while respecting each panel's workflow and information hierarchy.

### Bottom Properties inspector: dynamic states

This is a mandatory, high-priority audit. Do not validate Properties using only the empty-document screenshot.

Capture and exercise at least these states:

1. **No selection:** document/canvas properties such as canvas size, background, resolution and fit actions.
2. **Single vector selection:** position, dimensions, appearance, fill, stroke, opacity, geometry and supported shape-specific properties.
3. **Path selection:** path/point and path-specific values, including relevant selected-node context where supported.
4. **Text selection:** content/font/typography/layout controls and their relationship to the selected text object.
5. **Bitmap selection:** image dimensions, pixel/channel/mask and applicable image controls.
6. **Group or nested selection:** group-level values and clear indication of which object is being edited.
7. **Symbol instance selection:** Symbol Properties tab and instance-specific controls.
8. **Web object selection:** slice/hotspot/URL/behavior controls where applicable.
9. **Multi-selection:** selected object count, common/aggregated values, mixed values and controls that can safely apply to all selected objects.
10. **Tool-context state:** applicable options for tools that expose their own properties (for example brush/eraser/stamp/fill/picker/shape tools).
11. **Extension tabs:** disabled extensions absent; enabled extension tabs presented with the same quality as core tabs.
12. **Transitions:** select, deselect, change object type, enter/exit text edit, change tool, change active layer/page/state, and switch from one selection cardinality to another.

For every state, verify:
- The right controls appear and irrelevant controls disappear.
- Labels clearly describe the active target and units.
- Controls fit the available width and align consistently.
- Mixed values are communicated honestly; no stale value from the previous selection is shown as though it belongs to the new selection.
- Editing a value affects the intended object(s) and supports undo/redo and persistence.
- Resizing the Properties panel does not clip or scramble its controls.
- The inspector remains understandable as its content changes, without abrupt unrelated layout jumps.

Where selection/tool context changes which controls are shown, build explicit harness/E2E transitions. Static screenshots alone are insufficient.

### Dialogs and transient windows

Review every dialog as an individual component:
- Header/title and explanatory text.
- Content width, form alignment and field sizing.
- Grouping and hierarchy of options.
- Results, validation, warnings, errors and progress.
- Primary, secondary and destructive action hierarchy.
- Consistent button spacing and alignment.
- Cancel/close semantics, Escape, Enter, Tab/Shift+Tab, focus order and focus restoration.
- Content scrolling and action reachability at supported viewport sizes.

Find and Replace must be tested in both text and color modes, including no-results and populated-results states. Do not force all dialogs to identical widths or heights; choose dimensions from their content and workflow. Avoid a generic card redesign.

### Visual system

Use `docs/DESIGN.md` and the existing runtime palette as the authority:
- Keep the FireCraft/Fireworks-inspired dark-editor visual identity.
- Preserve compact control scale, but improve legibility and alignment.
- Use a clear type hierarchy between title, tab, section label, field label, value and secondary help.
- Use consistent border/surface roles, spacing, control heights and icon weight.
- Make selected, focused, hovered, pressed, disabled, warning and error states distinct.
- Avoid gratuitous shadows, rounded cards, excessive padding and decorative dividers.
- Avoid hard-coded one-off colors or typography where shared design tokens already cover the role.

## 5. Audit workflow

### A. Individual panel inventory

Create one row per concrete panel/window. Record:
- Panel ID/title and source renderer.
- Shared header/content primitive used.
- Default and useful minimum size.
- Main actions and key controls.
- Empty, populated, disabled/error and selected states.
- Known layout and interaction issues.
- Regression test(s) and visual receipt(s).
- Final disposition: FIXED, ACCEPTED, BLOCKED or tracked follow-up.

### B. Inspect each panel individually

For every component:
1. Open the panel in its normal intended docked or floating presentation.
2. Capture its full body and header at a readable scale.
3. Exercise every tab, button, selector, field, menu and contextual action.
4. Check labels, tooltips, keyboard focus, shortcuts, hit targets and cursor feedback.
5. Resize the individual panel where the UI supports it; inspect its useful minimum/maximum content area.
6. Check clipping, scroll behavior, value alignment, inconsistent padding and visual hierarchy.
7. Verify disabled, empty, unavailable, loading, warning, error and populated states as applicable.
8. Save/reopen or switch context where state persistence is part of the feature.
9. Capture before/after images from the exact source builds when changing the component.
10. Add concrete defects to the task ledger; do not leave obvious issues for the user to discover.

### C. Dynamic Properties validation

Use a real representative document with multiple object types. Drive selection and tool changes through the UI. Capture each state listed above and verify the inspector updates correctly. Include multi-selection with both common and mixed values. Record any object type or tool context for which Properties is intentionally not available.

### D. Dialog validation

Open each dialog from all supported entry points. Exercise every mode, input and action. Record at least one baseline and one state-transition capture. Check keyboard navigation and dismissal without relying solely on the mouse.

## 6. Evidence protocol

Every visual receipt must contain:
- Finding/task ID and final status.
- Exact source SHA and app version/build profile.
- Runtime/platform/browser.
- Application viewport and UI scale/OS DPI/browser zoom.
- Theme and the individual panel/dialog being captured.
- Panel state (tab, selected object type/count, active tool, populated/empty/error state).
- Reproduction or interaction steps.
- Before and after screenshot paths, where applicable.
- Related automated regression/E2E test and its exact result.
- Any limitations or blocked environments.

Use individual component captures at a readable scale. A full-workspace screenshot is useful as an overview but cannot replace a close-up of a panel's controls or a dynamic Properties state. Do not claim success from a screenshot of the static/default state alone.

## 7. Explicitly out of scope for this pass

The following are already working well according to the user and must not be redesigned as part of this request:
- Workspace modes/presets.
- Overall panel arrangement and window positioning as a whole.
- The mechanism for switching between docked, floating, dual-column or other workspace modes.
- The fact that many panels are visible at once in the supplied screenshot.

Preserve existing docking, floating, grouping and workspace-mode behavior. A component change must not regress those interactions, but this audit does not request a redesign of them.

## 8. Exit criteria

- Every individual registered panel/window has been inspected and has an evidence-backed disposition.
- Shared panel/window chrome is cohesive and all controls have clear placement and states.
- Panel bodies have deliberate spacing, grouping, alignment, control sizing and scroll behavior.
- The bottom Properties inspector has been verified across no-selection, single-object, object-type-specific, multi-selection, tool-context and extension states.
- Dialogs have correct content hierarchy, usable proportions, legible form controls and keyboard/focus behavior.
- No P0/P1 component-level UI defect remains open.
- The full-panel screenshot remains a valid diagnostic state; workspace modes and overall arrangement are unchanged except for regression fixes strictly required by component changes.
- An independent reviewer passes the same individual component workflows and dynamic Properties transitions.
