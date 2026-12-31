# Responsive Mobile & Tablet Workspace Plan — 2026-12-27

## Goal

Deliver a professional, canvas-first FireCraft experience on phones and tablets in **portrait and landscape**, without reducing the editor to a separate simplified product and without changing document/editor-engine ownership.

The primary mobile design is intentionally minimal: compact top menu, maximum canvas real estate, floating zoom, horizontally scrollable tools directly below the canvas with `…` overflow, and persistent bottom navigation (**Tools / Layers / Pages / States / More**). Panels are temporary overlays. Tablet layouts use the same interaction vocabulary and adapt overlay geometry and available controls to orientation and display size.

## Authority and scope

- **Implementation branch:** `work/responsive-mobile-tablet-2026-12-27`
- **Base:** current `main`, `e3c81e2d319812949fb65938ac581b18ce49b8ef`.
- **Canonical GUI:** `app/` and `app/src/` (native + WASM/PWA).
- **Detailed audit:** [RESPONSIVE-MOBILE-TABLET-AUDIT-2026-12-27.md](../audits/RESPONSIVE-MOBILE-TABLET-AUDIT-2026-12-27.md).
- **Atomic tasks:** [RESPONSIVE-MOBILE-TABLET-TASKS-2026-12-27.md](../tasks/RESPONSIVE-MOBILE-TABLET-TASKS-2026-12-27.md).
- **Handoff:** [RESPONSIVE-MOBILE-TABLET-HANDOFF-2026-12-27.md](../history/RESPONSIVE-MOBILE-TABLET-HANDOFF-2026-12-27.md).

This plan is scoped to responsive workspace behavior. It does not replace the repository-wide quality, release, CS6 compatibility, or two-tree consolidation programs.

## Reference graphics

Use these tracked concept images as the visual/interaction direction:

![FireCraft phone canvas-first reference](../audits/responsive-mobile-tablet-2026-12-27/mobile-canvas-first.svg)

**Phone:** no permanent tabs, rulers, side dock or inspector. The tool shelf sits immediately below the canvas; the five-item navigation remains persistent.

![FireCraft tablet portrait and landscape reference](../audits/responsive-mobile-tablet-2026-12-27/tablet-portrait-landscape.svg)

**Tablet:** consistent controls in both orientations; landscape can show a bounded panel overlay while retaining a dominant canvas.

The original supplied phone screenshot was used as the audit's before-state reference but is not included in the repository. These SVGs are conceptual guidance only. Do not treat them as exact implementation screenshots or copy incidental generated details that conflict with the existing FireCraft design system.

## Design principles

1. **Canvas first:** the canvas gets every flexible pixel not required for persistent navigation. No always-on side rail, inspector, rulers, document-tab strip, footer or status bar on phones.
2. **Show controls on demand:** tools are discoverable in a horizontal shelf and overflow menu; secondary panels appear only after a bottom-navigation selection or deliberate gesture.
3. **Consistent navigation:** phone and tablet share the same top menu, tool order, panel names and bottom navigation semantics.
4. **Full editor, progressive disclosure:** mobile users still reach the full registered panel/tool set; the UI changes presentation, not functionality.
5. **Orientation is presentation only:** rotating, resizing, browser chrome changes or entering split-screen may change layout and overlay geometry, but never mutate page dimensions, reset history, or silently discard the current zoom/viewport drag.
6. **Direct controls before gestures:** visible tap targets are always available. Swipe shortcuts are optional, edge/region scoped, cancellable and subordinate to canvas drawing.
7. **Reuse, do not fork:** use existing tool definitions, panels, commands, document/session/history and persistence; no mobile-only duplicate editor state.
8. **Accessible by default:** visible labels/tooltips where space permits, semantic accessible names/roles, keyboard and pen alternatives, sufficient touch targets, reduced-motion respect and predictable focus.

## Information architecture

### Persistent top header

Phone and tablet header should contain:
- Hamburger/menu toggle (opens the main menu and application actions).
- Current document name with a document-switcher affordance. Existing open documents remain available without a permanently visible tab row.
- Undo and redo.
- Save/commit action when applicable.
- Overflow for less frequent commands (export, document properties, fullscreen, preferences/help, etc.).

