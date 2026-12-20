# FireCraft Live Task Ledger

This is the repository-wide task index. CS6 feature-parity tasks live in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md); large workstreams keep their scoped atomic ledgers linked below and from [docs/README.md](README.md).

## Current Execution Queue

| ID | Status | Next action |
|---|---|---|
| RLS-01 | RESOLVED | v0.4.5 is published from tag SHA `0273c2c2`; all 11 release assets pass checksum and manifest validation. |
| PR-01 | IN PROGRESS | Rechecked 2026-12-20: PR #292 (`feat/formats: loss-aware native Fireworks interoperability`) is the product integration candidate at `5969affa7f0ca79b9163ba7b3a477f7dd28937ca`; cross-platform, coverage, CodeQL, classifier and CodeRabbit checks pass, while the backup CI `gate` is still running. Review found a freshness bug candidate: a present non-string `firecraft_native_mkts` value is treated as trusted even though format detection only validates string markers; add malformed-value tests and align trust with validated marker parsing before merge. PR #295 carries this task-ledger and branch-inventory refresh. PRs #290–#291 and #293–#294 are merged; closed historical refs remain subject to BR-01's per-ref salvage checks. |
| BR-01 | IN PROGRESS | Fresh inventory 2026-12-20: 9 GitHub heads, 38 GitForge heads, five worktrees. GitForge `main` diverges from GitHub `main`; every GitForge tip fails origin-main ancestry, so no ref is safe to remove by ancestry. Two worktrees are dirty and no clean auxiliary worktree has an owner-confirmed disposition. See the [current branch and worktree inventory](audits/BRANCH-INVENTORY-2026-12-20.md); delete nothing until per-ref content salvage and worktree ownership checks are complete. |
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

- [ ] **CON-01 — Preserve and reconcile all work.** PR #290 is integrated at `f9f9e624`; PR #291 (coverage validator) and #293 (branch cleanup receipt) have since merged. PR #292 is the product integration candidate at `5969affa7f0ca79b9163ba7b3a477f7dd28937ca`, with one required CI gate still running; PR #295 updates task status and records a fresh branch/worktree inventory. See [the 2026-12-19 consolidation recheck](audits/CONSOLIDATION-RECHECK-2026-12-19.md), [PR reconciliation receipt](audits/PR-RECONCILIATION-RECEIPT-2026-12-19.md), and [2026-12-20 branch inventory](audits/BRANCH-INVENTORY-2026-12-20.md). Preserve divergent refs and unowned/dirty worktrees until content salvage and ownership decisions are recorded.
- [ ] **CON-02 — Clear integration gates.** PR #291 passed its exact-head root gate, app coverage, Windows/macOS/WASM, CodeQL and classifier checks before merging. PR #292's cross-platform, coverage, CodeQL, classifier and CodeRabbit checks pass; backup CI `gate` is still running. Review identified a malformed freshness-marker trust case that needs tests and a fix before merge. No Adobe/Fireworks round-trip evidence exists. Exact-head CI, managed Aegis receipt, 99-feature evidence audit, 99% coverage, complete WCAG/accessibility and cross-platform UI evidence, canonical model/session/command migration, artifact provenance and release eligibility remain open.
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
- [ ] **Design language and shared UI consistency** — the earlier `work/ui-craft-consistency` work is integrated; continue from the remaining audit in the [design refactor plan](planning/DESIGN_REFACTOR_PLAN.md), with the build-matched screenshots, theme/accessibility coverage and all-feature evidence still open.
- Additional editor interaction and optional extension requests are tracked in [DESIGN-REFACTOR-FOLLOWUPS.md](tasks/DESIGN-REFACTOR-FOLLOWUPS.md). Historical Fireworks extension patterns and request signals are summarized in [FIREWORKS-EXTENSION-OPPORTUNITIES.md](research/FIREWORKS-EXTENSION-OPPORTUNITIES.md).
- [ ] **Repository quality program** — work through the phased [quality plan](planning/REPOSITORY_QUALITY_PROGRAM.md) and its [atomic task ledger](tasks/REPOSITORY-QUALITY-TASKS.md). Keep AT-10 and the two-tree/app modularization ledgers as the source of record for their scopes.

## Cleanup Receipt — 2026-12-20T10:35Z

**Branches deleted (local + remote):**
- `fix/native-fireworks-interop` (superseded by PR #300)
- `fix/native-fireworks-freshness-followup-2026-12-20` (content merged into PR #300)
- `fix/native-fireworks-interop-hardening-2026-12-20` (superseded)
- `fix/native-fireworks-complete-interop-2026-12-20` (superseded by PR #300)
- `pr292-complete` (stale)
- `safety/pr284-rebased-20261219` (stale)

**Worktrees removed:**
- `/nas/Temp/worktrees/firecraft-native-interop-hardening-2026-12-20` (pruned)
- `/nas/Temp/worktrees/firecraft-native-gradient-overflow` (retained for PR #300)

**PR #300 status:** OPEN, MERGEABLE, CI pending (gate, Analyze Rust, Rust coverage, Windows, macOS). Local tests: 672 passed, 0 failed, 1 ignored. Fmt fix pushed (`abcc8e2a`).

**Issue #289:** OPEN. Awaiting CS6 verification from reporter. No action possible without genuine CS6 reference files.

**Next:** Wait for PR #300 CI to complete, then merge. Continue with CT-31/32 modularization work.
