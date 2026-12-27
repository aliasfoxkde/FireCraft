# Responsive Mobile & Tablet Workspace — Atomic Task Ledger

**Branch:** `work/responsive-mobile-tablet-2026-12-27`  
**Base:** `main` at `e3c81e2d319812949fb65938ac581b18ce49b8ef`  
**Authority:** [Responsive plan](../planning/RESPONSIVE-MOBILE-TABLET-PLAN-2026-12-27.md) and [source audit](../audits/RESPONSIVE-MOBILE-TABLET-AUDIT-2026-12-27.md).  
**Status convention:** PLANNED → IN PROGRESS → IMPLEMENTED / ACCEPTANCE OPEN → VERIFIED. A code change alone never closes a task.

| ID | Phase | Priority | Depends on | Status | Acceptance |
|---|---:|---:|---|---|---|
| RMT-001 | 0 | P0 | — | PLANNED | Record exact base/toolchain, native/WASM baseline results, branch ancestry, and app module/renderer owner map. |
| RMT-002 | 0 | P0 | RMT-001 | PLANNED | Review `work/mobile-experience-2026-12-26` commit-by-commit against current main; record reusable code/tests and explicit do-not-port list. Preserve that branch. |
| RMT-003 | 0 | P0 | RMT-001 | PLANNED | Capture baseline screenshots at 390×844, 844×390, 820×1180, 1180×820 and desktop 1280×800 with exact SHA/browser/scale metadata. |
| RMT-004 | 1 | P0 | RMT-001 | PLANNED | Add deterministic Phone/Tablet/Desktop + Portrait/Landscape classifier using logical viewport and input capability hints; test four target orientations and small/split windows. |
| RMT-005 | 1 | P0 | RMT-004 | PLANNED | Reclassify on rotation, resize, split-screen and browser viewport changes; do not reset document geometry, session/history, active tool or user zoom/pan. |
| RMT-006 | 1 | P0 | RMT-004 | PLANNED | Add Auto/Phone/Tablet/Desktop override without overwriting the saved desktop workspace preset; restore previous desktop layout when leaving responsive mode. |
| RMT-007 | 2 | P0 | RMT-004..006 | PLANNED | Implement compact phone/tablet top header with hamburger, document switcher, undo/redo, save and overflow using existing command/menu actions. |
| RMT-008 | 2 | P0 | RMT-007 | PLANNED | Compose canvas-first center region; remove default document tabs, rulers, footer/status strip, permanent side rail and inspector from phone/tablet presentation. |
| RMT-009 | 2 | P0 | RMT-008 | PLANNED | Add floating zoom/fit controls and safe positioning; preserve existing canvas gesture and view transform semantics. |
| RMT-010 | 2 | P0 | RMT-008 | PLANNED | Implement phone portrait and phone landscape compositions; phone landscape must not be misclassified as tablet because width exceeds the phone-portrait breakpoint. |
| RMT-011 | 3 | P0 | RMT-008 | PLANNED | Build horizontally scrollable tool shelf directly below canvas from existing tool/group registry; use touch-sized hit targets and selected states. |
| RMT-012 | 3 | P0 | RMT-011 | PLANNED | Add fixed `…` overflow chooser for all tools, categories and secondary tool options; preserve grouped-tool active-member behavior. |
| RMT-013 | 3 | P0 | RMT-011..012 | PLANNED | Add persistent Tools / Layers / Pages / States / More bottom navigation with consistent order, active state, roles and actions. |
| RMT-014 | 4 | P0 | RMT-013 | PLANNED | Route Layers, Pages and States destinations to existing panel renderers; More exposes all remaining registered panels/actions. |
| RMT-015 | 4 | P0 | RMT-014 | PLANNED | Implement phone portrait sheet and phone landscape bounded overlay with close, internal scrolling, focus handling and canvas context. |
| RMT-016 | 4 | P0 | RMT-014 | PLANNED | Implement tablet portrait sheet and tablet landscape bounded side overlay; do not reserve permanent panel width. |
| RMT-017 | 4 | P1 | RMT-015..016 | PLANNED | Add optional thresholded edge-open and handle/header-scoped dismiss gestures; direct buttons remain available and gesture can be disabled. |
| RMT-018 | 5 | P0 | RMT-010, RMT-016 | PLANNED | Verify tablet portrait at 820×1180 and tablet landscape at 1180×820; tune header, tool shelf density, overlay bounds and nav spacing. |
| RMT-019 | 5 | P1 | RMT-018 | PLANNED | Verify tablet stylus, pen, trackpad, mouse and hardware keyboard interaction; keep phone/tablet tool order and naming consistent. |
| RMT-020 | 6 | P0 | RMT-008..019 | PLANNED | Integrate pinch-to-zoom and two-finger pan without stealing intended one-finger draw/select/transform operations. |
| RMT-021 | 6 | P1 | RMT-020 | PLANNED | Add touch-specific hit slop/selection tolerance and validate anchors/handles at multiple zoom levels; leave mouse/pen precision unchanged. |
| RMT-022 | 6 | P1 | RMT-020 | PLANNED | Audit long-press/context menu and blank-canvas Undo/Redo touch access; ship only interactions supported by event traces and safety tests. |
| RMT-023 | 6 | P0 | RMT-007..018 | PLANNED | Update `app/index.html` viewport/dynamic-height/safe-area CSS after baseline inspection; verify notch/home-indicator and browser-chrome handling. |
| RMT-024 | 6 | P1 | RMT-023 | PLANNED | Verify installed-PWA behavior on available physical devices and document unsupported browser/OS limitations precisely. |
| RMT-025 | 7 | P0 | RMT-007..024 | PLANNED | Add unit/harness tests for classification, orientation changes, overlay geometry, tool navigation, panel destination routing and gesture cancellation. |
| RMT-026 | 7 | P0 | RMT-025 | PLANNED | Add browser E2E tests for phone/tablet portrait/landscape, tool shelf scrolling, overflow, nav panels and canvas gestures. |
| RMT-027 | 7 | P0 | RMT-025..026 | PLANNED | Capture build-matched screenshots/traces for all acceptance matrix viewports with SHA, browser/device, OS, scale and safe-area metadata. |
| RMT-028 | 7 | P0 | RMT-025..027 | PLANNED | Run app fmt, strict Clippy, all-target tests, native check/build, release WASM build/smoke, docs links, exact-head CI, required performance and lifecycle evidence is attached by RMT-039..042. |
| RMT-029 | 7 | P1 | RMT-025..028 | PLANNED | Accessibility review: screen reader labels/roles, focus traversal, touch target size, keyboard paths, contrast, text scaling and reduced motion. |
| RMT-030 | 7 | P0 | RMT-027..029 | PLANNED | Regression review at desktop 1280×800 and 1920×1080; verify saved workspace/presets, menu parity, document geometry, undo/redo and existing panel behavior. |
| RMT-031 | 7 | P0 | RMT-027..030, RMT-032..042 | PLANNED | Update docs map, task ledger, plan, release/feature claims as appropriate and concise handoff; mark only evidence-backed items VERIFIED. |
| RMT-032 | 0 | P0 | RMT-001 | PLANNED | Build representative performance corpus and record source-SHA-pinned baseline on low-tier phone, mid/high-tier phone, tablet and desktop reference profiles. Include empty, vector-heavy, large-raster, many-layer, mixed/effects, multi-document workloads and real interactions. |
| RMT-033 | 0/6 | P0 | RMT-032, RMT-041 | PLANNED | Measure p50/p95/p99 frame time, stalls/dropped frames, input-to-visible latency, shelf scroll, panel transitions, CPU/resident memory, GPU texture/cache behavior and cold/warm WASM startup/artifact size where available. Record device, OS, browser, GPU, scale, workload and SHA. |
| RMT-034 | 6 | P0 | RMT-033 | PLANNED | Profile and optimize measured hot paths: canvas paint/compose, egui layout/allocation, repaint cadence, gesture dispatch, redundant scans/uploads and shelf scrolling. Avoid blocking work and per-frame heap churn; prove each change with before/after metrics. |
| RMT-035 | 6 | P0 | RMT-033 | PLANNED | Bound texture/image/preview/font caches using measured per-tier budgets; verify eviction and document-close lifecycle; respect WebGL2/native texture limits and preserve source/export quality. |
| RMT-036 | 6 | P1 | RMT-033 | PLANNED | Defer expensive closed-panel work; profile large Layers/Styles/tool lists and add virtualization/caching only where measured; avoid unnecessary canvas invalidation when overlays open/close. |
| RMT-037 | 6 | P1 | RMT-033 | PLANNED | Measure and optimize WASM cold/warm startup, artifact transfer/compile and first interactive frame; preserve offline/PWA behavior and native/WASM capability parity. |
| RMT-038 | 6/7 | P0 | RMT-034..037 | PLANNED | Set workload-specific performance objectives after baseline. Evaluate provisional targets: mid-tier p95 interactive frame <=16.7 ms, low-tier p95 <=33.3 ms, and common-action input-to-visible p95 <=50 ms; document any revised target and method. |
| RMT-039 | 7 | P0 | RMT-032..038, RMT-041 | PLANNED | Re-run identical benchmark corpus on exact final SHA; attach before/after percentiles, memory/texture evidence and limitations. Add stable automated performance regression checks where deterministic; keep physical-device runs as attributable receipts, not flaky CI gates. |
| RMT-040 | 6/7 | P0 | RMT-033, RMT-035 | PLANNED | Add repeatable lifecycle tests for document open/close, tab switch, panel open/close, browser background/resume and GPU/WebGL context loss/recreation where reproducible. Verify unsaved document/session integrity and stable resource release. |
| RMT-041 | 0/6 | P0 | RMT-032 | PLANNED | Add a development/test-only benchmark harness and receipt schema for frame-time percentiles, input latency, scroll/panel timings, CPU/memory, GPU texture/cache use and WASM startup. Receipts must include exact SHA, device/runtime, scale, viewport, workload, warm-up/run count and unavailable metrics; collect no document content. |
| RMT-042 | 6/7 | P1 | RMT-033, RMT-035, RMT-040 | PLANNED | Validate resource-pressure and sustained-use behavior on available phone/tablet hardware: bounded caches, stable memory after repeated cycles, no idle repaint leak, and thermal/performance drift. Record battery/thermal data only where reliable instrumentation exists; document graceful fallback without reducing source/export quality. |

## Execution rules

- Work in dependency order; keep each commit cohesive and small.
- Use `app/` as the GUI source of truth. Do not change `crates/*` or the root engine for presentation-only behavior.
- Reuse existing tools, grouped-tool logic, menu dispatch, panel renderers and session/history. Do not make mobile-only copies.
- Preserve the old `work/mobile-experience-2026-12-26` branch. It is divergent, and its phone implementation is reference material, not a clean fast-forward.
- Never resize an existing document because viewport class/orientation changed.
- Do not treat headless/browser emulation as physical-device evidence.
- Keep tests, screenshot receipts and task statuses tied to the exact source SHA.
- No release, deployment or merge is authorized by this plan; use the repository's existing gates and release policy.
