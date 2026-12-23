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
| CGC-001 | [ ] | — | Record exact source/build SHA, app version, OS/browser, UI scale, canvas zoom/pan and clipboard backend. Preserve current branch/worktree state. |
| CGC-002 | [ ] | CGC-001 | Reproduce Copy/Paste from independent FireCraft instance A to B with a 3+ stop gradient. Record clipboard types, pasted object kind, all GradientFill fields and screenshot. |
| CGC-003 | [ ] | CGC-001 | Test Copy Selection as SVG separately. Capture generated markup and compare kind, color stops, opacity, axis and imported object values. |
| CGC-004 | [ ] | CGC-001 | Reproduce cursor artifact and pointer-target offset with close-up evidence. Record pointer position, canvas rect, zoom, pan, document coordinate and selected anchor/hit target. |
| CGC-005 | [ ] | CGC-001 | Reproduce gradient stop single/double-click and advanced picker at center and viewport edges. Record stop indices and actual overlay rectangles. |

## Wave 1 — Clipboard contract and format transport (P0)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-010 | [ ] | CGC-002 | Define a versioned FireCraft-private clipboard DTO/schema. Preserve selected object order, object model, all GradientFill fields, groups, paths, effects and required symbols/resources. Document compatibility. |
| CGC-011 | [ ] | CGC-010 | Add serializer/deserializer and fail-closed validation for version, bytes, object count, nesting, finite geometry, image dimensions/pixels, IDs and symbol references. Invalid data must fall through safely. |
| CGC-012 | [ ] | CGC-011 | Evaluate simultaneous multi-format native clipboard support on Windows/macOS/Linux. Prove custom FireCraft + SVG + PNG publication/readback. Select maintained backend or narrow platform adapters and document evidence. |
| CGC-013 | [ ] | CGC-011, CGC-012 | Publish structured FireCraft data, image/svg+xml and image/png together on supported native platforms. Cut must not delete source data when safe publication fails. |
| CGC-014 | [ ] | CGC-011 | Publish multiple ClipboardItem representations in WASM where supported. Verify custom MIME restrictions/permissions; keep SVG/PNG fallback and avoid raw private JSON as visible plain text. |
| CGC-015 | [ ] | CGC-013, CGC-014 | Change native and WASM Paste negotiation to prefer valid FireCraft data, then SVG, then raster, then text. Read all available formats before choosing; do not return early on PNG when structured/vector data exists. |
| CGC-016 | [ ] | CGC-015 | Preserve screenshot/browser-image paste, SVG paste, plain text/path paste and same-process paste. Invalid private payload falls through to SVG/PNG. |
| CGC-017 | [ ] | CGC-015 | Verify separate native FireCraft processes and browser tabs paste editable multi-object selections with exact supported gradient state, symbol closure and relative placement. |
| CGC-018 | [ ] | CGC-017 | Verify Cut/Paste, undo/redo, dirty state, selection order and stale local clipboard handling. Record actual clipboard types, object kinds and gradient values. |

## Wave 2 — SVG gradient serialization and interchange (P0/P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-020 | [ ] | CGC-003 | Refactor object_gradient_svg to emit every active linear color stop with offset/color/alpha and equivalent opacity semantics. Do not use only start/end. |
| CGC-021 | [ ] | CGC-020 | Add radial mapping only where representable; preserve center/radius/focal/third point where supported. Mark non-standard FireCraft kinds as unsupported/approximate for standard SVG. |
| CGC-022 | [ ] | CGC-020, CGC-021 | Ensure SVG import reconstructs all exported color/opacity stops as editable GradientFill state. |
| CGC-023 | [ ] | CGC-020–CGC-022 | Test 2/3/max stops, non-uniform offsets, alpha ramps, radial/linear kinds, angles, third point, multiple selected objects and unique SVG IDs. Compare browser rendering and FireCraft data. |
| CGC-024 | [ ] | CGC-023 | Define honest external SVG fallback for custom FireCraft kinds: exact standard mapping where possible, otherwise documented approximation or targeted raster fallback. Private clipboard remains exact. |

## Wave 3 — Cursor rendering and precision (P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-030 | [ ] | CGC-004 | Define one canonical Pointer/Subselection cursor geometry and hotspot for native and WASM. The visible arrow tip is the documented input point. |
| CGC-031 | [ ] | CGC-030 | Fix visible cursor artifacts. Inspect winding/triangulation, outline/fill overlap, alpha, clipping and scale; add geometry and pixel regressions. |
| CGC-032 | [ ] | CGC-030 | Trace screen pointer → canvas → document → hit target. Verify visible tip and selected anchor/object identity; correct pan/zoom/DPI/browser-scale offsets. |
| CGC-033 | [ ] | CGC-032 | Normalize anchor/handle hit tolerance in screen-space units across 25/50/100/200/400% zoom and elevated DPI/browser zoom. Keep neighboring handles distinguishable. |
| CGC-034 | [ ] | CGC-030, CGC-032 | Verify cursor state/visibility on canvas enter/leave, focus loss, popup/modal and tool switch. No double system/overlay cursor; standard cursor restores correctly. |
| CGC-035 | [ ] | CGC-031 | Precompute WASM cursor triangle/vertex geometry. Remove repeated point-vector allocation and polygon triangulation from pointer frames while preserving pixel parity. |
| CGC-036 | [ ] | CGC-031–CGC-035 | Capture exact-SHA close-ups and repeat real hover/click tests on native and WASM. Record platform blockers. |

