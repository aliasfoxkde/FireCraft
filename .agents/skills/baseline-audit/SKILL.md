---
name: baseline-audit
description: Establish and improve a measured quality baseline through repository-wide discovery, phased remediation, and verification. Use when asked for a comprehensive audit, cleanup, or project-quality goal; use `$qa` for a bounded feature or bug fix.
---

# AStack Baseline Audit

Turn a broad “make this repository solid” request into an evidence-backed, finite program of work. Execute the authorized in-scope tasks rather than returning only a plan. Read [goal adaptation](references/goal-adaptation.md) before translating blanket prompt language; read [scorecard guidance](references/baseline-scorecard.md) when setting metrics or interpreting targets.

## Workflow

1. **Bound the goal.** Identify the target repository, intended outcome, exclusions, release/deploy expectation, time/resource constraints, and required human decisions. A request to finish all work means all work in the authorized repository scope; it does not silently authorize fleet-wide changes, production operations, or unrelated redesign.
2. **Record the starting point.** Read project instructions and canonical current-state/task authorities. Record remote, branch, exact HEAD, working-tree state, open work relevant to the goal, and existing commits. Preserve uncommitted work; do not create a ceremonial start commit or stage unrelated files.
3. **Inventory and baseline.** Identify project type, runtime/toolchain, source boundaries, docs and authority map, tests, coverage metric/denominator, lint/type/build, CI, security tooling, GitHub protections, open PRs, and actual available integration paths. Run fast relevant checks first. Before an expensive sweep, consult applicable operational guidance and measure host/job pressure.
4. **Research only where it changes a decision.** Compare relevant peer projects and authoritative current documentation for tools, standards, workflows, or risky conventions. Record source, date, observed fact, inference, and limitation. Do not copy another repository's policy without validating it against this project's contracts.
5. **Triage findings.** For each issue record evidence, severity/impact, confidence, pre-existing/new/unknown status, owner, scope, dependency, acceptance check, and disposition. Separate objective failures, documentation improvements, architecture candidates, and subjective suggestions. Architecture findings are candidates, not approval to refactor.
6. **Plan phases.** Reuse the repository's canonical task ledger. For each task record ID, objective, scope/exclusions, dependencies, steps, acceptance, validation, risk/rollback, owner, status, and receipt. Order by impact and dependency; keep independent fixes reviewable. Do not create a competing backlog.
7. **Implement and learn.** Work one bounded task at a time. Verify the contract before changing it; for a reproducible regression, prove a focused test fails before the fix and passes afterward. Run configured pattern scans early when available, then the narrowest owning tests. Keep documentation, architecture, and behavior/security changes separately reviewable where practical.
8. **Verify the final state.** Run the exact relevant lint, type, test, E2E, documentation, accessibility, mutation, Aegis, and CI gates available for this repository. Use GitForge or GitHub Actions only through the project's actual configured path, against the exact candidate SHA. Distinguish live integrations from local fakes, simulations, plans, and unavailable services.
9. **Close out truthfully.** Update the canonical ledger and append a receipt with before/after metrics, exact commands, artifact links, final SHA/PR, completed tasks, and every remaining gap or blocker. Claim completion only for tasks with observed acceptance evidence or a named blocker.

## Operating constraints

- “Fix all issues” means resolve each in-scope confirmed issue or keep it tracked with reason, owner, and next action. It is not permission to perform arbitrary destructive cleanup or hide unresolved risk.
- Preserve project policy and behavior. Search references before moves, keep evidence and history, and never weaken gates, remove scanners, or add broad suppressions to make a score green.
- Respect the user's data instruction. Do not fabricate operational data, provider results, test outcomes, or security evidence. Use a test fixture or mock only when appropriate to the changed contract, label its boundary, and never present it as live evidence.
- Treat a requested 99% as a target to measure, not a number to manufacture. Keep denominators stable and show metrics separately; see [scorecard guidance](references/baseline-scorecard.md).
- Use the requested WCAG version and target for applicable web surfaces. AAA requires criterion-by-criterion evidence and human review; a tool score alone is not conformance.
- Commit only scoped, reviewed changes and only when repository policy and user authorization permit. Push to a task branch when authorized; never bypass protected-branch review. Create releases or deploy only when the task explicitly includes them and required approvals/gates are satisfied.

## Conditional references

- Read [execution integrations](references/execution-integrations.md) when Aegis, GitForge, GitHub Actions, external scans, or expensive validation are in scope.
- Use [AStack Documentation and Structure](../doc-structure/SKILL.md) when the work is specifically documentation organization.
- Use [AStack Memory Curation](../memory-curation/SKILL.md) when recurring session lessons should become durable project knowledge.
