# FireCraft consolidation audit — 2026-12-18

## Purpose and guardrails

This is the working baseline for the isolated branch `consolidation/production-readiness-2026-12-18`. It records the repository state and the evidence available at audit time so the consolidation can proceed without overwriting active agent work.

- Repository: [aliasfoxkde/FireCraft](https://github.com/aliasfoxkde/FireCraft)
- Default branch: `main`
- Audited base SHA: `532a98ef8a815b3a09e8c281ad563633ee84f303`
- Consolidation branch: [consolidation/production-readiness-2026-12-18](https://github.com/aliasfoxkde/FireCraft/tree/consolidation/production-readiness-2026-12-18)
- The consolidation branch was created from the audited `main` SHA above.

**Do not force-push or rewrite `main`, existing agent branches, release refs, or active PR heads.** No active worktree or branch may be deleted until its owner, dirty state, exact HEAD, and preservation destination have been checked. Never treat a successful mergeability flag as a substitute for tests or review.

## Executive status

This repository is not yet in a verifiable production-release state. The consolidation branch includes the main UI convergence, unique nightly governance/skills changes, dock-parity documentation, metadata-only extension foundations, research plans, selected marketing tests, and targeted editor/release/tooling fixes. The original PR #280 inline review queue is now fully dispositioned (65 of 65 threads resolved with code-specific replies). The 99-feature quality inventory and canonical document/session/command migration remain incomplete. On 2026-12-19, PR #288 head `4b4fafdcc61cfc0d79d22b83fec9e06a495ee84f` is open and mergeable, but all exact-head CI checks are still queued; no native/WASM/Docker test pass is claimed.

The correct strategy remains evidence-led: retain the untouched source branches, integrate unique changes without reverting newer work, complete the remaining architecture and quality gates, and certify one immutable candidate SHA before release.

## Current checkpoint — 2026-12-20

The preceding sections preserve the original audit baseline and must be read as a dated record, not current status. At this checkpoint, PR #288 is open on branch `consolidation/production-readiness-2026-12-18` at `91f63972be345a5b00461af20dfc1a424f7c03b2`, based on `main`. Exact-head GitHub checks are terminal: 13 passed, zero failed and three skipped. Root CI/WASM `50558776383`, Windows/macOS `50558776456`, CodeQL `50558776426`, coverage `50558776377`, Docker `50558776508`, and marketing validation `50558776468` passed. Run `50553444863` at the earlier `c485bc80` head failed because Aegis flagged a loopback URL inside a fake-browser test fixture; that fixture and its workflow step were removed.

At the cleanup tree committed as `95386e2e`, the full root `xtask ci-no-fmt` gate passed Aegis, pinned toolchain, root coverage, Clippy, tests, WASM, corpus, fuzz, reachability, audit and all remaining xtask gates. At exact pushed head `481b5d20`, GitForge `check --full` passed formatting, full-workspace Clippy and tests. At app source `c485bc80`, standalone-app strict Clippy passes; the current coverage run passes 648 library tests, 12 CLI, 5 hygiene and 10 MCP (one timing benchmark ignored), and reports 67.76% stable line coverage plus 45.74% nightly branch coverage. Release WASM built and started in Firefox 159 with real cursor/selection interactions captured. The local Aegis report covers every current finding; the hosted managed receipt remains unavailable because the scan manager rejects this worktree path. GitForge backup ref `fix/docker-lockfile-sync-2026-12-19` and the GitHub PR branch point at `91f63972`.

The v1 feature receipt validator currently accepts the receipt structure but reports all 99 features unverified. The documentation inventory likewise does not establish named owners or reviewed revisions, and 99% coverage, accessible browser E2E, Windows/macOS interactive acceptance, canonical document/session/command migration, data-preserving clipboard interchange, release provenance, and protected release eligibility remain open. No release or deployment is authorized by these results. Recheck this status after every pushed head; the authoritative live task status remains in `docs/TASKS.md` and `docs/tasks/REPOSITORY-QUALITY-TASKS.md`.


### Consolidation branch changes since the baseline

The branch has now integrated the following source histories and selected work:

- **PR #280 — UI/editor convergence:** full branch merged as a two-parent merge commit. Application, UI, panel and site changes are included. All 65 original inline review threads have since been answered and resolved; 10 Major and 25 Minor/other threads received source-specific disposition replies. The source PR remains an independent historical PR and was not merged to `main`.
- **PR #279 — nightly skills/CI:** 39 unique files and the skills index merged as a two-parent merge. This includes AStack QA, documentation, security, release and GitHub governance skills; repository policy files; the integrations registry; and Pages workflow. The conflicting older Docker, AT-10, Aegis and baseline snapshots were intentionally not overlaid.
- **PR #281 — dock parity:** its one-file CS6 parity update merged as a two-parent documentation merge after checking the claims against current UI source.
- **PR #285 — extension metadata:** manifest validator crate, authoring template, plan and root lock entry integrated selectively. This does not enable execution or provide a functioning marketplace/runtime.
- **PR #282 — marketing site:** the current integrated page/stylesheet/application is newer and more complete than the PR's older site snapshot. Its useful release-loader/catalogue test coverage was ported and adapted to the current page metadata. The old site HTML/CSS and obsolete GitHub Pages app URL were deliberately not overlaid. Docker fixes and immutable action pins from #280 address the CI configuration class of failures but require current-head CI.
- **PR #284 and independent branches:** the reference-informed roadmap, source audit, advanced SVG automation plan and image-processing extension plan are preserved in the consolidated docs. Stale copies of task/index files were not allowed to overwrite the reconciled versions.
- **ADR-0137:** the migration decision, detailed loss-aware canonical model plan and updated atomic CT ledger are included. Architecture approval remains distinct from implementation completion.

The exact source histories for #280, #279 and #281 are retained as merge parents. No contributing branch or release ref was rewritten or deleted.

### Targeted source fixes made on the integration branch

The following high-impact UI review findings were addressed in source, with regression coverage where possible:

- selection transitions now call the full selection-clear helper instead of clearing only the primary selected object;
- Shift-resizing a degenerate (zero-width or zero-height) selection no longer substitutes EPSILON and produces extreme aspect-ratio expansion;
- multi-object scale uses aggregate selection bounds and has a regression test;
- canvas rendering caches selection cardinality once per page rather than recomputing it per object; miniature inner-effect rendering skips invalid sub-pixel clamp ranges;
- the Aegis `git check-ignore --stdin` helper drains stdout concurrently while writing stdin to avoid pipe deadlock;
- taste-canvas screenshot filenames are generated independently of untrusted item IDs;
- browser and native file-picker cancellation/error paths reset pending reference-image intent;
- release stamping and verification now include standalone `app/` and `fuzz/` manifests and lockfiles; `fuzz/Cargo.lock` was brought into alignment with the current root local-crate version while preserving the fuzz driver at `0.0.0`;
- marketing release-loader and extension catalogue tests from #282 were adapted to the current site.

These source edits have not yet been compiled or run in a native/WASM test environment in this session. They must pass CI on the exact integration head before merge.

### Current integration checks

The earlier #279 nightly AT-10 failures belong to an older test snapshot. The integrated UI branch contains corrected/current tests for canvas rotation shortcuts, the mobile version switcher, shortcut-reference semantics and inline text-editor focus; that source branch previously reported 637 passed, 0 failed, 1 ignored in coverage, plus passing CLI, hygiene and MCP suites. This is useful prior evidence, not evidence for the combined integration head.

PR #287 was closed as a superseded draft; the same branch is now presented as ready-for-review PR #288 to trigger the required CI workflows. All required workflows must pass against one exact head before any merge decision.

## Branch and pull-request inventory

The following seven pull requests were open during this audit.

| PR | Head branch / SHA | Base branch / SHA | Scope | Audit disposition |
|---|---|---|---|---|
| [#279 nightly skills and CI](https://github.com/aliasfoxkde/FireCraft/pull/279) | `nightly` / `fcfe68dafb77f55e14167832e71fc70bcc794c79` | `main` / `532a98ef8a815b3a09e8c281ad563633ee84f303` | 46 files; skills, repository docs, CI/workflow and `xtask` changes | **Do not merge as-is.** App coverage run reported four failing AT-10 tests. Re-run and resolve all four on the final candidate SHA. |
| [#280 UI and editor convergence](https://github.com/aliasfoxkde/FireCraft/pull/280) | `fix/panel-ux-improvements` / `99ea4f7c29ee8863b0a1089b36e43eb6e31b3c57` | `main` / `532a98ef8a815b3a09e8c281ad563633ee84f303` | 139 files; +12,159 / -1,148 | **Primary feature candidate, not merge-cleared.** Core PR run reported passing cross-platform, CodeQL, Docker and coverage, but 61 of 65 inline review threads were unresolved at audit time. Independently verify/fix material findings and re-run checks after the fixes. |
| [#281 dock parity documentation](https://github.com/aliasfoxkde/FireCraft/pull/281) | `integrate/hill-climb-onto-main` / `78d5972ee510e242be5622fdbc79f3dfff91a5f3` | `main` / `532a98ef8a815b3a09e8c281ad563633ee84f303` | One documentation file | **Safe to consider as a narrow change only after verifying against merged UI source.** Its observed backup CI failed in the workflow-pin validator on ten mutable action references in `main`'s Docker workflow. |
| [#282 site visual refresh](https://github.com/aliasfoxkde/FireCraft/pull/282) | `fix/marketing-refresh-a11y-copy` / `13e915682c03bb68b2daa32559aa0478ef217faa` | `main` / `532a98ef8a815b3a09e8c281ad563633ee84f303` | 9 files; +2,478 / -579 | **Do not merge as-is.** Observed formatting check failed; desktop Docker image cannot find `/build/web/Cargo.toml`; web Docker image fails during the WASM Cargo build. Diagnose and verify both image contexts and the web build before merge. |
| [#284 reference-informed roadmap](https://github.com/aliasfoxkde/FireCraft/pull/284) | `research/inkscape-roadmap-plan-2026-12-18` / `49362db752722bae052cf92440cdd4213798dbe0` | `fix/panel-ux-improvements` / `f81f82ce5955af9781cf5377bfd2f8347bd810bd` | 8 files; documentation/research and a site stylesheet adjustment | **Stacked PR.** Do not retarget directly to `main` before its base work is integrated; preserve and selectively port its unique changes. |
| [#285 extension package metadata](https://github.com/aliasfoxkde/FireCraft/pull/285) | `feat/extension-framework-foundation-2026-12-18` / `7bc5cd0e345e0ce87ad392fa1adf9531d6c616d1` | `fix/panel-ux-improvements` / `8c7b140941dd9c71fe6bd720a3e43de6eb7ae60d` | 10 files; manifest validator, template and docs | **Stacked PR.** Keep metadata-only capabilities explicit; this is not an executable extension runtime or sandbox. Port after its dependencies are integrated and its Cargo tests pass. |
| [#286 canonical document model order](https://github.com/aliasfoxkde/FireCraft/pull/286) | `feat/canonical-model-convergence-2026-12-19` / `05c3db255731cfbcdb94302a9aff2132668694c4` | `fix/panel-ux-improvements` / `0fd4831d008c13ad6af4c63121e23b3624826e0e` | 4 files; ADR-0137 and model migration plan | **Stacked PR.** Review and preserve its migration order, but do not treat a plan as implementation or retarget before its common base is represented. |

### Branches without an open PR

- `feat/advanced-svg-editing-automation` (`41ffda2d...`): two commits, documentation-only; includes a 658-line SVG editing and automation plan.
- `feat/image-processing-extension` (`4eda45ba...`): three commits, documentation-only; includes a 337-line image-processing extension plan.
- `feat/canonical-model-convergence-2026-12-19`, `feat/extension-framework-foundation-2026-12-18`, `research/inkscape-roadmap-plan-2026-12-18`, `fix/panel-ux-improvements`, `nightly`, `integrate/hill-climb-onto-main`, and `fix/marketing-refresh-a11y-copy` are all active or referenced heads and must be retained until their content is reconciled.
- Five historical `release/*` refs are protected. Preserve them; do not bypass repository protections to delete them.

## Verified integration and CI risks

### 1. The active PR graph is not a flat stack

PRs #284, #285 and #286 target different commits on `fix/panel-ux-improvements`, not `main`. Their bases differ:

- #284 base: `f81f82ce5955af9781cf5377bfd2f8347bd810bd`
- #285 base: `8c7b140941dd9c71fe6bd720a3e43de6eb7ae60d`
- #286 base: `0fd4831d008c13ad6af4c63121e23b3624826e0e`

The related heads have diverged. In particular, `fix/panel-ux-improvements` and `nightly` are not sequential; each contains unique changes. Do not merge these whole branches in arbitrary order or assume one contains the other. Use exact commit ancestry and per-file diffs to identify unique work, then integrate in reviewable slices.

### 2. Historical nightly CI snapshot (superseded)

The observed coverage run for #279 reported 608 passed, 4 failed, 1 ignored on its older snapshot. The failed UI harness tests were:

- `at10_menu_bar_actions_are_wired`
- `at10_mobile_version_switcher_lists_versions_through_the_ui`
- `at10_shortcut_editor_rebinds_through_the_ui`
- `at10_typing_into_the_inline_text_editor_changes_the_object`

Those results remain a historical failure, not current proof of a regression. A source comparison against `fix/panel-ux-improvements` found that its version of `app/src/harness_tests/at10.rs` already reconciled the same test intentions:

- canvas rotation now uses the documented `Ctrl+Shift+Num9/Num7` chords and checks the shortcut documentation;
- the mobile version switcher test queries the accessible `Switch version` label rather than an exact, stale `Version` label;
- the misleading `at10_shortcut_editor_rebinds_through_the_ui` reference-dialog test is renamed to `at10_shortcut_reference_is_searchable_and_closable`, while the separate `at10_rebound_shortcut_replaces_the_default_combo` test covers actual rebinding;
- the inline text test asserts that the editor requests focus before sending text.

The UI branch's exact recorded coverage run then completed 637 passed, 0 failed and 1 ignored; its CLI (12), hygiene (5) and MCP (10) suites also passed. The corrected tests were retained while the stale failing `nightly` snapshot was not overlaid. This is prior evidence only; PR #288's exact-head tests have not completed. Do not drop coverage or skip assertions to obtain a green build.

### 3. Site PR CI has concrete packaging failures

The observed #282 workflow failures show:

- `cargo fmt --manifest-path app/Cargo.toml -- --check` reports a formatting difference in `app/src/harness_tests/at10.rs`.
- The desktop Docker build's root workspace references `web/Cargo.toml`, but the image build context does not copy that file into `/build/web/Cargo.toml`.
- The web Docker build fails during `trunk build --release`, with the underlying WASM Cargo error still requiring root-cause extraction.

The Docker workflow and Dockerfiles from the UI branch were imported to address these packaging failures. At PR #288 head `e39ea2df`, Docker run `50517421268` reproduced a separate desktop failure: Cargo's `--locked` check rejected the stale `firecraft-web` dependency list in the root `Cargo.lock` (`fwpng` remained after it was removed from `web/Cargo.toml`). The same hosted run's web image passed. Pinned-toolchain Cargo metadata regenerated the lockfile by removing only that stale entry, and `cargo build --release --locked -p app -p app-cli` passed locally at the exact source commit. That run also warned that the Docker actions were running Node 20 bundles under Node 24. Updated all four pinned Docker actions to verified Node 24 releases. At PR #288 head `9d9fd6d8`, Docker run `50523209702` passed both image builds and smoke checks: the web container reached healthy state and served the FireCraft title, and the desktop container ran `firecraft-cli --help`. Do not declare production images releasable until the remaining artifact, provenance, platform and release gates pass.

### 4. The UI PR still requires source-level review

At the initial review checkpoint PR #280 had 65 inline review threads: 4 resolved and 61 unresolved. Subsequent source inspection and integration fixed or dispositioned the reported editor, data-integrity, security, performance, taste-tooling and documentation findings. All 65 threads are now resolved, including all 10 threads classified Major. Replies point to specific fixes or corrections on the consolidation branch. Resolution of those historical threads does not replace the current integration CI gate. The main editor fixes included:

- aspect-ratio resizing for zero-width/zero-height objects and inward side-handle resizing;
- floating panel group position and draggable blank header space;
- browser reference-image decode error reporting;
- release stamping of standalone `app/` and `fuzz/` dependency constraints;
- browser screenshot path normalization;
- feedback server UTF-8 chunk handling, invalid JSON validation, feedback target identity and ordering;
- Aegis Git subprocess pipe deadlock and NUL-safe path handling;
- test writes to tracked generated reports;
- taste-canvas source-path handling, version camera restoration, multi-pointer ownership, and unmounted-piece validation;
- refinement-session UTF-8, request validation, publication identity, root confinement and global queue ordering;
- browser screenshot output path normalization.

The fixes and review dispositions are recorded in the integration history. Local build/test execution is still pending.

The PR's passing checks at an earlier checkpoint do not close these review findings or prove the final combined tree is correct.

### 5. Workflow security checks need consistent ownership

The #281 backup CI run rejected ten mutable GitHub Action tags on its older base. The SHA-pinned `.github/workflows/docker.yml` from the UI branch is now integrated. The exact current workflow and remaining repository workflows still require full current-head validation; every workflow should use immutable full-SHA references, reviewed versions and least-privilege permissions.

## Product and architecture release blockers

These are release gates, not optional feature requests.

1. **Canonical document migration and data preservation.** ADR-0137 defines the order, but the field-level inventory records lossy or unmapped fields: effects, paint and stroke options, smart-shape parameters, bitmap display bounds and tile identity, layer hierarchy/properties, slice behavior, rich text, export defaults, unknown Fireworks payloads, symbols and stable IDs. Complete the parity inventory and round-trip fixtures before changing persistent ownership.
2. **One production session and command path.** CT-31/32/52 remain open: production dispatch still uses app-local commands/session while the canonical engine bridge is test-only. The end state must route UI, CLI, MCP and other adapters through one validated command/session/transaction path; no second mutation registry.
3. **Format and persistence parity.** CT-41 remains open. Preserve FireCraft metadata and unknown Fireworks content, and prove open/edit/save/reopen across the legal corpus. Any unsupported destructive round-trip must fail safely or retain opaque data.
4. **Feature evidence.** The v1 inventory currently lists 99 features as `UNVERIFIED_NEEDS_AUDIT`. AT-10 and fail-closed receipt validation remain open. A menu item, enum variant or screenshot alone is not evidence of a working feature.
5. **Coverage and testing.** Quality notes report app line coverage around 68% and root line coverage around 80.7% on earlier exact SHAs. Those values must be remeasured on the final combined tree. Do not lower thresholds or claim 99% without a reproducible report.
6. **Accessibility and platform acceptance.** Browser E2E against the actual WASM artifact, screen-reader/navigation audit, contrast/reflow/reduced motion, native and browser acceptance, and save/recovery checks remain open.
7. **Security and provenance.** Finish parser/decompression/path-boundary and API/MCP authorization reviews, dependency/license/audit checks, Aegis disposition, SBOM/provenance coverage and release artifact validation.
8. **Clipboard and interoperability.** Editable Fireworks/FireCraft clipboard behavior, including explicit flattening and loss behavior, remains open.
9. **Documentation consistency.** The main task index still describes the two-tree architecture program as a draft while the detailed atomic ledger says ADR-0133 through ADR-0136 were approved. Resolve this contradiction and assign one live source of truth for each status.

## Safe integration sequence

1. **Preserve and baseline.** Record every branch/PR head SHA, base SHA, owner, worktree/dirty state, and exact unique commits. Keep all current branches and protected refs. Recheck the remote state before each mutation.
2. **UI integration base — integrated and reviewed.** #280 is a two-parent merge in this branch; all 65 inline review threads are answered/resolved. Exact-head native/WASM/full CI remains queued and is not yet passed.
3. **Nightly skills/governance — selectively integrated.** The 39 unique files are merged; the older failing AT-10 snapshot and conflicting code/baseline files were intentionally not overlaid. Keep nightly's branch and PR intact until the consolidated PR reaches main.
4. **Parity/site — selectively integrated.** #281 parity docs are merged. The #282 site code/tests were audited; its older layout/stylesheet are superseded by current sources, while release tests were ported. Docker/workflow fixes are included but require current-head Docker CI.
5. **Port architecture and extension work.** Preserve ADR-0137 and its migration inventory. Bring the extension manifest/schema/template as a metadata-only foundation only after the base branch and cargo graph are reconciled; keep executable extensions disabled until the canonical session/registry and capability enforcement are in production.
6. **Port independent research plans.** Preserve the advanced SVG and image-processing plans as planning documents, reconcile them with the product roadmap, and avoid implying that planned features are implemented.
7. **Complete the production foundations.** Canonical document/session/command migration, format parity, 99 feature receipts, accessibility, test coverage, security/provenance, platform and recovery acceptance, plus remaining user-visible editing defects, are still open.
8. **Release from a frozen candidate.** Freeze a commit SHA; run clean native release builds, actual WASM builds and browser E2E, cross-platform CI, full tests, Clippy/rustfmt/rustdoc, dependency/security/license gates, docs/site validation, Docker build/runtime smoke tests, file corpus round-trips, and release packaging/SBOM/provenance. Publish only after the exact candidate SHA passes.

## Definition of done

A production release is eligible only when all of the following are true on one immutable candidate SHA:

- no unexplained failing CI checks, skipped required jobs, or unresolved blocking review findings;
- native, WASM, browser, CLI and MCP workflows build and pass their acceptance suites;
- all 99 user-visible feature rows have reviewed functional evidence and visual receipts or are explicitly excluded from the release scope;
- critical document/format round trips preserve known and opaque data, with no silent truncation or conversion;
- one production document session, transaction/history path and command registry are authoritative;
- cross-platform, accessibility, security, dependency/license, artifact provenance and recovery gates have current receipts;
- documentation, release notes, package metadata, version stamping, Docker images and installation artifacts match the candidate;
- the release is reproducible from a clean checkout and its published checksums correspond to the uploaded assets.

## Current conclusion

The consolidation branch is an integration workspace, not a release candidate yet. It now includes documentation consolidation and the three-file Docker/workflow fix described above. At this checkpoint no pre-existing active PR has been merged, no agent branch has been rewritten or deleted, and no production release has been created. The immediate blockers are the PR topology, nightly's four functional failures, the site branch's formatting and Docker failures, the large unresolved UI review queue, and the uncompleted architecture/quality release gates.

## Current reconciliation — 2026-12-20, PR #290

The preceding conclusion is historical. GitHub now has one open consolidation PR: [#290](https://github.com/aliasfoxkde/FireCraft/pull/290), branch `plan/two-tree-editor-consolidation-2026-12`, based on `main`. PRs #279–#288 were closed unmerged as superseded. The active branch has modularization/CI work beyond PR #288; the active local checkout also contains one local CM-01 characterization commit (`39a3dbe4`) not yet present on the remote. At the remote head `92e797dc`, 12 checks succeeded, three were skipped, and the aggregate backup CI gate remained in progress.

The latest audited code fix cherry-picked from the former PR #288 line is `34818650`: remove the fake webhook endpoint that returned `delivered: true` after merely echoing the request. It also removes the related test UI and claims, with a regression test for 404 and OpenAPI/docs absence. On the active PR #290 source tree, strict all-target app Clippy passed, and the complete offline app tests passed: 655 library tests (one timing benchmark ignored), 12 CLI, 5 hygiene and 10 MCP. Docs links pass across 501 Markdown files. The webhook fix, local CM-01 commit, and formatting fix are pushed GitForge-first/GitHub-second through exact head `4bac0992`. GitHub has 8 successful, 0 failed, 4 pending, and 3 skipped checks at this checkpoint. App tests and strict Clippy pass locally. Aegis report found five stale counts after endpoint removal; the baseline was refreshed by removing one obsolete bearer-token URL key and updating four counts, with a follow-up report covering every finding. The active PR remains open and unreviewed. The 99 feature receipts, root 99% coverage, managed Aegis receipt, accessibility/platform acceptance, canonical migration, security/provenance, and release gates remain open. No release is eligible.

### Security follow-up — 2026-12-20

At source commit `e17b10b`, the standalone app's default and regenerated local API credentials now use 256 bits from `getrandom` with the browser WebCrypto backend. Entropy failure leaves the config revoked and empty, and native listener startup rejects an empty credential. The UI and terminal regeneration paths no longer derive tokens from clocks or fixed XOR. The full app suite passes (656 library, 12 CLI, 5 hygiene, 10 MCP; one isolated timing benchmark ignored), all-target app Clippy passes with `-D warnings`, `cargo check --release --target wasm32-unknown-unknown` passes, Aegis covers every finding, and the Markdown link check passes on 501 files. This closes only the token-generation subtask of QP-5.4; parser bounds, decompression, file roots, origins, authorization scope parity, quotas, cancellation and secret redaction remain open. The managed Aegis path allowlist, 99% coverage target, full AAA/platform evidence, release provenance and all other open canonical tasks remain unresolved. The older PR #290 hosted checks were not evidence for `e17b10b`; a fresh exact-head run is required after push.

### Live inventory — 2026-12-20, PR #290 at `13e53c1e`

The live PR query now reports one open PR (#290), with fresh exact-head checks running. Remote inventories report 48 GitForge heads and 17 GitHub heads; the local worktree list has eight entries after removing the clean `firecraft-consolidation-287` checkout, whose exact HEAD was an ancestor of #290. No remote refs were removed. The closed-PR refs remain preserved until the integration is merged, and the two independent research branches remain awaiting disposition. The PR and branch cleanup receipts are historical snapshots; the canonical task ledger contains this latest status.

### API boundary follow-up — 2026-12-20, source `446a03f`

The local HTTP server now rejects requests with a missing or duplicate Host header, duplicate Origin headers, a non-loopback authority, or an Origin that does not match its allowed loopback Host. CLI-style requests without Origin remain accepted. Focused policy tests cover matching numeric and named loopback authorities, absent Origin, missing/duplicate headers, and mismatched or attacker-controlled origins. At this source, all app tests pass (657 library, 12 CLI, 5 hygiene, 10 MCP; one isolated timing test ignored), strict standalone all-target Clippy passes, and `aegis --report` covers every finding. The reviewed fixed local-address findings are explained in the existing Aegis class note; no rule was disabled. This closes the local API Host/Origin subtask only; the rest of QP-5.4 and the other release gates remain open.

### Listener availability follow-up — 2026-12-20, source `88ddda5`

The listener now propagates failure to enable nonblocking accept and applies two-second read/write timeouts to accepted sockets. A local socket test leaves one connection idle, verifies a second connection with an invalid Host is rejected, then confirms the server resumes and serves the valid loopback docs request after the idle timeout. On this source, all app tests pass (658 library, 12 CLI, 5 hygiene, 10 MCP; one timing benchmark ignored), strict all-target Clippy passes, and Aegis reports every finding covered. This addresses listener availability only; parser framing limits, decompression, file roots, authorization parity, quotas and cancellation remain part of QP-5.4.

### Persisted credential migration — 2026-12-20, source `5055e35`

Workspace restore now recognizes the exact legacy token layouts produced by the former clock/XOR generators. It replaces those credentials with fresh secure randomness, revokes the new token, disables local API access, and reports the migration; if randomness is unavailable, it clears the old credential and keeps access revoked and disabled. User-selected tokens outside the legacy generated shapes continue to round-trip. On this source, the persistence migration test passes, the full app suite passes (659 library, 12 CLI, 5 hygiene, 10 MCP; one timing benchmark ignored), strict all-target Clippy passes, the WASM release check passes, and Aegis covers every finding. This closes the persisted-credential upgrade case; the remaining parser, file boundary, parity, quota and cancellation work stays open under QP-5.4.

### Bounded HTTP header framing — 2026-12-19, source `869ce835e4bc410c8b127e5f59acadfbe28d7b11`

The native API listener now accumulates fragmented header reads until CRLF-CRLF, rejects EOF before the terminator, and caps the header block at 8 KiB. Focused coverage exercises three-byte partial reads, incomplete EOF and oversized data; the live socket Host/Origin and idle-recovery test remains in the full suite. Validation on this source: 660 library tests passed, 1 timing benchmark ignored, 12 CLI, 5 hygiene and 10 MCP; strict all-target Clippy, the WASM release check, Markdown links (501 files) and full Aegis report passed. Initial Aegis findings from fixture-only loopback/port literals were removed from the fixture; no baseline entries or scanner rules were added or disabled. This closes HTTP header framing bounds only. Decompression, file roots, MCP/CLI scope parity, quotas, cancellation, redaction and error-surface audit remain open.

### Full root gate attempt — 2026-12-19, source `1f3edbd186ac2a6904ea3f236bcc5b856174f8f9`

The standalone app checks above pass, but the canonical `host-build-lease -- cargo run --offline -p xtask -- ci` is not green on this exact source. Aegis and pinned-toolchain checks pass. Root workspace coverage is 75.7% lines and 69.5% functions against the configured 80%/77% floors; the report also rejects an inconsistent export for `xtask/src/aegis.rs` (989 reported source lines versus 973 on disk). This needs investigation in the coverage measurement path and targeted root test work; the floor was not lowered. `gitforge check --full` refused workspace Cargo checks with exit 75 because it requires the managed queue, and `gitforge pipeline --list` returned 401 Unauthorized, so no local GitForge pipeline receipt could be obtained. On GitHub PR #290, exact head `1f3edbd186ac2a6904ea3f236bcc5b856174f8f9` has marketing validation, web Docker build, classify and fmt passed; cross-platform, coverage, CodeQL, desktop Docker, WASM and aggregate gate were still running at this observation.

### Managed coverage profile wiring — 2026-12-19, source `494e0babb1fee1fc4ce070cb12f02c2072092d1c`

The shared harness exposes a fixed `cargo-coverage` profile that invokes `scripts/coverage-gate.sh gate`, but FireCraft did not have that file. The new executable adapter calls the canonical `xtask coverage` gate offline, which measures both the root workspace and the workspace-excluded standalone app. `bash -n`, the invalid-argument exit path, `git diff --check` and Aegis passed. Submitting through the manager was attempted and rejected before job admission: its approved CWD roots do not include `/nas/Temp/repos/FireCraft`. The adapter is ready for a future admitted run; it is not a coverage receipt. The root gate's exact local result remains 75.7% lines / 69.5% functions and an impossible-export error for `xtask/src/aegis.rs` (989 reported lines, 973 on disk), recorded above. The GitHub `Rust coverage` workflow at preceding source `10a1e431` passed its standalone-app test-and-Cobertura job (660 library tests, 1 ignored; 12 CLI; 5 hygiene; 10 MCP); its separate Code Quality upload logged a non-blocking HTTP 404. That workflow does not run the root workspace coverage floor.

### Coverage wrapper pin — pending hosted confirmation

The root CI job and standalone-app coverage workflow now request `cargo-llvm-cov` 0.9.4 explicitly; the root cache key includes 0.9.4 so an older cached executable cannot satisfy the new key. The exact source has passed workflow action-SHA validation, `actionlint` with only the tool's unsupported `code-quality` permission-name check ignored, Markdown links and Aegis. The `code-quality: write` scope is required by GitHub's official coverage action and supported by GitHub Actions; no workflow permission was removed. This pin has not yet been verified by an exact-head hosted run.

### Fireworks clipboard format feasibility — 2026-12-19, source `dff64b51`

The CS6 reference confirms that Fireworks PNG source documents retain application-specific editable information, while exported PNGs contain image data only. Its clipboard section lists FreeHand, Illustrator, PNG, PICT, DIB, BMP, text, EPS and RTF among accepted inputs, but does not claim that native Fireworks object structure is serialized to the OS clipboard. FireCraft regular Copy currently retains cloned objects internally but publishes PNG/RGBA outside the app; a separate command publishes SVG text. The source-backed format boundary and recommended implementation sequence are recorded in `docs/research/FIREWORKS-CLIPBOARD-INTEROPERABILITY.md`, and the initial `.fw.png` clipboard feasibility research item is closed. Bidirectional payload capture against a real Fireworks installation, platform-specific multi-format publishing, `.fw.png` fidelity and exact-source changes remain open. Markdown link validation passes on this documentation source (502 files). The PreToolUse policy rejected local Aegis/Cargo invocation because this checkout is not admitted to the managed runner; no Aegis receipt is claimed for this commit. The change was pushed to GitForge then GitHub. Exact-head CI runs for `dff64b51` are pending/in progress at the recorded observation.

### Cargo lockfile freshness policy — 2026-12-20, pending exact-head CI

Added `scripts/check-lockfiles.sh` to resolve the root, standalone app and fuzz manifests with `cargo metadata --locked`; it fails if a workspace or its committed lockfile is missing or resolution would mutate lock state. The pinned GitHub fmt job invokes the check. The quality program now defines routine dependency review, advisory triage, duplicate-version/WASM impact review and owner/date requirements for narrow `deny.toml` exceptions; the exact `jpeg-encoder` IJG exception has a dependency-maintainer review date of 2027-03-31. `bash -n`, the full lockfile script, docs links (502 files), workflow action-SHA validation (68 references in 9 workflows), `actionlint` (with the documented unsupported `code-quality` scope warning filtered) and `git diff --check` passed. This is not yet QP-5.5 complete: exact-head CI and scheduled update automation remain to be assessed.
