# FireCraft Live Task Ledger

This is the repository-wide task index. CS6 feature-parity tasks live in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md); large workstreams keep their scoped atomic ledgers linked below and from [docs/README.md](README.md).

## Current Execution Queue

| ID | Status | Next action |
|---|---|---|
| RLS-01 | RESOLVED | v0.4.5 is published from tag SHA `0273c2c2`; all 11 release assets pass checksum and manifest validation. |
| PR-01 | IN PROGRESS | PR #306 merged as `0e659859`; its exact head `a9f7dd4f` passed 16 required checks with no failures, and all five post-merge workflows passed on merge SHA `0e659859`. PR #300's exact-head checks passed; genuine Adobe Fireworks round-trip acceptance remains open. |
| BR-01 | IN PROGRESS | 00:46 UTC snapshot (2026-12-21): GitHub has 3 heads (`main` `6bc32ba7`, PR #321 at `b0e7b532`, and PR #322 at `518a23ee`); GitForge has 11 (`main` plus PR branches #313–#322). PR #320 merged at `6bc32ba7`; its exact head `99652558` is now preserved by `archive/pr-320-99652558` on both remotes. PR #321 is CLEAN with all applicable GitHub checks successful; its exact head `b0e7b532` is preserved by `archive/pr-321-b0e7b53`. PR #322 is now a docs-only CS6 verification handoff, synchronized with `main`; five GitHub checks are pending. GitForge runs #316, #318, and #319 still report running; retain all GitForge PR refs until each exact-head run has a terminal receipt. The five stale GitHub release/review refs were deleted after exact recovery-tag and deployment checks; the original active `Safeguards` ruleset was restored. Default branches remain 101 GitHub-only and 63 GitForge-only commits apart; no force-push. See the [branch inventory](audits/BRANCH-INVENTORY-2026-12-20.md). |
| DOC-01 | IN PROGRESS | Reconcile the live ledger, roadmap, dated plans and public release facts; archive only after mapping unique work. |
| DOC-02 | RESOLVED | Recovered the ignored 2026-12-17 Vim swap to a separate file, compared it with the tracked plan, found no unique unsaved planning content, and removed the stale swap. |
| VIS-01 | IN PROGRESS | The marketing site now has its own documented palette and refreshed desktop/mobile light/dark hero evidence; finish the editor-wide component, theme, accessibility and platform audit in the design plan. |
| VIS-02 | IN PROGRESS | Added a fail-closed validator and CI self-tests for the 99 inventory/receipt pairs, including tracked functional logs, build-matched PNG evidence and source-change invalidation; all 99 remain unverified pending per-feature evidence review. `TOOL-SELECT` and `TOOL-SUBSELECT` have Linux functional and visual artifacts at `4d05d524`; `TOOL-SCALE` has matching evidence at `d22bd792`. All three remain `IN_PROGRESS` pending complete feature and cross-platform review. |
| EDIT-01 | IN PROGRESS | Shared multi-selection transforms, selection contours/handles, cursor states, layer highlighting and toolbar reset regressions are implemented. At `e668efa5`, polygon resize keeps its contour and transform bounds aligned; at `a86f82e1`, arbitrary-angle ellipse rotation preserves cubic smoothness; at `73947321`, rounded rectangle quarter-turn rotation preserves cubic corners; at `f689481d`, rounded rectangle resizing scales its radius proportionally and preserves anisotropic corner curves. PR #320 merged at `6bc32ba7`; arbitrary-angle Rect/Ellipse rotation now shares the Bézier-preserving conversion used by Convert to Path, covered by `arbitrary_rotation_preserves_rounded_rectangle_curve_handles` and `convert_rounded_rectangle_to_path_preserves_cubic_corners`. Build-matched Linux WASM evidence for the arbitrary-angle rounded rectangle is now recorded at [the 25.3° rotation and cursor captures](audits/visual/rounded-rect-arbitrary-rotation-2026-12-21/README.md); cross-platform/manual input evidence and wider geometry coverage remain open. At `2d7b5259`, the pinned app suite and strict Clippy pass; external-link launchers now detach stdio so a GUI handoff cannot hold test-runner pipes open. |
| INT-01 | IN PROGRESS | Cross-layer internal Copy/Paste now preserves the full selected object set, covered by `copy_and_paste_preserve_objects_selected_across_layers` and the full exact-tree `xtask ci` pass on `979921abb048fbf08a53d42730be46ba2a130cf1`; external Fireworks payload negotiation, structured formats, and explicit raster fallback messaging remain open pending real cross-app tests. See [clipboard interoperability](research/FIREWORKS-CLIPBOARD-INTEROPERABILITY.md). |
| EXT-01 | IN PROGRESS | Gather current-workflow demand and define the stable operation/SDK contract, trust model, permissions and local lifecycle; then complete `EM-1T` (`extensions/template/` plus one first-party pilot) before broader extraction or any remote Marketplace decision. See the [phased marketplace plan](planning/EXTENSION_MARKETPLACE_PLAN.md). |
| INF-01 | IN PROGRESS | PR #306 merges the verified Lightpanda 1.0.10 pin and capability research. Its exact head passed 16 required checks with no failures, and all five post-merge workflows passed on `0e659859`. Firefox through agent-browser 0.45.1 renders the styled site at 1280×900; Lightpanda semantic extraction works, but its screenshots omit visual styling and the FireCraft app route cannot start WebGL. Exact-SHA GitForge receipts and the Amortyx job contract remain open; the Amortyx contract is implemented locally but still needs a clean managed full gate. |
| PNG-01 | IN PROGRESS | Adam7 RGBA8 export and the cross-layer Copy/Paste regression merged in PR #313 as `9334d31edf1841ff53c0e29597775733ba1a520c`; exact PR head `a08a30418a46b964185b95cc4b98e8d760e0fb49` is preserved by `archive/pr-313-a08a304` on both remotes. The full `xtask ci` gate passed locally on source commit `979921abb048fbf08a53d42730be46ba2a130cf1`; GitHub's 11 applicable checks passed on the exact PR head. GitForge run `473e600b-3614-4d0f-91c3-4ee731628e8a` still reports running; retain its branch until terminal. UI evidence is `planning/v1-quality-program/evidence/adam7-optimize-panel-2026-12-20.md`. RGB/indexed modes and GIF interlace remain outside the current path. |
| MKT-01 | IN PROGRESS | Site styling, links and screenshots are complete locally; pass current-head CI and integrate its verified result. |
| QUAL-01 | IN PROGRESS | Full local `xtask ci` measured root workspace coverage at 80.9% lines / 77.2% functions (configured floors: 80% / 77%) and standalone `app/` at 68.1% lines / 72.8% functions (configured floors: 0% / 0%). Both gates pass, but neither supports the requested 99% target; improve app coverage and ratchet floors from measured baselines. |

See the dated audit for phase dependencies and exit criteria.

- [ ] **CON-01 — Preserve and reconcile all work.** PRs #316–#320 merged; the exact #320 head is now archived on both remotes. PR #321 is ready to merge after its successful GitHub checks and its exact head is archived; PR #322 remains open for the CS6 handoff. GitForge retains branches #313–#322 while exact-head runs are nonterminal. Five stale GitHub release/review tips and the stale duplicate interop tip have verified recovery tags; the original active `Safeguards` ruleset is restored. Reconcile divergent default branches without force-pushing. See the [2026-12-20 branch inventory](audits/BRANCH-INVENTORY-2026-12-20.md).
- [ ] **CON-02 — Clear integration gates.** PR #316, #318, and #319 GitForge runs still report running. PR #321 has all applicable GitHub checks successful; PR #322’s docs-only checks are still running. Harness PR #35’s refreshed checks have no reported failures and remain pending, including coverage. The local GitForge account cannot inspect or manage runners (403; maintainer role required), and `gitforge check --full` exits 75 because workspace checks require managed host admission. No Adobe/Fireworks round-trip evidence exists. Managed Aegis receipt, 99-feature evidence audit, 99% coverage, complete WCAG/accessibility and cross-platform UI evidence, canonical model/session/command migration, artifact provenance and release eligibility remain open.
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

**Historical state at 10:35Z:** PR #300 was open, with CI pending. It later merged as `d69c0e00`; see the post-merge inventory below. Local app suite at that time: 672 passed, 0 failed, 1 ignored. The app formatting fix was pushed at `abcc8e2a`.

**Issue #289:** OPEN. Awaiting CS6 verification from reporter. No action possible without genuine CS6 reference files.

**Historical next action (superseded):** Wait for PR #300 CI and merge. The current next actions are in the live queue and post-merge inventory.


## Post-merge cleanup receipt — 2026-12-20T11:30Z

PR #300 merged as `d69c0e00`; PR #302 merged as `a60bf953`. Six exact branch tips were archived to annotated `archive/pr-*` tags on GitForge and GitHub, verified remotely, and the matching redundant GitForge heads were deleted. GitForge heads fell from 43 to one. GitHub has 6 heads, including five protected release/review refs. Two local worktrees remain: main (one commit behind `origin/main`) and the clean documentation reconciliation branch. The live inventory documents remaining divergence and unfinished ref review.
