# Repository Quality Task Ledger

Plan of record: [Repository Quality Program](../planning/REPOSITORY_QUALITY_PROGRAM.md). Keep statuses and receipts current. A task closes only when its acceptance evidence exists. Existing domain work remains owned by the linked task ledgers; this list coordinates quality gates and does not duplicate their implementation details.

Status: `[ ]` open, `[~]` in progress, `[x]` complete, `[!]` blocked. `P0` blocks reliable progress, `P1` is required before declaring high confidence, `P2` is staged product/structure work. Do not claim a phase complete while a required task is open.

## QP-0 — Baseline and governance

- [x] QP-0.1 Preserve the existing checkout and create a dedicated worktree/branch from exact base SHA `532a98ef8a815b3a09e8c281ad563633ee84f303`.
- [x] QP-0.2 Commit initial design work as `c700293` and push `work/ui-craft-consistency` to GitForge, then GitHub `origin`.
- [x] QP-0.3 Record the initial app result: 610 passed, 4 failed, 1 ignored; preserve the four failures as tasks, not exclusions.
- [!] QP-0.4 Obtain an Aegis managed scan receipt for this exact branch commit. The approved manager exposes a FireCraft scan profile but its path allowlist rejects `/nas/Temp/repos/FireCraft`; a submission returned the explicit allowlist error. Exact-checkout `target/debug/xtask aegis --report` reviewed 35 uncovered findings, all false positives (escaped dynamic comments, constant SVG/HTML, DOM selectors, loopback-only probes, local UI IDs, geometry and fixture values); `aegis --bless` recorded the reviewed keys while keeping every pattern enabled. `cargo run -p xtask -- ci` at `b46efacc` and GitHub Actions run `50090388220` at `4be546e4` reproduced 467 older findings outside the baseline and one stale key; those historic findings were not re-blessed in this pass. Targeted review found and fixed a symlink-outside static-file read in the taste server. The whole-repo managed receipt remains open; no policy bypass was attempted.
- [~] QP-0.5 Record exact toolchain, host/target, repository revision and command output for every gate in a durable verification receipt. The current Linux host, Rust/Cargo, llvm-cov, Aegis and target inventory are recorded in the plan; add receipts as remaining gates run. On `511753e9`, GitHub coverage run `50382471700` executed the app suite (636 passed, 1 ignored), CLI (12), hygiene (5) and MCP (10), and uploaded a 7.5 MiB Cobertura artifact: 44,076/64,870 lines (67.95%). GitHub Code Quality ingestion returned a non-blocking HTTP 404; the artifact is preserved. This remains far below 99%.

## QP-1 — Remove baseline red gates (P0)

- [x] QP-1.1 Correct the AT-10 canvas rotation input to the supported Ctrl+Shift+Num9 chord; add the canvas clockwise/counterclockwise chords to `docs/SHORTCUTS.md`; isolated test passed.
- [x] QP-1.2 Give the compact version selector an explicit `Version v…` accessibility label and base compaction on viewport width; isolated 800px test passed.
- [x] QP-1.3 Expose searchable shortcut-reference rows to AccessKit; isolated `at10_shortcut_reference_is_searchable_and_closable` passes.
- [x] QP-1.4 Mark the AT-10 headless viewport focused and retain inline text focus after click release; the isolated text-entry test passes and asserts focus plus persisted input.
- [x] QP-1.5 Four isolated baseline cases pass; current app run passes 626 library tests, 12 CLI, 5 hygiene, 10 MCP, and doctests. The single ignored benchmark is explicitly isolated and passes (2.57s); it is ignored in aggregate runs because concurrent tests distort frame timing.
- [x] QP-1.6 App fmt and all-target Clippy (`-D warnings`) pass on the current tree; hygiene, CLI and MCP pass in the current full suite. The ignored benchmark has an isolation reason and an explicit passing run.
- [!] QP-1.7 Run root workspace `cargo run -p xtask -- ci`, docs checks, GitForge `check --full`, and Aegis; repair pre-existing failures without weakening gates. At `b46efacc`, docs checks and formatting pass; `xtask ci` stops at its failing Aegis gate. GitForge `check --full` reports zero changed files, passes formatting, then refuses root Clippy/test stages (exit 75) under the managed host queue policy for this worktree. GitHub Actions on `4be546e4` passes change classification and action pin checks but its docs Aegis step fails on the same baseline. No policy bypass was attempted.