The header must not duplicate the desktop command registry. Every action dispatches through the existing handler/command path.

### Flexible canvas region

- Occupies the complete region between the top header and lower navigation/tool controls.
- No default rulers, document tabs, global status strip, canvas footer, side tools rail or permanently open properties panel.
- Floating zoom in/out and fit controls overlay a corner/edge of the canvas; pinch-to-zoom and two-finger viewport drag are supported without changing the active tool's one-finger gesture contract.
- Context-sensitive selection affordances and object handles must be scaled/hit-tested for touch; they must not make the artboard itself smaller.
- Rulers, guides, grid, status detail and document info remain reachable through menu/More or transient overlays.

### Horizontal tool shelf (directly below canvas)

- Always visible in the default Tools destination.
- Horizontal scrolling with hidden scrollbar; natural touch drag and clear partial-item affordance communicate additional tools.
- Primary visible order: Pointer/Select, Subselect, Marquee/Selection, Shape, Pen/Path, Text, Brush/Paint, Eraser; preserve the full existing tool registry and its current grouping/active member semantics.
- `…` is a fixed trailing affordance outside the scroll viewport. It opens a categorized, searchable/scrollable tool chooser and tool-group flyouts; it is not itself part of the scrolling content.
- Active tool has a clear selected background and accessible selected state. Tool activation closes the chooser but does not unexpectedly close unrelated document state.
- Keep primary controls >=44×44 CSS px where feasible. If width is too constrained, scroll the shelf rather than shrinking controls into desktop-sized icons.

### Persistent bottom navigation

Five stable destinations, in this order:
1. **Tools** — shows the horizontal tool shelf and current tool options entry points.
2. **Layers** — opens the registered Layers panel in an overlay.
3. **Pages** — opens page management.
4. **States** — opens animation/state management.
5. **More** — opens the remaining panel/tool/action catalogue (Align, Styles, Path, Properties, effects, history, guides, etc., according to actual registry contents).

Bottom navigation remains visible while overlays are closed and while a panel overlay is open where geometry permits. Selected state and panel selection are explicit; do not infer selection from an incidental desktop dock tab.

### Panel presentation

- **Phone portrait:** bottom sheet or near-full-height sheet sized to usable area, with a clear drag handle, title, close action and internally scrollable content. The canvas may remain partially visible behind it.
- **Phone landscape:** bounded side sheet/drawer with width/height derived from usable safe-area-adjusted viewport; target no more than about 40% of usable width for a common inspector. Do not cover all editing controls; permit a full-screen panel only when explicitly expanded.
- **Tablet portrait:** wide bottom/side sheet based on available space, typically leaving canvas context visible.
- **Tablet landscape:** right-side overlay/drawer with bounded width (initial target 35–45% of usable width, with min/max limits), no permanent dock reservation; permit a larger panel preview without occluding the active selection unnecessarily.
- The panel body is rendered by its existing renderer. Do not copy panel implementations or invent a parallel panel registry.
- Close by explicit close control, same bottom destination toggle, Escape, and an optional swipe-dismiss gesture that cannot commit a canvas action.

## Viewport and orientation model

Implement a small, deterministic responsive presentation model with:
- `ViewportClass`: Phone, Tablet, Desktop.
- `Orientation`: Portrait, Landscape (derived from logical viewport dimensions).
- Input capability hints (touch availability, pointer type, stylus/pen where exposed) used as supporting evidence, not as sole identity.
- A user presentation override (Auto / Phone / Tablet / Desktop) that survives resize; Auto remains default.
- A responsive layout decision recalculated whenever the usable viewport size changes, including rotation, split-screen, browser chrome and OS resize.

Initial breakpoint proposal (validate using real device screenshots):
- **Phone:** short side <= 520 logical px, or very narrow usable width <= 700 logical px. This deliberately classifies 844×390 as a phone in landscape.
- **Tablet:** touch-capable viewport with short side > 520 and long side <= 1600 logical px; also classify non-touch constrained app windows below 900 px as compact tablet only when Auto mode and viewport geometry clearly indicate it.
- **Desktop:** otherwise.
- User override always wins over Auto classification.

