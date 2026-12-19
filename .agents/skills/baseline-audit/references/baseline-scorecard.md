# Baseline Scorecard

Take a baseline before refactoring, then compare the same scope and tools after each phase. Keep raw outputs and exact commit IDs. A scorecard is a diagnostic, not a composite quality grade.

| Area | Record | Interpretation limit |
|---|---|---|
| Tests | Passed, failed, skipped, ignored, blocked; suite and runtime | Pass rate can hide missing scenarios or skipped tests |
| Code coverage | Line, branch, function/region as available; numerator and denominator | More executed lines do not prove assertion quality |
| Mutation | Killed, survived, timed out, excluded/equivalent; tool/version/scope | Mutation score measures sensitivity, not correctness |
| Static checks | Format, lint, type, compiler/build; new vs baseline warnings | Do not hide old warnings or mix tool versions |
| Docs | Required concepts/pages mapped to authority, tested links, orphan count | A document count is not coverage; define required concepts and links |
| Accessibility | Applicable criteria assessed/passed, open findings, manual coverage | Automated scans cannot establish WCAG conformance |
| Security | Findings by severity/status, exact scanner/profile and scope | No alerts does not prove absence of vulnerabilities |
| CI | Required workflows and jobs at exact head SHA; elapsed/failure reason | A prior commit's green run is stale evidence |
| Architecture | Evidence-backed candidates, affected boundary, tests/seam, accepted decision | Subjective review is not a deterministic numeric score |
| Delivery | Tasks done/blocked/deferred, cycle/rework where measured | Do not compare different scope or risk as if equivalent |

Define each project's target by risk and practical cost. If the user sets a number, retain it as an explicit target but report current measured results and distance to it. Never adjust the denominator, skip failing categories, or inflate scope exclusions to manufacture improvement.
