# Responsive Mobile & Tablet Experience — Source Audit (2026-12-27)

## Scope and evidence boundary

- **Repository:** `aliasfoxkde/FireCraft`
- **Audited baseline:** `main` at `e3c81e2d319812949fb65938ac581b18ce49b8ef`
- **Implementation target:** standalone shipped application under `app/` (Rust/egui, native and WebAssembly/PWA).
- **New work branch:** `work/responsive-mobile-tablet-2026-12-27`, created from current `main`.
- **Prior related branch:** `work/mobile-experience-2026-12-26`; it is preserved and was inspected as reference, not merged.
- **Method:** GitHub source and documentation inspection, branch comparison, and review of the prior mobile branch's implementation/audit. No checkout, build, test run, physical-device session, or browser gesture trace was available during this audit. Findings below are source-backed observations, not claims of runtime/device verification.

This is a **responsive editor experience audit**, not a full repository, release, or CS6 feature audit.

## Executive finding

FireCraft already has workspace presets named **Mobile Mode** and **Tablet Mode**, and a previous mobile-experience branch contains a substantial phone-specific prototype. The current `main` layout nevertheless remains the desktop shell at phone/tablet sizes: compacting/hiding selected docks does not create a canvas-first mobile interface.

The desired work should therefore be treated as a **responsive presentation layer for the existing editor**, not a document/editor-engine rewrite. Preserve the canonical `FireCraft` app state, active document/session/history, tools, command dispatch, panel registry, renderer and persistence. Adapt the shell around them.

## Design reference graphics

The following graphics live beside this audit under `docs/audits/responsive-mobile-tablet-2026-12-27/`:

- `current-mobile-baseline.webp` — user-provided Android/phone screenshot showing the existing dense desktop-style interface.
- `mobile-canvas-first.webp` — refined phone concept: compact header, maximum canvas, floating zoom, horizontally scrollable tool controls with a fixed overflow affordance, and persistent bottom navigation.
- `tablet-portrait-landscape.webp` — paired tablet portrait/landscape concept; landscape demonstrates a bounded Layers overlay while preserving a dominant canvas.

These are product-design references, **not** implementation screenshots, source-code evidence, final pixel specifications, or acceptance receipts. The implementation may refine exact spacing and iconography, but must preserve the interaction hierarchy and canvas-first intent. Use real app screenshots to prove the result.

## Current source findings

| Area | Current source / evidence | Finding and implication |
|---|---|---|
| Shipped application ownership | `AGENTS.md`; root two-tree architecture | `app/` is the standalone shipped GUI, WASM and PWA application. The root workspace and `crates/*` are a separate engine/tooling tree. Responsive presentation work belongs in `app/src` unless a narrowly justified shared contract is needed. |
| Viewport classification | `app/src/layout.rs`, viewport initialization block | Initial classification is based on width: below 600 logical points selects Mobile Mode; below 860 selects Tablet Mode; otherwise the default desktop workspace is retained. This is a one-time preset selection. Later viewport-size changes are recorded without recalculating the presentation class. |
| Mobile preset | `app/src/app.rs`, `apply_workspace_preset("Mobile Mode")` | Hides the main toolbar, right dock and bottom inspector, but retains the ordinary app composition and a collapsed left tool dock. It does not itself provide a mobile-specific full-bleed canvas shell, hamburger header, horizontal tool shelf or bottom navigation. |
| Tablet preset | `app/src/app.rs`, `apply_workspace_preset("Tablet Mode")` | Retains the main toolbar, uses a collapsed left tools rail, collapsed right dock and collapsed bottom inspector. It is a desktop workspace preset, not separate portrait/landscape tablet compositions. |
| Top chrome | `app/src/layout.rs` delegates to `menus::menu_bar` | The shared desktop menu bar remains a fixed-height top panel. It is not the requested compact top menu with a document switcher and touch-friendly primary actions. |
| Canvas real estate | `app/src/layout.rs` | Global status, top menu, main toolbar (where enabled), dock widths, bottom inspector and other workspace chrome can all reduce the central canvas rectangle. The mobile preset hides some of these but does not replace the composition with a dedicated canvas-first view. |
| Tool palette | `app/src/panels/tools.rs`; `app/src/layout.rs::tools_dock_contents` | The primary tool surface is a grouped, vertically arranged desktop palette. The current `main` implementation has no dedicated horizontally scrollable mobile tool shelf with an explicit overflow affordance. The existing tool definitions/grouping should be reused. |
| Panels | `app/src/layout.rs`; panel registry/renderers under `app/src/panels/` | Existing panel and Properties renderers are reusable. Mobile/tablet should present the existing panel bodies in responsive overlays/sheets rather than creating parallel panel implementations. |
| Workspace state | `app/src/app.rs` | Existing workspace preset and dock visibility state already controls desktop surfaces. A responsive presentation state must not overwrite the user's desktop layout preference or create a competing persistence authority. |
| New-document/orientation behavior | Existing workspace presets and recent PR #393 | PR [#393](https://github.com/aliasfoxkde/FireCraft/pull/393) was merged on 2026-12-27 and addresses smaller-screen startup behavior, document orientation defaults and tablet WebGL2 texture limits. Treat that behavior as existing baseline and preserve its precedence rules; do not resize an open/restored document when device orientation changes. |
| Browser/PWA shell | `app/index.html`; `app/manifest.webmanifest` | The manifest requests `display: standalone`. The prior mobile branch identified missing safe-area/dynamic-viewport handling in the host page. Re-check the exact current HTML/CSS before changing it; ensure notches, home indicators and changing browser chrome do not cover or resize the canvas incorrectly. |

