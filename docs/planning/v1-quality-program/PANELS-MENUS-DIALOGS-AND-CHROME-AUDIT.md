# Panels, Menus, Dialogs, and Application Chrome Audit

## Audit every concrete surface

Do not infer completion from the 2026-11-26 UI integration gap matrix. That records architectural integration at a point in time, not proof of each panel's binding, semantics, finish or acceptance at current SHA.

Regenerate current inventory first. Starting panel checklist, not fixed count:
- Layers
- Styles
- Color Palette / Palette
- Color Mixer
- Swatches
- History
- Optimize
- Align
- Path
- Pages
- States / Switcher
- Info
- Special Characters
- Image Editing
- Auto Shapes
- Auto Shape Properties
- Document Library
- Common Library
- CSS Properties
- URL
- Behaviors
- Slices
- every other panel in current registry.

## Panel acceptance contract

### Presence and reachability
- Correct name/icon and menu/command entry.
- Open/close/collapse/expand/tab/pin/float/dock as supported.
- Correct default side/order and persistence.
- No duplicate entry/stale panel body.
- Controls reachable by keyboard/pointer where expected.

### Real model binding
- Empty, no selection, one selection, multi-selection, wrong object type and locked/hidden object states.
- Values reflect document/model, not stale local copies.
- Editing changes intended object and nothing else.
- Invalid input is rejected with useful message and no partial mutation.
- Mutations use shared command/engine, undo and dirty state.
- Undo/redo restores panel value and document.
- Save/reopen persists intended state.
- Selection/page/layer changes refresh panel.
- No panel-specific shadow model becomes alternate authority.

### Visual/interaction quality
- Header/tab alignment, padding, density, typography, icons and grouping.
- Label/value alignment, units, dropdown affordances, validation.
- Empty/loading/error/disabled states.
- Scroll, overflow, truncation and resize limits.
- Focus order, tab/enter/escape, shortcuts and focus restoration.
- Dark/light theme, DPI and narrow workspace.
- Tooltips explain non-obvious controls without clipping.
- Purposeful, interruptible animations.
- Persisted layout does not corrupt workspace.

### Panel-specific scenarios
- Layers: add/remove/rename/reorder/duplicate/lock/hide/indent/group; selection sync; drag target; nesting/masks.
- Styles: apply/update/rename/delete/duplicate/import/export; update instances where contract requires; preview/scale; undo/persistence.
- Palette/Swatches: pick/add/edit/delete/reorder/import/export, document/global scope and color synchronization.
- Color Mixer: input modes/conversion/alpha/hex validation/gamut/rounding/eyedropper/fill-stroke sync.
- Pages/States/Switcher: create/rename/duplicate/reorder/delete, master/current, object/state relationship, preview/playback if applicable, persistence.
- Optimize: settings match exporter; preview/final export agree.
- Path/Align: panel actions change actual path/selection and are undoable.
- Libraries: asset identity/insert/duplicate/missing resource/import/export; no fake proprietary assets.
- CSS/URL/Behaviors/Slices: values bind to actual web objects and exported output.
- History: navigation/revert, disabled boundaries, grouped transactions and dirty state.

These are prompts to discover tests, not claims every operation exists. Confirm feature contract and document genuine deferrals.

## Tool palette and options

User audit explicitly identified bad tool-widget padding. Measure:
- outer panel inset;
- group spacing;
- cell/icon bounds;
- selected tool styling;
- two-column/collapse/iconic/expanded modes;
- flyout hitbox, placement, open/dismiss;
- footer controls and Fill/Stroke/screen-mode;
- labels/shortcut tooltips and keyboard cycling;
- density at minimum window and Windows 100/125/150/200% scale.

Audit every tool's option strip/context-sensitive settings. One coherent visual system must govern cells, flyouts, controls, status and footer.

Specific request: GitHub link in Help/About or chrome must render as GitHub icon only, with accessible name/tooltip. No visible “GitHub” beside icon unless an accessibility mode requires it.

## Menus

- Verify every root/submenu against selected CS6 contract.
- Check label/order/grouping/separators/accelerator/disabled/checked state/dispatch.
- Keyboard: open, arrows, Home/End, Enter, Escape, submenu forward/back, mnemonic/Alt and focus restoration.
- No apparently active inert row.
- No command reports success without observable result.
- Known gap explicitly disabled/labelled and disposition recorded.
- Popup fits bounds, scrolls and aligns to trigger.
- Screenshot every root menu and submenu, including long/disabled/checked rows.

## Popups, dialogs and built-in windows

Audit every modal, popup and utility window:
- new document;
- open/import/file chooser wrappers;
- export/optimization;
- preferences/settings;
- keyboard shortcuts;
- color/style/resource pickers;
- text/object edit popups;
- AI/assistant/diagnostics;
- about/help/feature/feedback;
- preview/timeline/slice/hotspot/HTML-web export/confirmation;
- every other dialog discovered.

Each gets consistent title/header/icon, deliberate dimensions, hierarchy, padding/gaps/type, aligned controls/units, default/focus, keyboard tab order/Enter/Escape/cancel, validation/errors, disabled/loading/error, scroll/clipping, DPI/minimum window, state commit/rollback, buttons/destructive hierarchy, screenshot and real-operation receipt.

## Shared visual system

Audit theme tokens and shared renderers:
- spacing/control/row heights;
- typography;
- icon size/stroke;
- border/radius/elevation;
- panel header/tab variants;
- focus/hover/pressed/disabled;
- modal sizing/footer;
- motion/easing.

Refactor only after proving inconsistency and defining regression tests. Do not create abstraction without a second real consumer. Preserve command/document semantics.

## Acceptance

Every panel/menu/dialog/toolbar inventory record has expected behavior, real model/command binding, required screenshot states, interaction/persistence evidence, score ≥9 in each dimension and no P0/P1.
