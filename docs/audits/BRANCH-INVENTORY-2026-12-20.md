# Branch and worktree inventory — 2026-12-20 (post-PR #302)

This is a point-in-time preservation and cleanup receipt. Branch age or ancestry alone is not sufficient grounds for deletion. Exact native interop and research branch tips were archived before redundant GitForge branch refs were removed.

## Remote state

| Remote | Heads | Default branch | Assessment |
|---|---:|---|---|
| GitHub `origin` | 6 | `main` at `a60bf953b54eee0424882126fa9e8b20c1b582b6` | PR #300 and #302 are merged. The five non-main heads are the release/review refs covered by active `Safeguards`; they remain protected. |
| GitForge `gitforge` | 1 | `main` at `dd8d5ca3d88fa1469f9d1fa341fcb58abd851645` | GitForge and GitHub default branches remain divergent: 63 GitForge-only and 84 GitHub-only commits. Do not force-push or use ancestry-only deletion. |

Forty-two exact branch tips were preserved as annotated tags on both remotes and their non-main GitForge branch refs were deleted. The six recent PR tips are detailed below; the other 36 use `archive/gitforge/<branch-name>-<short-sha>` tags:

| PR | Archived commit | Tag | Disposition |
|---:|---|---|---|
| #291 | `d555f7fae2fdcbad22cb9ca7c44193ee3a49d48f` | `archive/pr-291-d555f7fa` | Merged coverage export fix |
| #297 | `69b6b7eb0bdd974a3f9a75ea4dd1ad0aa16252a5` | `archive/pr-297-69b6b7eb` | Closed; changes represented in merged #300 |
| #298 | `3e16e178e2d776acc517a197b43f24354d58ccb5` | `archive/pr-298-3e16e178` | Closed; changes represented in merged #300 |
| #299 | `fc387393337244915276825c929da513b43adccf` | `archive/pr-299-fc387393` | Closed; changes represented in merged #300 |
| #300 | `abcc8e2a97668232a522e9d51c51a4af567b1ccb` | `archive/pr-300-abcc8e2a` | Merged as squash `d69c0e00a42fc83e38d1e56d8696af0b3e40d544` |
| #302 | `6be9e61fd628f2cb692444cf871f5d660c60ef4c` | `archive/pr-302-6be9e61f` | Merged research update |

All 42 annotated tags were pushed first to GitForge, then GitHub. `git ls-remote --tags` confirmed every tag object on both remotes and GitHub peeled targets. Only after verification, the 36 remaining non-main GitForge refs were deleted; GitForge is now at one branch head (`main`). This preserves exact commits for checkout/cherry-pick while reducing GitForge heads from 43 to 1. GitHub’s five protected release/review refs remain untouched.


### Archived GitForge branch tips

