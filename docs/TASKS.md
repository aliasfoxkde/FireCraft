# FireCraft Live Task Ledger

This is the repository-wide task index. CS6 feature-parity tasks live in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md); large workstreams keep their scoped atomic ledgers linked below and from [docs/README.md](README.md).

## Current Execution Queue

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

See the dated audit for phase dependencies and exit criteria.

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
The repository-state audit's `gh issue list --state open` check returned no open issues on 2026-12-18. Recheck before assigning new work; older issue references remain historical context, not an active queue.


## Proposed Architecture Program (Draft)
- [ ] **Two-tree editor consolidation and official integrations** — proposed branch plan only; not yet merged or approved for destructive implementation. See [audit](audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md), [plan](planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md), [atomic tasks](tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) and [agent handoff](history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md).
- The plan includes mandatory API/SDK/CLI/MCP parity, explicit opt-in local API, remote OAuth/OIDC authorization and contract tests. Current Wave C task AT-10 remains separately open.

## Browser Automation Reliability
- [x] Reproduce the host's Chromium screenshot hang and add an opt-in Firefox-backed `firecraft-browser` wrapper with isolated user-scoped setup. See the [browser stack audit](research/browser-automation-stack.md).
- [ ] Integrate an engine-neutral browser job contract, resource budgets, artifact handling, and capability routing into the Amortyx middleware layer; add authenticated API/MCP access only through its integration contract.

## Design Refactor and User Follow-Ups
- [ ] **Design language and shared UI consistency** — active work on `work/ui-craft-consistency`; follow [design refactor plan](planning/DESIGN_REFACTOR_PLAN.md).
- Additional editor interaction and optional extension requests are tracked in [DESIGN-REFACTOR-FOLLOWUPS.md](tasks/DESIGN-REFACTOR-FOLLOWUPS.md). Historical Fireworks extension patterns and request signals are summarized in [FIREWORKS-EXTENSION-OPPORTUNITIES.md](research/FIREWORKS-EXTENSION-OPPORTUNITIES.md).
- [ ] **Repository quality program** — work through the phased [quality plan](planning/REPOSITORY_QUALITY_PROGRAM.md) and its [atomic task ledger](tasks/REPOSITORY-QUALITY-TASKS.md). Keep AT-10 and the two-tree/app modularization ledgers as the source of record for their scopes.
