# Antigravity / Helium Agent Handoff — FireCraft Correctness Stabilization

You are working in the existing repository with Antigravity's integrated browser and computer-use capabilities. The model is Helium at medium reasoning. Use a systematic, evidence-led workflow. Do not try to complete the entire project in one enormous edit.

## Start here

Repository: https://github.com/aliasfoxkde/FireCraft  
Branch: work/editor-correctness-stabilization-2026-12-21  
Base: PR #329 head 99bf80c98ed4b7cd9f89091cb5a688a71581cf05  
PR under review: https://github.com/aliasfoxkde/FireCraft/pull/329  
Open Fireworks compatibility issue: https://github.com/aliasfoxkde/FireCraft/issues/289

Read these documents completely, in this order:

1. AGENTS.md
2. docs/audits/EDITOR-CORRECTNESS-STABILIZATION-AUDIT-2026-12-21.md
3. docs/planning/EDITOR-CORRECTNESS-STABILIZATION-PLAN-2026-12-21.md
4. docs/tasks/EDITOR-CORRECTNESS-STABILIZATION-TASKS.md
5. .agents/skills/code-review/SKILL.md
6. .agents/skills/codebase-design/SKILL.md
7. .agents/skills/qa/SKILL.md
8. docs/features/native-fireworks-interop.md
9. docs/planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md
10. docs/planning/CANONICAL-DOCUMENT-MODEL-MIGRATION-PLAN-2026-12-19.md

## First assignment — Phase 0 only

Do not start code implementation immediately.

1. Inspect git status, worktree list, branches, remotes, and untracked/ignored files. Preserve every existing agent's work.
2. Confirm the branch base and current PR #329/main ancestry. PR #329 may have advanced or merged since this handoff was written; re-check live GitHub before proceeding.
3. Check exact-head CI and review comments. Do not rely on the historical snapshot in the audit.
4. Reconcile the 29 PR review observations with current source. Some may already be fixed by later commits. Mark each CONFIRMED, FIXED, STALE, NOT_A_BUG or DEFERRED.
5. Establish exact baseline commands/results for root, standalone app, WASM and docs.
6. Inventory available Fireworks CS6 installations, versions, reference files and permissions. Do not upload or commit customer/Adobe files.
7. Update the atomic task ledger with exact current status and blockers.
8. Report the Phase 0 result and begin STAB-DATA-001 only when the inventory is safe and current.

## Required operating method

- Work on one atomic task at a time, in dependency order.
- Keep commits small and scoped to one task or a tightly coupled regression/fix.
- Before changing code, reproduce the failure or prove it from the current implementation and write the expected behavior.
- Add the focused regression test first where practical. Confirm it fails for the intended reason.
- Apply the smallest correct fix.
- Run the focused test and nearest related tests.
- Run formatting and strict lint for touched crates.
- Inspect the final diff and re-evaluate related review findings.
- Update the task ledger and evidence receipt with exact SHA and results.
- Stop and write a short design note if a change affects persisted schema, native file encoding, ownership boundaries or a nontrivial rendering model.
- Do not run multiple agents on the same source files concurrently. Use distinct branches/worktrees for genuinely independent tasks only after dependency and ownership are clear.

## How to use Antigravity computer-use and browser

Use the browser for GitHub source, PR discussions, issue #289, exact-head CI, downloadable artifacts and public documentation.

Use computer-use for the actual desktop applications:
- Adobe Fireworks CS6 is the behavioral and visual source of truth for compatible workflows.
- FireCraft is the implementation under test.
- Open both applications on the same machine where possible.
- Use the same document dimensions, viewport, zoom, display scale and equivalent selections.
- Capture Fireworks first. Record what it actually does before trying to make FireCraft match it.
- Repeat the same operation in FireCraft.
- Compare both the screenshot and the resulting editable object structure.
- Use copies of documents; never overwrite the only source sample.
- Record source application version, file SHA-256, build SHA, operation steps and evidence paths.
- If Fireworks cannot launch, record the exact error and stop that external test. Do not substitute assumptions or an internet screenshot for application evidence.

Do not use generated mockups as proof of interface behavior. Use screenshots from the actual Fireworks and FireCraft builds.

### Side-by-side example: nested Subselection