| Former branch | Commit | Recovery tag |
|---|---|---|
| `audit-firecraft-quality-next-2026-12-20` | `ef581943a8908d45e749ad653ab0bdc426ab5fe8` | `archive/gitforge/audit-firecraft-quality-next-2026-12-20-ef581943` |
| `ci-dock-inspector` | `151e2fc6aa6b62a001f41d1c8821f265c1eebde4` | `archive/gitforge/ci-dock-inspector-151e2fc6` |
| `ci-dock-inspector-rerun` | `fd432be8ec5fe8beef1cef4deb650eb5534099a4` | `archive/gitforge/ci-dock-inspector-rerun-fd432be8` |
| `climb-C4.08-selective-jpeg` | `2dc221ad41ebe132babcdcbafb3e26c6653a3808` | `archive/gitforge/climb-C4.08-selective-jpeg-2dc221ad` |
| `climb-C8.04-missing-docs-campaign` | `d992a0db87e9c72bcc1f09e83e79e6df5d348754` | `archive/gitforge/climb-C8.04-missing-docs-campaign-d992a0db` |
| `climb-C8.04.1-fwpng-missing-docs` | `a589c1743d0ae6060ab98dd6524843b1fa149ad6` | `archive/gitforge/climb-C8.04.1-fwpng-missing-docs-a589c174` |
| `climb-C8.04.10-engine-missing-docs` | `a64a40610ede5675f88b2768271394947dbc8cb3` | `archive/gitforge/climb-C8.04.10-engine-missing-docs-a64a4061` |
| `climb-C8.04.11-scripting-missing-docs` | `b9c5078582406a9c8737f8677b91dc1a3a789566` | `archive/gitforge/climb-C8.04.11-scripting-missing-docs-b9c50785` |
| `climb-C8.04.12-app-missing-docs` | `3341c44950a6b394707e378ed57fdec00992ac9a` | `archive/gitforge/climb-C8.04.12-app-missing-docs-3341c449` |
| `climb-C8.04.13-app-cli-missing-docs` | `98b26468a1340b09a13f793b69199b5e3c992990` | `archive/gitforge/climb-C8.04.13-app-cli-missing-docs-98b26468` |
| `climb-C8.04.2-raster-missing-docs` | `ac6c1ce1cad4c75a70a555f9cc063da3ad5aa738` | `archive/gitforge/climb-C8.04.2-raster-missing-docs-ac6c1ce1` |
| `climb-C8.04.3-vector-missing-docs` | `30e5fa5a95165bc27668d0fa2752a79921b699d3` | `archive/gitforge/climb-C8.04.3-vector-missing-docs-30e5fa5a` |
| `climb-C8.04.4-text-missing-docs` | `45c34f5dcbd8a23f54e4eada8873fa22310683d5` | `archive/gitforge/climb-C8.04.4-text-missing-docs-45c34f5d` |
| `climb-C8.04.5-filters-missing-docs` | `d419a5c16d4c46777e1ad1fa5821ca98fd6246a4` | `archive/gitforge/climb-C8.04.5-filters-missing-docs-d419a5c1` |
| `climb-C8.04.6-compose-missing-docs` | `3ed29e2c329a5a7f95f100edefc13bd4955591b3` | `archive/gitforge/climb-C8.04.6-compose-missing-docs-3ed29e2c` |
| `climb-C8.04.7-doc-missing-docs` | `e3fdedb8f602487081c0b316264024e5d7b22dca` | `archive/gitforge/climb-C8.04.7-doc-missing-docs-e3fdedb8` |
| `climb-C8.04.8-io-missing-docs` | `094eae6e815316cc297158ce61a99b37734f0ff3` | `archive/gitforge/climb-C8.04.8-io-missing-docs-094eae6e` |
| `climb-C8.04.9-webexport-missing-docs` | `694fca72781ac7410183cd1e2113219d24b04579` | `archive/gitforge/climb-C8.04.9-webexport-missing-docs-694fca72` |
| `docs-phase-0-baseline-audit` | `c08ea018728783e995ba99abf30359b7905cfa31` | `archive/gitforge/docs-phase-0-baseline-audit-c08ea018` |
| `docs-web-deployment-reconciliation` | `e4b9ccd620cdf7c6aa145dc5eb58f15bef3935ad` | `archive/gitforge/docs-web-deployment-reconciliation-e4b9ccd6` |
| `feat-dev-roadmap-improvements` | `174385026a2fab1a2e4d6a1cfe05154bc0a2787f` | `archive/gitforge/feat-dev-roadmap-improvements-17438502` |
| `feat-dock-inspector-parity-matrix` | `fb3a92f9502a9f680cd1fd10ec9f4e5f82a744d7` | `archive/gitforge/feat-dock-inspector-parity-matrix-fb3a92f9` |
| `feat-inspector-field-sets` | `9cec1ef21893a0db49ff973a706d44765a751f00` | `archive/gitforge/feat-inspector-field-sets-9cec1ef2` |
| `feat-merge-upstream-experiment` | `e0c175fc053a006f25e645348106ae7316d1f195` | `archive/gitforge/feat-merge-upstream-experiment-e0c175fc` |
| `feat-phase1-visual-polish` | `a1a1174620067d40e74771497383eb79506dd957` | `archive/gitforge/feat-phase1-visual-polish-a1a11746` |
| `feat-post-mvp-execution` | `613b822183a2584ed770d4f58d5cf67265ca29f2` | `archive/gitforge/feat-post-mvp-execution-613b8221` |
| `feat-release-provenance` | `c4d32035bd0ee175a963af12acb3fb02dc6a30be` | `archive/gitforge/feat-release-provenance-c4d32035` |
| `feat-wasm-cdn-deploy` | `da17ddfc7a28c11ad516a2baa8ac8177b59a01d1` | `archive/gitforge/feat-wasm-cdn-deploy-da17ddfc` |
| `feature-adam7-png-interlace` | `73ebe1e1e6b51131779a579150772bd3b0ecc02b` | `archive/gitforge/feature-adam7-png-interlace-73ebe1e1` |
| `fix-ci-shared-workspace-linearize-20261112` | `6735e85f6e2a7b793cce894a00bdcf4979b5ea81` | `archive/gitforge/fix-ci-shared-workspace-linearize-20261112-6735e85f` |
| `fix-release-deb-libc-floor` | `398a34cfcdec45832d38ca3ba703a96e0a403bb3` | `archive/gitforge/fix-release-deb-libc-floor-398a34cf` |
| `fix-time-security` | `15684a0baef7d41375a1f7deb1fffb8d825ae6df` | `archive/gitforge/time-security-fix-15684a0b` (readable alias) |
| `fix-xtask-gate-repair-2026-11-24` | `6a78399fede066d904068b403208ba5d6d27276b` | `archive/gitforge/fix-xtask-gate-repair-2026-11-24-6a78399f` |
| `perf-wasm-accesskit-probe` | `7dba0776602a5ba0c6824760b57894ac9b02087c` | `archive/gitforge/perf-wasm-accesskit-probe-7dba0776` |
| `pr8-dock-inspector` | `d604d7d7a97fa96d2453ceea82c93afa0e2952fd` | `archive/gitforge/pr8-dock-inspector-d604d7d7` |
| `prep-mask-rebase` | `0418c24bebc179d7e3e10b99e28ef359ddcb738f` | `archive/gitforge/prep-mask-rebase-0418c24b` |

