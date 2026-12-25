# FireCraft Live Task Ledger

This is the repository-wide task index. CS6 feature-parity tasks live in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md); large workstreams keep their scoped atomic ledgers linked below and from [docs/README.md](README.md).

## Current Execution Queue

| ID | Status | Next action |
|---|---|---|
| RLS-01 | RESOLVED | v0.4.5 is published from tag SHA `0273c2c2`; all 11 release assets pass checksum and manifest validation. |
| PR-01 | IN PROGRESS | PR #329 is the current open integration PR (22 commits, 78 files at the 2026-12-21 audit). Latest head `99bf80c9`: coverage, backup CI and CodeQL in progress; cross-platform CI queued at the latest recheck. Recheck exact-head results before review/merge. See [stabilization audit](audits/EDITOR-CORRECTNESS-STABILIZATION-AUDIT-2026-12-21.md). |
| BR-01 | IN PROGRESS | GitHub branch inventory at stabilization branch creation: `main` (`3a8a7d62`), `feat/consolidate-2026-12-21` (`99bf80c9`), and this new `work/editor-correctness-stabilization-2026-12-21` branch based on that exact PR head. Preserve PR #329 and all local worktrees; do not prune until the agent inventory and PR disposition are complete. GitForge refs remain separately governed by the existing branch inventory. |
| DOC-01 | IN PROGRESS | Reconcile the live ledger, roadmap, dated plans and public release facts; archive only after mapping unique work. |
| DOC-02 | RESOLVED | Recovered the ignored 2026-12-17 Vim swap to a separate file, compared it with the tracked plan, found no unique unsaved planning content, and removed the stale swap. |
| VIS-01 | IN PROGRESS | The marketing site now has its own documented palette and refreshed desktop/mobile light/dark hero evidence; finish the editor-wide component, theme, accessibility and platform audit in the design plan. |
| VIS-02 | IN PROGRESS | Added a fail-closed validator and CI self-tests for the 99 inventory/receipt pairs, including tracked functional logs, build-matched PNG evidence and source-change invalidation; all 99 remain unverified pending per-feature evidence review. `TOOL-SELECT` and `TOOL-SUBSELECT` have Linux functional and visual artifacts at `4d05d524`; `TOOL-SCALE` has matching evidence at `d22bd792`. All three remain `IN_PROGRESS` pending complete feature and cross-platform review. |
| EDIT-01 | IN PROGRESS | Shared multi-selection transforms, selection contours/handles, cursor states, layer highlighting and toolbar reset regressions are implemented. At `e668efa5`, polygon resize keeps its contour and transform bounds aligned; at `a86f82e1`, arbitrary-angle ellipse rotation preserves cubic smoothness; at `73947321`, rounded rectangle quarter-turn rotation preserves cubic corners; at `f689481d`, rounded rectangle resizing scales its radius proportionally and preserves anisotropic corner curves. PR #320 merged at `6bc32ba7`; arbitrary-angle Rect/Ellipse rotation now shares the Bézier-preserving conversion used by Convert to Path, covered by `arbitrary_rotation_preserves_rounded_rectangle_curve_handles` and `convert_rounded_rectangle_to_path_preserves_cubic_corners`. Build-matched Linux WASM evidence for the arbitrary-angle rounded rectangle is now recorded at [the 25.3° rotation and cursor captures](audits/visual/rounded-rect-arbitrary-rotation-2026-12-21/README.md); cross-platform/manual input evidence and wider geometry coverage remain open. At `2d7b5259`, the pinned app suite and strict Clippy pass; external-link launchers now detach stdio so a GUI handoff cannot hold test-runner pipes open. |
| INT-01 | IN PROGRESS | Cross-layer internal Copy/Paste now preserves the full selected object set, covered by `copy_and_paste_preserve_objects_selected_across_layers` and the full exact-tree `xtask ci` pass on `979921abb048fbf08a53d42730be46ba2a130cf1`; external Fireworks payload negotiation, structured formats, and explicit raster fallback messaging remain open pending real cross-app tests. See [clipboard interoperability](research/FIREWORKS-CLIPBOARD-INTEROPERABILITY.md). |
| CBG-01 | IMPLEMENTATION PARTIAL / ACCEPTANCE OPEN | Code and focused regressions cover structured clipboard formats and precedence, standard SVG gradients, stop editor behavior, picker geometry and cursor calculations. Exact-head checks after `3dbe74db` and real UI acceptance are pending. Antigravity should complete cross-instance paste, SVG render and edit, stop double-click/picker, cursor hit targeting across zoom/scale, undo/redo and save/reopen with screenshots; record evidence in the [atomic ledger](tasks/CLIPBOARD-GRADIENT-CURSOR-TASKS-2026-12-23.md). Keep production acceptance open pending exact-SHA checks and release gates. See [audit](audits/CLIPBOARD-GRADIENT-CURSOR-AUDIT-2026-12-23.md), [plan](planning/CLIPBOARD-GRADIENT-CURSOR-PLAN-2026-12-23.md), [tasks](tasks/CLIPBOARD-GRADIENT-CURSOR-TASKS-2026-12-23.md) and [handoff](history/CLIPBOARD-GRADIENT-CURSOR-HANDOFF-2026-12-23.md). |
| CBG-01 | AUDIT COMPLETE / IMPLEMENTATION OPEN | Dedicated workstream on `work/clipboard-gradient-cursor-polish-2026-12-23`. Regular Copy publishes only flattened PNG/image across separate instances; SVG gradient export emits only two linear endpoints; native/WASM Paste prefers raster; Gradient Editor lacks color-stop double-click; advanced HSV/RGBA picker uses fixed expanded-height estimates; Subselection cursor artifact/precision needs exact-build validation. Execute CGC-001–CGC-055. See [audit](audits/CLIPBOARD-GRADIENT-CURSOR-AUDIT-2026-12-23.md), [plan](planning/CLIPBOARD-GRADIENT-CURSOR-PLAN-2026-12-23.md), [tasks](tasks/CLIPBOARD-GRADIENT-CURSOR-TASKS-2026-12-23.md) and [handoff](history/CLIPBOARD-GRADIENT-CURSOR-HANDOFF-2026-12-23.md). |
| EXT-01 | IN PROGRESS | Gather current-workflow demand and define the stable operation/SDK contract, trust model, permissions and local lifecycle; then complete `EM-1T` (`extensions/template/` plus one first-party pilot) before broader extraction or any remote Marketplace decision. See the [phased marketplace plan](planning/EXTENSION_MARKETPLACE_PLAN.md). |
| INF-01 | IN PROGRESS | PR #306 merges the verified Lightpanda 1.0.10 pin and capability research. Its exact head passed 16 required checks with no failures, and all five post-merge workflows passed on `0e659859`. Firefox through agent-browser 0.45.1 renders the styled site at 1280×900; Lightpanda semantic extraction works, but its screenshots omit visual styling and the FireCraft app route cannot start WebGL. Exact-SHA GitForge receipts and the Amortyx job contract remain open; the Amortyx contract is implemented locally but still needs a clean managed full gate. |
| PNG-01 | IN PROGRESS | Adam7 RGBA8 export and the cross-layer Copy/Paste regression merged in PR #313 as `9334d31edf1841ff53c0e29597775733ba1a520c`; exact PR head `a08a30418a46b964185b95cc4b98e8d760e0fb49` is preserved by `archive/pr-313-a08a304` on both remotes. The full `xtask ci` gate passed locally on source commit `979921abb048fbf08a53d42730be46ba2a130cf1`; GitHub's 11 applicable checks passed on the exact PR head. GitForge run `473e600b-3614-4d0f-91c3-4ee731628e8a` still reports running; retain its branch until terminal. UI evidence is `planning/v1-quality-program/evidence/adam7-optimize-panel-2026-12-20.md`. RGB/indexed modes and GIF interlace remain outside the current path. |
| MKT-01 | IN PROGRESS | Site styling, links and screenshots are complete locally; pass current-head CI and integrate its verified result. |
| QUAL-01 | IN PROGRESS | Full local `xtask ci` measured root workspace coverage at 80.9% lines / 77.2% functions (configured floors: 80% / 77%) and standalone `app/` at 68.1% lines / 72.8% functions (configured floors: 0% / 0%). Both gates pass, but neither supports the requested 99% target; improve app coverage and ratchet floors from measured baselines. |
| STAB-01 | IN PROGRESS | New correctness/interoperability workstream created on `work/editor-correctness-stabilization-2026-12-21`, based on PR #329 head `99bf80c9`. Execute the atomic ledger in dependency order: persisted data, nested selection, geometry, SVG, tracing, Fireworks two-way verification, exact-head CI and release evidence. No P0 task may be skipped. |
| CFC-01 | IN PROGRESS | CS6 compatibility and feature-completeness workstream created on `work/cs6-compatibility-completeness-2026-12-21` from main `da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba`. Initial source audit confirms defects in Subselection Delete dispatch, node snapping, Select cursor routing, Copy HTML dispatch and extension-backed Tools visibility. A screenshot-informed pass adds the oversized expanded color-picker popup and contextual eyedropper discoverability; the global Picker tool already exists and must be reused. The ledger now includes a product-wide GUI/UX audit, individual panel/window/dialog component polish (including dynamic Properties states), and independent validation. The all-panels-open screenshot is intentional; workspace modes and overall arrangement should remain unchanged. Execute the atomic tasks; Adobe two-way verification remains open under #289. See the [audit](audits/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-AUDIT-2026-12-21.md), [plan](planning/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-PLAN-2026-12-21.md), [tasks](tasks/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-TASKS.md) and [handoff](history/CS6-COMPATIBILITY-FEATURE-COMPLETENESS-HANDOFF-2026-12-21.md). |
| SVG-01 | AUDIT COMPLETE / IMPLEMENTATION OPEN | A current-source audit of the standalone SVG importer is on `work/svg-import-render-fidelity-2026-12-23`. Source-confirmed gaps include incorrect arc approximation, viewBox aspect mapping, affine shape transforms, compound fill rules, silent unsupported-element loss, masks/clips, CSS/text/resources and parser safety. Follow STAB-SVG-019–037; reproduce the user's real SVG before coding and distinguish importer loss from canvas rendering. |
| AUD-01 | OPEN | Next-phase autonomous code quality, security, OSS toolchain, and harness integration audit on `work/code-quality-security-audit-2026-12-21` (base `d95e0d2b`). See [plan](planning/CODE-QUALITY-SECURITY-AUDIT-PLAN-2026-12-21.md), [atomic ledger](tasks/CODE-QUALITY-SECURITY-AUDIT-TASKS.md), and [handoff](history/CODE-QUALITY-SECURITY-AUDIT-HANDOFF-2026-12-21.md). |