These are initial product breakpoints, not hard device-model boundaries. Do not use UA/device-model string sniffing as the sole classifier. Record actual logical viewport, DPI/scale factor, safe-area insets and input capabilities in diagnostic evidence.

### Orientation-specific composition

| Form factor | Portrait | Landscape |
|---|---|---|
| Phone | Header / large canvas / horizontal tool shelf / bottom nav; tool shelf scrolls; panels as tall sheets. | Same structure, with the canvas height recalculated; never reclassify as tablet only due to wide pixel width; panels become bounded overlays. |
| Tablet | Phone-like stacking with larger controls, wider tool visibility and spacious panel sheet. | Same persistent navigation; wider canvas; more tool shelf visible; panels as bounded side overlays; no permanently reserved side dock. |
| Desktop | Existing full desktop shell and workspace presets unchanged. | Existing full desktop shell and workspace presets unchanged. |

## Interaction model

### Gestures

- One-finger canvas interaction remains tool-owned (draw, select, drag, transform).
- Pinch zoom and two-finger viewport drag are viewport gestures; they must be recognized before a tool receives an accidental one-finger equivalent.
- Horizontal swipe to browse tools is confined to the tool shelf, not intercepted from the canvas.
- Optional right-edge swipe opens the panel drawer only when it starts in a reserved narrow edge strip and passes a directional threshold; provide a setting to disable it.
- Optional swipe-down dismisses a panel only when the gesture starts on its handle/header, never when it starts in the canvas.
- Do not ship ambiguous two-finger tap undo/three-finger tap redo or arbitrary long-press-to-right-click as default behavior. Add only after event traces and destructive-action safety tests prove they do not collide with drawing.
- Direct header/menu, `…`, bottom navigation and close actions remain fully functional without gestures.

### Touch precision

- Increase touch hit testing for selection handles and anchors without changing document-space geometry.
- Use an explicit touch slop/tolerance separate from mouse/pen hit tolerance.
- Keep pen pressure/tilt behavior and mouse precision unchanged.
- Palm rejection is only claimed if the native/browser event stream actually provides enough information; otherwise document platform limits rather than simulating a guarantee.
- Avoid synthetic secondary-click dispatch from an unverified long press.

## Architecture and state ownership

- Keep `app/src/layout.rs` as the existing layout entry/composition owner; extract a focused responsive presentation module (name/path selected after inspecting the current module boundaries) for classification, shell composition and panel overlay geometry.
- Keep `FireCraft` and existing session/document/history owners canonical.
- Reuse existing menu dispatch, active tool setter, tool grouping, `PanelId`, `render_panel_by_id`, Properties and page/state panel renderers.
- Responsive visibility/selected destination and transient gesture tracker belong to existing app presentation state or a tightly scoped responsive-state owner; do not serialize transient pointer data into document files.
- Persist only stable user preferences (presentation override, optional gesture toggles, maybe last selected navigation destination) through the existing workspace/persistence pathway. Do not persist device geometry as a desktop workspace preset.
- Keep the user's desktop workspace preset/layout untouched when auto-entering Phone or Tablet presentation; switching back to Desktop restores the previous workspace configuration.
- Do not change the root `crates/*` engine unless a proven platform/input contract is missing from the app adapter and reviewed separately.

## Performance engineering requirements

Performance is a required acceptance dimension for the responsive workspace, not an optional post-launch polish task. Phone/tablet layouts must not trade away editor responsiveness, canvas quality or resource stability.

### Phase 0 performance baseline

Create a repeatable representative workload corpus and record a source-SHA-pinned baseline before UI implementation. Include:

- Empty/default page and representative vector-heavy artwork.
- Large raster image(s), mixed raster/vector artwork and effects.
- Many-layer documents, nested groups, long layer lists, multiple pages/states and multiple open documents.
- Normal selection/transform/draw, pinch zoom/viewport drag, tool-shelf horizontal scroll, panel open/close and document switch.
- Cold and warm WASM/PWA launch; native startup separately.

Capture, where measurable: p50/p95/p99 frame times, frame stalls/dropped frames, input-to-visible latency, canvas interaction latency, scroll smoothness, panel transition latency, CPU load, resident memory, GPU texture allocation/eviction, WASM transfer/compile/initialization duration and artifact size. State clearly which metrics cannot be collected on a given platform. Include battery/thermal observations where exposed and memory/cache behavior across repeated open/close cycles.