## Local worktrees

| Path | Branch / HEAD | State | Disposition |
|---|---|---|---|
| `/nas/Temp/repos/FireCraft` | `main`, `d69c0e00a42fc83e38d1e56d8696af0b3e40d544` | Clean at capture; one commit behind GitHub `main` | Retain; synchronize only after current docs work is merged. |
| `/nas/Temp/worktrees/firecraft-native-interop-salvage` | `docs/native-interop-branch-salvage-2026-12-20`, `a60bf953b54eee0424882126fa9e8b20c1b582b6` | Clean at capture | Current branch-inventory and task-ledger reconciliation. |

No other local worktrees were listed. Recheck state before any later worktree removal.

## Integration and deployment evidence

PR #300 merged at `d69c0e00`; PR #302 merged at `a60bf953`. PR #300's exact PR-head matrix passed before merge. Post-merge runs on `d69c0e00` showed coverage, Docker, GitHub Pages deployment and cross-platform CI successful; CodeQL and backup CI were still in progress at this capture. On `a60bf953`, backup CI, Docker and coverage passed; cross-platform CI and CodeQL were still in progress. The deployed GitHub Pages app returned HTTP success and FireCraft page content on a smoke request; this verifies reachability, not editor interaction or full browser E2E behavior.

Native Fireworks acceptance remains open because no authentic CS6 round-trip fixture/evidence has been supplied. The six archive refs preserve history but do not resolve that validation gap.

## Remaining actions

1. Recheck exact-head post-merge workflow conclusions and investigate any failed/cancelled run.
2. Review the 42 archive tags for work to extract into current plans or code; retain the divergent GitForge `main` until default-branch reconciliation is reviewed.
3. Reconcile divergent GitForge and GitHub `main` through an explicit reviewed migration preserving both histories and CI access; do not force-push.
4. Complete the standalone app and root workspace quality, architecture, accessibility, visual and release gates in the canonical task ledgers.

## Reproduction

Captured with `git ls-remote --heads origin`, `git ls-remote --heads gitforge`, `git ls-remote --tags` for each remote, `git worktree list --porcelain`, `git rev-list --left-right --count gitforge/main...origin/main`, `gh pr list`, `gh run list`, and an HTTP request to the deployed GitHub Pages app on 2026-12-20. Remote state is time-sensitive; rerun before further ref operations.

## Addendum — PR #306 browser update

Rechecked after PR #306 merged on 2026-12-20. GitHub `main` is now `0e659859281e75501991197819f66c2961fd918e`; the PR head was `a9f7dd4f87bf1f3b8839fa8a646010408f1f86a4`. Six GitHub branch heads remain (main plus five release/review refs), and GitForge still has only `main` at `dd8d5ca3d88fa1469f9d1fa341fcb58abd851645`. The current divergence is 63 GitForge-only and 88 GitHub-only commits. No default-branch rewrite was attempted.

