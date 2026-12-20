# Branch and worktree inventory — 2026-12-20

This inventory was captured from the FireCraft repository after PRs #291, #293 and #294 merged and PR #295 was opened. It is a preservation decision record, not permission to delete a ref whose contents have not been salvaged.

## Remote state

| Remote | Heads | Default branch | Assessment |
|---|---:|---|---|
| GitHub `origin` | 9 | `main` at `b7dd06f75f76631d92cfda2563d96f49ce8fc769` | PR #292 and #295 are open. Eight other heads include the active native interop branch, the concurrent native interop working branch, `main`, and five release/review refs. |
| GitForge `gitforge` | 38 | `main` at `dd8d5ca3d88fa1469f9d1fa341fcb58abd851645` | The default branch is divergent from GitHub `main`; all 37 non-main tips fail the `git merge-base --is-ancestor <tip> origin/main` test. This test alone cannot classify branches as stale because GitHub squash merges and the GitForge default-branch divergence break ancestry. |

The prior cleanup receipt already identifies 35 GitForge refs whose unique file deltas need salvage review. The current inventory adds this quality branch and the recently merged coverage branch, bringing the live total to 38. No GitForge ref is deleted in this pass: there is no safe ancestry basis against GitForge `main`, and no completed per-ref content/salvage review for the remaining refs. Old release refs are retained pending tag, release artifact and protection checks; age is not evidence of redundancy.

## Local worktrees

| Path | Branch / HEAD | State | Disposition |
|---|---|---|---|
| `/nas/Temp/repos/FireCraft` | `fix/native-fireworks-interop`, `1948f7bb23e1db0c62344b966e3dfb3e51f5d62c` | Modified `app/src/harness_tests/at10.rs`, `docs/planning/NATIVE-FIREWORKS-INTEROP-PLAN-2026-12.md`; untracked `coverage.json` | Preserve; this is active work outside this branch. |
| `/nas/Temp/worktrees/firecraft-coverage-export-integrity` | `main`, `b7dd06f75f76631d92cfda2563d96f49ce8fc769` | Clean | Retain until its owner confirms it is disposable. |
| `/nas/Temp/worktrees/firecraft-quality-next-2026-12-20` | `audit/firecraft-quality-next-2026-12-20`, `839158ecdb1e6668b0e2041b9f2b79ef5a34fab0` | Clean after commit | Active quality task. |
| `/tmp/fc-base` | detached, `a6ad4a58c217453d4b8316c178c11aa4194f20d0` | Clean | Retain; ownership and purpose are not established by this inventory. |
| `/tmp/fc-ci` | detached, `1948f7bb23e1db0c62344b966e3dfb3e51f5d62c` | Modified `.aegis-baseline.tsv` | Preserve; dirty state and owner must be reconciled before removal. |

No worktree is removed. The two dirty worktrees contain changes that must not be overwritten, and the clean/temporary worktrees have no proven owner disposition.

## Next actions

1. Refresh the per-ref salvage table from the 2026-12-19 cleanup receipt. For each GitForge ref, record the owner/PR, exact tip, tree delta, matching GitHub PR or tag, retained copy, and delete/retain decision.
2. Check the five GitHub release/review refs against tags, release artifacts and branch protections. Delete only a redundant ref whose content is retained elsewhere and whose purpose is closed.
3. Reconcile GitForge `main` and GitHub `main` through a reviewed migration; do not force either default branch to match as a shortcut.
4. Ask each worktree owner to close or retain the two clean auxiliary worktrees and preserve both dirty worktrees until their current changes are committed or intentionally discarded.

## Reproduction

Commands used: `git worktree list --porcelain`, `git ls-remote --heads origin`, `git ls-remote --heads gitforge`, `git fetch gitforge '+refs/heads/*:refs/remotes/gitforge/*' --prune`, `git merge-base --is-ancestor <tip> origin/main`, `gh api repos/aliasfoxkde/FireCraft/branches --paginate`, and `git -C <worktree> status --short --branch` for each listed worktree. Inventory values above are observations from this date; rerun before any deletion.

## Recheck after PR #292 and #295 merged — 2026-12-20 09:05 UTC

PR #292 merged at `823cc079`; PR #295 merged at current GitHub `main` `6bf8ac644c4ac7a191f66aee82176381da52eead`. PR #296 (native interop planning docs) and PR #297 (native-file hardening) are now open. The old `feat/native-fireworks-interop-2026-12-19` ref was recreated briefly during the merge-state race, then deleted on both remotes after the fix moved to PR #297; its useful patch is preserved by PR #297's rebased head `2c344c11`.

| Remote | Heads | Current state |
|---|---:|---|
| GitHub `origin` | 9 | `main` at `6bf8ac644c4ac7a191f66aee82176381da52eead`; open PR heads #296 and #297. Five release/review refs remain under the existing `Safeguards` ruleset. |
| GitForge `gitforge` | 39 | `main` remains divergent. All 39 branch tips, including `main`, fail the test that the tip is an ancestor of GitHub `main`; no ref was eligible for deletion under that rule. `git rev-list --left-right --count origin/main...gitforge/main` reports 76 GitHub-only and 63 GitForge-only commits. |

Three local worktrees remain, all clean at this recheck: the root checkout on `docs/native-fireworks-interop-planning` (`5283d61a`), the old coverage worktree on `main` (`b7dd06f7`, seven commits behind current origin), and the hardening worktree on `fix/native-fireworks-interop-hardening-2026-12-20` (`2c344c11`). No worktree was removed during this recheck. The two `/tmp` worktrees present in the earlier table have since disappeared; their removal is not attributed to this pass.

No further branch was deleted. Historical divergent refs, release refs, and the two open PR heads remain retained. Refresh the inventory again before cleanup; per-ref source salvage and GitForge/GitHub default-branch reconciliation remain open.

## Recheck after PR #296 merge and native hardening consolidation — 2026-12-20

PR #296 merged at `24de0a2c`. Its merge commit's parent is `aa84e652`, before PR #295's merge commit `6bf8ac64`; current GitHub `main` therefore does not contain the #295 task/branch inventory refresh. The native hardening candidate has been rebuilt on current main as PR #299 (`95b763ce`) so it does not rely on the earlier base. PRs #297 and #298 were closed as superseded, and their branches remain available pending the existing content-salvage review.

| Remote | Heads | Current state |
|---|---:|---|
| GitHub `origin` | 10 | `main` at `24de0a2c9adcebacf5347ae07733176ed2c97a9c`; PR #299 is open. Five release/review refs remain under `Safeguards`. |
| GitForge `gitforge` | 41 | `main` remains divergent. No branch tip is an ancestor of GitHub `main`; `git rev-list --left-right --count origin/main...gitforge/main` reports 81 GitHub-only and 63 GitForge-only commits. |

Two clean worktrees remain: `/nas/Temp/repos/FireCraft` on `main` and this native interop worktree on `fix/native-fireworks-complete-interop-2026-12-20`. No additional branch refs were deleted. Restore of the #295 ledger state is included in the current PR change set; default-branch reconciliation and per-ref salvage remain open.
