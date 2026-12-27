# Agent Handoff — Responsive Mobile & Tablet Workspace

**Branch:** `work/responsive-mobile-tablet-2026-12-27` (based on current `main` at `e3c81e2d319812949fb65938ac581b18ce49b8ef`).

Read first:
1. `AGENTS.md`
2. `docs/audits/RESPONSIVE-MOBILE-TABLET-AUDIT-2026-12-27.md`
3. `docs/planning/RESPONSIVE-MOBILE-TABLET-PLAN-2026-12-27.md`
4. `docs/tasks/RESPONSIVE-MOBILE-TABLET-TASKS-2026-12-27.md`
5. `docs/TASKS.md` and `docs/README.md`

Implement phase-by-phase in the task ledger. The target is **phone + tablet, portrait + landscape**: compact hamburger/document header; full flexible canvas with floating zoom; horizontal tool shelf directly below canvas with fixed `…` overflow; persistent **Tools / Layers / Pages / States / More** bottom navigation; responsive panel sheets/drawers. Tablet landscape may use a bounded side overlay, never a permanently reserved dock.

Use only the shipped GUI tree under `app/`. Reuse existing menu actions, tool registry/group semantics, panel renderers, document/session/history and workspace persistence. Preserve the desktop workspace and all desktop behavior. Recalculate presentation on rotate/resize/split-screen, but never mutate an existing document's dimensions, reset its history, or discard user zoom/pan. Do not let touch gestures steal canvas drawing; visible toggle controls must always work.

Review `work/mobile-experience-2026-12-26` for reusable code/tests only; it is 3 commits ahead and 5 behind this base. Do not merge/cherry-pick it wholesale: its prototype still includes tabs/footer in the phone canvas region and does not complete the approved tablet layouts. Port selectively after reconciling APIs.

Start with RMT-001..006 and RMT-032..033: establish the source/test baseline, review the divergent prior branch, capture all viewports and performance baselines, then implement classifier/resize/override before the shell/shelf/navigation/panels and tablet orientations. Performance is a required workstream: profile before optimizing canvas render/compose, egui layout/repaint/allocation, texture/cache lifecycle, scrolling, panel rendering, input latency and WASM startup. Set workload-specific budgets from measured low-/mid-tier devices; target the provisional frame/input objectives in the plan without sacrificing canvas quality or export fidelity. Keep task statuses and docs current. Validate 390×844, 844×390, 820×1180, 1180×820, 360×740, 600×800 and desktop 1280×800 / 1920×1080. Run app fmt, strict Clippy, all-target tests, native + WASM checks, browser E2E, docs checks and exact-head CI. Record build-matched screenshots, browser/device and source SHA. Do not claim physical-device/PWA acceptance without testing it. No release or merge from this branch without the repository's normal gates.
