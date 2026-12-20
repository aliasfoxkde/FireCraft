# Quality metrics

Metrics are signals for review and release decisions, not substitutes for user-visible behavior. Store machine-readable reports with tool and commit identity. Compare like-for-like scope and versions.

| Metric | How to report | Use |
|---|---|---|
| Test coverage | Line and branch coverage, by package and critical path | Find untested behavior; never treat a percentage as proof of correctness |
| Mutation score | Killed / non-equivalent mutants, plus escaped mutants by rule | Measure whether tests detect behavior changes |
| Defect escape rate | Production defects attributable to a change / shipped changes, over a stated window | Review missed risk and improve checks |
| Flake rate | Intermittent failures / repeated executions, by test and time window | Identify unreliable gates; do not retry away a failure |
| CI signal | Pass rate, duration percentiles, queue delay, and failure category | Keep the gate useful and operationally bounded |
| Accessibility | Automated violations by severity plus unresolved manual criteria | Track WCAG evidence without claiming automation proves conformance |
| Requirement traceability | Accepted scenarios with linked executable evidence / accepted scenarios | Find requirements without verification |

## Thresholds

Establish a baseline before ratcheting. Set package-specific targets for risk: money, authorization, safety, persistence, and externally visible contracts need stronger branch and mutation evidence than presentation-only changes. A new change must not reduce a critical-path metric without a recorded rationale and owner. Publish the denominator and exclusions beside every percentage. Treat unknown data as unknown, not zero.

## Release record

For each release gate, retain commit SHA, tool versions, command/job identity, scope, raw report link, threshold, observed result, and any waiver owner and expiry. A mock or fixture proves source behavior only; it does not prove a live provider, deployment, failover, or production reliability claim.
