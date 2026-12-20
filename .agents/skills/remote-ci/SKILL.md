---
name: remote-ci
description: Run resource-intensive checks through a configured GitForge or other remote CI runner and verify the resulting evidence. Use when the project or operator assigns builds to remote infrastructure.
---

# Remote CI

Execute project checks on the authorized runner while keeping source hosts within their resource and execution policy.

## Workflow

1. Read repository instructions, runner configuration, CI workflow, and the integration status. Confirm the selected host, checkout revision, permitted workloads, timeouts, artifact paths, and whether local containers or builds are prohibited.
2. Translate existing project commands into bounded CI stages. Preserve dependency order, resource limits, secret boundaries, and failure propagation. Never invent credentials, widen runner privileges, or submit a job to an unverified service.
3. Use GitForge only when explicitly enabled or requested and authentication is available. A local pipeline file or reachable health endpoint does not prove the pipeline works.
4. Verify the run's repository, commit, runner, job results, artifacts, and failure behavior. Retrieve logs without exposing secrets. If the remote service is unavailable, follow repository policy for an allowed fallback or report the blocker; do not silently move heavy work onto a constrained host.
5. Record observed evidence and any unverified integration claim.

See the [QA integration contract](../qa/references/integrations.md) and [integration status](../../../docs/INTEGRATIONS.md). GitForge's [runner guidance](https://github.com/aliasfoxkde/GitForge/blob/main/AGENTS.md) is the source for its current remote-runner boundaries. Use [qa](../qa/SKILL.md) for test selection and [repo-hygiene](../repo-hygiene/SKILL.md) for a broad repository audit.

## Completion

The run is tied to the intended commit and its relevant checks and artifacts were inspected, or the exact service/authentication blocker and permitted next step are recorded.