## QP-2 — Documentation and repository audit (P0)

- [ ] QP-2.1 Inventory all active docs, owners, last-reviewed source revisions, authoritative status and inbound links; distinguish immutable historical audits from live guidance.
- [~] QP-2.2 Reconcile `AGENTS.md`, `docs/TASKS.md`, `docs/README.md`, root `docs/architecture.md`, two-tree audit/consolidation docs and app modularization plan. Corrected task-ledger ownership/index wording; the two-tree source and release docs still need a full cross-check.
- [ ] QP-2.3 Audit every active plan/ledger for stale status, invalid paths, malformed Markdown, contradictory commands, unowned tasks and claims unsupported by source or CI.
- [ ] QP-2.4 Map all public user workflows, CLI flags, MCP tools, file formats, environment variables, security settings and release procedures to canonical docs and source/tests.
- [ ] QP-2.5 Add and run Markdown lint, link checking, spelling/terminology and docs coverage-matrix checks; fix findings or track narrowly owned exceptions.
- [ ] QP-2.6 Remove or archive duplicate/stale docs only after preserving unique decisions and task history; update the docs map and inbound links.

## QP-3 — Test and coverage program (P0)

- [~] QP-3.1 Generate reproducible separate line/branch reports for root workspace, standalone app, and relevant `xtask`/script code. Record exact source denominator and exclusions. App baseline: 68.27% line, 71.71% branch, 67.26% region coverage (108,566 lines; 3,987 branches). First root CI baseline on `fbb88a6c` (rustc 1.99.1): 80.7% lines, 76.8% functions, 187 files measured from 83 profiles; 3 files / 6,758 lines excluded by the existing reviewed scope. Region coverage was reported as 0.0% and is not a gate; a separate root branch report and script coverage remain open.
- [ ] QP-3.2 Map the active feature inventory to named unit/property/fuzz/integration/UI/E2E/visual tests; target at least 99% of applicable feature rows with current tests or explicit blocked status.
- [ ] QP-3.3 Identify high-risk untested interfaces: codecs/imports, transactions/undo, multi-document/session authority, clipboard, CLI/MCP/WebOS, auth/path scope, errors/cancellation and persistence.
- [ ] QP-3.4 Add interface-level tests for uncovered behavior, property tests for geometry/serialization invariants, and bounded fuzz targets for hostile parsers.
- [ ] QP-3.5 Add mutation testing for selected high-risk modules and prove assertions fail when behavior is changed.
- [~] QP-3.6 Ratchet per-tree line coverage toward >=99%; require reviewed test exclusions and publish line plus branch coverage without conflating them. Current app line coverage is 68.27% locally (67.95% in the GitHub Cobertura artifact; separate runs/toolchains); root CI coverage on `fbb88a6c` passes at 80.7% lines and 76.8% functions. The strict gate later stopped at Clippy because the new test used `expect()`; that test now returns errors without `expect()`, and focused Clippy/tests pass locally. Full gate rerun remains open. No threshold was lowered.
- [ ] QP-3.7 Keep all tests deterministic and isolated; tag real timing benchmarks and host/browser tests with resource requirements instead of silently ignoring failures.

## QP-4 — GitForge and GitHub Actions (P0)

