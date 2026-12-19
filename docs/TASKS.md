# FireCraft Live Task Ledger

All active work is broken into atomic tasks in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md). The repository-wide integration and release readiness state is recorded in the [consolidation audit](audits/CONSOLIDATION-AUDIT-2026-12-18.md).

## Consolidation and Production Readiness

| ID | Status | Next action |
|---|---|---|
| RLS-01 | RESOLVED | v0.4.5 is published from tag SHA `0273c2c2`; all 11 release assets pass checksum and manifest validation. |
| PR-01 | IN PROGRESS | Reconcile eight open PRs by exact SHA. PR #280 is at `6e6c2f0a`: 12 checks green; the macOS aarch64 job timed out once and its failed job is now rerunning (run `50507950854`), with no source failure reported. PR #281 and #279 each report all 13 required checks green, with three optional checks skipped. PR #288 is at `da8e0c4b`: fresh hosted CI has two checks passed and seven pending; its previous failure was the layer registry, now fixed by registering `extensions` at L0. The full local root `ci-no-fmt` gate passes after that repair; standalone app tests pass 648 library, 12 CLI, 5 hygiene and 10 MCP (one timing test ignored), and strict standalone all-target Clippy passes after isolating external URL launch from test runs. Root coverage measures 80.9% lines / 77.0% functions against 80% / 77% floors. PR #284 passes six marketing Node tests and docs links; #285 passes seven extension tests and strict Clippy at `3ceabbab`; #286 passes docs links at its recorded head. PR #282 remains on a stale main-based head with five failures: old app UI harness assumptions plus Docker context missing icon assets; preserve until #280 is integrated, then rebase/retest without dropping unique work. Firefox WASM E2E evidence covers host open, vector create, undo/redo and layered export with PNG signature validation; pointer editing and browser download/save remain open under QP-7.1. Standalone app coverage remains well below 99%. GitForge managed validation remains unavailable (queue exit 75; API 401). Do not merge or release unapproved heads. |
| BR-01 | IN PROGRESS | Live inventory after deleting only two GitForge refs retained at exact SHAs by GitHub PR refs: 46 GitForge heads, 16 GitHub heads, eight open PRs, and ten worktrees. The deleted refs were merged `ci/batch-17` (PR #7) and closed `ci/dock-inspector-parity-doc` (PR #8); see [cleanup receipt](audits/GITFORGE-BRANCH-REF-CLEANUP-2026-12-18.md). The PR-281 mirror is on separate GitForge branch `fix/pr281-parity-reconciliation` because the existing GitForge ref is divergent; do not overwrite it. Protected release refs remain blocked by active GitHub ruleset 26216843. Continue ancestry/PR-reference inventory after each PR resolution; unmatched refs with unique content and protected release refs remain preserved. |
| DOC-01 | IN PROGRESS | Reconcile the live ledger, roadmap, dated plans and public release facts; archive only after mapping unique work. |
| DOC-02 | RESOLVED | Recovered the ignored 2026-12-17 Vim swap to a separate file, compared it with the tracked plan, found no unique unsaved planning content, and removed the stale swap. |
| VIS-01 | IN PROGRESS | The marketing site now has its own documented palette and refreshed desktop/mobile light/dark hero evidence; finish the editor-wide component, theme, accessibility and platform audit in the design plan. |
| VIS-02 | IN PROGRESS | Added a fail-closed validator and CI self-tests for the 99 inventory/receipt pairs, including tracked functional logs, build-matched PNG evidence and source-change invalidation; all 99 remain unverified pending per-feature evidence review. `TOOL-SELECT` and `TOOL-SUBSELECT` have Linux functional and visual artifacts at `4d05d524`; `TOOL-SCALE` has matching evidence at `d22bd792`. All three remain `IN_PROGRESS` pending complete feature and cross-platform review. |
| EDIT-01 | IN PROGRESS | Shared multi-selection transforms, selection contours/handles, cursor states, layer highlighting and toolbar reset regressions are implemented. At `e668efa5`, polygon resize keeps its contour and transform bounds aligned; at `a86f82e1`, arbitrary-angle ellipse rotation preserves cubic smoothness; at `73947321`, rounded rectangle rotation preserves cubic corners; at `f689481d`, rounded rectangle resizing scales its radius proportionally and preserves anisotropic corner curves. Linux screenshot receipts exist for each geometry fix. At `2d7b5259`, the pinned app suite and strict Clippy pass; external-link launchers now detach stdio so a GUI handoff cannot hold test-runner pipes open. Finish rotated-path geometry and cross-platform/manual input evidence. |
| INT-01 | OPEN | Specify and test editable Fireworks/FireCraft clipboard behavior, including explicit flattening/loss cases. |
| EXT-01 | IN PROGRESS | Historical extension research is recorded; define the stable contract, trust model, permissions, lifecycle and Marketplace before implementing optional modules. |
| INF-01 | IN PROGRESS | Aegis and browser wrapper improvements are integrated. The Firefox-backed wrapper now passes an isolated page-open/accessibility-tree smoke check on the marketing and extensions pages; the seven-rule axe subset also passes 12 route/theme/viewport states. Full contrast axe still times out, Chromium capture remains unsupported on this host, and the engine/capability comparison plus exact-SHA GitForge receipts remain open. |
| MKT-01 | IN PROGRESS | Site styling, links and screenshots are complete locally; pass current-head CI and integrate its verified result. |
| QUAL-01 | IN PROGRESS | Run package baselines and strict gates; current evidence does not support a 99% coverage claim. Ratchet only after measured baselines. |

- [ ] **CON-01 — Preserve and reconcile all work.** Remote PR/branch inventory and selective integration are in progress; confirm local agent worktree owners/dirty states with their sessions before any cleanup. Keep original source branches and PRs until the consolidated PR reaches `main`.
- [ ] **CON-02 — Clear integration gates.** The stale nightly AT-10 snapshot was superseded by corrected UI-branch tests; Docker files and immutable action pins were integrated; material UI review findings received targeted fixes; site loader tests were expanded. The original PR #280 inline review queue is fully dispositioned (65/65 threads replied to and resolved). At PR #288 base `a5c28c0f`, hosted fmt, WASM, coverage (80.9% lines / 77.0% functions), Clippy and tests passed; its aggregate gate failed only because `extensions` was missing from the layer registry. Added it at L0 and corrected the active architecture table; the full local `ci-no-fmt` gate then passed. The full gate exposed a standalone-app menu harness launching `xdg-open` and retaining the captured pipes; external URL launch is now suppressed in tests and stdio is detached in production. The standalone app suite passes 648 library tests, 12 CLI, 5 hygiene and 10 MCP tests (one timing test ignored). PR #288 Docker run `50517421268` exposed a stale root lock entry: the `firecraft-web` lock package still listed `fwpng` after `web/Cargo.toml` removed it. Removing only that obsolete dependency made `cargo build --release --locked -p app -p app-cli` pass at `e39ea2df`. Updated the Docker action pins to Node 24; current-head run `50523209702` then passed both image builds and runtime smoke checks. At exact PR #288 head `591439a7`, hosted run `50536517080` passed the full root gate and WASM; cross-platform run `50536516970` passed Windows and macOS; CodeQL run `50536517102`, coverage run `50536516973`, Docker run `50536516990` and marketing preview `50536516985` all completed successfully. GitForge `check --full` and canonical local `xtask ci` also passed at this source SHA. The PR reports 13 passed, 0 failed and 3 skipped. Broader platform/a11y review, 99-feature evidence, GitForge managed receipts, artifact/provenance and release gates remain open.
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
