# FireCraft Repository Quality Program

## Purpose

This program turns the repository-wide quality request into evidence-based, dependency-ordered work. It covers the standalone `app/` product, the separate root Cargo workspace, docs, browser delivery, native releases, and the local GitForge pipeline. It does not authorize retiring either editor tree or bypassing the owner and migration gates in the two-tree consolidation plan.

The active visual language work remains governed by [DESIGN_REFACTOR_PLAN.md](DESIGN_REFACTOR_PLAN.md). Feature behavior already has the source-backed requirements in [AUDIT-AND-ATOMIC-TASKS.md](../AUDIT-AND-ATOMIC-TASKS.md) and AT-10 evidence rules. This program coordinates those sources instead of creating a competing product roadmap.

## Audit checkpoint and honest baseline

The initial branch checkpoint is `c700293` (`feat(ui): establish FireCraft design consistency baseline`), based on `532a98ef8a815b3a09e8c281ad563633ee84f303`. The working branch has since started fixing the baseline failures listed below. Evidence is specific to this checkpoint; rerun gates after any further source change.

| Area | Observed state | Gap / decision |
|---|---|---|
| Architecture | Root workspace and standalone `app/` are independent editor implementations with separate locks and release roles. | Keep both owners explicit. Consolidation is gated by the existing audited plan; don't infer ownership from the root architecture overview. |
| App tests | Initial serialized run: 610 passed, 4 failed, 1 ignored out of 615. Failures: canvas-rotation test chord, compact version selector accessibility/query, shortcut-reference row discoverability, inline-text keyboard focus. | Fix every failure and rerun each case plus the full app suite before raising coverage. The rotation failure is a test/spec mismatch; the other three need UI/harness fixes verified at the interface. |
| Root tests | Not run in this workstream yet. | Separate root workspace, `xtask`, and browser checks must be measured. |
| Docs | `python3 scripts/check_docs.py` passed at the design checkpoint (418 Markdown files). | Link health alone is not completeness, accuracy, ownership, or freshness. Audit canonical plans, archived material, command docs and build topology. |
| Design tokens | `npx @google/design.md lint DESIGN.md`: 0 errors, one `missing-primary` warning; 10 colors, 5 type sizes, 1 radius, 7 spacing tokens. | Keep semantic accent and selection roles; document the deliberate warning or add a primary role only if the source system supports it. |
| Visual evidence | Native captures exist for workspace, menu, canvas size, floating tools, transform, and light theme. OS cursor is absent from captures; no complete WASM/browser or cross-platform matrix is recorded. | Expand captures and record exact build, viewport, platform, theme, method and known capture limits. |
| CI and security | GitHub workflows pin third-party actions to full SHAs and `ci.yml` validates pins. A local GitForge remote and CLI are configured. | No branch-scoped GitForge pipeline receipt yet. Audit release/deploy permissions, trigger coverage, cancellation, cache trust, artifacts, and required checks. |
| Aegis | CLI exists. Managed scan submission rejected this worktree because the admission service only allows canonical repository roots. | Establish an approved way to scan an exact branch commit; never run around admission policy or report an unscanned branch as clean. |
| Accessibility | App uses egui AccessKit in its headless harness; no current WCAG conformance report was found. | Inventory web-supported criteria, then combine automated and manual testing. WCAG applies to the WASM/web surface, not as a blanket claim about native OS chrome. |

This is an initial evidence snapshot, not a repository-wide pass/fail score. Work items and receipts live in the [quality task ledger](../tasks/REPOSITORY-QUALITY-TASKS.md).

## Current checkpoint — 2026-12-20 (GitHub `main` `b7dd06f7`)

This checkpoint supersedes the earlier PR #288 snapshot below. PRs #290–#295 have merged; PR #296 (native interop planning) and #297 (native-file hardening) are open. At the latest check, #296 had its docs, platform and coverage checks pass with CodeQL still running. PR #297 had format/classifier pass, its platform/coverage/WASM/CodeQL jobs running and root gate queued. The hardening pass fixes malformed markers, Bézier gradient bounds, single-stop alpha, translucent RGB serialization and PNG chunk ordering. Workspace restore, repeated-save freshness, legacy vertex limits and tile-ID collisions still need dedicated implementation/tests, and real Adobe Fireworks round-trip evidence is absent. Current remote/worktree counts and preservation decisions are in the [2026-12-20 branch inventory](../audits/BRANCH-INVENTORY-2026-12-20.md).

