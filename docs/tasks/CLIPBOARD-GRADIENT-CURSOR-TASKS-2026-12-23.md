# Clipboard, Gradient and Cursor Task Ledger

**Branch:** work/clipboard-gradient-cursor-polish-2026-12-23  
**Base:** da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba  
**Audit:** ../audits/CLIPBOARD-GRADIENT-CURSOR-AUDIT-2026-12-23.md  
**Plan:** ../planning/CLIPBOARD-GRADIENT-CURSOR-PLAN-2026-12-23.md

## Status rules

- [ ] OPEN — not started.
- [~] IN PROGRESS — active; acceptance incomplete.
- [!] BLOCKED — platform/backend/permission unavailable; reason and owner required.
- [x] VERIFIED — focused tests and required exact-build evidence recorded.

A same-process harness test does not prove clipboard behavior between independent application instances.

## Wave 0 — Reproduction and baseline

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-001 | [ ] | — | Record exact source/build SHA, app version, OS/browser, UI scale, canvas zoom/viewport offset and clipboard backend. Preserve current branch/worktree state. |
| CGC-002 | [ ] | CGC-001 | Reproduce Copy/Paste from independent FireCraft instance A to B with a 3+ stop gradient. Record clipboard types, pasted object kind, all GradientFill fields and screenshot. |
| CGC-003 | [ ] | CGC-001 | Test Copy Selection as SVG separately. Capture generated markup and compare kind, color stops, opacity, axis and imported object values. |
| CGC-004 | [ ] | CGC-001 | Reproduce cursor artifact and pointer-target offset with close-up evidence. Record pointer position, canvas rect, zoom, viewport offset, document coordinate and selected anchor/hit target. |
| CGC-005 | [ ] | CGC-001 | Reproduce gradient stop single/double-click and advanced picker at center and viewport edges. Record stop indices and actual overlay rectangles. |

## Wave 1 — Clipboard contract and format transport (P0)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-010 | [x] | CGC-002 | Define a versioned FireCraft-private clipboard DTO/schema. Preserve selected object order, object model, all GradientFill fields, groups, paths, effects and required symbols/resources. Document compatibility. |
| CGC-011 | [x] | CGC-010 | Add serializer/deserializer and fail-closed validation for version, bytes, object count, nesting, finite geometry, image dimensions/pixels, IDs and symbol references. Invalid data must fall through safely. |
| CGC-012 | [~] | CGC-011 | Evaluate simultaneous multi-format native clipboard support on Windows/macOS/Linux. Prove custom FireCraft + SVG + PNG publication/readback. Select maintained backend or narrow platform adapters and document evidence. |
| CGC-013 | [~] | CGC-011, CGC-012 | Publish structured FireCraft data, image/svg+xml and image/png together on supported native platforms. Cut must not delete source data when safe publication fails. |
| CGC-014 | [x] | CGC-011 | Publish multiple ClipboardItem representations in WASM where supported. Verify custom MIME restrictions/permissions; keep SVG/PNG fallback and avoid raw private JSON as visible plain text. |
| CGC-015 | [x] | CGC-013, CGC-014 | Change native and WASM Paste negotiation to prefer valid FireCraft data, then SVG, then raster, then text. Read all available formats before choosing; do not return early on PNG when structured/vector data exists. |
| CGC-016 | [x] | CGC-015 | Preserve screenshot/browser-image paste, SVG paste, plain text/path paste and same-process paste. Invalid private payload falls through to SVG/PNG. |
| CGC-017 | [~] | CGC-015 | Verify separate native FireCraft processes and browser tabs paste editable multi-object selections with exact supported gradient state, symbol closure and relative placement. |
| CGC-018 | [~] | CGC-017 | Verify Cut/Paste, undo/redo, dirty state, selection order and stale local clipboard handling. Record actual clipboard types, object kinds and gradient values. |