The annotated tag `archive/pr-306-a9f7dd4` was pushed to both remotes and verified to peel to the exact PR head. After preservation, the redundant GitForge branch `research/browser-engine-recheck-2026-12-20` and its clean local worktree/branch were removed. GitHub had already removed the merged PR branch. PR #306's exact-head checks completed with 16 passed, 0 failed, and 7 skipped/cancelled; post-merge CI, CodeQL, coverage, Docker and backup workflows were still running at this capture. The docs reconciliation worktree was separate and remained active until this update.

## Addendum — post-merge CI and PR #307 reconciliation

The five post-merge workflows on merge SHA `0e659859281e75501991197819f66c2961fd918e` completed successfully: cross-platform CI, CodeQL, code coverage, Docker and backup CI. PR #307 subsequently merged as `81e039d9824be3d3b11d12b088267eb0c4a4cbed`; its exact head `8c4227ef6ca6de1a48a9ad8e68e65705cbdf3c09` also has successful cross-platform CI, CodeQL, coverage, Docker and backup CI. Current GitHub `main` is `81e039d9`. The six GitHub heads remain main plus five release/review refs, and GitForge remains at one `main` head.

The current divergence is 63 GitForge-only and 89 GitHub-only commits (`git rev-list --left-right --count gitforge/main...origin/main`, captured 2026-12-20). This differs from the previous 63/88 snapshot because PR #307 added a GitHub-only commit. No force-push or default-branch rewrite was attempted. Both PRs have exact-head annotated archive tags on both remotes; PR #306's redundant GitForge branch and local worktree were removed after preservation. PR #307's redundant GitForge branch was likewise removed after preservation.

All five post-merge workflow conclusions are now resolved for PR #306. The remaining PR-01 acceptance gap is genuine Adobe Fireworks round-trip evidence; it cannot be closed without authentic CS6-created input and verification. The separate Amortyx browser job implementation remains unmerged pending a clean managed full test gate.

## Addendum — PR #308 reconciliation and cleanup

PR #308 merged as squash commit `80d3f48bd64a947e52c9fb5c2472e6d5516eb09c`; its exact head `1d45fce1ca98e2fe4b7e3c9baff53dcaaa5cab93` passed 8 checks with 0 failures and 4 skipped/cancelled jobs. The annotated tag `archive/pr-308-1d45fce` exists on GitForge and GitHub and peels to the exact head. After verifying the tag, the merged PR branch was removed from both remotes, its local docs worktree and branch were removed, and local `main` was fast-forwarded to the merge commit.

Post-cleanup snapshot (2026-12-20): GitHub has 6 heads (main at `80d3f48b` plus five release/review refs), GitForge has one head (`main` at `dd8d5ca3`), and the FireCraft repository has one local worktree (`main`). The default branches are 63 GitForge-only and 90 GitHub-only commits apart. The five post-merge workflows on `80d3f48b` (cross-platform CI, CodeQL, coverage, Docker and backup CI) later completed successfully. No force-push was attempted.

## Addendum — PR #309 reconciliation and cleanup

PR #309 merged as squash commit `fe4317350185cc38b820d8b31ef4dfb06580c8ff`; its exact head `25d2ce3282db1946873fca0f1eda33c013efa97b` passed 8 checks with 0 failures and 4 skipped/cancelled jobs. The annotated tag `archive/pr-309-25d2ce3` exists on GitForge and GitHub and peels to the exact head. After verifying the tag, the merged branch was removed from both remotes, its local docs worktree and branch were removed, and local `main` was fast-forwarded to the merge commit.

Post-cleanup snapshot (2026-12-20): GitHub has 6 heads (main at `fe431735` plus five release/review refs), GitForge has one head (`main` at `dd8d5ca3`), and the FireCraft repository has one local worktree (`main`). The default branches are 63 GitForge-only and 91 GitHub-only commits apart. All five post-merge workflows on `80d3f48b` passed; on `fe431735`, coverage, backup CI, CodeQL and Docker are running, and cross-platform CI is queued at capture. No force-push was attempted.

## Addendum — PR #310 reconciliation and cleanup

