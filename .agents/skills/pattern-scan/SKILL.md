---
name: pattern-scan
description: Run a configured Aegis, Atheon, or compatible pattern scanner and triage its findings with provenance and safe reporting. Use for explicit policy, secret, or pattern scans; use qa for the full test workflow.
---

# Pattern Scanning

Use a scanner as early feedback for the policy classes it supports. Keep scanner findings separate from functional test results and preserve sensitive output safely.

## Workflow

1. Identify the configured scanner, version, rule/profile set, target scope, data handling, output location, and expected exit semantics. Use repository configuration or the user's explicit selection; do not add a scanner implicitly.
2. Run a narrow scan first when it can answer the request. Expand to the requested repository scope with bounded resources. Keep reports in ignored/private storage unless a sanitized artifact is intended for review.
3. Record command, scanner version, profile, revision, exit status, and report location. Redact matched secrets and sensitive values from summaries.
4. Triage each actionable finding by file, line, category, severity, and evidence. Fix confirmed issues. For uncertain matches, inspect enough context without reproducing sensitive content. Do not suppress broad rule classes or present a nonzero findings exit as a tool crash.
5. Re-run the affected scan after changes and compare the exact finding disposition. A clean scan is evidence only for the selected scanner, rules, and scope.

Use the [scanner adapter contract](../qa/references/integrations.md) and the [integration status register](../../../docs/INTEGRATIONS.md). Atheon guidance is based on its [documented scanner policy](https://github.com/aliasfoxkde/Atheon-Enhanced/blob/main/AGENTS.md) and is not a claim that Atheon is currently configured in this repository.

## Completion

Every reported finding has a verified disposition, sensitive data stays redacted, and the scanner result is not conflated with tests or overall correctness.
