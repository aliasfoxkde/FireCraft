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