## Wave 2 — SVG gradient serialization and interchange (P0/P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-020 | [x] | CGC-003 | Refactor object_gradient_svg to emit every active linear color stop with offset/color/alpha and equivalent opacity semantics. Do not use only start/end. |
| CGC-021 | [x] | CGC-020 | Add radial mapping only where representable; preserve center/radius/focal/third point where supported. Mark non-standard FireCraft kinds as unsupported/approximate for standard SVG. |
| CGC-022 | [x] | CGC-020, CGC-021 | Ensure SVG import reconstructs all exported color/opacity stops as editable GradientFill state. |
| CGC-023 | [~] | CGC-020–CGC-022 | Test 2/3/max stops, non-uniform offsets, alpha ramps, radial/linear kinds, angles, third point, multiple selected objects and unique SVG IDs. Compare browser rendering and FireCraft data. |
| CGC-024 | [~] | CGC-023 | Define honest external SVG fallback for custom FireCraft kinds: exact standard mapping where possible, otherwise documented approximation or targeted raster fallback. Private clipboard remains exact. |

## Wave 3 — Cursor rendering and precision (P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-030 | [~] | CGC-004 | Define one canonical Pointer/Subselection cursor geometry and hotspot for native and WASM. The visible arrow tip is the documented input point. |
| CGC-031 | [~] | CGC-030 | Fix visible cursor artifacts. Inspect winding/triangulation, outline/fill overlap, alpha, clipping and scale; add geometry and pixel regressions. |
| CGC-032 | [~] | CGC-030 | Trace screen pointer → canvas → document → hit target. Verify visible tip and selected anchor/object identity; correct viewport offset/zoom/DPI/browser-scale offsets. |
| CGC-033 | [~] | CGC-032 | Normalize anchor/handle hit tolerance in screen-space units across 25/50/100/200/400% zoom and elevated DPI/browser zoom. Keep neighboring handles distinguishable. |
| CGC-034 | [ ] | CGC-030, CGC-032 | Verify cursor state/visibility on canvas enter/leave, focus loss, popup/modal and tool switch. No double system/overlay cursor; standard cursor restores correctly. |
| CGC-035 | [~] | CGC-031 | Precompute WASM cursor triangle/vertex geometry. Remove repeated point-vector allocation and polygon triangulation from pointer frames while preserving pixel parity. |
| CGC-036 | [~] | CGC-031–CGC-035 | Capture exact-SHA close-ups and repeat real hover/click tests on native and WASM. Record platform blockers. |

## Wave 4 — Gradient stop UX and picker containment (P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-040 | [~] | CGC-005 | Double-click color-stop pin selects that exact stop and opens/focuses its color editor. Guard against the second click adding another stop. |
| CGC-041 | [~] | CGC-040 | Define opacity-pin double-click to select/focus opacity controls, not a color control. |
| CGC-042 | [~] | CGC-040 | Preserve single-click select, empty-track click-to-add, drag-move, drag-off-delete, stop order/identity and Add/Remove controls. Test click vs double-click vs drag. |
| CGC-043 | [x] | CGC-005 | Refactor advanced HSV/RGBA picker into a bounded anchored overlay/subview. It must not append below the color grid or expand/reflow Gradient Editor. |
| CGC-044 | [x] | CGC-043 | Use measured geometry and viewport constraints. Test all four edges, short viewports, bounded scroll, Escape/outside-click and focus return. Remove or replace hard-coded 274/430 px assumptions. |
| CGC-045 | [x] | CGC-043 | Unify picker behavior across toolbar, Properties and Gradient Editor while retaining palette/HEX/RGB/alpha/advanced controls. Avoid inconsistent nested picker variants. |
| CGC-046 | [~] | CGC-040–CGC-045 | Polish Gradient Editor alignment, stop-marker affordance, color/opacity distinction, selected/focus states, tooltips and high-stop-count behavior; preserve all 14 kinds. |
| CGC-047 | [ ] | CGC-042–CGC-046 | Verify undo/redo and save/reopen for stop edits, double-click color changes and stop switching while picker is open. |

## Wave 5 — Independent validation and release gates

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-050 | [~] | Waves 1–4 | Create clipboard, SVG-gradient, cursor and picker fixtures with source hashes and expected model/pixel results. |
| CGC-051 | [~] | CGC-050 | Run app tests, strict Clippy, root CI, formatting and docs/link checks at exact SHA. |
| CGC-052 | [~] | CGC-051 | Build native and WASM release. Run browser clipboard/gradient interaction tests and capture runtime/console errors. |
| CGC-053 | [~] | CGC-052 | Run separate-process native clipboard tests on Windows/Linux/macOS where available. Record real formats exposed. Same-process-only tests do not count. |
| CGC-054 | [~] | CGC-052, CGC-053 | Independent reviewer repeats A→B paste, SVG gradient round-trip, cursor hit accuracy and stop double-click/color picker flows. |
| CGC-055 | [~] | CGC-054 | Fix new P0/P1 findings and rerun affected flows. Publish exact-SHA evidence. Open PR only after gates pass; merge only after review/CI. |