See the dated audit for phase dependencies and exit criteria.

- [ ] **CON-01 — Preserve and reconcile all work.** PRs #316–#320 and #322–#323 are merged; exact PR #320, #322 and #323 heads are archived on both remotes. PR #321 is the only open GitHub PR; its current exact head needs an archive tag before merge. GitForge has 11 heads and retains the #322 handoff ref pending exact-run-state visibility. Five stale GitHub release/review tips and the stale duplicate interop tip have verified recovery tags; the original active `Safeguards` ruleset is restored. Reconcile divergent default branches without force-pushing. See the [2026-12-20 branch inventory](audits/BRANCH-INVENTORY-2026-12-20.md).
- [ ] **CON-02 — Clear integration gates.** PR #321 has all 8 applicable checks passed and awaits exact-head archival/merge. Harness PR #35 at `abe5a9aa` has focused tests, strict Clippy, format, security, docs, and Aegis passed; frontend, Python, MSRV and coverage remain pending. The local GitForge account cannot inspect runner inventory (403; maintainer role required), and `gitforge check --full` exits 75 because workspace checks require managed host admission. No Adobe/Fireworks round-trip evidence exists. The managed full-workspace gate, 99-feature evidence audit, 99% coverage, complete WCAG/accessibility and cross-platform UI evidence, canonical model/session/command migration, artifact provenance and release eligibility remain open.
- [ ] **CON-03 — Complete canonical architecture migration.** Follow [ADR-0137](decisions/0137-canonical-model-migration-order.md) and the [canonical document-model migration plan](planning/CANONICAL-DOCUMENT-MODEL-MIGRATION-PLAN-2026-12-19.md). The accepted decision defines order; it does not mean CT-40/41/52 implementation is complete.
- [ ] **CON-04 — Complete v1 quality evidence.** Close AT-10 and the 99-feature receipt audit; remeasure test coverage and complete accessibility, security, platform, browser, recovery and release provenance checks.
- [ ] **CON-05 — Freeze and certify a release candidate.** Run all build, test, security, dependency, documentation, packaging and artifact checks against one immutable SHA before tagging or publishing.

