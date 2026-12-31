# Session Postmortem and Learnings — 2026-12-31

## Current update — 2026-12-31

- PR #443 merged as `cce1324c`; panel extraction PR #491 merged at exact head `089e9836cfb8d95f66f7b91ee20ac029cf97472a` as `833aff50`. Hardening PR #492 is open at `ae804f7fa9eb73fb9253e06148a4ec942b2c4399`. GitHub's latest published release remains v0.4.10; no release or deployment was made for these code changes.
- In the hardening worktree based on `833aff50`, recovered the 22 tests found in `87603b63^:app/src/app/edit.rs`, removed 12 verified orphan duplicates (~9,022 lines), kept active `panels/properties/symbol.rs`, added the orphan guard plus self-tests to GitHub and GitForge CI, and removed the one now-stale Aegis baseline entry for deleted `panels/properties/body.rs` (Aegis bless reported 0 added, 1 removed).
- Local standalone app suite passed after the #491 merge (893 unit tests, 2 ignored; 12 CLI; 5 hygiene; 10 MCP). Strict all-target Clippy passed on the combined hardening branch after the unrelated `/nas/Temp/repos/img2svg` compiler released the build lease. PR #491's exact-head gate was terminal green. Format, 655-file docs-link check, orphan guard and self-tests, GitForge pipeline validation, module-size guard, and `git diff --check` passed after the #491 merge. The full local wasm32 GUI build and Chromium startup passed; the Version menu visually showed the restored v0.4.5 archived-release entry. The remote archive marker had separately returned HTTP 200. This is local browser evidence, not a claim that this unreleased branch is live on Pages.
- Local Chromium also verified `File → Preview in Browser` (a second tab titled “Untitled-1.fw.png — FireCraft Preview”) and `File → Exit` (closed the active document, returned to Welcome, and displayed the browser-tab-close instruction). There were zero console errors.
- Aegis passed after baseline refresh. The hardening change is committed and pushed to GitForge and GitHub as `339dfa17`; PR #492 required checks are pending. The browser run had six warnings and zero console errors; warnings were unavailable adapters and graphics readback performance notices.
- Worktree inventory found no local uncommitted changes outside the hardening branch and two pre-existing user-owned dirty worktrees (v0.4.10 baseline changelog; whiteboard prototype). They remain untouched. Removed the duplicate detached Agentic IDE worktree (same SHA as its clean branch worktree), deleted the local `refactor/extract-layout` ref after #491 merged, and deleted local `fix/text-convert-to-path` after confirming PR #472 merged; removed the already-redundant local module-size branch after confirming its exact limit is in `origin/main`. GitForge has no remaining refs for merged PRs #480–#491. Other clean feature branches contain unique or superseded work and remain for explicit content disposition. GitHub release list still has v0.4.10 latest.

**Status:** audit updated at 2026-12-31 10:39 UTC. PR #474 merged. PR #443's observed head `1058a649` had 6 passed checks, 3 skipped checks, and 4 pending. PR #490's observed head `fe9bad4c` had 7 passed checks, 3 skipped checks, and 3 pending after the earlier Aegis failure. This report records observed results only.

## Verified progress