## Evidence log

## Current session closeout — 2026-12-24

- The active implementation worktree is `/nas/Temp/worktrees/firecraft-clipboard-pr` on `work/clipboard-gradient-cursor-polish-2026-12-23`, exact HEAD `3dbe74db88269feb67109a092b6e2743c56ee6a0`. It is clean before this documentation update. The main checkout is a separate clean worktree and must not be used for this task.
- `origin/work/clipboard-gradient-cursor-polish-2026-12-23` points at the same HEAD. `gitforge/work/clipboard-gradient-cursor-polish-2026-12-23` remains at `4445529511e9097af0c0f603c08a6f02cf32a549`; a fetch attempt reached `origin` but GitForge's local service at `the local GitForge service port` was unavailable. Do not claim a GitForge push or exact-head remote receipt.
- Commits after the prior validation receipts are `cd54d80d` (adapter/test/editor conversion fixes) and `3dbe74db` (Aegis baseline and test lint cleanup). Existing test/build receipts at `9ba2dae1`, `2c77e206` and earlier SHAs do not validate this exact HEAD. Record fresh automated results in the evidence log below before changing automated task status.
- GUI acceptance remains assigned to the Antigravity computer-use session: independent FireCraft UI A→B paste, SVG interaction/render comparison, stop double-click and picker flows, cursor hit targeting, save/reopen, and native/WASM interaction screenshots. Follow the evidence fields in the acceptance gaps and handoff. Keep CGC-001–005 and all incomplete GUI-dependent tasks open until evidence is attached.
- Root release acceptance also remains open: the recorded root CI coverage failure is historical and must be rerun at the chosen integration/release SHA; exact protected checks, package/SBOM/install evidence and published-target smoke checks are not present.