1. In Fireworks, create a group containing a rectangle, a path with several anchors, and an unrelated sibling object.
2. Save a reference copy. Capture the Layers panel and canvas.
3. Select the child path with the Subselection tool. Select one anchor and drag it.
4. Record which anchor moves, whether handles move, what the sibling does, and what undo restores.
5. Repeat with a rectangle child: drag a primitive outline/handle and confirm the group does not move as a whole.
6. In FireCraft, open an equivalent copy and repeat exactly.
7. Compare selected target, handles, child geometry, sibling geometry, undo/redo, and save/reopen.
8. Record screenshots and test/fixture IDs. A visually displayed child with a parent-level mutation is a FAIL.

### Side-by-side example: native Fireworks PNG

1. In Fireworks, create a document with at least two layers, a nested group, a vector path, a text object, a bitmap, a multi-stop gradient and one Live Filter.
2. Save a copy as .fw.png. Record file size and SHA-256.
3. Open in FireCraft. Record any warning or fallback. Compare visible and editable structure.
4. Save from FireCraft to a new filename. Never overwrite the original.
5. Open that result in Fireworks. Confirm it opens without an internal error and layers/vectors remain editable.
6. Edit one native object in Fireworks, save another copy, then reopen in FireCraft.
7. Confirm the native edit wins when the freshness marker indicates the native tree changed.
8. Record every property that is flattened, approximated, missing or preserved.
9. Repeat the opposite direction with a FireCraft-created document.

### GitHub attachment integrity example

1. Open issue #289 in the integrated browser.
2. Download the exact original attachment bytes. Do not open/save them through an image editor first.
3. Obtain the sender's original SHA-256 or request a ZIP with a SHA-256 manifest.
4. Hash the download and compare the values.
5. Record exact size/hash. If the sender cannot provide an original digest, state that attachment integrity is not proven.

## Specific traps to avoid

- Do not assume deriving Default makes old Serde data deserialize. It does not automatically supply missing fields.
- Do not mutate a nested child by editing the parent Group or by cloning a child without writing it back.
- Do not show handles for one target while hit-testing or mutating another.
- Do not average a spatial SVG mask into one object opacity and call it supported.
- Do not treat a transparent hole as an ordinary solid region during tracing.
- Do not convert semitransparent pixels into opaque colors.
- Do not accept a gradient model unless it reconstructs the sampled source within an explicit error bound.
- Do not trust an old binary path when a different CARGO_TARGET_DIR was used for the build.
- Use (cd app && cargo test ...) subshells so later root commands remain in the repository root.
- Use cargo run --manifest-path app/Cargo.toml when launching the standalone app adapter. cargo run -p app selects the workspace package and may test the wrong implementation.
- A successful parser unit test does not establish Adobe compatibility.
- A successful build does not establish a packaged, installed, working Windows/macOS app.
- A flattened fallback does not count as preserving an editable layered file.

## Verification commands

Run from repository root unless noted:

~~~bash
cargo fmt --all -- --check
cargo clippy --offline --workspace -- -D warnings
cargo test --offline --workspace
cargo fmt --manifest-path app/Cargo.toml -- --check
cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings
cargo test --offline --manifest-path app/Cargo.toml
cargo run --locked --offline -p xtask -- ci
python scripts/check_docs.py
~~~

Use documented xtask release commands for WASM/native packaging. Re-check docs/RELEASING.md and workflow files before running a build. Do not claim a platform package passed unless it was actually produced and installed/launched on that platform.

## Stop conditions

Stop and request owner direction before:
- destructive cleanup, branch deletion, reset or forced rebase;
- changing the native file format or migration semantics without an ADR;
- accepting data loss or silently flattening editable content;
- publishing a release or changing version/tag assets;
- closing issue #289;
- changing security/Aegis baselines or weakening CI;
- merging a PR.

## Final report format

For each task provide:
- Task ID.
- Exact commit SHA.
- Changed files.
- Root cause and behavior before/after.
- Regression test and command.
- Exact pass/fail result.
- Fireworks comparison, screenshot evidence and platform.
- Remaining limitation.
- Next task ID.

Do not claim the stabilization program is finished while any P0 task or required Fireworks verification is open.