- [~] QP-4.1 Inventory all workflow triggers/jobs/secrets/permissions/runners/caches/artifacts/deploy targets and map required GitForge pipeline stages. Workflow set and coverage job were inspected; a complete stage/trigger matrix remains open.
- [!] QP-4.2 Validate locally with GitForge fast, changed-scope and full checks; reconcile output with the exact GitHub Actions run on the same SHA. GitForge `check --fast` on this checkout ran formatting successfully, then the managed host queue refused workspace Clippy/tests (exit 75); the manager separately rejects this repo path for managed submissions. `gitforge pipeline --list` is blocked by missing local GitForge auth (401), while `.gitforge.yml` passes the repository's offline structural validator. GitHub run `50381565010` on `b9528173` exposed invalid Docker image tags because `{{branch}}` is empty for SHA tags in pull-request metadata; changed both Docker workflows to the context-independent `sha-` prefix. On `511753e9`, Docker, CodeQL, app coverage and cross-platform macOS/Windows pass. On `fbb88a6c`, Docker, CodeQL and app coverage pass; root coverage is 80.7% lines / 76.8% functions, but the full gate stops at strict Clippy on the new test's `expect()` calls. The tests and focused Clippy now pass locally after correction; rerun full Actions and cross-platform macOS leg remain open. Authenticated GitForge run and green matching full Actions receipt remain open.
- [~] QP-4.3 Check explicit least-privilege token permissions, full-SHA action pins, untrusted PR execution, shell interpolation, cache poisoning, artifact provenance, concurrency and cancellation. All 68 current action references validate as full SHAs, and the Docker workflow passes actionlint; the broader security review remains open.
- [ ] QP-4.4 Verify matrices cover Linux, Windows, macOS and `wasm32-unknown-unknown` for the code each tree ships; use real browser smoke/E2E for the web build.
- [~] QP-4.5 Verify branch protection names match stable required checks and docs-only changes still run docs/security gates without leaving pending checks. All five GitHub `release/*` refs with merged PRs were audited at exact matching heads: `release/v0.3.17` (#235), `release/v0.3.18` (#241), `release/0.3.0` (#193), `release/review-preview-brand` (#207), and `release/v0.2.5` (#6). Release tags/releases and merged PR records remain. GitForge's stale `release/0.3.0` ref was removed; GitForge had no other `release/*` refs. GitHub rejected deletion of all five under active `Safeguards` ruleset 26216843 (`GH013: Cannot delete this branch`); it applies deletion, non-fast-forward, PR, code-quality and linear-history rules to `release/*`. Do not bypass or weaken the complete release branch policy just to remove historical refs. All local worktrees map to active PR branches. Retire the refs only through an owner-approved narrow rule design or leave them protected with this documented reason.
- [ ] QP-4.6 Gate Pages/Cloudflare/native release jobs on protected refs, exact tested artifacts, SBOM/manifests and smoke checks; document rollback.
- [~] QP-4.7 Reconcile open PR scope and base branches before cleanup or merge. #279 (nightly), #281 (parity), and #282 (site) remain separate open workstreams. #284 is an Inkscape research-plan PR based on #280's feature branch; preserve it and retarget/rebase it onto `main` after #280 merges. Do not delete its head branch or merge the stacked PR against an unstable base.
- [~] QP-4.8 Remove duplicate full CI runs for the same feature commit without weakening required checks. `CI (backup)` now runs for all PRs, pushes to `main`, and `v*` tags, so a feature commit is gated once through its PR while production tag validation remains intact. Ruleset 26216843 is active on default/stable/release refs; it declares no explicit required-status-check rule, so this trigger change does not remove a named required check. `actionlint`, all 68 full-SHA action pins and the pin validator self-tests pass. Review of `actionlint` also exposed a pre-existing `wasm32` job reference to `needs.changes` without declaring that dependency; added `changes` to `needs`. Await the new PR workflow run on this exact change before closing.

## QP-5 — Strict Rust, dependency and security checks (P1)

- [~] QP-5.1 Audit both Cargo workspaces for lint consistency, `unsafe_code = "forbid"`, rustdoc warnings, MSRV/toolchain and feature/target combinations. Every internal path dependency now declares version 0.4.5; replaced direct `ttf-parser` use with `skrifa`; focused outline tests and the current full app suite pass. Root checks remain open.
- [~] QP-5.2 Add strict Clippy/rustdoc checks incrementally; eliminate findings instead of adding broad allowances. Standalone app all-target Clippy with `-D warnings` passes; root workspace Clippy and rustdoc gates remain open.
- [~] QP-5.3 Run cargo-deny, cargo-audit, cargo-machete, license/provenance checks and Aegis on both trees; disposition every finding. App `cargo deny check all` passes advisories, bans, licenses and sources after the scoped IJG exception plus packaged attribution; duplicate-version warnings remain for review. Root checks and Aegis disposition remain open.
- [ ] QP-5.4 Audit parser bounds, decompression, file roots, HTTP origins/tokens, MCP/CLI scope parity, quotas, cancellation, secret redaction and error surfaces.
- [ ] QP-5.5 Add dependency update policy, lockfile freshness checks and reviewed exceptions with owner and expiry.

## QP-6 — UI craft and accessibility (P1)

- [ ] QP-6.1 Complete the open work in [DESIGN_REFACTOR_PLAN.md](../planning/DESIGN_REFACTOR_PLAN.md): full baseline states, system/custom themes, browser/mobile, shared controls and before/after receipts.
- [ ] QP-6.2 Audit AccessKit names/roles/value/state, keyboard navigation/focus, contrast, non-color selection cues, zoom/reflow, reduced motion and text scaling.
- [ ] QP-6.3 Create a criterion-by-criterion WCAG 2.1 AAA request matrix, extended with applicable WCAG 2.2 criteria; combine axe/Playwright with manual keyboard and screen-reader checks.
- [ ] QP-6.4 Verify WASM input/cursor capabilities on supported browsers and implement an in-app cursor rendering fallback where native bitmap cursors are ignored.
- [ ] QP-6.5 Build a live interactive catalog of actual shared egui controls and variants; compare native and WASM renderings and preserve accessible interaction.

## QP-7 — E2E and supported platform confidence (P1)

- [ ] QP-7.1 Run the actual browser E2E suite against a built WASM artifact for document open/edit/undo/save/export and host bridge contracts.
- [ ] QP-7.2 Exercise native CLI/MCP and WebOS adapters against the canonical operations and authorization path; include malformed/oversized input, retries and cancellation.
- [ ] QP-7.3 Validate import/export, Fireworks clipboard fidelity, app install/update/uninstall, offline behavior and workspace/theme persistence on supported OSes.
- [ ] QP-7.4 Capture build-matched Linux/Windows/macOS and browser viewport receipts; record hardware/OS-dependent gaps rather than simulating them.

## QP-8 — Architecture and cleanup (P1)

- [ ] QP-8.1 Refresh the two-tree source audit against current exact SHAs; record divergent behavior and release/CI owners.
- [ ] QP-8.2 Execute the approved ownership and migration gates in the consolidation plan; retain both trees until data/feature/release parity is proven.
- [ ] QP-8.3 Apply the app module plan using cohesive owners, interface tests, deletion tests and dependency-direction checks; avoid line-count refactors.
- [ ] QP-8.4 Audit generated, stale, ignored and untracked material for provenance and user data before removal; document reproducible generators.
- [ ] QP-8.5 Check dependencies for duplicate functionality, license compatibility, WASM feature leakage, compile cost and maintenance health before adding/removing crates.

## QP-9 — Product and extension requests (P2)

- [~] QP-9.1 Complete the editor requests in [DESIGN-REFACTOR-FOLLOWUPS.md](DESIGN-REFACTOR-FOLLOWUPS.md), each with an observable spec and regression evidence. Cross-layer Layers highlighting, shared multi-object resize/move, pointer transform affordances, cubic path bounds and both floating toolbar move/reset flows now have regressions. The pointer transform screenshot was refreshed from an isolated native build at `fbb88a6c`; the capture helper now accepts `FIRECRAFT_BIN`, and its shell syntax and capture were verified. Cursor shape/hover rendering, rotated geometry, editable clipboard and complete feature screenshots remain open.
- [~] QP-9.2 Define extension manifest/capabilities, disabled-by-default lifecycle, user consent, revoke, compatibility, offline install, update/rollback and threat model before implementation. A phased contract and acceptance plan now lives in [EXTENSION_MARKETPLACE_PLAN.md](../planning/EXTENSION_MARKETPLACE_PLAN.md); only the first opt-in behavior for existing utility entries is implemented.
- [~] QP-9.3 Stage Intelligence, Terminal, Debugging, Notebook, Markdown/Document Editor, Sculta and Blender Connect as independent capability tasks with standardized listings and screenshots. The plan records current implementation versus required extraction; no unimplemented integration is listed as available.
- [~] QP-9.4 Revalidate historical Fireworks extension research against current user workflows; do not treat historical downloads/catalogs as current demand evidence. Added historical command/panel and catalog evidence plus recent 2021–2026 Fireworks forum workflow signals in [the extension research](../research/FIREWORKS-EXTENSION-OPPORTUNITIES.md); a current-user ranking/interview remains required before setting product priority.

## QP-10 — Release and closeout (P1)

- [ ] QP-10.1 Reconcile release ledger, changelog, feature evidence, source/tag SHA, SBOM, artifacts and install verification.
- [ ] QP-10.2 Run GitForge full and GitHub required checks on the exact protected release commit; preserve receipts.
- [ ] QP-10.3 Create a GitHub release and deploy only from the protected verified tag when release criteria apply; smoke-test both published web targets and native packages.
- [ ] QP-10.4 Close with current task statuses, evidence links, known limitations and the next prioritized tasks; push the final conventional commit to GitForge then `origin`.