Test at least one low-tier and one mid/high-tier phone profile, a tablet profile and desktop reference. Record actual hardware, OS, browser/runtime version, GPU/renderer, viewport, scale/DPI, workload and source SHA. Browser emulation is useful for layout but is not equivalent to physical-device performance.

### Device lifecycle, power and resource pressure

- Exercise the editor during a sustained editing session, not just a one-minute launch smoke. Watch for frame-time drift, memory growth, thermal throttling and battery-heavy idle behavior.
- Test background/resume, screen lock/unlock, browser tab suspension/resume, viewport rotation, split-screen resizing and document switching while work is open.
- Test GPU/WebGL context loss and recreation where the platform/test environment supports it. A recoverable context loss must not corrupt the document, lose unsaved edits or retain invalid texture handles.
- On memory pressure, evict reconstructible previews and bounded caches before risking the active document/session. Preserve source document data and full-quality exports. Make fallback behavior observable and non-destructive.
- Ensure closed panels, idle tool shelves and inactive documents do not run continuous timers or repaint loops. Honor reduced-motion preferences and avoid decorative animation in the editing hot path.
- Capture battery/thermal observations only where the device exposes trustworthy signals; do not extrapolate battery life from benchmark durations.

### Benchmark and regression method

- Store the benchmark corpus and scripted user journeys with deterministic fixture IDs. Each receipt records source SHA, build profile, device/model class, OS/runtime, browser version, GPU/renderer, scale factor, logical and physical viewport, safe-area dimensions, battery/thermal state where known, workload ID, run duration and measurement limitations.
- Use identical runs for before/after comparisons; capture warm-up policy, run count, foreground/background state and device temperature/power conditions. Report distributions, not a single best frame.
- Instrument in development/test builds only. Keep telemetry opt-in or local and exclude document contents, artwork pixels, filenames and other user data from performance receipts.
- Use automated CI only for stable deterministic workloads and trend detection. Physical-device performance remains an attributed evidence receipt because thermal state, OS scheduling and GPU drivers make hard CI pass/fail thresholds noisy.
- A performance optimization must include a correctness check and a before/after measurement. Revert or revise optimizations that shift cost into memory, startup, export, quality or input precision.

### Optimization policy

1. Profile before optimizing. Identify the dominant measured costs in canvas rendering/compose, texture upload/cache invalidation, egui layout and allocations, repeated repaint, gesture/input dispatch, panel rendering and large-list scrolling.
2. Keep work off the hot interactive path. Avoid blocking I/O, expensive parsing, full document scans, repeated allocations and duplicate document/raster copies on every frame or pointer event.
3. Preserve cache correctness while avoiding redundant work. Cache stable layout/derived data where invalidation is explicit; do not cache mutable selection/document state past its validity.
4. Bound resource use. Define image/texture/preview/font cache budgets by device tier from measurements; implement eviction and release on document close/replacement. Respect native and WebGL2 texture limits. Do not silently lower source/export resolution or flatten editable content.
5. Render only what is needed. Closed panel bodies should not perform expensive frame work; long lists may use virtualization after profiling confirms the need. Open/close overlays should not rebuild the document or invalidate the canvas unnecessarily.
6. Keep canvas quality stable. Any adaptive preview/texture strategy must be explicit, reversible, visually checked and must preserve full-quality document data and exports.
7. Optimize WASM startup with measured evidence: artifact size, download, compile and first interactive frame. Consider code/data lazy loading only where supported by the app architecture; do not defer essential editing controls or compromise offline/PWA behavior.
8. Measure both typical and stress workloads after each optimization. A lower frame time is not accepted if correctness, precision, visual output, undo/redo, persistence or memory stability regresses.

### Provisional performance objectives

These are engineering targets to validate and tune after the Phase 0 baseline—not claims about current performance or unconditional guarantees across all devices:

