# Agent handoff — FireCraft two-tree editor consolidation

**Target repository:** aliasfoxkde/FireCraft  
**Base SHA:** 8ea41ee651f0d778a087dff47e8ecf89e84ee10f  
**Branch:** plan/two-tree-editor-consolidation-2026-12  
**Plan:** ../planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md  
**Task ledger:** ../tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md  
**Audit:** ../audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md  
**Reference audit:** ../research/two-tree-reference-project-audit-2026-12-07.md  
**`app/src` module plan:** ../planning/APP-SOURCE-MODULARIZATION-PLAN-2026-12.md

## Copy/paste execution instructions

You are working in aliasfoxkde/FireCraft, not FireCraft-CraftAnything-Experiment.

Read AGENTS.md, CLAUDE.md, docs/TASKS.md, docs/architecture.md, the linked architecture/quality audits, the existing November 26 primary-repository decision, the two-tree audit, the reference audit, docs/standards/APP-INTEGRATION-CONTRACT.md and the full consolidation plan. Confirm the branch and base SHA before editing. Preserve unrelated user changes and active worktrees.

Treat the task ledger as the current source of truth. On the audited branch head `8b2987f8400becb2de9b76b86d142516920ba994`, CT-01 through CT-30 and INT-01 through INT-10 are marked complete; verify those receipts against the actual checkout and do not repeat completed work unless the source has changed. The next integration task is CT-31. Use the dedicated `app/src` modularization plan for the source-module work and keep each change focused, with its own evidence and exit condition.

### Hard constraints

1. Do not switch repositories or merge unrelated histories.
2. Do not remove either editor, replace either Cargo lockfile or change the release source before architecture, document and rollback decisions have passed.
3. Do not silently change the cross-repository canonical product decision.
4. Do not copy VectorCraft, PhotoCraft or OxyBrush source, assets or product wording. Learn from their documented behavior and architecture only.
5. Do not claim OxyBrush implementation details were independently verified by this audit; its user-facing plugin and testing docs were the inspected evidence.
6. Do not create a new crate, command registry, event bus, plugin system or generic abstraction merely to make the architecture look layered.
7. Every document mutation must eventually route through one Session and one command/transaction path.
8. Preserve native Fireworks PNG chunks/nodes and standalone FireCraft iTXt documents. Never silently discard unsupported data.
9. Do not mark unsupported import/export formats as implemented.
10. Keep exact-SHA test/build/release evidence. Do not present cross-compilation as platform acceptance.
11. Stop on unresolved license, source provenance, data-loss or repository-ownership decisions.
12. Do not publish, merge, tag, force-push or delete existing branches/tags.
13. Keep `app/` as the canonical GUI shell. Preserve its Windows, browser and WebOS behavior during refactoring.
14. Do not add a second command registry, document model, session/history engine, codec or rendering algorithm under `app/src` when a canonical shared implementation already exists.

### Immediate execution handoff — do this first

Work only in `aliasfoxkde/FireCraft`, on `plan/two-tree-editor-consolidation-2026-12`. The last verified PR head is `8b2987f8400becb2de9b76b86d142516920ba994`; confirm the actual local HEAD before doing anything because the branch may have moved.

1. Read [APP-SOURCE-MODULARIZATION-PLAN-2026-12.md](../planning/APP-SOURCE-MODULARIZATION-PLAN-2026-12.md) and the current CT ledger.
2. Execute **MS-01 only**: verify worktree/worktrees and source SHA; re-run app formatting, strict Clippy, tests, module-size gate, and WASM target availability; produce the function/state/import ownership map for `app.rs`, `canvas.rs`, `layout.rs`, `panels/bodies.rs`, `app/object.rs` and `harness.rs`.
3. Do not move production code in MS-01. Record actual test outcomes, script failures, missing targets, current file counts and the first recommended extraction in an exact-SHA receipt.
4. After MS-01 closes, continue with CT-31/32 and MS-03 using the existing `crates/engine::CommandRegistry` and canonical `crates/engine::Session`/`History`/`Delta`. **Do not create a parallel `app/src/commands.rs` registry or retain a second editing engine.**
5. Refactor one responsibility at a time. Do not mass-split every file over 800 lines, split by arbitrary line count, or combine mechanical moves with unrelated feature work.

Suggested Windows PowerShell commands (run separately and preserve each exit code):

```powershell
git status --short --branch
git worktree list --porcelain
git rev-parse HEAD
cargo fmt --manifest-path app/Cargo.toml -- --check
cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings
cargo test --offline --manifest-path app/Cargo.toml
rustup target list --installed
```

Run `bash scripts/module-size.sh` from Git Bash or an available Bash environment. Run the WASM check only when `wasm32-unknown-unknown` is installed; otherwise record it as not run. Do not claim a platform passed from cross-compilation alone.

### Architecture method

Use the existing improve-codebase-architecture skill for candidate discovery. Use the local codebase-design skill before designing a high-impact module; apply the deletion test, dependency classification and interface-as-test-surface rule. Use design-it-twice for major interface choices. Use code-review for every consolidation PR, with separate Standards and Spec findings.

A refactor is accepted only when it reduces duplicated behavior, creates a deeper interface, improves locality/leverage or improves independent testability. File size by itself is not an architecture argument. Do not add a new module if deleting it would merely scatter its complexity across callers.

### Required handoff for each task

- Start/end SHA and branch.
- Local working-tree and worktree status.
- Task ID and originating requirement.
- Files/modules examined and modified.
- Commands actually run and pass/fail output.
- Tests and target platforms exercised.
- Evidence artifact paths/hashes.
- Data compatibility, undo/recovery and release impact.
- Standards review and Spec review findings, kept separate.
- Unresolved risks and one next task.

No task is marked complete from code review, compile, screenshot, manual assertion or a green unrelated workflow alone.


## Official API / SDK / CLI / MCP requirement

Treat the integration track as a required architectural capability. Do not interpret this as “always run a cloud service”:

- The application operation contract is always available to in-process UI/domain callers.
- The network API listener is disabled by default for local desktop/local-first deployments.
- Local CLI and MCP should work when explicitly launched; prefer MCP stdio.
- If local HTTP is enabled, use authenticated loopback-only binding, Origin/Host validation and revocable credentials.
- Remote API/MCP mode requires TLS and standard OAuth/OIDC resource-server authorization with scopes and resource-level checks.
- SDK, CLI and MCP all call the same canonical operations as the UI and HTTP API.
- Do not expose arbitrary filesystem, shell or process execution.
- Implement INT-01 through INT-10 before convergence work moves beyond the architecture decision gate.
