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

This repository is not yet in a verifiable production-release state. The open work contains valuable product, design, research, and architecture changes, but multiple branches have diverged or are stacked on different historical snapshots. Several current CI runs fail, the UI convergence PR has a large unresolved review queue, architecture migration is still incomplete, and the 99-feature quality inventory has not been audited to completion.

The correct strategy is a controlled, evidence-led integration. First preserve all work, then establish a canonical integration base, selectively integrate independent commits, repair CI and correctness failures, complete the document/session/command migration without data loss, and only then run release acceptance.


### Consolidation branch changes made after the baseline snapshot

The integration branch now also contains a narrow, independently reviewed infrastructure slice copied from the UI branch's tested Docker configuration:

- `.github/workflows/docker.yml` — full-SHA GitHub Action pins and stable `sha-` metadata tags.
- `Dockerfile.desktop` — copies the root workspace's `web/` and `assets/` inputs into the build stage, fixing the missing `/build/web/Cargo.toml` workspace member observed in #282.
- `Dockerfile.web` — copies `assets/` and installs the lock-matched `wasm-bindgen-cli` version from Cargo sources before invoking Trunk, avoiding the independent GitHub release-asset download path.

These exact source files are present on `fix/panel-ux-improvements` at the time of audit. The UI PR's observed Docker workflow completed successfully on its then-current head. That is supporting evidence for the source configuration, not a substitute for rerunning Docker on the consolidation branch after the port. The branch's latest CI result must be checked before merging.

The branch also preserves ADR-0137, the canonical document migration plan and updated CT task ledger, plus the advanced SVG and image-processing plans. The main task index was reconciled to state that architecture decisions are approved while implementation remains open, and to remove the stale numbered open-issues list after a live repository issue search returned no open issues.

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

### 2. Nightly CI has functional failures

The observed coverage run for #279 reported 608 passed, 4 failed, 1 ignored. The failed UI harness tests were:

- `at10_menu_bar_actions_are_wired`
- `at10_mobile_version_switcher_lists_versions_through_the_ui`
- `at10_shortcut_editor_rebinds_through_the_ui`
- `at10_typing_into_the_inline_text_editor_changes_the_object`

These are test failures, not a green signal. A source comparison against `fix/panel-ux-improvements` found that its version of `app/src/harness_tests/at10.rs` already reconciles the same tests:

- canvas rotation now uses the documented `Ctrl+Shift+Num9/Num7` chords and checks the shortcut documentation;
- the mobile version switcher test queries the accessible `Switch version` label rather than an exact, stale `Version` label;
- the misleading `at10_shortcut_editor_rebinds_through_the_ui` reference-dialog test is renamed to `at10_shortcut_reference_is_searchable_and_closable`, while the separate `at10_rebound_shortcut_replaces_the_default_combo` test covers actual rebinding;
- the inline text test asserts that the editor requests focus before sending text.

The UI branch's exact recorded coverage run then completed 637 passed, 0 failed and 1 ignored; its CLI (12), hygiene (5) and MCP (10) suites also passed. This is strong evidence that the old nightly test snapshot is stale relative to the UI branch, not proof that the final combined tree is green. During integration, keep the corrected UI-branch tests, preserve any genuinely unique nightly tests, and rerun the full suite on the combined SHA. Do not drop coverage or skip assertions to obtain a green build.

### 3. Site PR CI has concrete packaging failures

The observed #282 workflow failures show:

- `cargo fmt --manifest-path app/Cargo.toml -- --check` reports a formatting difference in `app/src/harness_tests/at10.rs`.
- The desktop Docker build's root workspace references `web/Cargo.toml`, but the image build context does not copy that file into `/build/web/Cargo.toml`.
- The web Docker build fails during `trunk build --release`, with the underlying WASM Cargo error still requiring root-cause extraction.

Do not declare Docker images releasable until both images build from a clean checkout and are smoke-tested as actual containers.

### 4. The UI PR still requires source-level review

At audit time PR #280 had 65 inline review threads: 4 resolved and 61 unresolved (10 unresolved Major, 51 unresolved Minor). These comments are review leads, not automatically accepted defects. Source inspection confirmed several of the high-impact patterns in the branch; all must be checked and covered with regression tests or explicitly dispositioned before merge. The unresolved Major findings include:

- aspect-ratio resizing for zero-width/zero-height objects and inward side-handle resizing;
- floating panel group position and draggable blank header space;
- browser reference-image decode error reporting;
- release stamping of standalone `app/` and `fuzz/` dependency constraints;
- browser screenshot path normalization;
- feedback server UTF-8 chunk handling, invalid JSON validation, feedback target identity and ordering;
- Aegis Git subprocess pipe deadlock and NUL-safe path handling;
- tests that overwrite tracked generated reports instead of testing in a temporary directory.

Other unresolved Major findings include a missing marketing-page test update, a formatting error, an unsafe miniature-scale effect clamp, a cancelled reference-picker state leak, and render-time repeated selection-count work. A local-tools security finding also flags screenshot output path traversal in the taste measurement script. Confirm exploitability and intended contracts before making changes; do not dismiss the finding solely because it is a developer tool.

The PR's passing checks at an earlier checkpoint do not close these review findings or prove the final combined tree is correct.

### 5. Workflow security checks need consistent ownership

The #281 backup CI run rejected ten mutable GitHub Action tags in `.github/workflows/docker.yml` on its base. Other recent task notes claim all action references were SHA-pinned on a later branch. Reconcile the actual current file and exact head before treating either statement as current. Every workflow should use immutable full-SHA references with reviewed versions and least-privilege permissions.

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
2. **Establish the UI integration base.** Review #280 at the exact candidate SHA, independently verify the outstanding high-risk comments, fix regression tests, and rerun all checks. Avoid mixing research plans, marketing changes, or extension runtime scope into this large code PR.
3. **Reconcile the nightly branch.** Compare unique files/commits against the UI base. Port workflow, AStack skill, audit, and `xtask` improvements in small commits; fix the four failing tests first. Do not blanket-merge the divergent nightly branch.
4. **Integrate documentation and site work.** Bring #281 parity wording into alignment with actual merged behavior. Repair #282 formatting and both Docker build contexts before moving its site changes into the candidate.
5. **Port architecture and extension work.** Preserve ADR-0137 and its migration inventory. Bring the extension manifest/schema/template as a metadata-only foundation only after the base branch and cargo graph are reconciled; keep executable extensions disabled until the canonical session/registry and capability enforcement are in production.
6. **Port independent research plans.** Preserve the advanced SVG and image-processing plans as planning documents, reconcile them with the product roadmap, and avoid implying that planned features are implemented.
7. **Complete the production foundations.** Close document parity, command/session migration, format parity, 99 feature receipts, accessibility, test coverage, security/provenance, platform and recovery acceptance, plus the outstanding user-visible editing defects.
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