- On the agreed mid-tier reference device/workload, target p95 interactive frame time at or below 16.7 ms for common canvas, tool shelf and navigation interactions.
- For constrained low-tier devices, define and test an explicit stable fallback budget (initial candidate: p95 at or below 33.3 ms) rather than allowing repeated severe stalls.
- Target p95 input-to-visible response at or below 50 ms for common tool selection, navigation and panel open/close actions.
- Use the display's measured refresh rate in receipts; the 16.7 ms target is the initial 60 Hz reference budget, not a blanket 120 Hz promise.
- Establish workload-specific budgets for cold/warm WASM startup, first interactive frame, resident memory and GPU texture/cache use from measured device baselines. Do not invent universal limits before measuring.
- Establish a stable memory/cache envelope for repeated document-open/close and tab-switch cycles; verify that memory is released or stabilizes after the workload is complete.
- Include at least one sustained-use profile to surface thermal throttling and idle repaint/power waste. Battery and thermal numbers are informational unless repeatable instrumentation is available.
- Performance thresholds must be reproducible, include device/workload metadata and run against a controlled benchmark path. Keep noisy physical-device measurements as tracked receipts, not brittle CI gates.

## Implementation phases and gates

### Phase 0 — Baseline, porting decision, performance and evidence setup

- Record exact starting SHA, toolchain and current exact-head test status.
- Create a representative document/workload corpus and capture the performance baseline described above: frame-time distributions, input latency, scroll/panel responsiveness, startup, CPU/memory and texture/cache use where measurable.
- Define reusable benchmark journeys and a compact receipt format so each profiling run records comparable metadata and limitations.
- Add lifecycle/stress journeys for repeated document open/close, multiple open tabs, closed/open panels, background/resume, orientation/resize while editing, large-layer scrolling, resource pressure and context recreation where reproducible.
- Record low-tier, mid/high-tier, tablet and desktop reference profiles; establish provisional per-tier budgets only after these measurements.
- Rebase/review the preserved `work/mobile-experience-2026-12-26` implementation against new `main`; extract useful pure gesture/classification tests and mobile shell pieces without copying obsolete structure.
- Capture current main baseline at phone portrait/landscape and tablet portrait/landscape, with desktop regression controls.
- Confirm current `app/index.html` meta viewport/CSS and `app/manifest.webmanifest`; write down safe-area and dynamic viewport gaps.
- Produce a component/ownership map and keep the design mockup as a visual reference (it is not implementation evidence).

**Exit:** exact source baseline, file/owner map, preserved prior branch, buildable local base, and accepted before-state captures.

### Phase 1 — Responsive classifier and presentation state

- Add tested width/height/orientation/input capability classifier and Auto/Phone/Tablet/Desktop override.
- Recompute presentation when usable viewport changes without changing document/page size, history, active tool or zoom/viewport drag.
- Ensure automatic transitions do not overwrite the saved desktop workspace preset.
- Add unit tests for phone portrait 390×844, phone landscape 844×390, tablet portrait 820×1180, tablet landscape 1180×820, narrow split-screen, desktop 1280×800, DPI scaling and explicit overrides.

**Exit:** deterministic classification tests pass; resize/rotation changes only presentation; desktop mode and saved layout are unchanged.

### Phase 2 — Phone shell and maximum canvas workspace

- Implement compact header and document switcher; preserve all current menu actions.
- Remove document tabs, rulers/footer/status strip and side docks from the default phone composition.
- Put the canvas into the flexible center region and keep zoom controls floating above it.
- Implement portrait and landscape with safe-area-aware geometry.
- Preserve startup/new-document orientation rules already landed by PR #393; opening/restoring/rotating an existing document must not mutate dimensions.

**Exit:** 390×844 and 844×390 captures show the canvas using all available flexible space with no clipped header or bottom controls; all hidden controls remain reachable.

### Phase 3 — Tool shelf and bottom navigation

- Add horizontal tool shelf below canvas and a fixed trailing `…` overflow control.
- Build the shelf from the existing tool registry and active grouped-tool semantics, not hand-maintained parallel tool definitions.
- Implement persistent Tools/Properties/Layers/Pages/More bottom nav; States remains available from More.
- Map destinations to existing panel renderers and menu actions; expose all tools/panels in overflow/More.
- Verify scroll direction, tool activation, selected state, accessibility roles and no gesture conflict with the artboard.

**Exit:** primary tools are reachable by one tap/scroll, all tools and panels remain available, and bottom navigation stays consistent across phone orientations.