## Existing mobile branch review

The branch `work/mobile-experience-2026-12-26` was compared against `main`:

- **Relationship:** diverged; 3 commits ahead and 5 behind the audited `main` baseline at comparison time. Do not merge it wholesale or use it as the new branch base.
- **Unique work:** adds `app/src/layout/mobile.rs` (468 lines), layout/app integration, touch-edge gesture tracking, a horizontally scrollable bottom tool shelf, mobile drawer/property overlays, mobile tests, PWA adjustments, and dated audit/plan/task docs.
- **Useful seams:** it keeps the existing app state and tool/panel renderers, includes portrait/landscape phone detection, tests initial canvas orientation behavior, and explicitly avoids changing an existing document during later orientation changes.
- **Differences from the refined direction:** its prototype still renders the document tab strip and a 24 px canvas footer inside the phone canvas region; its tool-shelf actions are labelled `Panels` and `Props` rather than using the desired five-item persistent bottom navigation; and it does not deliver a complete distinct tablet portrait/landscape composition. Its drawer/property geometry and touch gesture ownership still need review at real phone/tablet sizes.
- **Evidence recorded on that branch:** its task ledger records an app suite, strict Clippy, release WASM build and Chromium viewport captures for 390×844 and 844×390 at a historical branch SHA. The same ledger states remote exact-head CI was pending and that installed-PWA behavior, real device/browser variation and accessibility review were not verified. Treat these as historical branch receipts, not proof for this new branch or current `main`.

The old branch should remain available as a source of candidate code and tests. The implementation agent must compare individual changes with the current `main` API and port only what still fits the accepted design.

## Gap severity

### P0 — Product-defining mobile layout

1. No dedicated, live responsive shell for phone portrait and landscape.
2. No canvas-first region that consumes all space between the compact header and lower controls.
3. No horizontal, touch-sized tool shelf directly below the canvas with an obvious `…` overflow control.
4. No persistent five-destination bottom navigation: Tools, Layers, Pages, States, More.
5. No concise touch-accessible top menu/document header.
6. No coherent panel open/close model that restores the full canvas without permanently reserving side or bottom inspector space.

### P0 — Tablet layout

1. Tablet Mode remains a collapsed desktop dock preset.
2. Portrait and landscape are not designed as explicit compositions.
3. Viewport rotation/split-screen changes do not re-run responsive presentation classification after initial setup.
4. Tablet overlays need deliberate sizing so they expose full panel functionality while keeping the canvas context available.

### P1 — Input and interaction

1. Horizontal tool navigation must not steal drawing gestures from the canvas.
2. Pinch zoom and two-finger pan must coexist with single-pointer drawing/selection.
3. Swipe-to-open behavior must be optional, thresholded and cancellable; direct visible toggle buttons are always available.
4. Canvas context actions need touch equivalents; do not rely on hover, right-click or keyboard shortcuts.
5. Hardware pen, mouse and keyboard paths must remain intact.