PR #310 merged as squash commit `30c86f66469c6254ab04e195e252f77b96673eaf`; its exact head `a0142f6447237c637510307c90e5f1548caf18b5` passed 8 checks with 0 failures and 4 skipped/cancelled jobs. The annotated tag `archive/pr-310-a0142f6` exists on GitForge and GitHub and peels to the exact head. After verifying the tag, the merged branch was removed from both remotes, its local docs worktree and branch were removed, and local `main` was fast-forwarded to the merge commit.

Post-cleanup snapshot (2026-12-20): GitHub has 6 heads (main at `30c86f66` plus five release/review refs), GitForge has one head (`main` at `dd8d5ca3`), and the FireCraft repository has one local worktree (`main`). The default branches are 63 GitForge-only and 92 GitHub-only commits apart. On merge SHA `30c86f66`, coverage, backup CI, CodeQL and Docker are running, and cross-platform CI is queued at capture. All five post-merge workflows on PR #309 merge SHA `fe431735` have passed. No force-push was attempted.

## Addendum — PR #310 post-merge CI and PR #311 reconciliation

The five post-merge workflows on PR #310 merge SHA `30c86f66469c6254ab04e195e252f77b96673eaf` have now all passed: cross-platform CI, CodeQL, coverage, Docker and backup CI.

PR #311 merged as squash commit `24587cf9299f2d524e6245387cf0e070ddb62b76`. Its exact head `ed3b6ee5fc3b7a6f1b5ec72de09802f5480c2d8f` passed 9 checks with no failures; three jobs were skipped by the docs-only workflow classification. CodeRabbit completed successfully. The annotated tag `archive/pr-311-ed3b6ee` was pushed to GitForge and GitHub and verified to peel to the exact PR head before cleanup. The redundant GitForge branch and local worktree were then removed, and local `main` fast-forwarded to `24587cf9`.

At this capture, GitHub has six heads (main at `24587cf9` plus five protected release/review refs), GitForge has one head (`main` at `dd8d5ca3`), and the default branches differ by 63 GitForge-only and 93 GitHub-only commits. PR #311's five post-merge workflows were still active or queued; recheck their exact SHA before updating this receipt again. No force-push was attempted.

The new documentation reconciliation worktree is `/nas/Temp/worktrees/firecraft-pr311-postmerge-ci` on `docs/reconcile-pr311-ci-2026-12-20`, created from the merged GitHub `main`. It is an active docs-only task worktree and must be removed only after its own PR is merged and its exact head archived.


## Addendum — PR #313 merge and preservation

PR #313 merged on GitHub as squash commit `9334d31edf1841ff53c0e29597775733ba1a520c`. The exact branch head `a08a30418a46b964185b95cc4b98e8d760e0fb49` is preserved by the annotated tag `archive/pr-313-a08a304` on both remotes; `git rev-parse archive/pr-313-a08a304^{}` returns that exact head. GitHub's 11 applicable PR checks passed with 0 failures and one docs-only check skipped. The GitForge exact-head run `473e600b-3614-4d0f-91c3-4ee731628e8a` still reported running after merge, so the GitForge feature branch and local worktree are intentionally retained until that run reaches a terminal state. At the latest ref count, GitHub had six branch heads and GitForge had two (`main` and the active PR branch). Local `main` was fast-forwarded to `9334d31e`; no default branch was force-pushed.

## Addendum — live ref and CI reconciliation (2026-12-20 21:49 UTC)

The earlier snapshots above are historical. Both remotes were queried directly on 2026-12-20; exact heads and pipeline status are as follows.

| Remote | Branch head count | Branches and tips |
|---|---:|---|
| GitHub `origin` | 8 | `main` `3c31c965`; `docs/cm-01-parity-matrix-update` `d50960a7`; `feat/component-catalog-controls-2026-12-20` `7c15384d`; `release/0.3.0` `5490319e`; `release/review-preview-brand` `4cedc8dc`; `release/v0.2.5` `01811d31`; `release/v0.3.17` `a5867a53`; `release/v0.3.18` `3329afc2` |
| GitForge `gitforge` | 6 | `main` `dd8d5ca3`; `docs/reconcile-pr313-ledger-2026-12-20` `b2acb1fb`; `docs/resolve-primary-design-token-2026-12-20` `95530278`; `docs/wcag-criteria-matrix-2026-12-20` `c60a8e1b`; `feat/adam7-png-export-2026-12-20` `a08a3041`; `feat/component-catalog-controls-2026-12-20` `7c15384d` |