The design detector returned no findings for `site/index.html` or `site/` on this exact source checkout. The earlier pasted hook findings therefore remain a historical, unreproduced report; no ignore values were added. The current design plan still requires the complete shared-component, theme, accessibility and platform audit.

The docs-only GitForge `check --changed` run on quality branch `839158ec` passed formatting but refused full-workspace Clippy/tests with exit 75 because those need the managed host queue. It is not a green full check. The docs branch’s docs tests (3), Markdown link check (504 files), whitespace check and Aegis scans passed with zero findings. On the current native hardening branch, format checks and Aegis scans pass; five native regression tests produced red proofs before fixes, and the combined post-fix run reached 13 passes plus one over-tight gradient assertion. After correcting that expectation, the host-build lease repeatedly deferred on shared CPU/I/O pressure and the exact-head rerun remains required. Preserve that limit in the PR and CI receipt.

## Historical checkpoint — PR #288, 2026-12-20

PR #288 is pushed to GitForge and GitHub at `91f63972`. Exact-head GitHub checks finished with 13 passed, zero failed and three skipped: root CI/WASM `50558776383`, Windows/macOS `50558776456`, CodeQL `50558776426`, coverage `50558776377`, Docker `50558776508`, and marketing validation `50558776468`. The local root `xtask ci-no-fmt` gate passed on cleanup commit `95386e2e`, and GitForge `check --full` passed formatting, full-workspace Clippy and tests at `481b5d20`. These results do not close the larger product, architecture, accessibility, coverage or release criteria.

