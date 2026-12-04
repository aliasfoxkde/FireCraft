# Baseline and Release Reconciliation

**Snapshot:** 2026-12-04. Refresh every value during execution.

## Experiment/source repository

- Repository: https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment
- Release: https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.14
- Tag source commit: 1f0997e3384c0586e51a3fd6bcbac339edc95aab
- Release workflow: https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/actions/runs/47319220900
- The workflow completed successfully for release quality, Linux x86_64, macOS universal, WASM, Windows x86_64, GitHub Release publication, Cloudflare versioned review Pages deployment and GitHub Pages deployment.
- Public app: https://aliasfoxkde.github.io/FireCraft-CraftAnything-Experiment/

A successful Pages deployment action is strong evidence deployment completed, but it is not a substitute for checking the live public response. Fetch BUILD-INFO/build marker, manifest and relevant WASM assets; record version/source SHA/content hashes and compare with the tag release bundle. Record the current experiment main SHA separately because main advanced beyond the v0.3.14 tag.

## Destination repository

- Repository: https://github.com/aliasfoxkde/FireCraft
- Main SHA inspected: 244a24ee04437c9b006a0ada4edb1e75565e3796
- Workspace version: 0.3.0
- Latest published release observed: https://github.com/aliasfoxkde/FireCraft/releases/tag/v0.2.5 (2026-11-03).
- Destination v0.3.0 workflow: https://github.com/aliasfoxkde/FireCraft/actions/runs/47332673837 — failed 2026-12-04.
- Main CI on the same HEAD passed: cross-platform run 47332472015 and backup run 47332471994.
- PR #189 consolidation is merged (merge commit 5a1a5b2c3bc7a333c1f14b622993c007b458dbe4). Do not rely on old docs that say it is still in flight.
- One open PR observed during planning: #194, a marketing-site width change. Recheck and preserve unrelated work.

## Exact destination release failure observed

Native package verification passed:
- DEB installed and desktop entry validated.
- CLI ran and read/exported a document.
- Desktop binary launched and stayed up for launch window.
- Uninstall and reinstall succeeded.

The web step ran cargo run --quiet --package xtask -- dist --web and failed its bridge smoke:

~~~text
[xtask] dist --web FAILED
bridge smoke did not pass (no green verdict in the DOM); page title region:
FireCraft host: FAIL openDocument: "load": invalid state (documents require native build)
~~~

The draft release job was skipped. Do not call v0.3.0 published or release-ready because a Cargo version and tag exist. Reproduce on current destination main and identify the contract/state transition rejecting the WASM operation. Keep the smoke intact. Fix the underlying initialization/bridge or fixture contract, then prove the browser flow passes with release-built artifacts.

## Why reconciliation is required

Source and destination version numbers describe different product histories. Do not assume:
- every v0.3.14 commit is already in destination main;
- PR #189 represents all later experiment changes;
- destination docs accurately describe current code;
- Rust/native tests prove WASM or hosted deployment;
- a visible version label proves source/build/deployment identity.

## Phase 0 tasks

1. Fetch current main, tags, releases, open/merged PRs and branch heads in both repos.
2. Verify source v0.3.14 tag SHA and current experiment main SHA. Record ancestry and compare source commits against destination history.
3. Identify changes introduced after the source revision already integrated. Classify per-feature: present, missing, diverged, superseded, excluded, conflicting.
4. Compare behavior, not only file names or commit ancestry.
5. Reconcile destination authorities: AGENTS, CLAUDE, TASKS, NEXT, HANDOFF, PROGRESS, CS6-PARITY, FEATURES, GAPS, PLAN, POST-MVP-BASELINE-AUDIT, POST-MVP-EXECUTION-PLAN, POST-MVP-ROADMAP, integration audits and ADRs.
6. Regenerate actual tool, panel, command, menu and format inventories.
7. Reproduce the WASM bridge failure. Preserve logs, DOM/title, console, fixture and SHA. Do not disable or mock the smoke.
8. Verify both hosted apps with semantic browser smoke, including create/open/edit/save/export—not only HTTP 200.
9. Create an integration decision log for every imported/deferred change and why.

## Required output

- Current source main SHA and v0.3.14 tag SHA.
- Current destination main SHA and workspace version.
- Published release status of each repo.
- Source/destination delta matrix by feature family.
- Unintegrated/diverged work with source/target references and proof.
- Release artifact/deployment matrix with job IDs and public endpoint checks.
- Reproduction/root-cause report for the WASM bridge failure.
- Approved integration PRs/commits and clean migration-complete base SHA.

## Release authority

Respect decisions 0075 and 0088, docs/RELEASE-ENGINEERING-PLAN.md, docs/RELEASING.md, docs/release/ARTIFACT-MATRIX.md, docs/release/CERTIFICATION.md and docs/tasks/T27-cross-platform-release.md. Refresh outdated evidence; do not rewrite historical receipts. Do not silently redefine the approved release matrix.
