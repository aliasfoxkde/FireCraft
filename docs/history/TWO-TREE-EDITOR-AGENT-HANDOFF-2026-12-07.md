# Agent handoff — FireCraft two-tree editor consolidation

**Target repository:** aliasfoxkde/FireCraft  
**Base SHA:** 8ea41ee651f0d778a087dff47e8ecf89e84ee10f  
**Branch:** plan/two-tree-editor-consolidation-2026-12  
**Plan:** ../planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md  
**Task ledger:** ../tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md  
**Audit:** ../audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md  
**Reference audit:** ../research/two-tree-reference-project-audit-2026-12-07.md

## Copy/paste execution instructions

You are working in aliasfoxkde/FireCraft, not FireCraft-CraftAnything-Experiment.

Read AGENTS.md, CLAUDE.md, docs/TASKS.md, docs/architecture.md, the linked architecture/quality audits, the existing November 26 primary-repository decision, the two-tree audit, the reference audit, docs/standards/APP-INTEGRATION-CONTRACT.md and the full consolidation plan. Confirm the branch and base SHA before editing. Preserve unrelated user changes and active worktrees.

Execute CT-01 through CT-15 first, then INT-01 through INT-10, then CT-16 through CT-51 in order. Start with CT-01 only. Do not jump to a code refactor because the desired architecture looks obvious. Establish the exact source inventory and build/test receipts first. Each task must be a focused change with its own evidence and a clear exit condition.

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

### First execution pass

For CT-01 through CT-08:

- Inventory branch, tags, worktrees, changed files, open issues/PRs and current agent activity.
- Capture root and standalone Cargo metadata and native/WASM dependency feature trees separately.
- Build a cross-tree source ownership and feature/interaction matrix.
- Trace each release artifact from workflow to manifest, binary and dependency graph.
- Re-run tests, Clippy, formatting, coverage, security and WASM gates for both trees.
- Retrieve and diagnose Release run 47960740801's provenance failure.
- Reconcile this exact source SHA against the older maintainability and architecture reports.

Do not modify application code during this first pass. Commit the baseline receipt and wait for CT-09 shell comparison/owner decisions before selecting a product implementation.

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
