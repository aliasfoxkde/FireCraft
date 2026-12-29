# Responsive Mobile & Tablet Workspace — Atomic Task Ledger

**Active integration branch:** `work/systematic-enhancements-2026-12-28`
**Base:** `main` at `e3c81e2d319812949fb65938ac581b18ce49b8ef`  
**Authority:** [Responsive plan](../planning/RESPONSIVE-MOBILE-TABLET-PLAN-2026-12-27.md) and [source audit](../audits/RESPONSIVE-MOBILE-TABLET-AUDIT-2026-12-27.md).  
**Status convention:** PLANNED → IN PROGRESS → IMPLEMENTED / ACCEPTANCE OPEN → VERIFIED. A code change alone never closes a task.

| ID | Phase | Priority | Depends on | Status | Acceptance |
|---|---:|---:|---|---|---|
| RMT-001 | 0 | P0 | — | IN PROGRESS | Record exact base/toolchain, native/WASM baseline results, branch ancestry, and app module/renderer owner map. |
| RMT-002 | 0 | P0 | RMT-001 | PLANNED | Review `work/mobile-experience-2026-12-26` commit-by-commit against current main; record reusable code/tests and explicit do-not-port list. Preserve that branch. |
| RMT-003 | 0 | P0 | RMT-001 | PLANNED | Capture baseline screenshots at 390×844, 844×390, 820×1180, 1180×820 and desktop 1280×800 with exact SHA/browser/scale metadata. |
| RMT-004 | 1 | P0 | RMT-001 | IMPLEMENTED / ACCEPTANCE OPEN | Logical viewport classifier and unit cases added for phone/tablet portrait and landscape plus desktop; input-capability hints and small/split cases remain. |
| RMT-005 | 1 | P0 | RMT-004 | IMPLEMENTED / ACCEPTANCE OPEN | Classification runs on every frame's current content rect; no document/session/view state is reset by classification. Browser/physical rotation traces remain. |
| RMT-006 | 1 | P0 | RMT-004 | IMPLEMENTED / ACCEPTANCE OPEN | Auto/Phone/Tablet/Desktop override is persisted by egui without changing the saved desktop preset; layout restoration evidence remains. |
| RMT-007 | 2 | P0 | RMT-004..006 | IMPLEMENTED / ACCEPTANCE OPEN | Compact header, document switcher, undo/redo/save and menu overlay added using existing session/command/file paths; touch/browser validation remains. |
| RMT-008 | 2 | P0 | RMT-007 | IMPLEMENTED / ACCEPTANCE OPEN | Responsive path omits desktop tabs/docks/status/footer and leaves flexible canvas region; viewport screenshots remain. |
| RMT-009 | 2 | P0 | RMT-008 | IMPLEMENTED / ACCEPTANCE OPEN | Floating zoom/fit controls added; safe-area-aware placement and gesture preservation need runtime validation. |
| RMT-010 | 2 | P0 | RMT-008 | IMPLEMENTED / ACCEPTANCE OPEN | Phone portrait/landscape share one composition and classifier test includes 844×390; screenshots remain. |
| RMT-011 | 3 | P0 | RMT-008 | IMPLEMENTED / ACCEPTANCE OPEN | Scrollable tool shelf derives ordered entries from the existing grouped registry; hit-target and scroll tests remain. |
| RMT-012 | 3 | P0 | RMT-011 | IMPLEMENTED / ACCEPTANCE OPEN | Fixed `…` opens a categorized full-tool chooser derived from the registry; secondary group actions and E2E remain. |
| RMT-013 | 3 | P0 | RMT-011..012 | IMPLEMENTED / ACCEPTANCE OPEN | Persistent five-destination navigation added; screen-reader and keyboard review remain. |
| RMT-014 | 4 | P0 | RMT-013 | IMPLEMENTED / ACCEPTANCE OPEN | Layers/Pages/States and More route to existing `PanelId` renderers; every panel needs runtime review. |
| RMT-015 | 4 | P0 | RMT-014 | IMPLEMENTED / ACCEPTANCE OPEN | Phone portrait sheet and landscape bounded overlay added with close and internal scroll; focus/dismiss behavior remains. |
| RMT-016 | 4 | P0 | RMT-014 | IMPLEMENTED / ACCEPTANCE OPEN | Tablet portrait/landscape overlays adapt to class/orientation without reserving dock width; geometry evidence remains. |
| RMT-017 | 4 | P1 | RMT-015..016 | PARTIAL / ACCEPTANCE OPEN | Upward drag beginning on the Tools destination opens the existing Properties inspector; a persisted Gesture shortcuts toggle controls it and direct navigation stays available. Right-edge panel opening, handle/header-scoped dismissal, touch-runtime traces and physical-device review remain. |
| RMT-018 | 5 | P0 | RMT-010, RMT-016 | PLANNED | Verify tablet portrait at 820×1180 and tablet landscape at 1180×820; tune header, tool shelf density, overlay bounds and nav spacing. |
| RMT-019 | 5 | P1 | RMT-018 | PLANNED | Verify tablet stylus, pen, trackpad, mouse and hardware keyboard interaction; keep phone/tablet tool order and naming consistent. |
| RMT-020 | 6 | P0 | RMT-008..019 | PLANNED | Integrate pinch-to-zoom and two-finger viewport drag without stealing intended one-finger draw/select/transform operations. |
| RMT-021 | 6 | P1 | RMT-020 | PLANNED | Add touch-specific hit slop/selection tolerance and validate anchors/handles at multiple zoom levels; leave mouse/pen precision unchanged. |
| RMT-022 | 6 | P1 | RMT-020 | PLANNED | Audit long-press/context menu and blank-canvas Undo/Redo touch access; ship only interactions supported by event traces and safety tests. |
| RMT-023 | 6 | P0 | RMT-007..018 | IMPLEMENTED / ACCEPTANCE OPEN | `viewport-fit=cover`, dynamic viewport height and safe-area host padding added; installed browser/PWA behavior remains unverified. |
| RMT-024 | 6 | P1 | RMT-023 | PLANNED | Verify installed-PWA behavior on available physical devices and document unsupported browser/OS limitations precisely. |
| RMT-025 | 7 | P0 | RMT-007..024 | IMPLEMENTED / ACCEPTANCE OPEN | Classifier and override unit tests added; overlay geometry, navigation, gesture cancellation and native/WASM suite results remain open. |
| RMT-026 | 7 | P0 | RMT-025 | IMPLEMENTED / ACCEPTANCE OPEN | Playwright Chromium capture harness ran against a release WASM build at the pinned source SHA for phone/tablet portrait/landscape and desktop. It currently uses mouse input in emulated touch viewports; browser touch traces and physical-device behavior remain open. |
| RMT-027 | 7 | P0 | RMT-025..026 | IMPLEMENTED / ACCEPTANCE OPEN | Six build-matched viewport captures and metrics are attached for `0aa84cd920531379de4290faaa0e6f1808d87d9b`; screenshots are post-harness-interaction states, including Pages open on phone captures. All six reported a canvas and no page errors. Emulation is not device acceptance. |
| RMT-028 | 7 | P0 | RMT-025..027 | PLANNED | Run app fmt, strict Clippy, all-target tests, native check/build, release WASM build/smoke, docs links, exact-head CI, required performance and lifecycle evidence is attached by RMT-039..042. |
| RMT-029 | 7 | P1 | RMT-025..028 | IN PROGRESS | Accessible names were added for responsive header controls and primary targets are enlarged; full screen-reader/focus/contrast/text-scale/reduced-motion review remains. |
| RMT-030 | 7 | P0 | RMT-027..029 | PLANNED | Regression review at desktop 1280×800 and 1920×1080; verify saved workspace/presets, menu parity, document geometry, undo/redo and existing panel behavior. |
| RMT-031 | 7 | P0 | RMT-027..030, RMT-032..042 | PLANNED | Update docs map, task ledger, plan, release/feature claims as appropriate and concise handoff; mark only evidence-backed items VERIFIED. |
| RMT-032 | 0 | P0 | RMT-001 | IN PROGRESS | Synthetic workload IDs and repeat protocol documented; source-SHA-pinned low-tier/mid-tier/tablet/desktop baseline runs remain uncollected. |
| RMT-033 | 0/6 | P0 | RMT-032, RMT-041 | IN PROGRESS | Browser harness records RAF frame percentiles, pointer/wheel-to-next-frame proxies, startup-ready duration, viewport, JS heap where exposed and screenshots; CPU/RSS/GPU/cache, panel transition, physical input latency and cold/warm WASM decomposition remain. |
| RMT-034 | 6 | P0 | RMT-033 | PLANNED | Profile and optimize measured hot paths: canvas paint/compose, egui layout/allocation, repaint cadence, gesture dispatch, redundant scans/uploads and shelf scrolling. Avoid blocking work and per-frame heap churn; prove each change with before/after metrics. |
| RMT-035 | 6 | P0 | RMT-033 | PLANNED | Bound texture/image/preview/font caches using measured per-tier budgets; verify eviction and document-close lifecycle; respect WebGL2/native texture limits and preserve source/export quality. |
| RMT-036 | 6 | P1 | RMT-033 | PLANNED | Defer expensive closed-panel work; profile large Layers/Styles/tool lists and add virtualization/caching only where measured; avoid unnecessary canvas invalidation when overlays open/close. |
| RMT-037 | 6 | P1 | RMT-033 | PLANNED | Measure and optimize WASM cold/warm startup, artifact transfer/compile and first interactive frame; preserve offline/PWA behavior and native/WASM capability parity. |
| RMT-038 | 6/7 | P0 | RMT-034..037 | PLANNED | Set workload-specific performance objectives after baseline. Evaluate provisional targets: mid-tier p95 interactive frame <=16.7 ms, low-tier p95 <=33.3 ms, and common-action input-to-visible p95 <=50 ms; document any revised target and method. |
| RMT-039 | 7 | P0 | RMT-032..038, RMT-041 | PLANNED | Re-run identical benchmark corpus on exact final SHA; attach before/after percentiles, memory/texture evidence and limitations. Add stable automated performance regression checks where deterministic; keep physical-device runs as attributable receipts, not flaky CI gates. |
| RMT-040 | 6/7 | P0 | RMT-033, RMT-035 | PLANNED | Add repeatable lifecycle tests for document open/close, tab switch, panel open/close, browser background/resume and GPU/WebGL context loss/recreation where reproducible. Verify unsaved document/session integrity and stable resource release. |
| RMT-041 | 0/6 | P0 | RMT-032 | IMPLEMENTED / ACCEPTANCE OPEN | Development browser capture harness, workload corpus and receipt schema added; native/device/GPU/lifecycle instrumentation and executed receipts remain. |
| RMT-042 | 6/7 | P1 | RMT-033, RMT-035, RMT-040 | PLANNED | Validate resource-pressure and sustained-use behavior on available phone/tablet hardware: bounded caches, stable memory after repeated cycles, no idle repaint leak, and thermal/performance drift. Record battery/thermal data only where reliable instrumentation exists; document graceful fallback without reducing source/export quality. |
| RMT-043 | 6 | P1 | RMT-004, RMT-018 | IMPLEMENTED / ACCEPTANCE OPEN | Touch rotation snaps within 5° of 0°, 45°, 90°, 180° or 270° by default; Snap Settings and saved preferences control it. Desktop mouse rotation remains unchanged. Exact native/WASM behavior passes unit and preference migration tests; browser/PWA touch traces and physical-device review remain. |

