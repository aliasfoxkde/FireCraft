---
name: github-actions
description: Design, audit, secure, or troubleshoot GitHub Actions workflows, reusable workflows, local actions, CI gates, deployment pipelines, and release automation. Use when changing .github/workflows, .github/actions, or Actions security.
---

# GitHub Actions Engineering

Build workflows that are deterministic, least-privileged, understandable, and aligned with the repository's actual quality gates. The canonical repository policy is [GitHub Operating Standard](../../../docs/GITHUB_OPERATING_STANDARD.md).

## Workflow

1. **Inspect the current contract.** Read repository instructions, all relevant workflow files, caller workflows, local/reusable actions, pinned action revisions, CI job names, rulesets/required statuses, environments, secrets usage, and deployment triggers. Check existing workflow run evidence before modifying a gate.
2. **Select the right reuse primitive.** Use a reusable workflow for a multi-job pipeline or shared workflow policy; use a composite action to package repeatable steps within a job. Keep a normal workflow for repository/event orchestration. Read [workflow design](references/workflow-design.md).
3. **Model trust and permissions.** Identify which events can be triggered by forks, which code is untrusted, which jobs need secrets/write access, and which environment can deploy. Set minimal GITHUB_TOKEN permissions at workflow and job level. Read [Actions security](references/actions-security.md).
4. **Design deterministic execution.** Pin runtime/tool versions, lock dependencies, set explicit timeouts, define concurrency, avoid broad path/event triggers when they are unnecessary, and preserve actionable logs/artifacts. Use stable job names when branch rulesets require them.
5. **Implement the smallest change.** Keep unrelated workflow refactors separate. Do not add actions or secrets just to achieve an automation pattern that the project does not need.
6. **Validate statically and dynamically.** Parse YAML, validate expressions and action inputs, inspect pinned SHAs against upstream repositories, check permissions per job, run local lint/contract checks, and execute the workflow on the intended event or a safe test branch. Verify both success and failure behavior.
7. **Verify host integration.** Confirm required status check names, deployment environment protections, artifact retention, action policies, and actual run outputs in GitHub. A local workflow parse or green unit test is not proof of a live Actions run.
8. **Report the trust boundary.** State which events/jobs use secrets, token permissions, external actions and deployment credentials; identify unverified host settings and unavailable tests.

## Required invariants

- Pin third-party actions to verified full-length commit SHAs unless an applicable GitHub workflow dependency lockfile provides stronger enforced integrity. Include a human-readable version comment.
- Set permissions explicitly; default to read-only or no permissions and elevate only the job/step that requires it.
- Never execute untrusted pull request code in a privileged pull_request_target workflow.
- Avoid interpolating attacker-controlled event text directly into shell scripts; pass values through environment variables and validate them.
- Use OIDC/short-lived credentials instead of long-lived cloud keys when supported.
- Separate build/test from privileged release/deployment steps and gate production environments.
- Do not weaken existing gates or rename required jobs without updating repository rulesets and validating the new checks.

## Conditional references

- Read [workflow design](references/workflow-design.md) for structure, triggers, reuse, concurrency, caching, artifacts, and deployments.
- Read [Actions security](references/actions-security.md) for permissions, pinning, untrusted events, secrets, OIDC, and supply-chain controls.
- For release title/tag/body conventions, use [GitHub Releases](../github-releases/SKILL.md).