- PR #439's Aegis false positives came from numeric source-line ranges in prose. Removing those ranges preserved the evidence and let the local Aegis and docs checks pass. PR #439 merged at `43208eab`.
- PR #483 was merged at `f9df0f21` after its exact head `957d73af` reached 10 passed checks, 3 skipped checks and no failures. Its two-file canvas extraction stayed isolated.
- PR #474 merged at exact head `376e00300adcd5003941dcaaf71f98b038ec0b40` as `f4a4c151`. Its terminal checks were 11 passed, 3 skipped, no failures or pending checks. The local #474 branch and GitForge ref were deleted after its clean worktree was removed.
- The live GitHub Pages and Cloudflare Pages build markers both report FireCraft 0.4.10 from `f4a4c151`. GitHub's latest release API still reports published, non-prerelease v0.4.10, published at `2026-12-31T02:05:15Z`, with desktop, web, CLI, package, checksum, SBOM, provenance and manifest assets. No new release was made for consolidation changes.
- PR #474 was reconciled onto current `main`. The Help menu and component-catalog test conflicted because the branch carried older labels and menu row numbers. The current #487 menu and its row positions were kept. Local Clippy caught a duplicated lint attribute introduced by the merge; it was removed.
- PR #474 local validation passed: app Clippy with warnings denied; 871 unit tests passed and 2 were ignored; 12 CLI, 5 hygiene and 10 MCP tests passed; docs links passed across 652 files; module-size reported no regressions; the standalone WASM target built.
- Chromium verified Preferences → Defaults, the Extensions panel, Marketplace cards and filters, the version switcher, and the update dialog. The dialog reported v0.4.10 both installed and latest. Captures are in `visual/extension-settings-marketplace-2026-12-31/`.
- PR #443's local PWA lifecycle capture passed reload recovery, profile reopen, dirty-page protection and simulated quota-failure preservation with no page errors. Local Aegis and docs-link checks passed after reconciling its changelog with current `main`.
- The version menu had stale v0.4.9 labels and its historical navigation callback had been dropped. PR #474 updates the release list, restores navigation, routes the current release to `/app/`, and keeps older releases on `/app/versions/<tag>/`. Live browser interaction after #474's deploy verified both routes and the updater against build `f4a4c151`; captures are in `visual/live-release-switcher-2026-12-31/`.
- Live browser checks verified both #487 panel clipping fixes on deployed build `f4a4c151`: at 1360 × 540, a ten-layer list scrolls while its footer remains visible; at 800 × 600, the right panel group controls and layer footer stay inside the viewport edge. Captures are in `visual/live-panel-clipping-2026-12-31/`.
- After merging current `main` into #443, local all-target Clippy passed, the standalone app suite passed (871 unit tests, 2 ignored; 12 CLI; 5 hygiene; 10 MCP), the standalone wasm32 build passed, docs links passed across 653 files, and Aegis passed.

## Current remote state at audit refresh

| PR | Exact head | Current evidence | Disposition |
|---|---|---|---|
| #474 | `376e00300adcd5003941dcaaf71f98b038ec0b40` | Merged as `f4a4c151`; 11 passed, 3 skipped, no failures or pending checks | MERGED; branch and clean worktree removed |
| #443 | `1058a649615795957a97de967883fa71ac01c99a` before this visual-evidence update | Combined local Clippy, app tests, WASM build, docs check and Aegis passed; latest main merged without conflicts; 6 passed, 3 skipped, 4 pending | Push this final evidence update to GitForge then origin; wait for exact-head checks |
| #490 | `fe9bad4c2483cd5d3e369f9682be6d58ea61c00a` | The earlier head `86869638` failed Aegis on an email-address pattern and stale baseline key. Latest observed head has 7 passed, 3 skipped, 3 pending, with no reported failure | Wait for terminal checks; do not edit its worktree |

GitHub `main` is `f4a4c151`. GitForge `main` is `dd8d5ca3` (2026-12-03); the refs share ancestor `fdc0e282` (2026-11-27), with 63 GitForge-only and 262 origin-only commits. The #474 branch was deleted from GitForge after merge; the #443 feature ref is present. The default branch histories are divergent, so no merge or force update was attempted.

## Failures and near misses

- One main-integration command ran from the root checkout instead of the new PR #483 worktree. It merged current `main` into the clean, unpushed local code-workspace refactor branch. The branch's unique extraction remained intact and was not pushed. Future branch operations must print and verify both `pwd` and `git branch --show-current` immediately before merge, reset, delete or push.
- The #474 merge's duplicate lint attribute was not visible in textual conflict output. Run all-target Clippy after every conflict resolution, then run the complete local app suite before pushing.
- The #443 changelog conflict had unique entries on both sides. Keeping the whole file from either parent would have dropped real release history; the merge retained both sets and passed Aegis.
- A cold standalone WASM compile took about 6 minutes and waited for host I/O admission. The lease protected other builds. The follow-up incremental build completed in about a minute; local browser evidence was then gathered without deploying.
- The local browser server omitted `BUILD-INFO.txt`, producing an expected 404 while the updater still read GitHub's release API correctly. Future local browser fixtures should supply a build marker to keep console output clean.
- A release audit caught an old stable-version menu label that existing checks had not flagged. Verify linked release tags and deployed routes against the live release API and HTTP status, not only source assertions.
- A command intended for an isolated worktree was run from the root checkout earlier in the session. Verify repository root, branch and worktree before mutations; the same check found GitForge `main` is divergent and must not be advanced with a blind push.

## Worktree, branch and release handling