Use [TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md](tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) for architecture implementation details, [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md) for feature-parity tasks, and [REPOSITORY-QUALITY-TASKS.md](tasks/REPOSITORY-QUALITY-TASKS.md) for quality receipts. Do not mark any item complete without its defined evidence.

| DIA-01 | IN PROGRESS | Diagram Studio opt-in editor pilot, Visio/SVG research, semantic model, data connectors and community widget. Execute docs/tasks/DIAGRAM-STUDIO-TASKS-2026-12-23.md; do not advertise planned codecs or connectors as implemented. |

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
Current open issue: [#289 — Fireworks PNG decoding / real-world compatibility](https://github.com/aliasfoxkde/FireCraft/issues/289). It remains open because Adobe CS6 two-way verification and attachment byte-integrity checks remain incomplete. The dedicated compatibility and feature-completeness work is tracked on `work/cs6-compatibility-completeness-2026-12-21`; do not close #289 until genuine CS6 open/edit/save/reopen evidence passes. PR state must be rechecked before acting because this ledger is branch-local.


## Proposed Architecture Program (Draft)
- [ ] **Two-tree editor consolidation and official integrations** — proposed branch plan only; not yet merged or approved for destructive implementation. See [audit](audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md), [plan](planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md), [atomic tasks](tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) and [agent handoff](history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md).
- The plan includes mandatory API/SDK/CLI/MCP parity, explicit opt-in local API, remote OAuth/OIDC authorization and contract tests. Current Wave C task AT-10 remains separately open.

## Browser Automation Reliability
- [x] Reproduce the host's Chromium screenshot hang and add an opt-in Firefox-backed `firecraft-browser` wrapper with isolated user-scoped setup. See the [browser stack audit](research/browser-automation-stack.md).
- [ ] Integrate an engine-neutral browser job contract, resource budgets, artifact handling, and capability routing into the Amortyx middleware layer; add authenticated API/MCP access only through its integration contract.

## Design Refactor and User Follow-Ups
- [ ] **Design language and shared UI consistency** — the earlier `work/ui-craft-consistency` work is integrated; continue from the remaining audit in the [design refactor plan](planning/DESIGN_REFACTOR_PLAN.md), with the build-matched screenshots, theme/accessibility coverage and all-feature evidence still open.
- Additional editor interaction and optional extension requests are tracked in [DESIGN-REFACTOR-FOLLOWUPS.md](tasks/DESIGN-REFACTOR-FOLLOWUPS.md). Historical Fireworks extension patterns and request signals are summarized in [FIREWORKS-EXTENSION-OPPORTUNITIES.md](research/FIREWORKS-EXTENSION-OPPORTUNITIES.md).
- [ ] **Repository quality program** — work through the phased [quality plan](planning/REPOSITORY_QUALITY_PROGRAM.md) and its [atomic task ledger](tasks/REPOSITORY-QUALITY-TASKS.md). Keep AT-10 and the two-tree/app modularization ledgers as the source of record for their scopes. Current-state agent handoff: [AGENT-HANDOFF-2026-12-21.md](history/AGENT-HANDOFF-2026-12-21.md).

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