### P1 — Host viewport and accessibility

1. Confirm `viewport-fit=cover`, dynamic viewport sizing and safe-area insets in the current `app/index.html`.
2. Keep touch targets comfortably usable; target 44×44 CSS px for primary touch controls where geometry allows, with a documented minimum for dense shelves.
3. Provide accessible names, roles, focus order, high-contrast selected states, keyboard alternatives and reduced-motion support.
4. Verify actual browser/PWA behavior; emulation alone is not sufficient for a device-support claim.

## Accepted design direction

### Phone portrait and landscape

- A compact top header contains the hamburger/menu toggle, document title/switcher, undo, redo, save and overflow actions.
- The canvas occupies the entire flexible center. No permanently visible document tabs, rulers, status strip, side rail, inspector or canvas footer.
- Zoom controls float over the canvas and never consume a dock column.
- A horizontal, touch-sized tool shelf sits directly **below the canvas**. Cursor/select/subselect, shape, pen, text, brush and other primary tools are horizontally scrollable. The `…` affordance opens the complete categorized tool list and secondary controls.
- A persistent bottom navigation row exposes **Tools, Layers, Pages, States, More**. The selected destination opens the appropriate tool surface or registered panel.
- Panels open as overlays/drawers/sheets. Closing them restores the canvas-first workspace. Rulers, guides, status details and secondary controls are opt-in overlays, not default chrome.
- Phone landscape uses the same interaction model; it must not be misclassified as a tablet merely because its width is greater than 600 px.

### Tablet portrait and landscape

- Keep the same top-level navigation vocabulary and full-canvas default; no permanent right inspector or left tool rail.
- Portrait: phone-like stacked composition with a wider tool shelf and tablet-sized panel sheet.
- Landscape: same compact header and horizontal tool shelf; panel drawers can use a bounded side overlay (not a permanently reserved dock) and expose a larger amount of the panel body. The canvas remains the dominant surface.
- Tool and navigation controls may show more visible items on the wider display, but their order and actions remain consistent with phone layouts.
- Keyboard, trackpad and stylus input remain first-class; touch-only affordances must not block desktop-like tablet workflows.

## Architecture constraints

- Keep `app/` as the shipped GUI source of truth.
- Keep document dimensions, selection, commands, undo/redo, session, persistence and file format state in their existing owners.
- Implement responsive classification and chrome composition as a presentation adapter around `FireCraft`, not a new editor or duplicated command registry.
- Reuse current `Tool`, `PanelId`, panel renderers, menu actions and command paths.
- Separate transient gesture tracking from persisted workspace/document state.
- Do not force OS immersive mode; browser/PWA display behavior is platform-mediated.
- Do not use user-agent sniffing as the sole breakpoint decision. Prefer logical viewport geometry and available input capabilities, with a manual presentation override.
- Never change an existing document's width/height because viewport orientation or layout class changed.

## Performance audit findings

### Evidence observed