### Phase 4 — Panel sheets and swipe/toggle interaction

- Implement phone portrait sheet, phone landscape bounded overlay, tablet portrait sheet and tablet landscape side overlay.
- Open panels by direct bottom navigation; add optional thresholded edge swipe and handle-scoped dismiss.
- Keep panel content internally scrollable and responsive; avoid clipping and nested-scroll dead zones.
- Ensure the canvas remains visible when appropriate and closing any panel restores the full flexible canvas.

**Exit:** Layers, Pages, States, More, Properties, Align, Styles and other registered panels open/close cleanly at all four phone/tablet viewport sizes; existing renderer behavior remains intact.

### Phase 5 — Tablet portrait and landscape polish

- Validate wider tool shelf density, header spacing, panel overlay limits and touch target sizing.
- Ensure tablet landscape does not fall back to desktop docks merely due to width and does not misclassify phone landscape.
- Preserve stylus, trackpad, keyboard and mouse behavior.
- Handle split-screen and continuous viewport resizing without layout jitter.

**Exit:** 820×1180 and 1180×820 captures pass visual review and all functional controls remain discoverable.

### Phase 6 — Gestures, precision, performance and host viewport

- Add pinch zoom/two-finger viewport drag integration with current canvas navigation.
- Add touch-specific selection tolerance/hit slop while preserving mouse/pen paths.
- Snap touch rotation drags within a small angular tolerance of 0°, 45°, 90°, 180° and 270°; expose the control in Snap Settings and keep desktop mouse behavior unchanged.
- Profile the new responsive shell and canvas on the representative workload corpus. Optimize demonstrated hotspots in frame composition, repaint scheduling, layout/allocation, canvas paint/compose, GPU texture upload/cache invalidation, shelf scrolling and panel list rendering.
- Bound caches/resource use and verify texture eviction/document-close lifecycle; respect GPU texture limits and preserve full-resolution source/export fidelity.
- Ensure closed panels do not perform expensive work; add virtualization only to measured large lists; keep expensive file/format initialization out of the frame/input path.
- Measure WASM artifact and cold/warm startup; optimize transfer/compile/first-interactive-frame cost without breaking offline/PWA behavior.
- Review blank canvas/object context actions and long press only if safe.
- Update browser viewport sizing and safe-area CSS using current host code, including dynamic viewport units and fallback handling.
- Verify installed PWA and browser chrome behavior where device access exists.

**Exit:** no touch gesture steals an intended draw/select action; safe areas are respected; browser emulation and physical-device evidence are distinguished; measured performance objectives are met or remaining device-specific gaps are documented with evidence and mitigation.

### Phase 7 — Accessibility, regression, performance and exact-head acceptance

- Keyboard-only and hardware keyboard paths; screen reader names/roles/focus; contrast and selected state; text scaling; reduced motion.
- Test native build, WASM build, app tests, strict Clippy, formatting, docs checks and the applicable repository CI gates.
- Re-run the identical performance workload corpus; compare before/after frame-time percentiles, input latency, startup, memory and GPU resource behavior. Tie results to the exact final source SHA and document any workload/device regressions.
- Run repeated lifecycle and sustained-use checks: open/close documents, switch tabs, open/close panels, background/resume and trigger orientation changes. Verify memory stabilizes, caches evict, textures recover and no repaint loop persists while idle.
- Record low-tier power/thermal observations where supported; explicitly state when the environment cannot supply reliable battery or thermal data.
- Browser E2E for phone/tablet portrait/landscape with screenshots and interaction traces.
- Desktop regression at 1280×800 and 1920×1080; workspace preset persistence and menu/panel parity.
- Record exact SHA for every screenshot, browser/device, OS, scale factor, viewport and test receipt.
- Update this plan, task ledger, docs map, and handoff as tasks move; keep acceptance open for any untested platform.

**Exit:** all scoped tasks either pass with exact-head evidence or remain explicitly blocked with owner, reason and next action. No unsupported "mobile/tablet fully supported" claim.

## Acceptance matrix

