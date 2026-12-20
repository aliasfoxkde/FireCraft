# Branch and worktree inventory — 2026-12-20

This inventory was refreshed after PR #300 became the sole open product PR. It records preservation state; it is not blanket permission to delete a branch or worktree.

## Remote state

| Remote | Heads | Default branch | Assessment |
|---|---:|---|---|
| GitHub `origin` | 11 | `main` at `24de0a2c9adcebacf5347ae07733176ed2c97a9c` | PR #300 is open at `a8b1be4f1de7fe20f3e248fe53be203063a160b7`. PRs #297–#299 are closed/superseded. |
| GitForge `gitforge` | 42 | `main` | GitForge `main` is divergent from GitHub `main`. The 2026-12-20 comparison found 81 GitHub-only and 63 GitForge-only commits; no GitForge branch tip is an ancestor of GitHub `main`. An ancestry-only deletion rule is therefore unsafe. |

PR #300 includes the malformed marker trust fix, native gradient geometry/alpha and transparent-color fixes, chunk ordering, repeat-save freshness, and exact preservation of native gradient vertices beyond the app's 12 editable slots. PR #299 was closed as superseded by #300 after that branch was based on current `main`; #300 adds overflow retention. Exact-head Windows, coverage, CodeQL and backup CI passed. The macOS job was cancelled before runner setup (`steps=[]`); a targeted retry was requested. Do not report that platform as passed until the retry completes.

No remote refs were deleted during this recheck. The 42 GitForge refs still require per-ref evidence: exact tip, unique tree delta, matching retained PR/tag/canonical ref, and explicit disposition. Closed PR refs remain recoverable and are preserved until their content is verified against the integrated result. Release refs also remain under the active `Safeguards` ruleset.

## Local worktrees

| Path | Branch / HEAD | State | Disposition |
|---|---|---|---|
| `/nas/Temp/repos/FireCraft` | `main`, `24de0a2c9adcebacf5347ae07733176ed2c97a9c` | Clean at inventory time | Main checkout; retain. |
| `/nas/Temp/worktrees/firecraft-native-gradient-overflow` | `fix/native-gradient-vertex-overflow-2026-12-20`, `a8b1be4f1de7fe20f3e248fe53be203063a160b7` | Clean at inventory time | PR #300 head; retain until integration and post-merge verification. |
| `/nas/Temp/worktrees/firecraft-native-interop-hardening-2026-12-20` | `fix/native-fireworks-complete-interop-2026-12-20`, `fc387393337244915276825c929da513b43adccf` | Clean at inventory time | PR #299 superseded copy; retain until its unique changes are verified in PR #300, then remove the worktree and ref if safe. |

The two auxiliary worktrees are clean and associated with this native interop effort. No user data or dirty files were present at capture. Recheck immediately before removal because worktree state can change.

## Next actions

1. Complete the macOS exact-head retry for PR #300. If it is cancelled again before runner setup, report the runner infrastructure blocker and retain the PR without treating it as green.
2. Compare PR #299's complete tree delta with PR #300 and confirm all intended commits are represented. Only then remove the superseded local worktree/ref, after checking branch protection and recovery refs.
3. Review each GitForge head against its exact content and retained canonical copy. Do not delete branches based on age, naming, or ancestry alone.
4. Reconcile GitForge `main` with GitHub `main` through a reviewed migration that preserves both unique histories and verifies PR/check access. Do not force-push either default branch.

## Reproduction

Commands used: `git worktree list --porcelain`, `git ls-remote --heads origin`, `git ls-remote --heads gitforge`, `gh pr list --state open`, `gh pr view 300`, `gh run list`, and `gh run view 50607063941`. Remote counts at capture were 11 GitHub heads and 42 GitForge heads. Re-run before any ref/worktree deletion.