- The previous mobile branch provides a phone shell and records a release WASM build plus Chromium viewport captures, but its task ledger does **not** report frame-time, interaction-latency, memory, GPU texture/upload, scrolling smoothness or WASM cold-start measurements.
- PR [#393](https://github.com/aliasfoxkde/FireCraft/pull/393), merged on 2026-12-27, includes a WebGL2 texture-limit clamp for tablets and changes startup orientation/workspace selection. This is important compatibility groundwork, not proof of bounded GPU memory or smooth rendering on mobile hardware.
- The current `app/src/layout.rs` and prior `layout/mobile.rs` provide composition evidence; this audit did not profile the canvas renderer, image/texture cache lifecycle, repaint cadence, or large-layer panel performance. Those remain explicit Phase 0 profiling targets.
- The responsive UI must not improve apparent smoothness by silently lowering document resolution, flattening editable vectors, mutating source pixels, disabling quality features without user-visible capability policy, or retaining unbounded duplicate document/texture caches.

### Performance gaps to close

1. No reproducible performance baseline is recorded for phone/tablet workloads or browser/native targets.
2. No defined representative document corpus covers empty canvas, vector-heavy, raster/large-image, many-layer, text/effects, multi-page and mixed-content documents.
3. No recorded frame-time distribution, input-to-visible latency, scroll performance, cold/warm WASM startup, resident memory or GPU texture allocation profile is tied to a source SHA.
4. No device-tier strategy or graceful resource-pressure behavior is defined. The existing WebGL2 texture-limit clamp handles a capability boundary but does not establish an application-level memory budget.
5. The planned tool shelf, overlays and navigation introduce additional hit-testing, layout and repaint paths that must be measured; adding permanent animation or repeated polling/repaint loops would undermine the canvas-first goal.
6. GPU context loss, browser background/resume, OS memory pressure and texture-cache release behavior have no mobile/tablet evidence in the reviewed mobile receipts.
7. Sustained-workload power/thermal behavior is not measured. A layout that passes a brief interaction check may still degrade after prolonged rendering or trigger device thermal throttling.
8. No repeatable, source-pinned benchmark harness/receipt schema is yet defined for the responsive workstream.

### Required performance strategy

- Establish before/after measurements on at least one representative low-tier and one mid/high-tier mobile profile, plus tablet and desktop reference profiles. Record actual hardware/browser/OS, scale factor, viewport, build SHA and workload.
- Measure p50/p95/p99 frame time, dropped/stalled frames, input-to-visible response, tool-shelf scroll smoothness, panel-open/close latency, cold/warm WASM startup, CPU usage, resident memory and GPU texture/cache behavior where tooling permits.
- Profile before changing rendering algorithms. Inspect canvas paint/compose paths, texture uploads and cache invalidation, egui layout/allocation/repaint behavior, panel rendering and large-list scrolling.
- Keep the interactive canvas/input path responsive: avoid blocking work, repeated full-tree rebuilding, redundant texture uploads, per-frame heap churn, unnecessary repaint loops and duplicate document/raster buffers.
- Bound image/texture/font/preview caches with observable eviction and lifecycle tests. Respect WebGL2 and native GPU limits; do not allocate above reported device limits. Investigate tiling/downscaled previews only where measured large-image failures justify them and preserve full-resolution export/source fidelity.
- Render expensive panels when visible or requested, not continuously behind closed overlays. Virtualize long layer/style/tool lists only where profiling demonstrates a measurable benefit.
- Optimize the WASM startup path and artifact only against measured transfer/compile/initialization cost. Preserve required formats/tools and native/WASM behavior parity.
- Define performance budgets after Phase 0 measurements. Candidate targets to evaluate—not yet certified guarantees—are p95 interactive frame time at or below one 60 Hz frame (16.7 ms) on the agreed mid-tier reference workload, with an explicit graceful 30 Hz-class fallback budget for constrained devices; p95 input-to-visible response at or below 50 ms for common tool and navigation actions. Document workload, device and methodology before enforcing numeric CI thresholds.
- Performance changes require a correctness/visual review alongside speed: no missing pixels, stale texture, degraded vector quality, broken undo/redo, changed exports, or regressions in selection precision.
- Include resource-lifecycle checks for document close/reopen, texture recreation after context loss, cache eviction, tab switching, background/resume, and repeated panel open/close. Memory should stabilize under repeated cycles rather than grow monotonically.
- Include a sustained-use profile to expose thermal throttling, repaint leaks, accumulated texture allocations and battery-heavy idle repaint. Idle/closed overlays must not trigger unnecessary continuous frames.

## Audit limitations and next validation

This audit does not establish the exact current rendered geometry, native touch behavior, WASM pointer-event fidelity, or PWA safe-area behavior. The implementation phase must capture the exact `main` baseline from a fresh build, record source SHA/toolchain/browser, then recapture each target viewport after every UI phase. Use physical devices where available and distinguish browser emulation from real-device acceptance.

## Updated audit outcome

The workstream is now explicitly **design + performance + device-lifecycle** scope. The prior mobile branch provides a useful implementation reference but does not close the canvas-first phone design, tablet orientation coverage, or the missing performance/resource evidence. The new branch retains a docs-first baseline; no implementation or runtime acceptance is implied by these reference assets.
