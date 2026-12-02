# Responsive, Mobile and Cross-Device Test Plan

## 1. Acceptance philosophy

A responsive build is not mobile support. A screenshot is not an editing workflow. A successful WASM compile is not a physical-device pass.

Every support claim must identify:
- Exact source SHA and release/package identity.
- Browser and browser version.
- OS and OS version.
- Device/model or documented emulation environment.
- Viewport dimensions and device-pixel ratio.
- Input device (mouse, finger, pen, keyboard).
- Workflow performed.
- Expected and observed outcome.
- Screenshot/video/log only where useful, without private document content.
- Known limitations.

## 2. Automated viewport matrix

Keep existing experiment harness dimensions 1360×860 and 960×640. Add representative logical viewport cases:

| Profile | Viewport | Expected presentation |
|---|---:|---|
| Small phone | 320×568 | Phone portrait, compact |
| Standard phone | 360×800 | Phone portrait |
| Phone | 375×812 | Phone portrait |
| Phone | 390×844 | Phone portrait |
| Large phone | 430×932 | Phone portrait |
| Phone landscape | 844×390 | Phone landscape |
| Phone landscape | 932×430 | Phone landscape |
| Small tablet | 600×900 | Tablet |
| Tablet portrait | 768×1024 | Tablet portrait |
| Tablet landscape | 1024×768 | Tablet landscape/compact |
| Compact desktop | 960×640 | Compact or tablet-like |
| Desktop | 1280×800 | Desktop |
| Desktop | 1360×860 | Desktop |
| Desktop | 1920×1080 | Desktop |

Add safe-area variants and a visual-viewport/keyboard-reduced viewport for phone/tablet.

These are test geometries, not claims every device has exact dimensions.

## 3. Layout tests

- No menu label/icon/row is clipped.
- File menu scrolls within safe viewport.
- Top/bottom safe-area controls remain visible.
- Canvas receives non-zero remaining viewport.
- No permanent dock appears in Phone profile.
- Every tool family and panel is reachable.
- Tool-family selection does not unexpectedly block canvas.
- Panel sheet opens/closes without changing document data.
- Tablet portrait and landscape produce intentional layouts.
- Desktop workspace and dock behaviors remain intact.
- High-DPI scaling does not shrink controls or distort coordinates.
- Orientation change during open panel/menu restores valid geometry.
- Text input/dialogs remain visible when keyboard opens.

## 4. Canvas fit/view tests

- Initial app start uses measured Fit in Window.
- Initial zoom is not based on a fixed 50% constant.
- Fit uses actual canvas dimensions after profile layout.
- Landscape and portrait documents fit correctly.
- Collapsing panels changes measured canvas rectangle.
- Fit policy re-runs only after meaningful viewport transition.
- Manual zoom does not reset on ordinary resize.
- Manual focal point is preserved as far as possible on rotation.
- Fit in Window does not mutate document dimensions, object geometry, dirty state or undo history.
- Fit Canvas to Contents remains a separate explicit document edit.
- Enter/exit Immersive preserves selection, tool, page, layer, zoom policy and previous workspace visibility.

## 5. Input/gesture tests

### Single pointer
- Tap Select.
- Drag selected object.
- Brush stroke.
- Pencil stroke.
- Path node placement.
- Text object selection/edit.
- Tool flyout selection.
- Panel sheet interaction.

### Two pointers
- Pan canvas.
- Pinch zoom anchored at gesture center.
- Pinch while object selected.
- Start second touch during provisional one-finger draw.
- End one finger before the other.
- Pointer cancellation.
- Browser interruption.
- Orientation change mid-gesture.

### Long-press
- Empty canvas.
- Selected object.
- Brush active.
- Path active.
- Text object.
- Near safe-area edges.
- Disable long-press and use explicit radial trigger.
- Mouse right-click and keyboard context-menu action.

No case may commit a hidden brush dot, path node or partial object mutation merely because a context menu was requested.

## 6. Radial menu tests

