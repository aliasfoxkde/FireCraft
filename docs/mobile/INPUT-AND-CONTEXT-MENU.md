# Touch, Gesture Arbitration and Context Menu Specification

## 1. Goals

- Make the same tools and operations natural with mouse, keyboard, touch and pen.
- Add predictable two-finger canvas navigation.
- Add long-press context actions without creating unintended edits.
- Make the Radial context menu the default across profiles.
- Retain a traditional List menu mode.
- Use one action model for radial, list and keyboard renderers.
- Keep interaction targets usable at current device scale and safe viewport.

## 2. Current input path

In the experiment, app/src/canvas.rs reads egui pointer state directly and dispatches to the active tool. Primary pointer-down can immediately start object selection, brush strokes, path-node placement or other tool operations. A secondary click stores context_menu_pos and renders canvas_context_menu() as a rectangular foreground Area.

This is a useful foundation, but one gesture must have one owner.

Do not add a long-press check only after the existing tool pointer-down path. That risks a brush dot, path node or selection edit before the menu appears.

## 3. Input capability and normalized model

Create a small input-domain model rather than spreading browser event checks through canvas/tools code.

~~~rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerDevice {
    Mouse,
    Touch,
    Pen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputIntent {
    Tap,
    Draw,
    Drag,
    Pan,
    Pinch,
    Context,
    Cancelled,
}
~~~

The browser adapter may provide device metadata. egui remains the primary event transport for supported events. Retain pointer identity when available so multiple touches and active pen input can be distinguished.

Resolved workspace profile and input capability are separate. A touch laptop may use desktop layout with touch-appropriate hit targets.

## 4. Gesture arbitration state machine

Intended flow:

~~~text
PointerDown
   |
   v
PendingContact
   |-----------------------|
   |                       |
movement threshold         stationary hold threshold
exceeded                   exceeded
   |                       |
   v                       v
Draw/Drag/Pan intent       Context intent
   |                       |
dispatch buffered          cancel pending edit,
samples to tool             open context menu
   |
   v
PointerUp / Cancel
   |
commit or safely rollback
~~~

The recognizer distinguishes tap, continuous draw, drag, pan, pinch and context invocation.

### Required rules

- On touch pointer-down, do not irreversibly mutate the document before recognizer classification.
- Buffer enough early samples to start a stroke/drag without losing the initial segment.
- Where practical, render a provisional stroke preview while deferring document mutation/undo commit until classification is stable.
- Recognized long-press cancels pending edit before opening menu.
- pointercancel, lost capture, browser interruption or orientation change closes/cancels the current gesture without partial undo state.
- Mouse right-click remains immediate.
- Pen barrel/secondary button uses secondary-button event when exposed.
- Multitouch takes precedence for viewport pan/pinch and must not also start one-finger drawing.
- No tool receives duplicate down/up events when gesture is reclassified.

### Long-press conflict strategy

The product requirement is that long-press opens context menu without creating a stray brush dot.

Implement a pending-touch transaction:

1. Store down position, pointer ID, timestamp and active tool.
2. Buffer early movement samples.
3. If movement exceeds the configured drag threshold before hold timeout, dispatch down and buffered samples to active tool.
4. If hold threshold is reached without meaningful movement, cancel pending tool action and open radial menu at original position.
5. If pointer releases before either threshold, resolve it as tap and deliver normal tap action.
6. If a second touch appears, transition to multitouch navigation and safely reconcile any provisional one-finger interaction.

A transient stroke preview may begin before document commit so the user does not perceive sluggish drawing. Measure this carefully; do not introduce a fixed delay into pen/stylus drawing.

Provide a preference to disable touch long-press and use the explicit radial-menu trigger.

## 5. Default gesture map

| Input | Default action | Notes |
|---|---|---|
| One-finger tap | Current tool tap/select | Existing tool semantics |
| One-finger drag | Current tool draw/drag | Active tool owns gesture |
| Two-finger drag | Pan canvas | No document mutation |
| Two-finger pinch | Zoom at gesture center | Preserve focal document point |
| Two-finger rotation | Disabled by default | Optional future mapping |
| Long-press | Radial context menu | Pending edit cancelled first |
| Mouse right-click | Radial context menu | List mode user-selectable |
| Pen secondary/barrel | Radial context menu if exposed | Capability detected |
| Keyboard context key | Context menu with keyboard focus | Radial/list keyboard navigation |
| Dedicated menu control | Radial context menu | Available if long-press disabled/conflicts |

Two-finger tap undo is not enabled by default. It may be considered later as an explicit configurable gesture after accidental-trigger testing.

## 6. Multitouch pan and zoom

egui 0.37 InputState exposes multi_touch() with gesture center, translation delta, zoom delta, rotation delta and touch count.

Use this before implementing a browser-only pinch recognizer. Verify behavior on each browser/OS because egui documents backend/device limitations.

Illustrative canvas adapter:

~~~rust
let gesture = ui.input(|input| input.multi_touch());

if let Some(gesture) = gesture {
    if gesture.num_touches >= 2 {
        app.pan_canvas(gesture.translation_delta);

        if (gesture.zoom_delta - 1.0).abs() > 0.001 {
            app.zoom_canvas_at(
                gesture.center_pos,
                gesture.zoom_delta,
            );
        }
    }
}
~~~

Helper names are proposed seams; they may not exist in current source.

Zoom is anchored at gesture center. Compute the document-space point under the center before scaling, apply zoom, then adjust pan so the same document point remains under the new center.

Use egui zoom_delta() as a fallback where appropriate. Do not rotate the document from multi-touch rotation delta unless the user explicitly enables a future rotation gesture.

## 7. Radial menu — product behavior

**Default style:** Radial  
**Default detail:** Standard  
**Alternative style:** List  
**Supported on:** desktop, tablet and phone

The Radial menu is a context-aware command navigator. It uses shared command/action identifiers and current selection state.

### Anatomy

- Center hub: FireCraft mark or neutral center control; tap center dismisses or navigates back.
- Primary sectors: categories/high-frequency actions.
- Secondary level: sub-actions for selected category.
- Selection highlight: clear focus and readable label.
- Disabled actions: visible disabled state and reason/tooltip where useful.
- Safe positioning: wheel must not clip behind notches, home indicators, app edges or browser UI.

Avoid displaying many tiny sectors simultaneously.

### Detail levels

| Level | Proposed sectors | Behavior | Initial diameter target |
|---|---:|---|---:|
| Compact | 4 | Highest-frequency actions | About 176–200 logical points |
| Standard | 6 | Main contextual categories | About 216–240 logical points |
| Advanced | 8 | Expanded categories; secondary ring/submenu on selection | About 248–280 logical points |

These are design targets, not fixed sizes. Clamp to the safe viewport and prioritize usable touch targets. If Advanced cannot fit safely, reduce radius and reveal a secondary wheel/sheet.

### Activation

- Mouse: right-click opens immediately at pointer.
- Touch: long-press opens after configured hold threshold if no draw/drag intent was recognized.
- Pen: use secondary/barrel button when available.
- Keyboard: open from context-menu key or command shortcut and provide deterministic keyboard focus.
- Accessibility: expose an equivalent navigable list regardless of visual wheel style.

### Selection

Support:
- Tap/click a sector.
- Press-drag from center toward a sector and release.

Initial release should prioritize reliable tap selection. Marking-menu directional selection may be enabled after testing. Do not require complex radial gesture completion for basic access.

### Position and safe bounds

Use safe content rectangle, not raw canvas/window rectangle:
- Anchor initially at long-press/right-click position.
- Shift inward if wheel would clip.
- If anchor is near safe edge, place center so active ring remains inside.
- Retain original invocation point for context hit-testing.
- Dismiss on outside tap, Escape, cancellation or successful action.
- Prevent accidental dismissal from second finger during gesture transitions.

## 8. Context-sensitive action catalogue

Build ContextActionModel from active document, selection, tool and capabilities. Do not hard-code a separate action list in each renderer.

### No selection
- Undo/Redo according to history.
- Paste.
- Choose Tool.
- Fit in Window.
- Canvas presentation/immersive mode.
- Canvas/document actions that make sense without selected object.

### Single object
- Cut, Copy, Duplicate, Delete.
- Transform.
- Arrange.
- Properties.
- Styling.
- Type-specific actions.

### Multiple objects
- Group/Ungroup where applicable.
- Align/Distribute.
- Transform.
- Arrange/front/back.
- Copy/Cut/Delete.
- More actions.

### Path
- Edit path points/Subselection.
- Add/remove node.
- Convert to path where applicable.
- Join/split.
- Boolean path operations where selection permits.
- Transform and styling.

### Text
- Edit Text.
- Font/size/format.
- Fill/color.
- Alignment.
- Arrange/transform.

### Bitmap
- Crop.
- Transform.
- Raster filters.
- Adjustments.
- Copy/duplicate/delete.
- Selection/mask actions only if supported by final engine.

### Slice/hotspot
- URL.
- Behavior.
- Export/web settings.
- Arrange and properties.

Action catalogue must reflect actual merged command inventory. Do not advertise a command that is not implemented.

## 9. Context-menu settings

Proposed settings:
- Style: Radial / List.
- Detail: Compact / Standard / Advanced.
- Long-press enabled.
- Hold duration.
- Menu size: Automatic / Smaller / Larger.
- Haptics: Off / On where supported.
- Marking gesture enabled.
- Radial on all profiles or touch profiles only.
- Restore defaults.

Default: Radial + Standard + Long-press enabled + Automatic size. Haptics default off until platform support and preference are verified.

Settings should be per profile/device where users may have meaningfully different preferences. They must not fork the command model.

## 10. Traditional List alternative

The List renderer:
- Uses the same ContextActionModel.
- Scrolls within safe viewport.
- Groups actions and separates destructive actions.
- Shows shortcuts on desktop/keyboard profiles.
- Uses larger touch rows on touch profiles.
- Supports keyboard focus/accessibility labels.
- Preserves disabled-state explanations.
- Never opens off-screen.

The existing rectangular context menu is the starting renderer to refactor, not a second action implementation to retain unchanged.

## 11. Gesture settings and accessibility

Expose:
- Touch long-press enable/disable.
- Hold duration and drag-threshold presets.
- Two-finger pan/pinch enable/disable.
- Gesture sensitivity.
- Optional user mappings.
- Larger hit targets.
- Alternative list menu.
- Reduced-motion option.

No critical command may be gesture-only. Provide a visible control, command palette, menu or accessible panel route.

## 12. Acceptance tests

- Long-press creates no brush dot or document object.
- Long-press adds no path node.
- Normal tap/short brush strokes have no noticeable delay.
- Drag selection and drawing are not misclassified as long-press.
- Two-finger pan does not move selected document objects.
- Pinch zoom is anchored at gesture center.
- Pointer cancellation leaves no uncommitted undo record.
- Mouse, touch, pen and keyboard open the same menu model.
- Radial detail levels remain within safe bounds at 320×568 and larger.
- List exposes every applicable action radial exposes.
- Selection type changes actions correctly.
- Disabled actions are not executable.
- No menu action bypasses shared editing commands.