- The v0.4.10 release is published with platform packages, web bundle, checksums, SBOM, provenance and manifests. Its protected `release/v0.4.10` branch rejected deletion under GitHub rules and remains preserved.
- Closed release-prep PRs #395 and #399 each had three unique commits. Their exact tips were archived as `archive/pr-395-v0.4.8-3c65430b` and `archive/pr-399-v0.4.8-current-f635bc6f` on GitForge and GitHub; their clean worktrees and local/GitForge branch refs were then removed. The protected `release/firecraft-0.4.8` branch remains.
- The extension worktree has an uncommitted `docs/CHANGELOG.md` change, the v0.4.10 baseline worktree has a changelog edit, and the whiteboard POC worktree has code and docs edits. They were left untouched. Clean worktrees with unique mobile, responsive, IDE, SVG, quality-audit, Orbit and SimpleSculpt3D work remain for explicit triage rather than mass deletion.
- AAK reported no assigned `YOUR STEP` in its current driver state. Its worktree has active edits to `aak/climb.py`, `tests/test_climb.py` and new `aak/languages.py`; those edits were not touched. The AAK instruction requires an assigned step and restricts the agent to its allowed files.

## Process changes to carry forward

1. Keep a single exact-head state table for each PR: base SHA, head SHA, merge status, active check state, local receipts and unique worktree data. Refresh it after every merge because `main` may advance while a run is active. Record the failing job and source location, not just the red status.
2. Reconcile each PR in its own explicitly named worktree, resolve conflicts by comparing both sides' behavior, then run formatting, all-target Clippy, relevant suites and browser checks before pushing.
3. Keep visual evidence tied to the source SHA and viewport. Screenshots prove the captured state only; mark live-deployment items complete only after checking the live build marker and live UI.
4. Do not treat a successful release upload as proof that version links or updater comparisons are correct. Verify asset inventory, latest-tag API, build marker and each linked route.
5. Leave unrelated dirty worktrees and protected branches alone. Clean only refs whose merged disposition and lack of unique work are verified.
6. Treat GitForge and GitHub refs as separate inventories. Confirm ancestry before syncing a default branch; archive unique closed-PR tips before deleting their last branch ref.

## Remaining work at this checkpoint

- PR #443 still needs its refreshed exact-head checks and merge disposition. PR #490's replacement head needs terminal checks. PRs #439, #474 and #483 are merged. The current open PR set is #443 and #490.
- The session ledger's hardening work was overstated: the exact `87603b63` parent contains 22 deleted `edit.rs` tests, not 24. All 22 names were absent from current source and are restored in the current hardening branch. The old 13-path orphan list included the active `app/src/panels/properties/symbol.rs` module; the 12 actual orphans (9,022 lines) are removed and guarded by a script plus self-tests in GitHub and GitForge CI. `pending_version_nav` is present in main from PR `#474`. The direct v0.4.5 menu link has been restored in the hardening branch after the archive URL returned its build marker; app/browser validation remains pending.

## Current update — 2026-12-31

- PR `#443` merged as `cce1324c85604698489ca79a2081ec55868ae100` after its exact head `a3e44220` passed all required checks (11 successful, 4 skipped, no failures or pending jobs). Its GitForge branch was deleted; its clean worktree and local branch were removed.
- New isolated hardening branch `fix/recover-edit-tests-and-orphans-2026-12-31` is based on that merge. Source audit corrected two earlier miscounts: 22 missing edit tests (not 24), and 12 orphan files (not 13) because `panels/properties/symbol.rs` is an active module. The 12 verified dead files total 9,022 lines.
- The 22 tests have been restored and pass; the 12 dead files have been removed; the orphan guard and two self-tests are wired into GitHub and GitForge formatting checks. Local app tests pass (893 unit, 2 ignored; 12 CLI; 5 hygiene; 10 MCP), strict Clippy passes, and docs, script tests, orphan check, GitForge pipeline validation, app formatting, and module-size checks pass. Local WASM and Aegis are still waiting for managed host build admission because other repository builds and `/nas` I/O pressure exceed the lease threshold.
- `AGENTS.md` in Autonomous-Agent-Kit permits one driver-assigned step and forbids editing outside its step allowlist. AAK currently reports `planning done: []` and has active changes in `aak/cli.py`, `aak/climb.py`, `aak/engine.py`, `aak/scheduler.py`, `skills/hill-climb/SKILL.md`, `tests/test_climb.py`, plus untracked resource files. Those edits are not touched by this FireCraft hardening pass.
- The `pending_version_nav` behavior is restored in #474 and its live current/previous routes were verified. Independent branches and worktrees still need triage, including the quality audit, mobile/responsive, SVG, Orbit, IDE, SimpleSculpt3D and dirty whiteboard work. Do not delete unique work until its owner and intended disposition are established.