## Execution rules

- Work in dependency order; keep each commit cohesive and small.
- Use `app/` as the GUI source of truth. Do not change `crates/*` or the root engine for presentation-only behavior.
- Reuse existing tools, grouped-tool logic, menu dispatch, panel renderers and session/history. Do not make mobile-only copies.
- Preserve the old `work/mobile-experience-2026-12-26` branch. It is divergent, and its phone implementation is reference material, not a clean fast-forward.
- Never resize an existing document because viewport class/orientation changed.
- Do not treat headless/browser emulation as physical-device evidence.
- Keep tests, screenshot receipts and task statuses tied to the exact source SHA.
- No release, deployment or merge is authorized by this plan; use the repository's existing gates and release policy.

## Incremental implementation receipt

| Exact source SHA | Evidence |
|---|---|
| `7df184b919c36f6d1b92d9f9b62a64050fb65583` | Added an optional upward Tools-nav gesture to open the existing Properties inspector, a hamburger-menu toggle, and a direct Properties destination. The gesture threshold test passes. Full app suite: 816 library passed/2 ignored, CLI 12, hygiene 5, MCP 10; strict Clippy, WASM check, app formatting and docs links pass. Browser/device interaction and full responsive acceptance remain open. |
| `06d929ec1e06db4cbecd957185bace85ed1e1a8e` | Mobile touch rotation snaps within 5° of 0°, 45°, 90°, 180° or 270° with an opt-out in Snap Settings. Common-angle, preference round-trip and legacy workspace default tests pass. Full app suite (817 library passed/2 ignored, CLI 12, hygiene 5, MCP 10), strict Clippy, WASM check, formatting and docs links pass. Browser/PWA touch traces and physical-device evidence remain open. |
| `0aa84cd920531379de4290faaa0e6f1808d87d9b` | Release WASM build and six-viewport Playwright Chromium emulation completed. Receipt: [`responsive-browser-receipt.json`](../audits/responsive-mobile-tablet-2026-12-27/evidence/0aa84cd/responsive-browser-receipt.json). Phone portrait/landscape, small phone, tablet portrait/landscape and desktop all reached `ready`, reported viewport-sized canvas CSS bounds, and had no page errors. Full app suite: 817 library passed/2 ignored, CLI 12, hygiene 5, MCP 10; strict Clippy, app format check and docs links pass. The harness uses mouse interactions even in touch-emulated contexts; captures are post-interaction (phone sheet is Pages). Reported frame p95 is about 16.7 ms under headless emulation, not a device performance result. Touch event traces, default-state captures, installed PWA, physical devices and exact-head remote CI remain open. |
