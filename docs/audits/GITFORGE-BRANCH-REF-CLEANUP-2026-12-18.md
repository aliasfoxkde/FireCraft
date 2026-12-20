# GitForge Branch Reference Cleanup — 2026-12-18

## Scope and result

Inventory was collected from GitForge with `git ls-remote --heads` and cross-checked against all GitHub pull request heads and states. The starting GitForge set had 119 branch refs. Deleted 60 refs only when the GitForge tip SHA exactly matched a GitHub PR head with a merged result and the branch had no open PR. The PR and merged commit remain available on GitHub. In a second pass, deleted 15 refs whose exact tip matched a closed, unmerged GitHub PR head, with no open PR or local worktree dependency; the closed PR retains its commits and review, and GitHub branches remain untouched. Also deleted two redundant aliases whose full commit IDs were still retained by their canonical branch names. The cleanup left 42 GitForge refs: one `main`, four active PR heads, and 37 unmatched, no-PR, or tip-mismatched refs preserved for review.

No force-push or repository-rule change was made. No GitHub branch was deleted by this operation. The five protected historical GitHub `release/*` refs remain blocked by active ruleset 26216843; their tags/releases and merged PR records are intact.

## GitForge and GitHub default-branch divergence

At audit time GitForge `main` was `dd8d5ca3` and GitHub `main` was `532a98ef`. `git rev-list --left-right --count origin/main...gitforge/main` reports 62 GitHub-only commits and 63 GitForge-only commits. They are not in a fast-forward relationship. GitForge `main` was retained, and this cleanup did not merge, rewrite, or force-push either default branch. Before treating GitForge as the canonical CI mirror, reconcile the two histories through a reviewed migration/merge plan and verify GitForge PR and check access.

## Deleted refs

Each row records the exact tip used to authorize deletion and the merged PR that preserves its review and history.