| Task | Source SHA | Platform/runtime | Command/workflow | Result | Evidence |
|---|---|---|---|---|---|
| CGC-010, CGC-011, CGC-015, CGC-016, CGC-020–CGC-024, CGC-030–CGC-033, CGC-040–CGC-044 | `9ba2dae1e05ee251c264d820a072538c19834a44` | Linux x86_64; Rust app unit suite | `/home/mkinney/.local/bin/host-build-lease -- cargo test --offline --manifest-path app/Cargo.toml --lib` | PASS: 734 passed, 0 failed, 2 ignored. Includes structured-vs-nonempty-text precedence, SVG independent ramp round-trip, max stops, popover bounds, picker open-state, cursor geometry and zoom tolerance regressions. Does not substitute for UI-to-UI or visual acceptance. | Full command output, 2026-12-23 |
| CGC-051 (partial), CGC-052 native build and screenshot | `9ba2dae1e05ee251c264d820a072538c19834a44` | Linux x86_64, native release | `/home/mkinney/.local/bin/host-build-lease -- cargo build --offline --manifest-path app/Cargo.toml --release` | PASS: optimized native release build completed without warnings. | Build receipt, 2026-12-23 |
| CGC-052 native visual startup | `9ba2dae1e05ee251c264d820a072538c19834a44` | Linux X11 via Xvfb, 1360×860, DPR 1 | `FIRECRAFT_BIN=app/target/release/firecraft scripts/gui-shot.sh .../native-editor-1360x860.png 1360x860` | PASS: release app launched and captured. Startup-only view; no gradient/cursor interaction is claimed. | `evidence/native-editor-1360x860.png` |
| CGC-051 (partial) | `9ba2dae1e05ee251c264d820a072538c19834a44` | Linux; formatting/docs | `cargo fmt --manifest-path app/Cargo.toml -- --check`; `python3 scripts/check_docs.py` | PASS: formatting, diff whitespace and 529-file Markdown link check. | Command receipts, 2026-12-23 |
| CGC-012, CGC-013, CGC-017 (prior implementation receipt) | `3a0056796480d3664e9edf0969c9a4577353da2d` | Linux X11 via Xvfb; two test processes | `xvfb-run -a host-build-lease -- cargo test --offline --manifest-path app/Cargo.toml --lib clipboard::tests::native_clipboard_payload_reaches_a_separate_process -- --ignored --nocapture` | PASS at that earlier SHA: child process read private FireCraft JSON, SVG and PNG. A later exact-source process test is recorded below; full application UI A→B paste remains unverified. | `app/src/clipboard.rs` ignored integration test |
| CGC-012, CGC-013, CGC-017 (format transport only) | `9ba2dae1e05ee251c264d820a072538c19834a44` | Linux X11 via Xvfb; separate test process | `xvfb-run -a app/target/debug/deps/firecraft-b40a91463fa031e2 clipboard::tests::native_clipboard_payload_reaches_a_separate_process --ignored --nocapture` | PASS: child process read FireCraft JSON, SVG and PNG. This does not prove complete UI A→B paste or non-Linux backends. | Test output, 2026-12-23 |
| CGC-017 (native structured state across processes) | `2c77e206832c0c887ff297a2c52fdc5f11219619` | Linux X11 via Xvfb; separate test process | `xvfb-run -a host-build-lease -- cargo test --offline --manifest-path app/Cargo.toml --lib clipboard::tests::native_clipboard_payload_reaches_a_separate_process -- --ignored --nocapture` | PASS: child decoded and compared the complete three-color/three-opacity radial `GradientFill`, including axis/focal point, and read SVG/PNG. The commit only expands a test fixture; full UI A→B remains unverified. | Test output, 2026-12-23 |
| CGC-014 (browser API smoke) | `0368343f08d0567eb8f575788d2c2e790be21139` | Chromium 154.0.8037.92, Playwright 1.65.1 | Browser Clipboard API smoke with permission-granted page and one multi-format `ClipboardItem` | PASS: browser accepted and read back PNG, SVG and `web application/x-firecraft-objects+json`; this was an API smoke test, not the full FireCraft WASM workflow. | Terminal receipt, 2026-12-23 |
| CGC-051 root CI | `491bbf422931b0beb61758ee49f5f00eb66575fb` | Linux | `/home/mkinney/.local/bin/host-build-lease -- cargo run -p xtask -- ci` | FAIL: Aegis and toolchain passed (Aegis noted three stale baseline keys); workspace coverage measured 66.4% lines and 62.8% functions against 80% and 77% thresholds. | `xtask ci` output, 2026-12-23 |
| CGC-052 WASM build/runtime partial | `9ba2dae1e05ee251c264d820a072538c19834a44` | Chromium 154.0.8037.92; Playwright 1.65.1; 1360×860, DPR 1 | Pages-equivalent WASM release build (`CARGO_PROFILE_RELEASE_STRIP=debuginfo`), wasm-bindgen, pinned Binaryen 133 optimization and browser launch | PASS: WebGL2 initialized, no page/console errors, app canvas 1360×860, clipboard API read back FireCraft JSON/SVG/PNG. | `evidence/wasm-editor-1360x860.png` |
| CGC-051 strict Clippy | `2c77e206832c0c887ff297a2c52fdc5f11219619` | Linux x86_64 | `/home/mkinney/.local/bin/host-build-lease -- cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings` | PASS, including the expanded ignored native process test. | Command output, 2026-12-23 |

## Acceptance gaps

- CGC-002 and CGC-017 still lack full FireCraft instance A → instance B Paste evidence with a multi-stop gradient, complete object values, real clipboard flavors and screenshots. The separate-process transport test only proves the published formats are readable.
- Native Windows/macOS and Wayland acceptance, browser Firefox/Safari acceptance, elevated DPI/browser scaling, cursor hover/click target identity and native/WASM cursor close-ups remain unverified.
- CGC-034 and CGC-035 remain open: cursor lifecycle restoration and per-frame WASM geometry performance were not proven by the current unit tests.
- Gradient color-stop double-click is tested through its handler and real swatch-open state, but a full event sequence through the Gradient Editor, second-click duplicate prevention, advanced HSV/RGBA editing, undo/redo and save/reopen still need runtime evidence.
- The captured native screenshot is an editor startup view, not a gradient/cursor interaction capture. WASM release/browser app runtime, app-level clipboard transport, SVG render differential and save/reopen visual evidence remain outstanding.
- Independent review confirmed the native precedence fix and found no new code defect, but explicitly withheld production acceptance pending the workflows above and the final release gates.
- Do not claim production-ready acceptance while these evidence gaps or the blocked root CI gate remain open.
