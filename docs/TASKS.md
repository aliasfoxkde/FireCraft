# FireCraft Live Task Ledger

The core UI fix specifications are in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md). This page is the live execution ledger; repository-wide findings and acceptance conditions are in the [2026-12-18 audit and execution plan](audits/REPO-STATE-AND-EXECUTION-AUDIT-2026-12-18.md).

## Current Execution Queue

| ID | Status | Next action |
|---|---|---|
| RLS-01 | RESOLVED | v0.4.5 is published from tag SHA `0273c2c2`; all 11 release assets pass the aggregate checksum and manifest validation. |
| PR-01 | IN PROGRESS | Repair and verify current checks on #280; inspect #279, #281 and overlapping #282, then integrate or close only after preserving unique work. |
| BR-01 | IN PROGRESS | Keep protected GitHub release refs; inventory the remaining GitForge refs and worktrees before proposing more deletion. |
| DOC-01 | IN PROGRESS | Reconcile the live ledger, roadmap, dated plans and public release facts; label superseded plans only after mapping unique work. |
| DOC-02 | OPEN | Recover and review the ignored 2026-12-17 Vim swap before deleting it. |
| VIS-01 | IN PROGRESS | Reconcile the marketing-site design scan and screenshots; the application taste canvas, token audit and build-matched editor baseline remain. |
| VIS-02 | OPEN | Build fail-closed validation for all 99 feature receipts; keep every feature unverified until functional and visual evidence is reviewed. |
| EDIT-01 | OPEN | Reproduce and fix selection bounds, multi-object transforms, Pointer/Subselect/node states, selected-layer highlighting and toolbar reset/pop-out. |
| INT-01 | OPEN | Specify and test editable Fireworks/FireCraft clipboard behavior, including explicit flattening/loss cases. |
| EXT-01 | OPEN | Research demand and define the bundled opt-in extension contract, trust model, permissions, lifecycle and Marketplace; then build `extensions/template/` with agent instructions, validation and a first-party example before wider rollout. |
| INF-01 | IN PROGRESS | Aegis now filters Git-ignored paths and its baseline; workflow pin checks pass. Verify GitForge pipeline execution and document auth/receipt limitations. |
| MKT-01 | IN PROGRESS | Site styling, links, responsive screenshots and local checks are complete on the active feature branch; pass current-head CI and integrate its verified result. |
| QUAL-01 | OPEN | Establish current coverage/lint/accessibility baselines and ratchet by package and critical workflow rather than claiming 99% prematurely. |

See the dated audit for dependencies, detailed acceptance checks and phase exit criteria.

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

## GitHub Issue Tracker Snapshot

`gh issue list --state open` returned no open issues on 2026-12-18. Recheck the tracker before assigning future work; issue references in older plans may be closed or superseded.


## Proposed Architecture Program (Draft)
- [ ] **Two-tree editor consolidation and official integrations** — proposed branch plan only; not yet merged or approved for destructive implementation. See [audit](audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md), [plan](planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md), [atomic tasks](tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) and [agent handoff](history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md).
- The plan includes mandatory API/SDK/CLI/MCP parity, explicit opt-in local API, remote OAuth/OIDC authorization and contract tests. Current Wave C task AT-10 remains separately open.