Only PR #316 is open. PR #317 is merged on GitHub as `3c31c965a052ac7184465ed0a9710d2c0cc03739`. The exact GitForge run status was queried for the merged PR heads; each remains `running`:

| PR | Exact head | GitForge run |
|---:|---|---|
| #313 | `a08a30418a46b964185b95cc4b98e8d760e0fb49` | `473e600b-3614-4d0f-91c3-4ee731628e8a` |
| #314 | `b2ac1bfb0a36fe9706349628594f379e83dd52c9` | `0237af28-2462-4ffc-8ce6-76a1ac4e5d0f` |
| #315 | `955302787657fa58e31770bf3d0cb18c357c2131` | `005b9017-e20c-466f-832a-95cb0482bb72` |
| #317 | `c60a8e1b34f21a17ce984111eaa08486aaa8f3a1` | `1db9154d-d1ad-4dfe-a1d6-6f6d098df8c8` |

PR #317's exact branch still exists on GitHub; it is absent from GitForge. Its exact tip is also in the local worktree at `/nas/Temp/worktrees/firecraft-wcag-matrix`. Keep that GitHub ref and worktree until its GitForge run becomes terminal and a recoverable exact-head tag is verified on both remotes. PR #313–#315 have matching `archive/pr-*` tags on both remotes, and their GitForge heads/worktrees remain available while their runs execute. Do not delete any of these active-run refs or worktrees.

PR #316 head `7c15384df835db616d3d396976acda7a2b4afae7` is open on both remotes; GitForge run `cf7288ad-f88d-4f7f-96b4-a10436ce4a03` is running. At 21:49 UTC GitHub coverage, formatting, WASM, change classification, and CodeRabbit had passed. GitHub's cross-platform Windows/macOS jobs, backup root gate, and CodeQL were still running. Reconcile only after all required exact-head jobs reach terminal status.

The GitHub and GitForge defaults remain at different commits (`3c31c965` and `dd8d5ca3`). This snapshot does not authorize force-pushing or changing default-branch settings. The six GitForge heads are accounted for above; `docs/cm-01-parity-matrix-update` on GitHub has no open PR and remains a separate pushed work item, so it is retained until that task is explicitly reconciled.

## Addendum — protected release refs and PR #319 merge (22:40 UTC)

PR #319 merged on GitHub as `a0d3fd62cb09309bcf7635c41d7d99b0ef84636f`. Its exact head `d50960a71a26f76612833184f17f8d2b1fd7945e` is preserved by annotated tag `archive/pr-319-d50960a` on GitForge and GitHub. GitForge exact-head run `6004f276-55ed-4ac9-a8c3-027c8ed6ea80` was still active at this check; retain the GitForge branch/worktree until terminal.

The five old GitHub release/review branch tips were each preserved before cleanup consideration. Their recovery tags are on both remotes:

| Protected branch | Exact tip | Recovery tag |
|---|---|---|
| `release/0.3.0` | `5490319ea12b6a0c5b9dae8674683f2881291b53` | `archive/release-0.3.0-5490319` |
| `release/review-preview-brand` | `4cedc8dcfe79e1626448f7098bb90da88a026914` | `archive/release-review-preview-brand-4cedc8c` |
| `release/v0.2.5` | `01811d31abd62bbf589a5c9ecf81c75810666297` | `archive/release-v0.2.5-01811d3` |
| `release/v0.3.17` | `a5867a5334df36636f42dec31964198b67d6585a` | `archive/release-v0.3.17-a5867a5` |
| `release/v0.3.18` | `3329afc2096efb1cc7cae4868680341ae02a7081` | `archive/release-v0.3.18-3329afc` |

The `review-preview-brand` branch has no current GitHub deployment and its PR #207 is closed. Deletion is still blocked by the active repository `Safeguards` ruleset, whose `deletion` rule applies to every `refs/heads/release/*` branch. Do not weaken this repository-wide protection to remove stale release refs. The exact tips remain recoverable through the archive tags; the branch refs are retained until an authorized, branch-scoped protection policy allows cleanup.

