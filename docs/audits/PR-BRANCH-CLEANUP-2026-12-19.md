# PR & Branch Cleanup Receipt — 2026-12-19

**Branch:** `plan/two-tree-editor-consolidation-2026-12`
**Head at cleanup:** `658c3fc0` (merge of PR #288 follow-up commits)
**Integration PR:** [#290](https://github.com/aliasfoxkde/FireCraft/pull/290) → `main`

## Ancestry audit (exact commands)

`git merge-base --is-ancestor origin/<branch> HEAD` for every open PR head:

| PR | Branch | Verdict |
|---|---|---|
| #279 | `nightly` | ancestor of HEAD — superseded |
| #280 | `fix/panel-ux-improvements` | ancestor of HEAD — superseded |
| #281 | `integrate/hill-climb-onto-main` | ancestor of HEAD — superseded |
| #282 | `fix/marketing-refresh-a11y-copy` | 2 unique commits, both content-superseded: docker SHA pinning already present in HEAD (`docker.yml` pins all actions); site visual-consistency rewrite superseded by the landing-page redesign on this branch (56 merge conflicts, all in redesigned `site/` files) |
| #284 | `research/inkscape-roadmap-plan-2026-12-18` | ancestor of HEAD — superseded |
| #285 | `feat/extension-framework-foundation-2026-12-18` | ancestor of HEAD — superseded |
| #286 | `feat/canonical-model-convergence-2026-12-19` | ancestor of HEAD — superseded |
| #288 | `consolidation/production-readiness-2026-12-18` | 7 commits landed after the earlier `de1a62cd` merge point; merged into HEAD at `658c3fc0` (2 additive doc conflicts resolved: `docs/README.md`, `docs/TASKS.md`) |

## Actions taken

1. Merged `origin/consolidation/production-readiness-2026-12-18` into the
   integration branch (`658c3fc0`); resolved the two additive doc
   conflicts by keeping HEAD's structure plus the incoming CON-01..05
   section and the coverage-baseline/documentation-inventory links (all
   referenced files verified present).
2. Verified the merge: `cargo check --manifest-path app/Cargo.toml` pass,
   `cargo check -p xtask` pass.
3. Pushed the integration branch (`daeb08be..658c3fc0`).
4. Opened integration PR #290 → `main` (`main` is a strict ancestor:
   0 behind / 360 ahead).
5. Closed PRs #279, #280, #281, #282, #284, #285, #286, #288 with a
   comment pointing at #290.

## Branch deletion policy

Per CON-01, the source branches are **retained** until #290 reaches
`main`. After the merge, delete: `nightly`, `fix/panel-ux-improvements`,
`integrate/hill-climb-onto-main`, `fix/marketing-refresh-a11y-copy`,
`research/inkscape-roadmap-plan-2026-12-18`,
`feat/extension-framework-foundation-2026-12-18`,
`feat/canonical-model-convergence-2026-12-19`,
`consolidation/production-readiness-2026-12-18` (remote), plus the
stale GitForge refs listed in
`GITFORGE-BRANCH-REF-CLEANUP-2026-12-18.md` once their preserved work is
confirmed merged.

## Residual risk

- #282's site legibility fixes are not carried over verbatim; the
  redesigned landing page is the successor. If any specific a11y/copy
  fix from `642360ee` is still wanted, it must be re-applied against the
  new site (tracked as MKT-01).
- Worktrees under `.worktrees/` (integration-firecraft-1.0,
  marketing-v0.3.5, pr188-reconcile) belong to other sessions; not
  touched.

## Execution record — 2026-12-19 (post-#290 merge, `main` at `f9f9e624`)

PR #290 merged into `main` (squash; `main` tree == `b78936f0` tree). The
deletion policy above was executed against `main`.

### Deleted

**Worktrees (7, all clean):** `firecraft-marketing-refresh` (aegis dir),
`firecraft-canonical-model-convergence`, `firecraft-extension-framework`,
`firecraft-inkscape-roadmap-plan`, `firecraft-main-align`,
`firecraft-nightly-fmt`, `firecraft-tools-rail-label-fix`.

**Local branches (11):** the eight policy branches (`nightly`,
`fix/panel-ux-improvements`, `integrate/hill-climb-onto-main`,
`fix/marketing-refresh-a11y-copy`, `research/inkscape-roadmap-plan-2026-12-18`,
`feat/extension-framework-foundation-2026-12-18`,
`feat/canonical-model-convergence-2026-12-19`,
`consolidation/production-readiness-2026-12-18`) plus three superseded
fix branches whose tips are ancestors of the merged PR head
(`fix/nightly-fmt-2026-12-19`, `fix/tools-rail-label-overflow-2026-12-19`,
`fix/pr288-manifest-build`).

**Origin branches (10):** the eight policy branches plus two docs-plan
branches whose planning documents are already present in `main`
(`feat/advanced-svg-editing-automation`, `feat/image-processing-extension`).

**GitForge refs (12):** the eight policy branches plus
`fix/pr281-parity-reconciliation`, `fix/docker-lockfile-sync-2026-12-19`
(both ancestors of integration HEAD `658c3fc0`), and the stale
`plan/two-tree-editor-consolidation-2026-12` mirror (3 files behind
`main`; local branch already removed).

### Retained

- `main`, `fix/coverage-export-integrity-2026-12-20` (open PR #291),
  `safety/pr284-rebased-20261219` (intentional safety copy, not on the
  policy list), and the five protected `release/*` refs.
- `feat/native-fireworks-interop-2026-12-19` (local + origin): carries one
  unmerged commit `82b0bfb6` ("docs(formats): record the native interop
  evidence base") committed during this session by a concurrent process;
  preserved, not deleted.
- `fix/native-fireworks-interop` (origin): unmerged `NATIVE-FIREWORKS-INTEROP-*`
  planning documents relevant to layered `.fw.png` interop.
- 35 GitForge preservation refs (`climb/*`, `ci/*`, `docs/*`, `feat/*`,
  `fix/*`, `perf/*`, `prep/*`, `pr8-*`): file-delta inspection shows each
  still carries 15–17 files absent from `main` (e.g.
  `climb/C8.04-missing-docs-campaign`: 151 unique files, 16 not in `main`).
  Per the GitForge receipt criterion ("may contain useful work; inspect
  commit and file deltas before any further deletion or salvage") these
  remain retained pending per-ref salvage review.

### Residual risk

- The 35 GitForge preservation refs are unreviewed for salvage; deleting
  them without inspection would risk losing unmerged docs/code. A focused
  salvage pass (extract useful commits into a PR, then delete) is the
  recommended next step, tracked separately.
- `feat/native-fireworks-interop-2026-12-19`'s unmerged commit appeared
  mid-session from a concurrent process; its provenance should be confirmed
  before any merge or deletion.