- Compact/Standard/Advanced content correct.
- Radial is default.
- List preference works.
- Selection changes context actions.
- Disabled action state accurate.
- Destructive actions distinguishable.
- Secondary menu returns to parent/center.
- Wheel clamps into safe viewport.
- Menu near edge remains fully visible.
- Outside tap, Escape, cancellation and successful action dismiss correctly.
- Touch target size usable.
- Keyboard and accessibility navigation reach all actions.
- List alternative exposes same applicable actions.
- Menu works in CanvasFocused and Immersive.

## 7. Editing workflow acceptance

Run each workflow on desktop, tablet and phone profiles where browser/engine supports the interaction:

1. Create portrait and landscape document.
2. Draw rectangle, ellipse and freeform/vector path.
3. Edit path nodes/handles.
4. Select, move, resize and rotate objects.
5. Change fill, stroke, gradient and properties.
6. Paint and erase with touch.
7. Paint with supported pressure-sensitive pen.
8. Edit text, including IME composition.
9. Add/reorder/hide/lock layers.
10. Navigate pages and states.
11. Apply live effect/filter.
12. Undo and redo edits.
13. Save project document.
14. Close and reopen it.
15. Import external image.
16. Export supported raster/vector formats.
17. Recover after simulated interruption.
18. Verify orientation change does not modify document geometry.

Validate persisted bytes/document semantics where appropriate, not just UI state.

## 8. PWA acceptance

- Install route works on supported platforms.
- Installed app launches in standalone mode where supported.
- Manifest orientation permits both portrait and landscape.
- Offline cold launch works after cache population.
- App shell and JS/WASM versions cannot mismatch.
- Update available is visible.
- Update is not activated over unsaved work without safe flow.
- App resumes after backgrounding.
- Recovery prompt appears after interruption.
- Storage quota and persistence denial are handled.
- User can export/backup documents.
- PWA mode does not rely on address-bar dimensions.

## 9. WebOS acceptance

- App launches at correct host window dimensions.
- Host can open/import document.
- FireCraft can save/export through host.
- App-private storage remains isolated.
- Host save failure does not clear FireCraft dirty state.
- Suspend/resume preserves document.
- Host close follows unsaved-work confirmation.
- WebOS phone app window selects FireCraft Phone profile.
- WebOS desktop window selects profile from available viewport.
- Standalone PWA works without WebOS.
- Host protocol fixtures pass in both repositories.

## 10. Accessibility acceptance

- Visible controls have names/labels.
- Keyboard navigation and focus remain usable.
- No hover-only operation.
- Browser WASM focus is visible.
- Contrast meets project requirements.
- Touch targets meet WCAG 2.2 AA target-size rules or documented spacing/equivalent exception.
- Gesture-only actions have visible/keyboard alternatives.
- Reduced motion affects menu/sheet animations.
- Screen-reader support is evaluated using actual accessibility tree, not inferred from canvas ARIA attributes.
- Text scaling/zoom does not make critical controls unreachable.

Do not claim WCAG conformance until criterion-by-criterion audit is complete.

## 11. Physical-device matrix

At minimum, use representative:
- Android phone with Chromium-based browser.
- Android phone with lower memory/older GPU.
- iPhone with supported Safari.
- iPad/tablet with touch and stylus where available.
- Desktop with mouse and keyboard.
- Touch-capable convertible/laptop.

Record model, OS, browser, viewport, devicePixelRatio, touch points, pen model and supported metadata.

Simulator/emulator supplements but does not replace physical input tests for pressure, palm behavior, haptics, browser keyboard and lifecycle.

## 12. Performance metrics

Record, do not guess:
- Cold PWA startup to interactive canvas.
- Warm startup.
- WASM download/instantiate time.
- Idle and large-document memory.
- Frame time during pan/zoom.
- Brush stroke latency and sample count.
- Large canvas render behavior.
- Layer/object count at which frame time degrades.
- Save/export duration and peak memory.
- Resume/recovery duration.

Set numeric release thresholds after collecting baseline on representative low/mid/high hardware. Do not invent universal thresholds from desktop results.

## 13. Evidence/release rules

- One browser pass supports only that browser/device combination.
- Browser automation certifies layout and interaction logic, not hardware pressure/palm behavior.
- Compile/test suite does not certify PWA installation.
- WebOS registry entry does not certify WebOS compatibility.
- Manifest/service worker do not certify offline editing.
- Keep failing/unverified cases visible.
- Update public support claims only after evidence is recorded.
