---
name: qa
description: Plan, implement, or review project-specific QA for code changes, including strict stack linting, layered tests, Gherkin, mutation analysis, quality metrics, CI integration, and WCAG 2.2 AAA evaluation for web apps. Use when a user asks to establish or improve a project's QA process; don't trigger for an isolated test question.
---

# AStack

Turn a requested change into a small set of independently checkable tasks and a risk-based verification plan. Read only the stack and integration references needed for the repository at hand.

## Workflow

1. Read repository instructions, working tree state, package manifests, and existing CI. Identify supported runtimes, test commands, user-visible paths, and the smallest authorized scope. Preserve project policy and working changes.
2. Make an atomic task list. Each task has one observable outcome, a bounded file or behavior scope, its dependencies, an acceptance check, and a completion state. Split work that cannot be reviewed or reverted as one coherent unit. Sequence interface/contracts before dependents; run independent checks in parallel only when the repository allows it.
3. Select the matching stack profile from [strict-linting.md](references/strict-linting.md). Load only that profile. Reuse current project tools and pin versions; keep the current toolchain unless evidence supports a change. Report missing tools and unverified checks explicitly.
4. Define the behavior from user-visible outcomes. Add or update a Gherkin scenario when it clarifies an acceptance contract, then map each scenario to an executable check. Use unit tests for local rules, integration tests at real module/service boundaries, and smoke/E2E checks for critical user journeys. Avoid redundant tests that assert the same behavior at every layer.
   For a reported bug or regression, reproduce it with a focused test before changing production code; observe that test fail for the reported reason, apply the smallest fix, then observe it pass and check the nearest related failure mode. If reliable reproduction is impossible, record why and use the strongest available evidence without claiming red/green proof.
5. For web apps, read [web-accessibility.md](references/web-accessibility.md) and make WCAG 2.2 AAA the target. Pair automated checks with keyboard, zoom/reflow, and assistive-technology review. Record unmet criteria and manual-review boundaries; never infer conformance from a tool score.
6. Choose mutation testing for changed business rules and risk-bearing branches using [mutation-testing.md](references/mutation-testing.md). Explain excluded or equivalent mutants. Treat a score as evidence about test sensitivity, not correctness.
7. Add quality metrics and gates as defined in [quality-metrics.md](references/quality-metrics.md). Baseline first, set thresholds by risk, and preserve raw reports. Do not optimize a headline number by excluding weak areas.
8. Use integrations only when selected by repository configuration or explicitly requested. Read [integrations.md](references/integrations.md), then only the chosen adapter. Third-party skill sources are reviewed and pinned before use. OpenCodifier may classify or route work and must abstain when evidence is weak; executable checks remain authoritative.
9. Complete the requested implementation and checks. State commands and actual outcomes, gaps, and evidence. A plan is complete only when each in-scope task has an acceptance result or a named blocker.

## Completion record

For non-trivial work, leave a concise QA record in the repository or PR: scope, stack profile, atomic tasks, checks run, results, mutation findings, accessibility findings where applicable, metrics, and deferred checks with an owner. Do not claim a test, scan, CI job, or conformance result that was not observed.
