# v1 Feature Scoring Rubric — Minimum 9/10

## Scoring rule

Every v1 feature must score at least 9.0/10 in every dimension, not merely average 9.0. Visual quality cannot compensate for broken behavior; robust engine behavior cannot compensate for a confusing or unpolished GUI.

Suggested weighted summary:
- Functionality/correctness: 30%.
- Interaction/workflow: 20%.
- Visual fit/finish/polish: 20%.
- Consistency/accessibility/input: 10%.
- Robustness/recovery/persistence/performance: 10%.
- Evidence/regression protection: 10%.

The weighted score is reporting only. Acceptance is fail-closed:
- Every dimension ≥9.0.
- Every mandatory acceptance criterion passes.
- No open P0/P1 defect.
- Required screenshots and real-app interaction receipts exist.
- Required-but-unverified platform/state means BLOCKED.
- Deliberate limitations are outside v1 scope and reflected in product claims.

Do not average away a 4/10 behavior because other dimensions look excellent.

## Dimension anchors

### Functionality and correctness
- 0: absent, inert, corrupts data or unusable.
- 5: narrow happy path only; common actions broken or wrong.
- 8: primary flow works, but important edge cases/state transitions remain incomplete.
- 9: expected workflows reliable; inputs, state, outputs, undo/redo, persistence and errors verified.
- 10: exceptional correctness, broad edge coverage and independent oracles/property tests where suitable.

### Interaction quality and workflow
- 0: cannot discover/operate.
- 5: awkward, inconsistent, surprising, workarounds required.
- 8: usable but friction/focus/ordering/feedback/menu/state restoration remains deficient.
- 9: intuitive/predictable; labels, grouping, keyboard/pointer behavior, feedback and recovery meet expectation.
- 10: efficient, coherent and exemplary without needless complexity; validated with real workflows.

### Visual fit, finish and polish
- 0: broken, clipped, unstyled or unreadable.
- 5: inconsistent geometry, padding, typography, hierarchy, icons or states.
- 8: coherent overall but obvious awkwardness, density, mismatched styling, rough animation or layout defects.
- 9: deliberate spacing/alignment; type, colors, icons, hierarchy, states and transitions consistent; professional review passes.
- 10: exceptionally refined and balanced across required windows, themes and DPI.

### Consistency, accessibility and input
- 0: focus/input blocks use or state inaccessible.
- 5: inconsistent shortcuts/focus, poor visibility, small targets or missing labels.
- 8: primary paths pass but secondary states/scaling/AT evidence incomplete.
- 9: expected input is consistent; labels/focus/contrast/scale and relevant AT paths verified; limitations honest.
- 10: exemplary consistency/accessibility with extensive real input/AT review.

### Robustness, recovery, persistence and performance
- 0: crashes, corruption or lost work.
- 5: common state errors, stale values, unsafe failure or obvious performance problems.
- 8: common paths stable but recovery, large-document, cancellation or performance issues remain.
- 9: stable under expected inputs; failures explicit; persistence/recovery work; performance measured and acceptable.
- 10: strong failure isolation, resilience, property/fuzz coverage where useful and measured headroom.

### Evidence and regression protection
- 0: assertions only; no reproducible evidence.
- 5: shallow test/screenshot without build identity.
- 8: focused tests/screenshots exist but states or end-to-end evidence incomplete.
- 9: exact SHA/environment/test IDs, real-app action/results, required screenshots and regression protection.
- 10: independent reproducible evidence, broad contracts/property/mutation tests and no unexplained gaps.

## Gate levels

P0: data loss/corruption; wrong/inert core action; path/selection/undo broken; wrong export; startup/save/reopen/WASM deployment broken; unusable/unreadable UI.

P1: primary expected behavior wrong; tool/panel/menu/dialog inaccessible or misleading; significant clipping/spacing/hierarchy defect; focus/input blocks important flow; missing required E2E evidence; document/undo/persistence inconsistency.

P2: minor non-core issue with no primary workflow/accessibility impact, documented with owner and disposition.

P3: speculative/future product enhancement.

P0/P1 cannot be waived by score.

## Scoring authority

- Machine validator verifies required evidence, criteria state, numeric scores, hashes and gates. It does not judge aesthetics.
- Implementer may provide a self-score, labelled self-assessed.
- Independent reviewer records acceptance score and real visual/functional review.
- Maintainer resolves benchmark/scope exceptions.

A screenshot does not prove behavior. A test does not prove visual quality. A score without real artifact and interaction evidence is invalid.

## Hill-climb loop

1. Define expected behavior/reference.
2. Capture baseline real-app screenshots and action results.
3. Reproduce defects and create focused failure cases.
4. Fix root cause in a small vertical slice.
5. Re-run focused/related regression tests.
6. Capture same states in same environment.
7. Compare outcome and visuals.
8. Re-score dimensions independently.
9. Continue until every dimension ≥9.0 and all gates pass.
10. Record exact SHA and receipt.

Each iteration must follow a reproduced defect, measurable discrepancy or failed criterion, not arbitrary speculation.