| Target | Required viewport | Required checks |
|---|---:|---|
| Phone portrait | 390×844 | Header, max canvas, zoom overlay, horizontal tools + ellipsis, five-item nav, sheet, gestures |
| Phone landscape | 844×390 | Same phone model, safe-area fit, no accidental tablet desktop docks, compact overlay |
| Small phone / split | 360×740 and 600×800 | Overflow, scrollability, no clipped hit targets, resizing |
| Tablet portrait | 820×1180 | Larger tool shelf, bottom navigation, spacious panel sheet |
| Tablet landscape | 1180×820 | Canvas-first, wider tool shelf, bounded side overlay, stylus/keyboard |
| Desktop regression | 1280×800 and 1920×1080 | No layout, shortcut, menu, workspace persistence or canvas behavior regression |
| Performance reference | Low-tier phone, mid/high-tier phone, tablet and desktop; same corpus | Frame-time percentiles, input latency, scroll/panel responsiveness, startup, CPU/memory and texture/cache use before/after |
| Lifecycle / sustained use | Repeated open/close, tab switch, background/resume and a sustained editing session | Memory stabilizes, caches evict, GPU resources recover, no idle repaint leak; thermal/battery observations where available |

## Definition of done

- Phone and tablet both work in portrait and landscape.
- The canvas has no permanently reserved side dock, document tabs, rulers or inspector in mobile/tablet default mode.
- Primary tools are in the horizontally scrollable shelf below the canvas; `…` exposes all remaining tools.
- Bottom navigation is persistent and contains Tools, Properties, Layers, Pages and More; States remains reachable from More.
- Touch rotation snaps intuitively to the configured common angles without a modifier; users can turn it off in snapping preferences.
- Panels use responsive overlays/sheets and existing renderers.
- Layout reclassifies on rotation/resize and preserves document dimensions, session/history, active tool and view state.
- Desktop workspace and all existing tool/panel functionality remain intact.
- Touch, stylus, keyboard, accessibility and PWA behavior are covered by named evidence.
- Performance is measured before and after: interactive frame time, input latency, tool-shelf scroll, panel transitions, WASM cold/warm startup, CPU/memory and GPU texture/cache lifecycle.
- Resource caches are bounded and released on close/replacement; GPU context loss and background/resume paths are handled; low-tier fallback behavior is explicit; no silent source/export quality loss occurs.
- Repeated document/tab/panel lifecycle tests show stable memory/resource use; no unbounded cache growth or unnecessary idle repaint is present.
- A sustained-use profile has been reviewed for thermal/performance drift, and unavailable battery/thermal metrics are documented honestly.
- Agreed performance budgets pass on named reference profiles or residual gaps have explicit, evidence-backed limitations and mitigation.
- Docs, tasks, screenshots and acceptance claims match the exact final source SHA.

## Explicit non-goals

- Rewriting the editor engine, document model, rendering pipeline or command/session/history architecture.
- Creating a reduced mobile-only tool set or a second panel implementation.
- Replacing the desktop interface or redesigning the marketing website.
- Auto-resizing existing documents to match screen orientation.
- Claiming all device/browser support from viewport emulation alone.
- Making gestures the only way to access menus, tools or panels.

## Responsive implementation review checklist

Before closing the workstream, independently review these cross-cutting concerns:

- **Safe geometry:** safe-area insets, dynamic viewport changes, on-screen keyboard, browser chrome, display cutouts, system gesture areas and split-screen. Confirm phone landscape chrome does not crowd out the canvas.
- **Small-target ergonomics:** active tool and document controls remain touchable at minimum supported widths; shelf scrolling never clips the fixed overflow control.
- **State restoration:** responsive override, panel selection, active tool and open document restore correctly, while transient gestures are discarded safely.
- **Input arbitration:** touch, pen/stylus, mouse, trackpad and keyboard paths remain distinct; cancellation never leaves a tool in a pressed/dragging state.
- **Canvas stability:** overlays do not resize or reinitialize the document; rotation and safe-area changes do not reset viewport drag/zoom after first-fit.
- **Quality and resources:** no hidden flattening, export-quality change, invalid texture reuse, cache leak or unnecessary repaint is introduced to hit a frame-time target.
- **Evidence honesty:** mockups are concept assets; browser emulation is not physical-device validation; all final acceptance evidence points to the exact source SHA.
