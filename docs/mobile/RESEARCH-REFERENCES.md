# Research References and Technical Notes

Check compatibility against exact locked dependency version and browser/device matrix before relying on an API.

## 1. FireCraft source references

Current experiment source baseline reviewed for this plan:

- [Experiment repository](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment)
- [app/Cargo.toml](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/Cargo.toml) — eframe/egui 0.37 and WASM dependencies.
- [app/src/app.rs](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/app.rs) — app state, fit calculation, workspace presets and document commands.
- [app/src/app/edit.rs](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/app/edit.rs) — existing full-screen canvas toggle.
- [app/src/layout.rs](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/layout.rs) — editor shell composition and shortcut dispatch.
- [app/src/menus.rs](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/menus.rs) — CS6 menu system and File menu.
- [app/src/canvas.rs](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/canvas.rs) — pointer path, canvas rendering and context menu.
- [app/src/panels/tools.rs](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/panels/tools.rs) — grouped tool UI.
- [app/src/main.rs](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/main.rs) — native and WebRunner startup.
- [app/index.html](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/index.html) — browser shell.

The established FireCraft repository is the planning destination, but its current workspace is not path-identical to the experiment. Re-check destination source after integration.

## 2. egui/eframe 0.37

- [egui InputState 0.37](https://docs.rs/egui/0.37.0/egui/struct.InputState.html) — touch state, multi_touch(), zoom_delta(), has_touch_screen().
- [egui MultiTouchInfo 0.37](https://docs.rs/egui/0.37.0/egui/struct.MultiTouchInfo.html) — center position, translation, zoom, rotation and touch count.
- [egui Event 0.37](https://docs.rs/egui/0.37.0/egui/enum.Event.html) — event model and touch details.
- [eframe 0.37](https://docs.rs/eframe/0.37.0/eframe/) — application framework/browser integration.

egui documents backend/device limitations for multitouch. Use existing support first; add the smallest adapter needed for missing pen metadata or browser behavior.

## 3. Browser input references

- [W3C Pointer Events](https://www.w3.org/TR/pointerevents/)
- [MDN Pointer Events](https://developer.mozilla.org/en-US/docs/Web/API/Pointer_events)
- [MDN PointerEvent](https://developer.mozilla.org/en-US/docs/Web/API/PointerEvent)
- [MDN getCoalescedEvents](https://developer.mozilla.org/en-US/docs/Web/API/PointerEvent/getCoalescedEvents)
- [MDN pointercancel](https://developer.mozilla.org/en-US/docs/Web/API/Element/pointercancel_event)
- [MDN touch-action](https://developer.mozilla.org/en-US/docs/Web/CSS/touch-action)

Relevant details:
- pointerType distinguishes mouse, touch and pen.
- pressure/tilt/twist are available only to the extent platform supplies them.
- getCoalescedEvents can improve drawing sample fidelity but is not universally available.
- pointercancel may occur when browser/OS takes ownership of a touch interaction, orientation changes or hardware/OS interactions interrupt pointer.

## 4. Browser viewport and PWA references

- [VisualViewport](https://developer.mozilla.org/en-US/docs/Web/API/VisualViewport)
- [Create a standalone PWA](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/How_to/Create_a_standalone_app)
- [Web app manifest](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest)
- [Manifest display](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/display)
- [Manifest orientation](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/orientation)
- [Offline and background operation](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Guides/Offline_and_background_operation)
- [Storage quotas and eviction](https://developer.mozilla.org/en-US/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria)

Standalone PWA removes typical browser URL/navigation UI but does not necessarily remove OS status/navigation bars. Manifest orientation should remain any for an editor intended to support portrait and landscape. Offline behavior requires explicit asset caching; installability alone does not create an offline app.

## 5. Accessibility and target sizing

- [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
- [WCAG 2.2 SC 2.5.8 Target Size (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum)

WCAG 2.2 AA sets a 24×24 CSS-pixel minimum target size subject to exceptions. FireCraft should use larger practical hit areas for primary touch controls, but must not claim conformance from target size alone.

## 6. ArtCraft WebOS references

- [WebOS repository](https://github.com/aliasfoxkde/ArtCraft-WebOS)
- [Architecture overview](https://github.com/aliasfoxkde/ArtCraft-WebOS/blob/main/docs/architecture/overview.md)
- [Browser contract](https://github.com/aliasfoxkde/ArtCraft-WebOS/blob/main/docs/architecture/browser.md)
- [Bridge protocol](https://github.com/aliasfoxkde/ArtCraft-WebOS/blob/main/docs/architecture/bridge.md)
- [Mobile/integration plan](https://github.com/aliasfoxkde/ArtCraft-WebOS/blob/main/docs/planning/INTEGRATION-MOBILE-AGENT-PLAN.md)
- [Local-first productivity beta issue #37](https://github.com/aliasfoxkde/ArtCraft-WebOS/issues/37)
- [Long-term platform roadmap issue #13](https://github.com/aliasfoxkde/ArtCraft-WebOS/issues/13)

WebOS remains separate. Its current origin-checked iframe/storage bridge and FireCraft RPC must be reconciled with the experiment's proposed versioned MessagePort contract before changing either side.

## 7. Related ArtCraft implementation to review

PhotoCraft has stylus-related work in the ArtCraft ecosystem. Inspect its current source/commit history as an implementation reference for:
- Browser pen metadata extraction.
- Passing pressure/tilt/twist into Rust.
- Isolating browser adapters from portable document/brush engine.

Do not copy code without checking license, current implementation, version compatibility and source ownership. Reimplement required behavior against FireCraft's actual eframe 0.37 dependencies and test independently.

## 8. Research rules

- Prefer official API/specification documentation.
- Re-check exact dependency versions/browser support before implementation.
- Do not infer hardware capability from product marketing.
- Do not copy third-party creative app assets/proprietary code.
- Use related creative applications as workflow references only.
- Record unsupported/inconsistent browser behavior as a limitation.
- For every API chosen, add fallback path and deterministic test.
