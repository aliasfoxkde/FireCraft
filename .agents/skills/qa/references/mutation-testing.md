# Mutation testing

Mutation testing checks whether tests notice plausible defects. Apply it to changed decision logic, validation, authorization, money, persistence, retry/idempotency, and other risk-bearing branches. Use a stack-native tool and pin its version/configuration.

1. Run the ordinary test suite first and keep its baseline result.
2. Restrict mutation scope to changed production code and its meaningful dependencies. Mutate operators, conditions, boundaries, defaults, error handling, and state transitions.
3. Record killed, survived, timed-out, and excluded mutants separately. Investigate survivors against a behavior requirement; add a focused test when the mutant represents a real defect.
4. Mark an equivalent mutant only with a short semantic explanation and a reproducible reference. Keep exclusions narrow and review them with the diff.
5. Ratchet critical packages against their baseline. Report the exact denominator and tool timeout. A global score can hide untouched or excluded code.
6. In mutmut, use `on_dependency_change = "rerun"` when data, configuration, or dependency changes can affect tests; the default warning preserves cached results and can leave stale mutant outcomes.

Examples of ecosystem tools include cargo-mutants for Rust, Stryker for JavaScript/TypeScript, mutmut or Cosmic Ray for Python, and go-mutesting or an actively maintained equivalent for Go. Confirm support for the exact language/tool version before requiring it in CI. Use sampled/nightly mutation runs when full runs exceed the PR budget; never label a sampled result as exhaustive.
