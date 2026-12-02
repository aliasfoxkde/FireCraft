# Stylus, Brush Sampling and Mobile Text Input

## 1. Purpose

Stylus and text entry are core creative workflows. They affect brush engine, event sampling, palm mitigation, undo history, browser keyboard and text composition.

The experiment uses eframe/egui 0.37. It does not install a dedicated browser PointerEvent adapter for pressure/tilt/twist/coalesced pen samples. Do not assume generic pointer events provide all stylus metadata.

## 2. Normalized pointer sample

Proposed input structure:

~~~rust
#[derive(Clone, Copy, Debug)]
pub struct PointerSample {
    pub pointer_id: u64,
    pub device: PointerDevice,
    pub position: egui::Pos2,
    pub pressure: f32,
    pub tilt_x: f32,
    pub tilt_y: f32,
    pub twist: f32,
    pub timestamp_ms: f64,
}
~~~

Exact types may change. Keep normalized model independent of web_sys so stroke engine/tests can run natively.

For mouse/finger input, provide sensible defaults when pressure/tilt is absent. Do not confuse unsupported pressure with guaranteed zero pressure.

## 3. Browser adapter

Use Pointer Events for browser pen metadata where supported.

Relevant fields:
- pointerType: mouse, pen or touch.
- pointerId: identity across gesture.
- pressure: normalized pressure.
- tiltX and tiltY.
- twist.
- getCoalescedEvents(): higher-granularity samples for a dispatched pointer move.

Coalesced-event support is not universal. Feature-detect it and fall back to original event.

The browser adapter must:
- Register only against FireCraft canvas or a scoped input surface.
- Normalize pointer coordinates to egui/canvas logical coordinates.
- Include device-pixel-ratio and canvas scaling in coordinate tests.
- Respect pointer capture.
- Handle pointercancel and lostpointercapture.
- Remove listeners when WebRunner/app is disposed or reinitialized.
- Avoid duplicate listeners after PWA resume/restart.
- Bound event/sample buffers.
- Avoid an unbounded sample queue per frame.

Process coalesced samples in timestamp order. Do not use predicted events as authoritative document geometry; they may be used for transient preview only.

## 4. Stroke architecture

Separate input sampling, stroke construction and document mutation:

~~~text
Pointer Events / egui events
           |
           v
Normalized PointerSample stream
           |
           v
Stroke Sampler / Stabilizer
           |
           v
Stroke Builder
           |
           v
Brush Engine / Rasterizer
           |
           v
Preview + Document Commit
           |
           v
Single undo transaction
~~~

Sampler owns ordering, smoothing and resampling. Brush engine maps samples to brush geometry. Document commit occurs as one logical edit/undo transaction per completed stroke.

Do not mutate document independently for every browser event. That can create excessive snapshots, dirty-state churn and fragmented undo history.

Brush engine must be testable with synthetic sample sequences without browser, egui frame or physical stylus.

## 5. Pressure behavior

Pressure maps through configurable curves, not a fixed linear formula.

Potential channels:
- Brush radius.
- Opacity/flow.
- Texture/softness where active brush supports it.

Settings:
- Pressure curve/preset.
- Minimum pressure size.
- Maximum size.
- Pressure affects size.
- Pressure affects opacity.
- Pressure smoothing.
- Stabilization.
- Per-brush default behavior.

Pressure outside expected range must be clamped or treated as unavailable, not allowed to create invalid geometry.

## 6. Tilt and twist

When present, tiltX/tiltY can influence directional brush shape and angle. Twist can rotate brush tip.

Expose them only for brush types that use them. Do not make them alter normal vector selection or document geometry.

Hardware support varies. Report capability accurately. Do not advertise tilt on a device that only sends position and pressure.

## 7. Pen/touch priority and palm mitigation

A stylus can be used while a finger or palm is near the screen. Implement capability-aware priority:

- If pen is actively in contact, reject unintended new touch drawing contacts within configured suppression policy.
- Preserve intended two-finger gestures when no pen is active.
- Do not suppress all touch permanently because a device has a stylus.
- Handle browsers/OSes that already perform palm rejection.
- Make policy configurable and measurable.
- Test pen down/up, finger contact, palm contact, pen hover and rapid handoff.

FireCraft cannot guarantee universal palm rejection because browser/hardware may suppress or omit events before the app receives them. State limitation plainly.

## 8. Touch precision

Hit-area enlargement must not change document geometry.

For touch:
- Increase selection/node/resize hit-test tolerance in screen-space.
- Keep object bounds and exported geometry unchanged.
- Provide magnifier/precision mode for difficult anchor selection.
- Give clear visual feedback for selected node/handle.
- Avoid making small canvas handles impossible to operate with a finger.

## 9. Mobile text input and IME

Text editing is a P0 mobile acceptance requirement.

Test:
- Tapping an existing text object.
- Creating a new text object.
- On-screen keyboard open/close.
- Cursor placement and caret movement.
- Selection handles.
- Copy/cut/paste.
- Multiline input.
- Enter/Return semantics.
- Undo/redo without stealing text-edit undo.
- IME composition for languages that use composition.
- Text field visibility when keyboard is open.
- Orientation change while editing.
- Focus restoration after keyboard dismissal.

If browser virtual keyboard, selection handles or IME cannot be made reliable through current egui hidden DOM input path, implement a narrowly scoped DOM-backed text editor overlay positioned over canvas text object. It must synchronize with the same FireCraft document text operation and must not become a second text model.

DOM overlay must:
- Use active document text bounds and transform.
- Match zoom, pan, canvas scale and device pixel ratio.
- Respect safe-area and VisualViewport dimensions.
- Be removed or committed/cancelled deterministically.
- Preserve undo and dirty semantics.
- Never intercept drawing when not editing text.
- Remain keyboard-accessible and correctly labelled.

## 10. Acceptance

- Mouse produces normal strokes with sensible default pressure.
- Finger can draw when active tool/gesture policy permits it.
- Supported pen changes brush width/opacity according to pressure.
- Coalesced events improve sampling where available; fallback works.
- Tilt/twist do not crash/corrupt a stroke when absent.
- Pen/finger arbitration mitigates unintended marks on tested hardware.
- Completed stroke is one undoable change.
- Cancelled input leaves no partial stroke.
- Mobile text works with real on-screen keyboard on supported browser/device matrix.
- Non-Latin IME composition does not duplicate or lose characters.
