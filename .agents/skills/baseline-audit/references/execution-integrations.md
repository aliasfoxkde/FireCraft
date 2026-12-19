# Scans, CI, and Expensive Validation

## Preflight

Before a full workspace build, broad scan, mutation sweep, large test suite, cleanup, or deployment validation, inspect host resource pressure, free space on the actual build/storage volume, active jobs/process descendants, and repository-specific admission controls. Consult the project's operational-traps/runbook when one exists. Keep searches rooted at the smallest relevant directories; repeated broad NAS scans can worsen pressure and cannot always be interrupted safely.

Run the narrow owning check first, then broaden only if its result justifies the cost. Use timeouts, process-group cleanup, and structured output for long tasks. A pressure-gated skip is pending, not passed.

## Aegis or another pattern scanner

Discover the configured scanner, version, profile, scope, and report path. Run it early on relevant changes when policy and access permit. Preserve JSON/SARIF output and exit status; do not print secrets found in content. A content-pattern scan does not stand in for dependency, workflow, secret, or architecture review. Do not weaken rules or add blanket baselines to clear findings.

## GitForge and GitHub Actions

Read the repository's pipeline configuration, required checks, runner constraints, and branch rules. Validate the exact candidate SHA through the supported local GitForge or Actions path when available. Capture each job result and artifact. A local recreation is not a GitForge run; a workflow file is not evidence that the workflow completed. Do not bypass required approval or merge gates.

## Real and simulated boundaries

State what dependency was real, what was mocked, which positive/failure paths were exercised, and the exact tested scale. Use mocks for deterministic unit contracts where appropriate, but reserve operational claims for a real permitted boundary. Do not claim a service works because configuration parses or a fake scanner returned a sample report.