| GitForge branch | Deleted tip | Merged PR |
|---|---|---|
| `branding/flame-vector-refresh` | `8c2b65850cea43ed9999caca4448ce1af1bff605` | [#119](https://github.com/aliasfoxkde/FireCraft/pull/119) |
| `branding/use-approved-master-artwork` | `12447082d313c48f5a2fcbd60820d1dcf741b82f` | [#144](https://github.com/aliasfoxkde/FireCraft/pull/144) |
| `chore/changelog-squash-rows` | `c1a10ea6eb185ea319a57fe43c92f1c2f6a011ae` | [#145](https://github.com/aliasfoxkde/FireCraft/pull/145) |
| `chore/pin-workflow-actions` | `002eb56e4bef81c10b459fa69f2d8d4bfda6f85a` | [#130](https://github.com/aliasfoxkde/FireCraft/pull/130) |
| `chore/windows-recipe-audit` | `8617557c498b92483c82edb0056e179afdb6472b` | [#134](https://github.com/aliasfoxkde/FireCraft/pull/134) |
| `ci/per-job-cargo-cache` | `dbb07fbbd720d6a2bbe96213b53b45175b634b61` | [#129](https://github.com/aliasfoxkde/FireCraft/pull/129) |
| `ci/web-smoke-real-v2` | `92b675e1e54238e99a10ff3f11fa7da632abd141` | [#40](https://github.com/aliasfoxkde/FireCraft/pull/40) |
| `codex/marketing-preview-deploy` | `0c80ad769206902f05eb5c0853e328816df5a689` | [#191](https://github.com/aliasfoxkde/FireCraft/pull/191) |
| `codex/marketing-v0-3-5` | `c504a12a064a3ac0e179d5a70b3bc31ebba19bfb` | [#190](https://github.com/aliasfoxkde/FireCraft/pull/190) |
| `docs/approve-mvp-scope` | `41bce579067919ca3a2a68d1af39de97a6fcb481` | [#174](https://github.com/aliasfoxkde/FireCraft/pull/174) |
| `docs/audit-handoff-2026-11-13` | `a5f0409ed2dfb8b9aee95a513fbf9a7a5d8b35c9` | [#149](https://github.com/aliasfoxkde/FireCraft/pull/149) |
| `docs/board-ledger-hygiene` | `0a6eb74cfe858ae741ff0a78ad3d4d3bd7416170` | [#167](https://github.com/aliasfoxkde/FireCraft/pull/167) |
| `docs/ci-runbook-aegis-leg` | `8c980ef106f315f84c4981c458fcf7dc9e96b09c` | [#173](https://github.com/aliasfoxkde/FireCraft/pull/173) |
| `docs/close-t27-23-t27-24-t27-62` | `8bd1aad5e96b0f12c4c6badcc713059ea27eb612` | [#175](https://github.com/aliasfoxkde/FireCraft/pull/175) |
| `docs/deployment-receipt` | `eceb0a2537d01cc1ca7c075f25014df9cf37c235` | [#127](https://github.com/aliasfoxkde/FireCraft/pull/127) |
| `docs/firecraft-v1-consolidation-handoff` | `76bfbaaec3a42422e115acff3d1c5d4c5ba89e10` | [#188](https://github.com/aliasfoxkde/FireCraft/pull/188) |
| `docs/fox-motif-retirement` | `09dda753f104481ac5901954ec856ed0fc57d18f` | [#132](https://github.com/aliasfoxkde/FireCraft/pull/132) |
| `docs/linux-compat-table` | `b2ae382f64f7b62c2eed908871f02e8877820afd` | [#177](https://github.com/aliasfoxkde/FireCraft/pull/177) |
| `docs/post-mvp-product-roadmap` | `bbf3a782c2a7d28cc0c48b0e4d6af3bb8a286155` | [#182](https://github.com/aliasfoxkde/FireCraft/pull/182) |
| `docs/reachability-gap-and-coverage-measurement` | `22c981ed2d8c79c8f883149091898f7de393ab39` | [#142](https://github.com/aliasfoxkde/FireCraft/pull/142) |
| `docs/readme-dark-hero` | `b38c0cfa6512463a14c17bee86cdbb33e2b0d2dd` | [#115](https://github.com/aliasfoxkde/FireCraft/pull/115) |
| `docs/release-execution-board-sync` | `513ee34997dec98190df2fb248b77b6f5a55c33f` | [#74](https://github.com/aliasfoxkde/FireCraft/pull/74) |
| `docs/t27-19-32-release-ledger` | `867f938408fe1d7d498b792a35e61e3bfd0a49bf` | [#170](https://github.com/aliasfoxkde/FireCraft/pull/170) |
| `docs/track-campaign-mandate` | `fc220dcbf3f184868a1ddece1f242406dba03af9` | [#73](https://github.com/aliasfoxkde/FireCraft/pull/73) |
| `docs/wave-closeout-2026-11-14` | `6b845e79970a322f10b1535bc4d8dbd48d99597b` | [#148](https://github.com/aliasfoxkde/FireCraft/pull/148) |
| `docs/wave2-closeout` | `4ff7f873797cae85be817e1c2df5bd6072d765bc` | [#151](https://github.com/aliasfoxkde/FireCraft/pull/151) |
| `feat/animation-timeline-ui` | `6964285b07d238ed319f5c2cdc5aff2bea02844b` | [#118](https://github.com/aliasfoxkde/FireCraft/pull/118) |
| `feat/cs6-chrome-closeout` | `d367f18d2802f4b03f99dcccc8a4e0bb4bf258d8` | [#153](https://github.com/aliasfoxkde/FireCraft/pull/153) |
| `feat/history-rewind-palette` | `a8e978b80b9850d0e97df332c27a92202c864281` | [#122](https://github.com/aliasfoxkde/FireCraft/pull/122) |
| `feat/icon-resource-survey` | `b8606187f6388206a11316ba87159775e13ee753` | [#154](https://github.com/aliasfoxkde/FireCraft/pull/154) |
| `feat/keymap-sets` | `254fd059116ab527a63e1e4241eeead75030c1de` | [#165](https://github.com/aliasfoxkde/FireCraft/pull/165) |
| `feat/mask-stack-ui-v2` | `71f658c88dfbfaf843d52738a3ab18df99a534eb` | [#113](https://github.com/aliasfoxkde/FireCraft/pull/113) |
| `feat/panel-dispatch-regressions` | `89100c9b9722c8d5cfb00408c5f8e2c7bf0ca3c9` | [#152](https://github.com/aliasfoxkde/FireCraft/pull/152) |
| `feat/panel-docking` | `829ffb81f5918ad6d442b4f440f5daf62de8841b` | [#128](https://github.com/aliasfoxkde/FireCraft/pull/128) |
| `feat/play-animation` | `9a48433f93f648edf7946b517c8721df9d80c782` | [#133](https://github.com/aliasfoxkde/FireCraft/pull/133) |
| `feat/release-workflow-repair` | `bc0aef1f8686ade795cb63903d32746bf13390f0` | [#14](https://github.com/aliasfoxkde/FireCraft/pull/14) |
| `feat/selection-command-routing` | `34ac45e19d84041b38e406691172efea49940c77` | [#143](https://github.com/aliasfoxkde/FireCraft/pull/143) |
| `feat/wave2-final-eight` | `7d7ba96b7f382795b84d5b886db27a487f43cad6` | [#150](https://github.com/aliasfoxkde/FireCraft/pull/150) |
| `fix/aegis-baseline-adam7` | `73e9d9d6a9dca160fd4de0d966fed995664a18b0` | [#164](https://github.com/aliasfoxkde/FireCraft/pull/164) |
| `fix/aegis-baseline-audit147` | `61ae6590e979567b9ce4ad7554f3817300da5076` | [#161](https://github.com/aliasfoxkde/FireCraft/pull/161) |
| `fix/aegis-baseline-c408` | `e46dd176c541e5727a61d53befe003918cfa25ed` | [#162](https://github.com/aliasfoxkde/FireCraft/pull/162) |
| `fix/aegis-baseline-c804` | `d051f0e9a1803e26427e86004a8c7688e184afe2` | [#163](https://github.com/aliasfoxkde/FireCraft/pull/163) |
| `fix/aegis-baseline-chrome` | `b2c0d0e54229ff60f979bd71fac65e1718ad476c` | [#158](https://github.com/aliasfoxkde/FireCraft/pull/158) |
| `fix/aegis-baseline-docs149` | `5cdcd9697b25678abd7f53d4fec99e4dc129e126` | [#160](https://github.com/aliasfoxkde/FireCraft/pull/160) |
| `fix/aegis-baseline-icons` | `9ca2798dc324c38ae0244e653a7f761bfb78cb5e` | [#159](https://github.com/aliasfoxkde/FireCraft/pull/159) |
| `fix/audit-2026-11-13` | `ca1abf271aa6d3b15ab2257dd5f85230400f6eed` | [#147](https://github.com/aliasfoxkde/FireCraft/pull/147) |
| `fix/changelog-keeps-squashed-entries` | `e36f44fe67776d212579972160027591c241923d` | [#125](https://github.com/aliasfoxkde/FireCraft/pull/125) |
| `fix/ci-pinned-toolchain` | `af85b6e86fa7a5b07d3f45ebc8776db523e04f77` | [#135](https://github.com/aliasfoxkde/FireCraft/pull/135) |
| `fix/coverage-stdout` | `f0ab687a0fe867afdea2b08bcef0023d6f3e4607` | [#82](https://github.com/aliasfoxkde/FireCraft/pull/82) |
| `fix/export-preview-receipts` | `4cee4531e01c34103c59a3d08426fa85a80273e4` | [#155](https://github.com/aliasfoxkde/FireCraft/pull/155) |
| `fix/group-bounds-origin` | `6bfef1d37bd2eaf58f07ceeea14435bae437f5f8` | [#124](https://github.com/aliasfoxkde/FireCraft/pull/124) |
| `fix/mask-sampling-114` | `9b4360fac4c1d61f00d213a83b7d326d8d8a04c6` | [#180](https://github.com/aliasfoxkde/FireCraft/pull/180) |
| `fix/pin-the-toolchain` | `9d33029576dda4e0166f39314b6abc990b5670fe` | [#166](https://github.com/aliasfoxkde/FireCraft/pull/166) |
| `fix/plotted-draft-keeps-its-tool` | `7ff1321e85be2b285e400a1c7c9bcfc3b7199162` | [#171](https://github.com/aliasfoxkde/FireCraft/pull/171) |
| `fix/pr8-findings` | `1b641ea063f780c4d2dde8bc2e21c9901c5f13f4` | [#168](https://github.com/aliasfoxkde/FireCraft/pull/168) |
| `fix/t27-24-pr8-findings` | `a66500621d2abe7e22d96ed5ea84bf478cc28bb5` | [#172](https://github.com/aliasfoxkde/FireCraft/pull/172) |
| `fix/toolchain-pin-146` | `4d2675a724e1ac51d1610a004eade2564cc4b229` | [#179](https://github.com/aliasfoxkde/FireCraft/pull/179) |
| `integration/release-train` | `6bc3f90acec60c87b5491ce80ef7ab5a72bcbaac` | [#108](https://github.com/aliasfoxkde/FireCraft/pull/108) |
| `integration/shell-lineage` | `1884c046041c2071c0ed873e154768e3e089050f` | [#107](https://github.com/aliasfoxkde/FireCraft/pull/107) |
| `test/optimize-preview-export-receipt` | `0586ac39df59a0ed067453c43d2cb7431ee24ca0` | [#156](https://github.com/aliasfoxkde/FireCraft/pull/156) |

## Deleted duplicate aliases

These names shared the same full commit as the retained canonical ref, and neither name had a GitHub PR.

| Deleted alias | Shared tip | Retained ref |
|---|---|---|
| `ci/batch-17-rerun` | `56ee1bf0071de4ec80cc2888520979ef87dd9b40` | `ci/batch-17` |
| `review/post-mvp-execution` | `613b822183a2584ed770d4f58d5cf67265ca29f2` | `feat/post-mvp-execution` |

## Preserved active PR heads

| Branch | Tip | Open PR |
|---|---|---|
| `fix/marketing-refresh-a11y-copy` | `13e915682c03bb68b2daa32559aa0478ef217faa` | [#282](https://github.com/aliasfoxkde/FireCraft/pull/282) |
| `fix/panel-ux-improvements` | `0aafe32e5a92bfef43cdc3efd0d40892f277b524` | [#280](https://github.com/aliasfoxkde/FireCraft/pull/280) |
| `integrate/hill-climb-onto-main` | `f730d59f3bdb58d376505abbb15fbbe3e2efe79e` | [#281](https://github.com/aliasfoxkde/FireCraft/pull/281) |
| `research/inkscape-roadmap-plan-2026-12-18` | `2525128682b4dd0450ba54486d73765b35dd8b7c` | [#284](https://github.com/aliasfoxkde/FireCraft/pull/284) |

## Preserved unmatched or unmerged refs

These refs did not match an exact merged or closed PR head eligible for deletion, or have no GitHub PR record. They may contain useful work; inspect commit and file deltas before any further deletion or salvage.

| Branch | Tip | Reason retained |
|---|---|---|
| `ci/batch-17` | `56ee1bf0071de4ec80cc2888520979ef87dd9b40` | no GitHub PR record |
| `ci/dock-inspector` | `151e2fc6aa6b62a001f41d1c8821f265c1eebde4` | no GitHub PR record |
| `ci/dock-inspector-parity-doc` | `d4c1c3229477a579268df5cda66ca3502b9c2ac5` | no GitHub PR record |
| `ci/dock-inspector-rerun` | `fd432be8ec5fe8beef1cef4deb650eb5534099a4` | no GitHub PR record |
| `climb/C4.08-selective-jpeg` | `2dc221ad41ebe132babcdcbafb3e26c6653a3808` | no GitHub PR record |
| `climb/C8.04-missing-docs-campaign` | `d992a0db87e9c72bcc1f09e83e79e6df5d348754` | no GitHub PR record |
| `climb/C8.04.1-fwpng-missing-docs` | `a589c1743d0ae6060ab98dd6524843b1fa149ad6` | no GitHub PR record |
| `climb/C8.04.10-engine-missing-docs` | `a64a40610ede5675f88b2768271394947dbc8cb3` | no GitHub PR record |
| `climb/C8.04.11-scripting-missing-docs` | `b9c5078582406a9c8737f8677b91dc1a3a789566` | no GitHub PR record |
| `climb/C8.04.12-app-missing-docs` | `3341c44950a6b394707e378ed57fdec00992ac9a` | no GitHub PR record |
| `climb/C8.04.13-app-cli-missing-docs` | `98b26468a1340b09a13f793b69199b5e3c992990` | no GitHub PR record |
| `climb/C8.04.2-raster-missing-docs` | `ac6c1ce1cad4c75a70a555f9cc063da3ad5aa738` | no GitHub PR record |
| `climb/C8.04.3-vector-missing-docs` | `30e5fa5a95165bc27668d0fa2752a79921b699d3` | no GitHub PR record |
| `climb/C8.04.4-text-missing-docs` | `45c34f5dcbd8a23f54e4eada8873fa22310683d5` | no GitHub PR record |
| `climb/C8.04.5-filters-missing-docs` | `d419a5c16d4c46777e1ad1fa5821ca98fd6246a4` | no GitHub PR record |
| `climb/C8.04.6-compose-missing-docs` | `3ed29e2c329a5a7f95f100edefc13bd4955591b3` | no GitHub PR record |
| `climb/C8.04.7-doc-missing-docs` | `e3fdedb8f602487081c0b316264024e5d7b22dca` | no GitHub PR record |
| `climb/C8.04.8-io-missing-docs` | `094eae6e815316cc297158ce61a99b37734f0ff3` | no GitHub PR record |
| `climb/C8.04.9-webexport-missing-docs` | `694fca72781ac7410183cd1e2113219d24b04579` | no GitHub PR record |
| `docs/phase-0-baseline-audit` | `c08ea018728783e995ba99abf30359b7905cfa31` | closed/unmerged PR |
| `docs/web-deployment-reconciliation` | `e4b9ccd620cdf7c6aa145dc5eb58f15bef3935ad` | closed/unmerged PR |
| `feat/dev-roadmap-improvements` | `174385026a2fab1a2e4d6a1cfe05154bc0a2787f` | no GitHub PR record |
| `feat/dock-inspector-parity-matrix` | `fb3a92f9502a9f680cd1fd10ec9f4e5f82a744d7` | closed/unmerged PR |
| `feat/inspector-field-sets` | `9cec1ef21893a0db49ff973a706d44765a751f00` | no GitHub PR record |
| `feat/merge-upstream-experiment` | `e0c175fc053a006f25e645348106ae7316d1f195` | closed/unmerged PR |
| `feat/phase1-visual-polish` | `a1a1174620067d40e74771497383eb79506dd957` | no GitHub PR record |
| `feat/post-mvp-execution` | `613b822183a2584ed770d4f58d5cf67265ca29f2` | no GitHub PR record |
| `feat/release-provenance` | `c4d32035bd0ee175a963af12acb3fb02dc6a30be` | no GitHub PR record |
| `feat/wasm-cdn-deploy` | `da17ddfc7a28c11ad516a2baa8ac8177b59a01d1` | closed/unmerged PR |
| `feature/adam7-png-interlace` | `73ebe1e1e6b51131779a579150772bd3b0ecc02b` | no GitHub PR record |
| `fix/ci-shared-workspace-linearize-20261112` | `6735e85f6e2a7b793cce894a00bdcf4979b5ea81` | no GitHub PR record |
| `fix/release-deb-libc-floor` | `398a34cfcdec45832d38ca3ba703a96e0a403bb3` | closed/unmerged PR |
| `fix/time-cve-2026-25727` | `15684a0baef7d41375a1f7deb1fffb8d825ae6df` | closed/unmerged PR |
| `fix/xtask-gate-repair-2026-11-24` | `6a78399fede066d904068b403208ba5d6d27276b` | no GitHub PR record |
| `perf/wasm-accesskit-probe` | `7dba0776602a5ba0c6824760b57894ac9b02087c` | no GitHub PR record |
| `pr8-dock-inspector` | `d604d7d7a97fa96d2453ceea82c93afa0e2952fd` | no GitHub PR record |
| `prep/mask-rebase` | `0418c24bebc179d7e3e10b99e28ef359ddcb738f` | no GitHub PR record |

## Additional exact closed-PR refs deleted

These GitForge refs pointed exactly at their closed, unmerged GitHub PR head. The GitHub branch and PR were retained; only the GitForge duplicate ref was removed.

| GitForge branch | Deleted tip | Closed PR |
|---|---|---|

## Retained default ref

| Branch | Tip | Reason |
|---|---|---|
| `main` | `dd8d5ca3d88fa1469f9d1fa341fcb58abd851645` | Repository default; retained. |

## Current recheck — 2026-12-19

`git ls-remote --heads` reports 44 GitForge heads and 15 GitHub heads. GitForge has `main`, six branches that correspond to active PRs, and the 37 previously preserved unmatched/no-PR/tip-mismatched refs above. The seven open PRs and their branch relationship are:

| PR | GitHub head | GitForge head | Disposition |
|---|---|---|---|
| [#279](https://github.com/aliasfoxkde/FireCraft/pull/279) | `nightly` at `36f7c2f4` | absent | Preserve the GitHub branch/PR; latest recorded checks include coverage and formatting failures. |
| [#280](https://github.com/aliasfoxkde/FireCraft/pull/280) | `fix/panel-ux-improvements` at `99ea4f7c` | exact match | Active design/editor work; current checks are running. |
| [#281](https://github.com/aliasfoxkde/FireCraft/pull/281) | `integrate/hill-climb-onto-main` at `78d5972e` | `f730d59f` | Preserve both refs. They have 37 GitForge-only and 29 GitHub-only commits and are not fast-forward compatible. |
| [#282](https://github.com/aliasfoxkde/FireCraft/pull/282) | `fix/marketing-refresh-a11y-copy` at `13e91568` | exact match | Preserve the site work; latest recorded checks include Docker and formatting failures. |
| [#284](https://github.com/aliasfoxkde/FireCraft/pull/284) | `research/inkscape-roadmap-plan-2026-12-18` at `d5b607b9` | exact match | Stacked on #280; preserve and retarget/rebase only after dependency review. |
| [#285](https://github.com/aliasfoxkde/FireCraft/pull/285) | `feat/extension-framework-foundation-2026-12-18` at `7bc5cd0e` | exact match | Active extension framework work; preserve its worktree and branch. |
| [#286](https://github.com/aliasfoxkde/FireCraft/pull/286) | `feat/canonical-model-convergence-2026-12-19` at `05c3db25` | exact match | Stacked on #280; preserve until migration review and dependency resolution. |

No refs were deleted in this recheck. PR #279 has no GitForge mirror; PR #281's divergent tips were not force-pushed; #284's GitForge ref has since advanced to match its current PR head. Counts and status are time-specific; the cleanup totals in the scope section describe the completed 119-to-42 operation before these new active branches and PRs were created.

## Follow-up

## Inventory at lockfile repair commit `be91d284` — 2026-12-19

`git ls-remote --heads` reports 47 GitForge heads and 16 GitHub heads. There are eight open PRs and ten local worktrees after removing the temporary Docker reproduction worktree created for the lockfile investigation. No refs were deleted: the ancestry check found no non-protected, non-open, non-worktree GitForge branch fully contained in GitForge `main`, and no such GitHub branch fully contained in GitHub `main`. Unmatched and tip-mismatched refs remain preserved.

| PR | GitHub head | GitForge head | Disposition |
|---|---|---|---|
| [#288](https://github.com/aliasfoxkde/FireCraft/pull/288) | `consolidation/production-readiness-2026-12-18` at `be91d284` | same-named ref at `aeaecca8` | Preserve both divergent histories. A GitForge backup ref `fix/docker-lockfile-sync-2026-12-19` points to `be91d284` until the current PR history is integrated. |
| [#286](https://github.com/aliasfoxkde/FireCraft/pull/286) | `feat/canonical-model-convergence-2026-12-19` at `50a3276e` | exact match | Preserve active migration proposal and worktree. |
| [#285](https://github.com/aliasfoxkde/FireCraft/pull/285) | `feat/extension-framework-foundation-2026-12-18` at `3ceabbab` | exact match | Preserve active extension work and worktree. |
| [#284](https://github.com/aliasfoxkde/FireCraft/pull/284) | `research/inkscape-roadmap-plan-2026-12-18` at `09b96774` | exact match | Preserve stacked research and worktree. |
| [#282](https://github.com/aliasfoxkde/FireCraft/pull/282) | `fix/marketing-refresh-a11y-copy` at `13e91568` | exact match | Preserve site work and worktree. |
| [#281](https://github.com/aliasfoxkde/FireCraft/pull/281) | `integrate/hill-climb-onto-main` at `026a6709` | `f730d59f` | Preserve both divergent histories and the active worktree. |
| [#280](https://github.com/aliasfoxkde/FireCraft/pull/280) | `fix/panel-ux-improvements` at `b833d962` | exact match | Preserve active editor work and worktree. |
| [#279](https://github.com/aliasfoxkde/FireCraft/pull/279) | `nightly` at `56abf20d` | exact match | Preserve active nightly work and worktree. |

The GitForge `main`/GitHub `main` divergence and protected release-ref block remain as recorded above. The GitForge backup branch is an intentional additional preservation ref, not a cleanup candidate. Recheck after a PR merges or a ref owner closes its work.

Since this inventory, the PR #288 head and its GitForge backup ref both advanced to `58d5cffd` for the Node 24 Docker action update. Branch counts and dispositions are otherwise unchanged at this checkpoint.

At PR #288 head `11d17acd`, the remote counts remain 47 GitForge heads and 16 GitHub heads; the worktree count is now nine. Removed the clean, inactive `firecraft-pr288-fix` checkout after confirming its exact commits are already included in the open consolidation PR, but retained its local and GitForge branch refs. The temporary Docker reproduction checkout was also removed after its build completed. No additional remote ref deletion met the same-remote-main ancestry criterion.

- Review each preserved unmatched/unmerged ref against current source, open issue/PR records, and task ledgers.
- Extract useful commits or documents into a current PR before removing a ref.
- Keep release tags and release records as the durable release history; do not weaken the repository ruleset solely to delete historical protected branch names.
- Re-run this inventory before a later cleanup so newly opened PR refs are excluded.

## Historical recheck — 2026-12-20 (superseded below)

On the latest audit, GitForge has 47 branch refs and GitHub has 16. Eight GitHub PRs are open, and nine local worktrees remain. The GitForge `main` ancestry check finds no branch beyond `main` itself; comparing all branch tips to the 171 GitHub PR records finds no exact GitForge ref match to a merged PR head. No remote branch meets the documented preservation criteria for deletion. The current worktree is on PR #288's branch at `481b5d2068bb2ae6f7628f7762191cc65dbef68d`; its GitForge backup ref is `fix/docker-lockfile-sync-2026-12-19`. The other active PR heads, the divergent PR #281 mirror, the existing clean/dirty worktrees, and unmatched branches remain retained. This is a fresh inventory result; no remote refs or local worktrees were removed in this pass.


## Current recheck — 2026-12-20, PR #290 at `13e53c1e`

The live inventory reports 48 GitForge heads, 17 GitHub heads, one open PR (#290), and eight worktrees. The PR #290 branch points at `13e53c1e` on both remotes. Removed the clean local `/nas/Temp/worktrees/firecraft-consolidation-287` checkout after confirming its `deebbc46` HEAD is an ancestor of #290; all eight remaining worktrees map to their current branches. No remote refs were removed. The former PR #288 refs and GitForge backup refs remain preserved until #290 merges; the PR #281 mirror is still divergent, protected release refs remain, and the two research-only GitHub branches still need source-backed disposition. The merge-base check against GitForge `main` found no newly eligible remote deletion candidate. Re-run this inventory after #290 merges and before any branch deletion.
