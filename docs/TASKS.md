# FireCraft Live Task Ledger

All active work is broken into atomic tasks in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md). The repository-wide integration and release readiness state is recorded in the [consolidation audit](audits/CONSOLIDATION-AUDIT-2026-12-18.md).

## Consolidation and Production Readiness

The isolated integration branch `consolidation/production-readiness-2026-12-18` is based on `main` at `532a98ef8a815b3a09e8c281ad563633ee84f303`. [Consolidation PR #288](https://github.com/aliasfoxkde/FireCraft/pull/288) contains two-parent integrations of #280 UI/editor convergence, #279 unique nightly skills/governance work, and #281 dock-parity documentation, plus selected #285 extension metadata, site-test improvements from #282, research/architecture plans, and targeted correctness/release fixes. It is open for review and has not been merged to `main`; current-head CI is still required. PR #287 was closed as the superseded draft for the same branch.

- [ ] **CON-01 — Preserve and reconcile all work.** Remote PR/branch inventory and selective integration are in progress; confirm local agent worktree owners/dirty states with their sessions before any cleanup. Keep original source branches and PRs until the consolidated PR reaches `main`.
- [ ] **CON-02 — Clear integration gates.** The stale nightly AT-10 snapshot was superseded by corrected UI-branch tests; Docker files and immutable action pins were integrated; material UI review findings received targeted fixes; site loader tests were expanded. The original PR #280 inline review queue is fully dispositioned (65/65 threads replied to and resolved). At PR #288 base `a5c28c0f`, hosted fmt, WASM, coverage (80.9% lines / 77.0% functions), Clippy and tests passed; its aggregate gate failed only because `extensions` was missing from the layer registry. Added it at L0 and corrected the active architecture table; the full local `ci-no-fmt` gate then passed. The full gate exposed a standalone-app menu harness launching `xdg-open` and retaining the captured pipes; external URL launch is now suppressed in tests and stdio is detached in production. The standalone app suite passes 648 library tests, 12 CLI, 5 hygiene and 10 MCP tests (one timing test ignored). PR #288 Docker run `50517421268` exposed a stale root lock entry: the `firecraft-web` lock package still listed `fwpng` after `web/Cargo.toml` removed it. Removing only that obsolete dependency made `cargo build --release --locked -p app -p app-cli` pass at `e39ea2df`. Updated the Docker action pins to Node 24; run `50523209702` at `9d9fd6d8` passed both image builds and runtime smoke checks. At exact PR #288 head `591439a7`, hosted run `50536517080` passed the full root gate and WASM; cross-platform run `50536516970` passed Windows and macOS; CodeQL `50536517102`, coverage `50536516973`, Docker `50536516990` and marketing preview `50536516985` all completed successfully. At exact pushed head `c485bc80`, local GitForge `check --full`, standalone-app strict Clippy, all standalone-app tests, release WASM build and current-source Firefox cursor captures pass. Hosted run `50553444863` failed its full gate because Aegis found a loopback URL in a fake-browser test fixture; this cleanup removes that fixture and its CI invocation. The exact cleanup-head CI run is pending and must be reconciled before closing this gate. Broader platform/a11y review, 99-feature evidence, managed Aegis receipt, artifact/provenance and release gates remain open.
- [ ] **CON-03 — Complete canonical architecture migration.** Follow [ADR-0137](decisions/0137-canonical-model-migration-order.md) and the [canonical document-model migration plan](planning/CANONICAL-DOCUMENT-MODEL-MIGRATION-PLAN-2026-12-19.md). The accepted decision defines order; it does not mean CT-40/41/52 implementation is complete.
- [ ] **CON-04 — Complete v1 quality evidence.** Close AT-10 and the 99-feature receipt audit; remeasure test coverage and complete accessibility, security, platform, browser, recovery and release provenance checks.
- [ ] **CON-05 — Freeze and certify a release candidate.** Run all build, test, security, dependency, documentation, packaging and artifact checks against one immutable SHA before tagging or publishing.

Use [TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md](tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) for architecture implementation details, [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md) for feature-parity tasks, and [REPOSITORY-QUALITY-TASKS.md](tasks/REPOSITORY-QUALITY-TASKS.md) for quality receipts. Do not mark any item complete without its defined evidence.

## Active Waves

### Wave A — P0 Shell, Fonts, Dialogs, Menus & Shortcuts (`fix/p0-fonts-dialogs-menus-shortcuts` — merged PR #237)
- [x] **AT-01** — Fix `FontCatalog::sync_to_egui` wiping `FireCraft Phosphor` icon font + wire real `font_family`/`bold`/`italic` rendering (`app/src/fonts.rs`, `canvas.rs`)
- [x] **AT-02** — Fix modal draft/Cancel reverts (`CustomTheme`, `AISettings`, `CanvasSize`, `HTMLSetup`, `PageSetup`), remove duplicate File Browser format combo, fix `.fw.png` stem stripping, fix global `Escape` handling (`app/src/dialogs/`, `layout.rs`)
- [x] **AT-03** — Fix broken menu/context-menu handlers (`Close All`, `Save All`, `Revert`, `Select Similar`, `Align Selection`, `Rotate Canvas/Selection`, `Brightness/Contrast`, `Window` toggle + 10 panel hotkeys, `CS6 Dual-Column` preset, `Ctrl+Shift+C`, `Ctrl+Shift+P`, `Ctrl+D` collision, Slice/Hotspot behaviors)

### Wave B — P0 Tools, Properties, Layers, Styles, Chrome & Canvas (`fix/wave-b-at04-to-at07`)
- [x] **AT-04** — Fix Left Tools rail (`compact < 58`, Fill/Stroke color picker popovers, Web 1-col stack, flyout clamp, `Pencil` pixel stamping, Retouch undo)
- [x] **AT-05** — Fix Properties Inspector (Document brush vertical wrap, `ScrollArea::both`, `bottom_height = 168`, `push_undo` on edits, `selected_extra_layers` multi-select, Aspect Lock, `Line::set_bounds`, Blend Mode row, Hotspot Shape)
- [x] **AT-06** — Fix Layers, States, Behaviors & Styles (remove double `ScrollArea`, CS6 columns + Lock + `push_undo`/`sync_state()`, Web Layer protection, per-Slice `behaviors`, Styles thumbnail/apply/save)
- [x] **AT-07** — Fix Panel Chrome & Canvas (`panel_collapsible` chevron/tab truncation, right-dock clipping, splitter double-click, `2-Up`/`4-Up` hit-test, inline text click-outside, Slice/Hotspot badge, Knife vector-only)

### Wave C — P1 Missing CS6 Dialogs, Full Live Effects & Per-Feature Visual Audit
- [x] **AT-08** — Implement `Image Size…`, `Preferences…` (`Ctrl+U`), `Image Preview…` (`Ctrl+Shift+X`), `Keyboard Shortcuts…`, and real `Behaviors` HTML export
- [x] **AT-09** — Implement `InnerShadow`, `InnerGlow`, `GaussianBlur`, `ColorAdjust`, shape-masked `Bevel`, and `blend_mode` compositing in `canvas.rs` + `formats/`
- [ ] **AT-10** — Execute genuine per-feature functional + visual screenshot audit for all 99 features in `docs/planning/v1-quality-program/`

## Open GitHub Issues (Tracked)
A live repository issue search on 2026-12-18 returned no open issues. Older issue numbers in historical plans are not an active queue; recheck before assigning new work.


## Approved Architecture Program (Implementation In Progress)

The architectural direction is approved in ADR-0133 through ADR-0137. In particular, `crates/doc` is the persistent document authority; field parity and loss-aware adapters come first, then canonical session/history, then production command dispatch. Approval of the architecture and migration order does **not** authorize deleting the existing shell or format paths, and does **not** mean implementation gates have passed.

- [audit](audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md)
- [plan](planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md)
- [ADR-0137](decisions/0137-canonical-model-migration-order.md)
- [canonical model migration plan](planning/CANONICAL-DOCUMENT-MODEL-MIGRATION-PLAN-2026-12-19.md)
- [atomic CT/INT task ledger](tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md)
- [app source modularization plan](planning/APP-SOURCE-MODULARIZATION-PLAN-2026-12.md)
- [agent handoff](history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md)

The architecture requires one operation contract across GUI, CLI, API, SDK, MCP and WebOS, an explicitly opt-in local API, authorization on each operation and contract tests. Executable extensions remain gated on the canonical production session and command path. AT-10 remains separately open.