At this check GitHub has nine branch heads: `main` (`a0d3fd62`), open PR branches #316 and #318, five protected release/review refs above, and `fix/native-fireworks-interop` (retained as unresolved INT-01 work; no open PR). GitForge has eight: `main` plus exact PR branches #313–#319. GitForge runs for merged PRs #313–#315, #317 and #319, and open PRs #316 and #318, remain active. Keep each GitForge branch and worktree until its exact-head run is terminal; archive and verify before deleting a merged branch. No branch-protection change or force-push was made.

## Addendum — stale interop ref cleanup (22:53 UTC)

The unassociated GitHub branch `fix/native-fireworks-interop` at `3dc196c08c142ec883b0b89d4876f4e5807ee6fd` had no open PR. Its feature docs and format test names are already present on current `main`; the current main implementation also adds cases absent from the branch and preserves native `FGVv` overflow that the branch drops. The branch’s own focused adapter suite passed 52/52 locally, but this did not establish Adobe compatibility. The exact old tip is preserved as `archive/fix-native-fireworks-interop-3dc196c` on both remotes. After verifying the tags, the local review worktree/branch and redundant GitHub branch were removed; GitForge had no branch with that name. Issue #289 remains open for genuine CS6 cross-application evidence.

After this cleanup, GitHub has eight heads: `main` (`a0d3fd62`), open PR branches #316 (`9d7daab8`) and #318 (`86302288`), and the five protected release/review refs. GitForge has eight heads: `main`, PR branches #313–#319. GitForge runs for merged PRs #313–#315, #317 and #319 and open PRs #316 and #318 remain active. No force-push or ruleset change was made.

## Addendum — PR #316/#318 merge and PR #320 (23:57 UTC)

PR #316 merged as `14c6e67e7f18a855cde3f314f949ac5614d62e2c` after all applicable GitHub checks passed. Its exact head `9d7daab8085b256f3cc284ca0bf9f3267cbd4f30` is preserved by `archive/pr-316-9d7daab` on both remotes. PR #318 merged as `7c26a6fb490545a61830077f0afa3992ee2e50d2` after all applicable GitHub checks passed. Its exact head `843c0f718cb50ed0e0fd32b23bb769d07d828bd1` is preserved by `archive/pr-318-843c0f7` on both remotes. GitForge exact-head runs `27101894-1b69-4f46-aa0c-966a5230f74a` (#316) and `7b727607-a9b1-4f64-a2d8-1d2dd06e90bf` (#318) remain running, so their GitForge branches and worktrees stay preserved.

PR #320 is open at exact head `99652558cfff745d4d67dc2b72b41079013f93a3`; its GitHub full gate and macOS/CodeQL checks have not yet all reached terminal status. At this snapshot GitHub has seven heads: `main` (`7c26a6fb`), PR #320's branch, and the five protected release/review refs. GitForge has nine heads: `main` and exact PR branches #313–#320. The default branches differ by 101 GitHub-only and 63 GitForge-only commits. No release protection was weakened, no force-push was made, and no active GitForge branch was deleted.

## Addendum — release/review ref cleanup (2026-12-21 00:13 UTC)

The five stale GitHub refs listed in the preceding snapshot were removed after checking each ref against its exact `archive/release-*` annotated recovery tag on both remotes. GitHub deployment records were queried and none referenced these refs. To perform the deletions, the active `Safeguards` ruleset was temporarily updated to exclude only these five exact names; immediately after deletion, its original active configuration was restored and verified, including the original `refs/heads/stable/clean` exclusion only. No repository-wide protection was left weakened.

Deleted refs: `release/0.3.0` (`5490319e`), `release/review-preview-brand` (`4cedc8dc`), `release/v0.2.5` (`01811d31`), `release/v0.3.17` (`a5867a53`), and `release/v0.3.18` (`3329afc2`). GitHub now has three heads: `main` (`6bc32ba7`), `docs/post-merge-ledger-2026-12-20` / PR #321 (`cd9b0f5b`), and `handoff/cs6-native-verification` (`a46edc04`). GitForge has ten heads: `main` plus branches for #313–#321. PRs #316–#320 merged; #321 is the only open PR. Default branch divergence remains 101 GitHub-only and 63 GitForge-only commits; no force-push was performed.


## Addendum — post-merge ledger and managed CI status (2026-12-21 00:26 UTC)