The standalone app source at `c485bc80` passes strict all-target Clippy and 648 library tests (one isolated timing benchmark ignored), 12 CLI, 5 hygiene and 10 MCP tests. Fresh stable coverage is 67.76% lines and 72.39% functions. Nightly branch instrumentation reports 68.46% lines, 72.27% functions and 45.74% branches. The UI coverage distribution is uneven: canvas rendering, API routes, color management, extension/notebook UI and properties are materially under-covered. Exact commands, denominators and priority modules are recorded in the [coverage receipt](../audits/COVERAGE-BASELINE-2026-12-20.md) and [QP-3](../tasks/REPOSITORY-QUALITY-TASKS.md#qp-3--test-and-coverage-program-p0).

The branch inventory currently has 47 GitForge refs, 16 GitHub refs, eight open PRs and nine local worktrees. No non-protected GitForge ref is contained in GitForge `main`, and no ref exactly matches a merged PR head; cleanup cannot safely delete the remaining refs until their unique work is reviewed or preserved elsewhere. The managed Aegis receipt and 99% coverage remain blocked/open. Native and WASM cursor screenshots verify the narrow selection/transform request; the full design baseline, all 99 visual feature receipts, platform/theme/mobile states, canonical session/command migration and document workflow are not complete. This remains a progress checkpoint, not a release candidate.

## Historical verification snapshot — checkpoint `52840ee`

Verification host: Debian 13, `x86_64-unknown-linux-gnu`; rustc 1.99.1 (LLVM 23.1.1), Cargo 1.99.1, cargo-llvm-cov 0.9.1, and Aegis 0.6.3. Installed Rust targets include x86_64 Linux, wasm32 unknown-unknown, and Windows GNU/MSVC. Installed targets are inventory only; they are not evidence that those targets passed.

- Standalone app runs passed in parallel and serial modes before the dependency migration (614 library tests each). On the current tree, one complete run passes 617 library tests, 12 CLI tests, 5 hygiene tests, 10 MCP tests and doctests; one aggregate-ignored frame timing test passes when explicitly isolated (2.57s). App formatting, all-target Clippy with `-D warnings`, whitespace checks and the Markdown link checker pass. The full suite includes the cross-layer resize regression.
- `cargo llvm-cov --offline --manifest-path app/Cargo.toml --all-targets --summary-only` passes all non-ignored app tests and reports **68.27% line coverage** (108,566 instrumented lines; 34,444 covered), **71.71% branch coverage** (3,987 branches; 1,128 missed), and 67.26% region coverage. The 99% target is not met. This is the first standalone-app denominator; root workspace coverage remains unmeasured.
- The root `cargo run -p xtask -- ci` reaches Aegis and stops. The scan reports 467 findings not covered by `.aegis-baseline.tsv` and one stale baseline key. The findings are concentrated in `docs/planning/COMMAND-REGISTRY-INVENTORY-2026-12-15.md` (262), `.aegis-baseline.tsv` (94), and `docs/reports/devlog.md` (59); the remainder include local taste tooling and changelog/fuzz material. These are **unadjudicated**, not presumed false positives. No baseline re-bless was performed.
- Aegis 0.6.3 `scan --diff` over the branch delta from the original base found 35 matches in taste tooling (19 high, 8 medium, 8 low). Source review confirmed fixed UI markup and escaped comment text for the reported HTML sinks, and loopback-only self-probing with request-host and origin validation for local-service matches. The traversal review did uncover symlink escapes in static file serving and feedback queues; canonical real-path containment now protects file serving, taste-slug metadata, feedback directories and feedback-file reads. A live local-server smoke check confirms in-root access and feedback submission succeed, while symlink-outside access is refused and writes no external file. The current checkpoint diff scan, including the latest app interaction changes, reports zero new matches. Remaining matches include non-cryptographic comment identifiers and sample-data heuristics; they remain uncovered until their exact baseline keys are individually documented and the managed gate passes. The managed `xtask` scan and its 467 uncovered findings still require full repository adjudication; the targeted scan is not a substitute.
- Aegis `--report` reproduced the 467 count. The local managed-job admission service rejects this repository because its allowlist does not contain FireCraft. `gitforge check --full` therefore formatted successfully but its workspace Clippy and tests were refused with exit 75 by the host-queue guard. The sibling-worktree layout is required for the app's independent Cargo workspace; nesting it inside the original checkout makes Cargo treat `app/` as part of the wrong workspace.
- `python3 scripts/validate_workflow_pins.py .github/workflows` initially found ten mutable references in `.github/workflows/docker.yml`. They have now been pinned to the release SHAs for checkout v4.2.2, setup-buildx v3.12.0, login v3.6.0, metadata v5.7.0, and build-push v5.4.0. The validator then passed all 68 action references across nine workflows. These release tags and commit SHAs were checked against the upstream repositories.
- The standalone app's first `cargo deny check all` identified wildcard internal path dependencies, direct use of unmaintained `ttf-parser`, and an IJG attribution/license requirement from `jpeg-encoder`. All internal path dependencies now carry their matching workspace version. Text outline conversion now uses maintained `skrifa`. After adding a crate-and-version scoped IJG exception, root notice, and native package inclusion, `cargo deny check all` passes advisories, bans, licenses, and sources. It still reports duplicate-version warnings that need ownership and compatibility review. The updated public-API outline implementation passes its two focused outline tests and the full app test suite.

The focused UI changes are validated. The repository-wide quality program remains open: the Aegis findings require adjudication, root gates require an approved queue route, and app coverage is well below the stated target.

## Verification update — pushed checkpoint `511753e9`

All results below are for feature branch `fix/panel-ux-improvements` at exact source SHA `511753e9c7dd8c763cad355a21b372022a9b7c20`, unless called historical or in progress. Host: Debian 13, x86_64 Linux; rustc/Cargo 1.99.1. The branch is pushed to GitForge and GitHub. This is a working checkpoint, not a release candidate.

- `cargo fmt --all -- --check` and `cargo fmt --manifest-path app/Cargo.toml --all -- --check` pass. App all-target Clippy passes with `-D warnings` through `host-build-lease`.
- `cargo test --offline --manifest-path app/Cargo.toml` passes 636 library tests, 12 CLI tests, 5 hygiene tests, 10 MCP tests and doctests; one timing benchmark is ignored in the aggregate and remains an explicit isolated run. The full library suite took 103.78 seconds on this shared host.
- `target/debug/xtask aegis` passes: the content-keyed baseline covers every finding. The managed Aegis job still cannot run because the approved queue rejects the canonical FireCraft path; see QP-0.4. All 35 newly reported occurrences were reviewed before the baseline update, and each rule remains enabled.
- `python3 scripts/check_docs.py` passes for 431 Markdown files; `node --test tests/site-release-loader.test.mjs` passes all 6 tests. `actionlint .github/workflows/docker.yml`, `python3 scripts/validate_workflow_pins.py .github/workflows` (68 full-SHA action references), and `python3 scripts/validate_gitforge_pipeline.py .gitforge.yml` pass.
- Local `gitforge check --fast` formats successfully, then returns exit 75 when its managed host queue rejects workspace Clippy/tests. `gitforge pipeline --list` returns 401 because this host has no GitForge CLI login; only the offline pipeline structure was verified locally.
- GitHub coverage run `50382471700` passes and stores `rust-cobertura`; the exact artifact reports 44,076 of 64,870 app lines covered (67.95%). Cobertura does not include branch counters. GitHub Code Quality ingestion gets an HTTP 404, but the workflow treats upload as optional and preserves the artifact. The 99% target remains open.
- GitHub cross-platform run `50382471800` and Docker run `50382471871` completed successfully. Backup CI run `50382471693` still fails in `xtask ci-no-fmt`: root function coverage measured 76.6%, narrowly below the enforced 76.7% floor, while line coverage passed at 80.6% against 80%. This is a real gate failure; coverage thresholds are unchanged. Focused behavioral tests for web-golden normalization and status-report generation have been added locally and await host-build admission and measured confirmation.
- Build-matched transform screenshots remain open for this exact SHA. Existing pointer evidence is from ancestor `e21286f7`; visual assets from earlier refinement waves are not represented as current-build proof. An attempted capture revealed the shared target binary was stale (it embeds a deleted worktree path); it was discarded. Rebuild and recapture remain open.
- The design detector's last committed-site scan had zero findings after fixing the site issues, with one file-scoped `cramped-padding` suppression for the full-bleed page whose content is inset by 24px. The installed Impeccable binary does not implement the skill-documented `audit` command; the earlier successful detector scan and its narrow suppression remain the available evidence. `DESIGN.md` still has the separately documented `missing-primary` lint warning; no primary token was invented without source evidence.

## Subsequent checkpoint — `69de90cd`

This commit adds behavior assertions for production HTML/CSS normalization in `xtask::webgolden` and generated parity/scorecard reports in `xtask::status`. Together these exercise six previously uncovered production functions to address the CI function-coverage miss without changing its 76.7% floor. `cargo fmt --all -- --check`, docs link check (431 files), site Node tests (6/6), actionlint, action pin validation, GitForge pipeline validation, `git diff --check`, and `target/debug/xtask aegis --report` pass on the pending tree. Root test execution was submitted through `host-build-lease` but has not acquired admission because other workspace compilers and host pressure remain active; local test and coverage success are not claimed. GitHub backup run `50387208318` is running against this commit and is the next measurement. The stale GitForge `release/0.3.0` branch was deleted; GitHub rejects deletion of the three merged historical release refs under `GH013`, now tracked in QP-4.5.

## Subsequent checkpoint — `fbb88a6c`

The corrected focused root tests pass locally through the host lease: 179 `xtask` unit tests, 2 perf self-exec integration tests and 9 release-workflow integration tests; one benchmark is ignored by its explicit timing policy. The normalization assertions now match the existing HTML token stream and generated heading capitalization. A fresh app binary was built in `target/exact-capture` from this source tree; the pointer-transform screenshot was recaptured and visually reviewed at 1360×860. `scripts/gui-shot.sh` now accepts an explicit `FIRECRAFT_BIN`, preventing stale shared-target binaries from being used silently; `bash -n` and a real capture pass. The receipt records that this static image cannot verify cursor or hover appearance; the handle geometry has a named regression test, and cursor/platform checks remain open. The app Code coverage run and Docker pass; CodeQL also passes. Root coverage in run `50388917895` passes on rustc 1.99.1 at 80.7% lines and 76.8% functions across 187 files (3 files / 6,758 lines excluded); full CI then failed at strict Clippy because the added status test used forbidden `expect()` calls. The test now returns errors without `expect()`; focused xtask Clippy and all 179 + 2 + 9 tests pass locally. A full gate rerun is required. The cross-platform run's Windows leg passed; macOS was canceled once and its rerun is queued. The review preview deployed successfully. The latest GitHub release is published `v0.4.5`; no draft release is present, and no new release is cut from this feature branch. The branch audit found five merged GitHub `release/*` refs; all five deletions are denied by `GH013` rules and are tracked in QP-4.5.

## Follow-up to `fbb88a6c` — corrected locally, awaiting push

Replaced the test's `expect()` calls with `Result` propagation and contextual I/O errors. `cargo clippy -p xtask --all-targets -- -D warnings` and `cargo test -p xtask` now pass locally; the latter reports 179 unit tests, 2 perf self-exec tests and 9 release-workflow tests passing, with one ignored timing benchmark. Docs links, Aegis, formatting, shell syntax, screenshot receipt JSON and diff checks pass on this tree. The published `fbb88a6c` run remains red because it predates this lint correction; the next pushed commit needs a fresh full CI receipt. The cross-platform rerun for `fbb88a6c` is still waiting on macOS, with Windows running.

## Quality targets and measurement rules

1. **Tested behavior:** at least 99% of applicable rows in the active feature inventory have a current, named functional test or an approved, explicit blocker. Each test must exercise the production interface or adapter used by the feature. AT-10 still requires build-matched screenshot evidence for visual claims.
2. **Code coverage:** independently measure line and branch coverage for root workspace production Rust and `app/` production Rust. Work toward at least 99% line coverage for in-scope code. Publish denominators, excluded generated/platform-specific code and uncovered lines; no broad exclusions or inflated denominators. Branch coverage is reported and improved, not silently represented by line coverage.
3. **Documentation coverage:** 100% of active public workflows, commands, file formats, integration surfaces, build/release paths, security-sensitive settings, and architectural owners must map to a maintained canonical document and a source/test owner. Track that matrix; Markdown link success is a separate gate.
4. **Accessibility:** target WCAG 2.1 AAA as requested where the web surface can meaningfully conform, while using WCAG 2.2 as the forward-looking audit baseline because W3C recommends the latest version. Record criterion IDs, applicability, automated/manual method, and evidence; don't claim blanket AAA from a contrast script. Preserve keyboard, screen-reader, zoom/reflow, focus, reduced-motion, and non-color cues.
5. **CI:** every merge candidate gets formatting, strict lints, tests, docs checks, dependency/security checks, WASM compile/smoke, and evidence-required UI tests. Release/deploy jobs require their own protected conditions and exact-source artifact receipts.
6. **No false-green policy:** baseline failures remain visible until fixed or a verified, scoped reason is recorded. Do not lower thresholds, skip tests, loosen linting, or relabel incomplete behavior to obtain green CI.

## Phased execution

Phases are ordered by dependency. The current task ledger marks individual acceptance checks. A phase closes only when its exit evidence is recorded, not when its code lands.

### Phase 0 — Baseline and governance

Preserve user changes; pin the branch, commit, both repository trees and all tool versions. Maintain starting and ending pushed checkpoints. Verify GitForge and GitHub remote state. Run Aegis through approved admission, record unavailable gates precisely, and never treat a failed admission as a clean scan. Establish a single evidence directory policy: committed receipts for durable evidence, ignored scratch captures for local comparison.

**Exit:** clean, attributable starting checkpoint; tree ownership recorded; approved scan route and exact baseline gate results documented.

### Phase 1 — Remove current red gates

Fix the four app test failures found at `c700293`; rerun the four isolated tests, all app tests (parallel and serial if ordering differs), and Clippy. Then run root formatting, `xtask ci`, GitForge fast/full checks, docs checks, and Aegis. Repair pre-existing defects rather than excluding them. Investigate hangs, ignored tests, warnings and nondeterminism.

**Exit:** app and root baseline gates pass; every remaining ignored test has an owner, reason and activation condition; no untriaged known failure.

### Phase 2 — Repository and documentation audit

Inventory active Markdown, architecture decisions, issue ledgers, workflow references, examples, scripts, manifests, and generated/archived docs. Resolve contradictions across `AGENTS.md`, `docs/TASKS.md`, `docs/README.md`, architecture and release plans. Verify source-backed claims against both trees. Repair malformed Markdown, stale paths, duplicate instructions, unowned plans and unsupported completeness claims. Keep historical audit snapshots immutable where their exact-SHA provenance matters; add a current correction instead of rewriting history.

**Exit:** every active document has an owner, purpose, source links and review trigger; link check and markdownlint pass; the documentation coverage matrix is complete.

### Phase 3 — Coverage instrumentation and test design

Generate separate llvm-cov reports for root workspace and standalone app. Establish line/branch baselines and identify untested production modules. Map the feature inventory to unit, property/fuzz, integration, UI harness, browser E2E and visual screenshot tests. Add meaningful tests at module interfaces, not tests that merely execute lines. Add mutation testing to validate that high-value assertions detect behavior changes. Ratchet coverage by crate/module until the stated line target is reached without broad exclusions.

**Exit:** reproducible reports, exact denominator and exclusion rationale, inventory-to-test matrix, threshold ratchet in CI, and no unowned uncovered high-risk behavior.

### Phase 4 — CI/CD and supply-chain audit

Audit GitHub Actions and local GitForge as one release system: triggers, required checks, toolchain/lockfile reproducibility, least-privilege tokens, pinned actions, untrusted PR paths, cache keys and trust, artifacts/SBOM provenance, concurrency/cancellation, runner labels and timeouts. Run each applicable pipeline locally with GitForge and compare outputs/receipts with Actions. Add matrix coverage for native Linux/Windows/macOS and `wasm32-unknown-unknown`; test deploy workflows from protected refs only. Do not run production deploys from this feature branch.

**Exit:** documented gate map with owners, branch-protection check names, local and GitHub results, security review and a rollback path for each deploy target.

### Phase 5 — Strict Rust, dependency and security quality

Audit workspace and app manifests for consistent `unsafe_code = "forbid"`, panic/unwrap policy, rustdoc warnings, Clippy groups, formatting, MSRV and feature combinations. Run `cargo deny`, `cargo audit`, `cargo machete`, license/source checks and Aegis; classify findings before remediation. Enable stricter lint groups incrementally with narrowly scoped documented exceptions. Check WASM-specific dependency leakage and feature flags. Review parsers, decompression, filesystem scope, HTTP/API auth, CLI/MCP parity, resource quotas, logging redaction and clean-room provenance.

**Exit:** all configured security/dependency/lint checks pass; exceptions are minimal, owned and expiring; no unresolved critical/high finding or unsupported security claim.

### Dependency update and lockfile policy

The root, standalone `app/`, and `fuzz/` Cargo trees are independent dependency graphs and each must retain its committed `Cargo.lock`. CI runs `scripts/check-lockfiles.sh`, which asks Cargo to resolve each manifest with `--locked`; dependency changes that require an unreviewed lockfile edit fail. Dependency updates should be proposed together with their lockfile changes, upstream maintenance/license/advisory review, duplicate-version and WASM-feature impact, and applicable test results. Review routine updates at least quarterly and security advisories as they are triaged; use narrow updates when they reduce churn and do not prevent a required compatible security fix. Every accepted `deny.toml` exception must name the exact crate/version/scope, state the reason, identify the reviewing role, and carry a review-by date. At that date, remove or revalidate it based on current evidence; do not extend dates automatically.

### Phase 6 — Web accessibility, responsive UI and visual system

Complete the design plan's missing baseline and before/after evidence. Audit every shared chrome, tool, menu, dock, inspector, form, dialog, popup, selection and focus state in light/dark/system/custom themes and desktop/mobile widths. Use semantic AccessKit labels and keyboard behavior; measure text/non-text contrast and focus visibility; manually check screen-reader flow, zoom/reflow, pointer target sizing, color-only meaning and reduced motion. Use browser automation for WASM and compare screenshots at identical dimensions. Keep the Fireworks editor density and do not broaden this phase into product redesign.

**Exit:** WCAG applicability/criterion matrix reviewed, all applicable critical paths pass automated and manual checks, screenshots match current build receipts, no clipping/keyboard trap, and remaining exceptions have explicit rationale.

### Phase 7 — E2E and platform confidence

Build and exercise native app, CLI, MCP, WebOS host bridge, WASM browser, install packages and import/export paths. Cover open/edit/undo/save/export/reopen, clipboard fallback, malformed inputs, cancellation, auth and permission boundaries, large documents, offline behavior and theme/workspace persistence. Use real browsers/platform runners; simulated adapters are allowed only for isolated unit boundaries and must not be presented as E2E. Add Windows, macOS, Linux, Chromium and mobile viewport receipts where the feature claims support.

**Exit:** required end-to-end suite passes on the supported matrix; each skipped target is a documented external blocker, not a green substitute.

### Phase 8 — Architecture and repository structure

Execute the audited two-tree ownership decision and `APP-SOURCE-MODULARIZATION-PLAN` as their own gated work. Prioritize cohesive responsibilities with observable interfaces and deletion tests; preserve document/session/command ownership, format fidelity and GUI/CLI/MCP parity. Remove duplicate code/docs only after callers and receipts have migrated. Clean generated, stale, orphaned and ignored build material only after provenance and user data are checked. Do not split crates or add framework layers for line-count aesthetics.

**Exit:** each structural change improves locality/leverage, passes layer and interface tests, preserves both release paths until migration gates pass, and leaves no undocumented owner.

### Phase 9 — Product follow-ups and extension architecture

After quality gates stabilize, handle editor requests in the follow-up ledger: multi-select/group transforms, bounds and point affordances, Layers selection feedback, editable Fireworks clipboard exchange, floating toolbar reset. For optional extensions, design capability manifests, disabled-by-default lifecycle, permission/consent/revocation, version/dependency policy, offline bundled packages, screenshots, compatibility and rollback before implementing marketplace UI. Keep Intelligence, Terminal, Debugging, Notebook, Rich Text/Document Editor, Sculta and Blender isolated behind documented operations and least privilege.

**Exit:** each capability has an accepted workflow/spec, security review, test matrix, opt-in boundary and staged implementation tasks; no extension is enabled by default.

### Phase 10 — Release readiness and deploy

Reconcile release board, version, changelog, compatibility, source/tag, SBOM, native packages, WASM bundle, docs and screenshots. Run GitForge full pipeline and GitHub required checks on the exact release commit. Create a release only from a verified protected tag and deploy only after the applicable CI environment and rollback check pass. This feature branch is not a release candidate by itself.

**Exit:** exact-SHA build/release/deploy receipts, clean signed/protected provenance where configured, successful smoke test of deployed URLs and verified rollback instructions.

## Research basis

- GitHub recommends explicit least-privilege workflow permissions and pinning third-party Actions to full commit SHAs: [GitHub Actions security hardening](https://docs.github.com/en/code-security/tutorials/secure-your-organization/protect-against-threats) and [secure use reference](https://docs.github.com/en/actions/reference/security/secure-use).
- W3C recommends using the latest WCAG version; 2.2 is the current Recommendation and preserves 2.1 criteria while adding criteria: [WCAG 2.2](https://www.w3.org/TR/WCAG22/) and [WCAG overview](https://www.w3.org/WAI/standards-guidelines/wcag/).
- The upstream [egui CI workflow](https://github.com/emilk/egui/blob/main/.github/workflows/rust.yml) demonstrates separate formatting, lint, rustdoc, feature-configuration and WASM checks. Reuse the verification pattern, not its exact matrix or action pins.
- Cargo's default test target set includes unit, binary, integration, example build and library doctests; the two FireCraft trees still need separate invocations and reports: [Cargo test target selection](https://doc.rust-lang.org/cargo/commands/cargo-test.html#target-selection).

## Change and release policy

Use small conventional commits, push GitForge before `origin`, and keep this ledger current in each checkpoint. A task is complete only with code/doc diff, relevant test and lint output, and updated task state. Pushes are authorized for this task. Do not merge the branch or create a release from it unless its phase gates and repository release controls allow that operation.

## Verification update — 2026-12-19, `22d5e900`

The current feature branch is pushed to GitForge and GitHub at `22d5e900`. This is a progress checkpoint, not a release candidate. The app quality measurement was freshly collected against unchanged app source `ae9b4a11`: 69.73% line coverage (56,366/80,844), 72.19% branch coverage (3,043/4,215), and 68.49% function coverage (45,022/65,738). Therefore the 99% goal remains materially open. The app suite (638 passed, 1 ignored), strict all-target Clippy, WASM library check, release WASM build and Firefox cursor/readiness screenshots have evidence at that app source SHA. Site Node tests and three Firefox site screenshots are tied to `262d583b`.

At the current PR head, all six GitHub checks are queued: cross-platform `50459751415`, coverage `50459751432`, CodeQL `50459751374`, marketing preview `50459751403`, Docker `50459751422`, and backup CI `50459751495`. No result is inferred from queued status. GitForge formatting passes locally, but its managed host queue refuses full root Clippy/tests with exit 75, and GitForge pipeline inspection returns 401 because this checkout has no CLI login. Those access/queue blockers remain open under QP-4.2. The site design and screenshot review in QP-6.6 is complete; editor-wide accessibility, native/mobile matrix and interactive component catalog remain open.

The remaining work is still broad and is tracked in the atomic ledgers: all 99 feature receipts in AT-10, the 99% coverage and root workspace gates, exact-head PR reconciliation and safe ref cleanup, criterion-level WCAG 2.1 AAA / applicable 2.2 assessment, cross-platform E2E, two-tree architecture decisions, editor transform/clipboard/tool-bar follow-ups, and the optional extension architecture. No feature or quality phase is marked complete based on a plan alone.