## Wave 4 — Gradient stop UX and picker containment (P1)

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-040 | [ ] | CGC-005 | Double-click color-stop pin selects that exact stop and opens/focuses its color editor. Guard against the second click adding another stop. |
| CGC-041 | [ ] | CGC-040 | Define opacity-pin double-click to select/focus opacity controls, not a color control. |
| CGC-042 | [ ] | CGC-040 | Preserve single-click select, empty-track click-to-add, drag-move, drag-off-delete, stop order/identity and Add/Remove controls. Test click vs double-click vs drag. |
| CGC-043 | [ ] | CGC-005 | Refactor advanced HSV/RGBA picker into a bounded anchored overlay/subview. It must not append below the color grid or expand/reflow Gradient Editor. |
| CGC-044 | [ ] | CGC-043 | Use measured geometry and viewport constraints. Test all four edges, short viewports, bounded scroll, Escape/outside-click and focus return. Remove or replace hard-coded 274/430 px assumptions. |
| CGC-045 | [ ] | CGC-043 | Unify picker behavior across toolbar, Properties and Gradient Editor while retaining palette/HEX/RGB/alpha/advanced controls. Avoid inconsistent nested picker variants. |
| CGC-046 | [ ] | CGC-040–CGC-045 | Polish Gradient Editor alignment, stop-marker affordance, color/opacity distinction, selected/focus states, tooltips and high-stop-count behavior; preserve all 14 kinds. |
| CGC-047 | [ ] | CGC-042–CGC-046 | Verify undo/redo and save/reopen for stop edits, double-click color changes and stop switching while picker is open. |

## Wave 5 — Independent validation and release gates

| ID | Status | Depends | Atomic outcome and acceptance |
|---|---|---|---|
| CGC-050 | [ ] | Waves 1–4 | Create clipboard, SVG-gradient, cursor and picker fixtures with source hashes and expected model/pixel results. |
| CGC-051 | [ ] | CGC-050 | Run app tests, strict Clippy, root CI, formatting and docs/link checks at exact SHA. |
| CGC-052 | [ ] | CGC-051 | Build native and WASM release. Run browser clipboard/gradient interaction tests and capture runtime/console errors. |
| CGC-053 | [ ] | CGC-052 | Run separate-process native clipboard tests on Windows/Linux/macOS where available. Record real formats exposed. Same-process-only tests do not count. |
| CGC-054 | [ ] | CGC-052, CGC-053 | Independent reviewer repeats A→B paste, SVG gradient round-trip, cursor hit accuracy and stop double-click/color picker flows. |
| CGC-055 | [ ] | CGC-054 | Fix new P0/P1 findings and rerun affected flows. Publish exact-SHA evidence. Open PR only after gates pass; merge only after review/CI. |

## Evidence log

| Task | Source SHA | Platform/runtime | Command/workflow | Result | Evidence |
|---|---|---|---|---|---|
| CGC-011, CGC-015, CGC-016, CGC-020, CGC-021, CGC-024 | `3a0056796480d3664e9edf0969c9a4577353da2d` | Linux x86_64; Rust unit tests | `cargo test --offline --manifest-path app/Cargo.toml --lib` | 725 passed, 0 failed, 2 ignored. Includes malformed private payload fallthrough, SVG multi-stop/alpha rendering, radial focal round-trip and layered PNG save/reopen. | App test output, 2026-12-23 |
| CGC-012, CGC-013, CGC-017 | `3a0056796480d3664e9edf0969c9a4577353da2d` | Linux X11 via Xvfb; separate test processes | `xvfb-run -a host-build-lease -- cargo test --offline --manifest-path app/Cargo.toml --lib clipboard::tests::native_clipboard_payload_reaches_a_separate_process -- --ignored --nocapture` | PASS. Child process read FireCraft JSON, SVG and PNG formats; Windows/macOS/Wayland and full UI-to-UI Paste remain unverified. | `app/src/clipboard.rs` ignored integration test |
| CGC-051 (partial) | `b7dc6f209cda4c9dc7454238ac28301035254e31` | Linux x86_64 | `cargo fmt --manifest-path app/Cargo.toml -- --check`; `host-build-lease -- cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings`; `python3 scripts/check_docs.py` | PASS: formatting, strict Clippy, and 528-file Markdown link check. Root CI and native/WASM release builds are not yet recorded. | 2026-12-23 command receipts |
| CGC-053 (partial) | `b7dc6f209cda4c9dc7454238ac28301035254e31` | Linux X11 via Xvfb; separate test processes | Same ignored native clipboard command above | Queued behind shared-host I/O pressure at ledger update time; no result claimed for this SHA. | Pending |

## Acceptance gaps

- The full app suite and passing cross-process clipboard receipt above were produced before the final lint-only source commit (`b7dc6f2`). Rerun them at the final source SHA before marking their rows verified.
- External SVG import retains effective alpha but does not reconstruct FireCraft's independent opacity-stop model. The current test does not establish exact editable opacity settings.
- Advanced picker and Gradient Editor dimensions are position-constrained, but very small viewport widths/heights can still exceed the available area.
- Required zoom/DPI pointer hit tests, stop double-click interaction tests, real browser `ClipboardItem` transport, native/WASM visual evidence, full save/reopen UI flow, Windows/macOS lanes and independent reviewer acceptance remain outstanding.
- Independent review on 2026-12-23 found these gaps and did not accept the branch. Do not mark affected atomic tasks VERIFIED until they are fixed and the exact-SHA evidence is rerun.
