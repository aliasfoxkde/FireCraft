# Consolidation Recheck — 2026-12-19

## Decision

Use `plan/two-tree-editor-consolidation-2026-12` (PR #290) as the sole integration candidate. Do not merge directly to main or create another consolidation branch yet.

- Main: `532a98ef8a815b3a09e8c281ad563633ee84f303` (v0.4.5).
- PR #290 head at audit: `9460c08ba42535ffce98374b23b95684de65ba6c`.
- PR #290: 386 commits, 324 files, +24,136/-2,493; open and reported mergeable.
- The PR branch is 386 commits ahead of main and 0 behind in the compare result.
- Remote GitHub state only was inspected. Local worktree dirtiness, unpushed commits, agent ownership, and the claimed five local worktrees were not independently observable.

## Workstream disposition

| Branch | Remote head | Relationship to PR #290 | Disposition |
|---|---|---|---|
| `feat/canonical-model-convergence-2026-12-19` | `50a3276` | Ancestor | Integrated by ancestry; retain until PR #290 lands. |
| `feat/extension-framework-foundation-2026-12-18` | `3ceabb` | Ancestor | Integrated by ancestry; retain until PR #290 lands. |
| `fix/panel-ux-improvements` | `1ec4b2a` | Ancestor | Integrated by ancestry; retain until PR #290 lands. |
| `integrate/hill-climb-onto-main` | `026a670` | Ancestor | Integrated by ancestry; retain until PR #290 lands. |
| `fix/marketing-refresh-a11y-copy` | `13e9156` | Not an ancestor; prior cleanup receipt says content superseded | Review the specific a11y/copy deltas against the redesigned site before closing the loop. |
| `feat/advanced-svg-editing-automation` | `41ffda2` | Separate, docs-only plan | Keep separate; no product implementation to consolidate. |
| `feat/image-processing-extension` | `4eda45b` | Separate, docs-only plan | Keep separate; no product implementation to consolidate. |

The user reports 3 of 5 local worktrees complete. GitHub does not expose local worktree state, so do not infer which three local sessions are finished from branch ancestry alone. Confirm each worktree's branch, HEAD, dirty state, unpushed commits, and agent completion report before cleanup.

## Critical divergence

`consolidation/production-readiness-2026-12-18` at `deebbc460e577451097fc94a6437ce12eb2b9c27` is not the same branch as PR #290's head. Compared with the PR branch, it has 75 unique commits and is missing 7 commits from the PR branch (diverged). Preserve it. Compare its seven unique commits individually against the PR tree; cherry-pick only genuinely missing, non-superseded work. Do not merge the branch wholesale.

## PR #290 verification snapshot

At head `9460c08`:
- CI cross-platform: success.
- CodeQL: success.
- Code coverage: success.
- Docker: success.
- Marketing review preview: success.
- Backup CI: in progress.

These are point-in-time results. Recheck all required checks after any documentation update or code change. The PR description claims `cargo check` passes for app and xtask; this audit did not run local commands.

## Consolidation risks / remaining gates

1. **Large integration surface:** review the complete PR diff by coherent work package, not by commit count alone. Validate source ownership, deletion safety, and no duplicated document/session/command authorities.
2. **Aegis/security:** verify the current exact-head gate and every baseline adjudication. Never weaken the scanner or suppress new findings merely to get green.
3. **AT-10 evidence:** the live task ledger says all 99 feature receipts remain unverified pending review; three tool receipts are still in progress. Do not equate CI coverage success with feature acceptance.
4. **Canonical model migration:** accepted ADR/order is not proof that all migration tasks are implemented. Keep lossy conversion, persistence, identity, undo, and format round trips open until tested.
5. **Extensions:** manifest metadata is not executable extension support or a security boundary. Keep runtime loading/dispatch blocked until permission enforcement and lifecycle are verified.
6. **Marketing:** redesigned site supersedes the old branch wholesale, but verify whether any requested accessibility/copy fix was lost.
7. **Local worktrees:** preserve all unfinished and dirty work. No local worktree cleanup can be authorized from remote evidence.

## Ordered next steps

1. Inventory all five local worktrees and agent sessions; capture branch, HEAD, dirty/untracked state, unpushed commits, and completion status.
2. Keep PR #290 as the single integration branch. Do not merge, rebase, or force-push until the local inventory is reconciled.
3. Compare the seven unique commits on `consolidation/production-readiness-2026-12-18`; record keep/cherry-pick/superseded decisions with exact SHAs.
4. Review PR #290 by work package: modularization, package/workspace graph, CI, security/Aegis, app behavior, docs, marketing, and release provenance.
5. Re-run required checks on the final exact head; wait for backup CI and resolve any failures.
6. Complete app/WASM smoke tests and targeted regression tests. Review AT-10 evidence separately from coverage.
7. Update the single live task ledger and docs map. Do not create duplicate ledgers.
8. Only after owner approval and a green exact-head gate, merge PR #290. Then repeat branch/worktree inventory and delete only proven redundant refs.

## Guardrails

- Preserve all commits and dirty work; no `reset --hard`, `git clean`, forced rebase, or blind branch deletion.
- No PR merges, issue closures, releases, or remote branch deletions without owner approval.
- `app/` remains the canonical shipped GUI; do not revive a second GUI.
- Treat every prior receipt as SHA-specific and revalidate after changes.
