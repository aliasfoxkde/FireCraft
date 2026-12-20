# FireCraft Live Task Ledger

This is the repository-wide task index. CS6 feature-parity tasks live in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md); large workstreams keep their scoped atomic ledgers linked below and from [docs/README.md](README.md).

## Current Execution Queue

| ID | Status | Next action |
|---|---|---|
| RLS-01 | RESOLVED | v0.4.5 is published from tag SHA `0273c2c2`; all 11 release assets pass checksum and manifest validation. |
| PR-01 | RESOLVED | Reconcile all eight open PRs by exact SHA; current status and sequencing are recorded in the [PR reconciliation receipt](audits/PR-RECONCILIATION-RECEIPT-2026-12-19.md). #280 is at `71c2c290`: formatting, WASM, Windows/macOS, desktop/web, coverage, CodeQL and site validation passed; aggregate `xtask ci-no-fmt` remains in progress. #288 is repaired at `ad99a9c3`; its exact-head matrix is queued. #279, #281 and #282 have unique work but failed prior checks on stale heads and need retesting against the integrated parent. #284–#286 remain stacked work; #284 is merged with the current #280 base. The current-source Firefox 159.0 WASM E2E receipt covers host open, vector create, undo/redo and layered export with PNG signature validation; pointer-driven editing and browser download/save remain open under QP-7.1. GitForge managed validation remains unavailable (queue exit 75; API 401). Cleanup 2026-12-19: all eight PRs (#279–#288) closed as superseded by integration PR #290; ancestry audit and content checks in the [PR/branch cleanup receipt](audits/PR-BRANCH-CLEANUP-2026-12-19.md). Source branches retained until #290 merges, then deleted. |
| BR-01 | IN PROGRESS | Current inventory: 47 GitForge heads, 16 GitHub heads, eight open PRs and ten worktrees. The extra GitForge `fix/pr288-manifest-build` ref preserves the #288 CI repair without overwriting the divergent GitForge consolidation ref. #281/#288 have divergent mirrors and protected release refs remain. No additional deletion is safe until the open PR integration is complete; repeat the inventory after reconciliation. |
| DOC-01 | IN PROGRESS | Reconcile the live ledger, roadmap, dated plans and public release facts; archive only after mapping unique work. |
| DOC-02 | RESOLVED | Recovered the ignored 2026-12-17 Vim swap to a separate file, compared it with the tracked plan, found no unique unsaved planning content, and removed the stale swap. |
| VIS-01 | IN PROGRESS | The marketing site now has its own documented palette and refreshed desktop/mobile light/dark hero evidence; finish the editor-wide component, theme, accessibility and platform audit in the design plan. |
| VIS-02 | IN PROGRESS | Added a fail-closed validator and CI self-tests for the 99 inventory/receipt pairs, including tracked functional logs, build-matched PNG evidence and source-change invalidation; all 99 remain unverified pending per-feature evidence review. `TOOL-SELECT` and `TOOL-SUBSELECT` have Linux functional and visual artifacts at `4d05d524`; `TOOL-SCALE` has matching evidence at `d22bd792`. All three remain `IN_PROGRESS` pending complete feature and cross-platform review. |
| EDIT-01 | IN PROGRESS | Shared multi-selection transforms, selection contours/handles, cursor states, layer highlighting and toolbar reset regressions are implemented. At `e668efa5`, polygon resize keeps its contour and transform bounds aligned; at `a86f82e1`, arbitrary-angle ellipse rotation preserves cubic smoothness; at `73947321`, rounded rectangle rotation preserves cubic corners; at `f689481d`, rounded rectangle resizing scales its radius proportionally and preserves anisotropic corner curves. Linux screenshot receipts exist for each geometry fix. At `2d7b5259`, the pinned app suite and strict Clippy pass; external-link launchers now detach stdio so a GUI handoff cannot hold test-runner pipes open. Finish rotated-path geometry and cross-platform/manual input evidence. |
| INT-01 | OPEN | Specify and test editable Fireworks/FireCraft clipboard behavior, including explicit flattening/loss cases. |
| EXT-01 | IN PROGRESS | Gather current-workflow demand and define the stable operation/SDK contract, trust model, permissions and local lifecycle; then complete `EM-1T` (`extensions/template/` plus one first-party pilot) before broader extraction or any remote Marketplace decision. See the [phased marketplace plan](planning/EXTENSION_MARKETPLACE_PLAN.md). |
| INF-01 | IN PROGRESS | Aegis and browser wrapper improvements are integrated; finish exact-SHA GitForge receipts and engine/capability comparison. |
| MKT-01 | IN PROGRESS | Site styling, links and screenshots are complete locally; pass current-head CI and integrate its verified result. |
| QUAL-01 | IN PROGRESS | Run package baselines and strict gates; current evidence does not support a 99% coverage claim. Ratchet only after measured baselines. |

See the dated audit for phase dependencies and exit criteria.

- [ ] **CON-01 — Preserve and reconcile all work.** Remote PR/branch inventory and selective integration are in progress; confirm local agent worktree owners/dirty states with their sessions before any cleanup. Keep original source branches and PRs until the consolidated PR reaches `main`.
- [ ] **CON-02 — Clear integration gates.** Earlier integration work fixed the missing `extensions` layer registration, the standalone-app test harness's external URL launch, the stale `fwpng` root lock entry, and Node 20 Docker action warnings. The original PR #280 inline review queue is fully dispositioned (65/65 threads replied to and resolved). At exact PR #288 head `91f63972`, GitHub reported 13 passed, zero failed and three skipped. Root CI/WASM `50558776383`, Windows/macOS `50558776456`, CodeQL `50558776426`, coverage `50558776377`, Docker builds `50558776508`, and marketing validation `50558776468` passed. Local root `xtask ci-no-fmt` passes on cleanup commit `95386e2e`; GitForge `check --full` passes at `481b5d20`; current local Aegis reports every finding covered. The `c485bc80` hosted Aegis failure (`50553444863`) identified a fake-browser fixture that has since been removed with its CI invocation. The API audit also found a webhook endpoint that claimed delivery while merely echoing input; the endpoint and its misleading UI/docs were removed, and standalone-app Clippy plus all 675 non-ignored tests pass on the correction. Re-run hosted checks on the new pushed head. Remaining gates are substantial: all 99 feature receipts are unverified; the managed Aegis receipt is blocked by its path allowlist; 99% coverage, full WCAG/accessibility and cross-platform UI evidence, canonical model/session/command migration, artifact provenance and release eligibility remain open.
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