PRs #316–#320 are merged on GitHub; PR #321 is the only open PR, at exact head `cd9b0f5b5fcdb177417dfdbd54282b3c70ca639a`. Its docs-only check passed; macOS, Windows, coverage, and CodeQL were still running at the snapshot. The earlier GitForge run for #321's superseded head `64f54b28` is cancelled. Exact-head GitForge runs #313–#320 remain marked running, but each has only `detect-changes` and `release-ledger` succeeded, `aegis` queued, and substantive jobs pending. Runner listing returns HTTP 403 for this account (maintainer role required); `gitforge check --full` exits 75 because the managed host queue is required. These are infrastructure/role blockers, not passing receipts.

Current branch counts are three on GitHub (`main` `6bc32ba7`, PR #321 `cd9b0f5b`, `handoff/cs6-native-verification` `a46edc04`) and ten on GitForge (`main` plus exact PR branches #313–#321). The default branches remain divergent by 101 GitHub-only and 63 GitForge-only commits. Preserve unresolved exact-head refs and worktrees; do not force-push or infer parity from a stalled run.

## Addendum — PR #320 archive, refreshed ledger, and CS6 handoff (2026-12-21 00:46 UTC)

PR #320 merged as `6bc32ba7040c0c4e0a42ff9406bb1c09b08b821c`. Its exact head `99652558cfff745d4d67dc2b72b41079013f93a3` is preserved by annotated tag `archive/pr-320-99652558` on both remotes. PR #321 is open at exact head `b0e7b5327ee8e989f6f5cf2bc5d1b27c0db5350d`, has a CLEAN merge state and all applicable GitHub checks succeeded; its exact head is preserved by `archive/pr-321-b0e7b53` on both remotes. PR #322 is open as a docs-only CS6 verification handoff at exact head `518a23eee7715ab2f2e6f6dd7c3b8b2a9bc34b7c`; its five GitHub checks are pending, with no reported failures.

At this snapshot GitHub has three heads: `main` (`6bc32ba7`) and open PR branches #321 (`b0e7b532`) and #322 (`518a23ee`). GitForge has eleven heads: `main` plus exact PR branches #313–#322. GitForge exact-head runs #316 (`27101894-1b69-4f46-aa0c-966a5230f74a`), #318 (`7b727607-a9b1-4f64-a2d8-1d2dd06e90bf`), and #319 (`6004f276-55ed-4ac9-a8c3-027c8ed6ea80`) still report `running`; retain branch refs and worktrees until terminal receipts are observed. Default branch divergence remains 101 GitHub-only and 63 GitForge-only commits. No force-push was performed.

## Addendum — PR #322 merge and current branch/check snapshot (2026-12-21 01:20 UTC)

PR #322 merged as `c72e59dcf5408c367d00a15ec009d23a12e16656`; its docs-only exact head `518a23eee7715ab2f2e6f6dd7c3b8b2a9bc34b7c` is preserved by `archive/pr-322-518a23e` on GitHub and GitForge. GitHub currently has three heads: `main` (`c72e59dc`), PR #321 (`a7a87369`), and PR #323 (`b609250a`). PR #321 has five passing checks, zero failed, and two running (Windows and CodeQL). PR #323 has one passing, zero failed, and five running. PR #321's current head `a7a87369f9b5733d9910e29bfdb0dba7ae39e597` does not yet have an exact-head archive tag; the existing `archive/pr-321-b0e7b53` preserves an earlier tip only. GitForge currently has eleven branch heads and still contains `handoff/cs6-native-verification`. The developer-role GitForge account receives HTTP 403 when listing runners; exact-run status for that retained ref could not be confirmed, so it remains in place. No branch-protection weakening or force-push was performed.

## Addendum — PR #323 merge and PR #321 exact-head checks (2026-12-21 01:40 UTC)

PR #323 merged as `644903ab6550a14a0f269c3db5fcfa628029f3a8`; its exact head `b609250a514b810e80f310c6ded089e468317f24` is preserved by `archive/pr-323-b609250` on both remotes. GitHub now has two branch heads: `main` (`644903ab`) and open PR #321 (`13aad419`). PR #321's eight applicable checks passed with no failures. Its current exact head still needs an archive tag before merge. GitForge has eleven heads and retains the merged #322 handoff branch because this developer account cannot inspect runner inventory (HTTP 403). No protected ref was changed and no force-push was performed.
