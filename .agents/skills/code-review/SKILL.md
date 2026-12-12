---
name: code-review
description: Review FireCraft changes against repository standards and the originating spec as two separate axes.
disable-model-invocation: true
---

# FireCraft two-axis code review

Use this skill for a branch, PR or working-tree review. Review the changes from a fixed point; do not review the entire repository as a substitute for reading the diff.

## 1. Pin the review range

- Resolve and record the exact base SHA and head SHA.
- Confirm the diff is non-empty.
- Inspect the merge-base diff, untracked files and commit list.
- Read the originating issue/spec and acceptance criteria.
- If there is no spec, state “No originating spec found” and do not invent one.
- Inspect recent changes around the touched files to catch already-fixed or known behavior.

## 2. Standards axis

Read every relevant repository standard before judging the diff: AGENTS.md, CLAUDE.md, Cargo lints, architecture/layer rules, security/license/clean-room rules, formatting and documentation conventions, current ADRs and applicable skills.

Review for:

- Violations of explicit FireCraft rules.
- Dependency direction and native/WASM feature leakage.
- Panic/unwrap/expect and error handling in production paths.
- Direct document mutation bypassing Session, history, dirty state or cache invalidation.
- Duplicate command or format logic.
- Unbounded parsing, decompression, memory or job execution.
- License, attribution, clean-room and source-provenance issues.
- Speculative generality, unnecessary seams, shallow modules and middle-man indirection.
- Missing regression tests at the interface.
- Documentation or task-ledger drift.

Documented repository rules override generic code-smell heuristics. A smell is a judgement call, not an automatic violation. Do not report what CI/lints already catch as if it were a separate manual finding.

## 3. Spec axis

Review only whether the change meets the originating spec:

- Requirements missing or only partially implemented.
- Behavior that appears implemented but is incorrect.
- Error paths, cancellation, data migration or recovery not covered.
- Unsupported or partial behavior presented as complete.
- Scope creep not requested by the task.
- Acceptance evidence missing or weaker than the spec requires.

For architecture/consolidation work, explicitly check the intended old-path deletion test and whether the former owner still implements the same behavior.

## 4. Report format

Keep the axes separate. Do not merge, rank or let one excuse the other.

### Standards

For every finding: severity, file/line, violated rule or heuristic, impact, evidence and concrete correction. Mark hard standards violations separately from design judgement calls.

### Spec

For every finding: severity, requirement reference, file/line, missing/incorrect behavior, expected behavior and regression proof required.

### Verified areas

List important areas checked with no finding, and exact commands/tests actually run. Distinguish inspected from executed.

### Summary

State finding counts per axis and the worst finding within each axis. Do not invent an overall score. Do not claim the patch is safe because CI is green if the spec axis has gaps.

## Review discipline

- Prefer specific, reproducible findings over generic advice.
- Do not request unrelated refactors in a focused PR.
- Do not suppress findings by broad lint allowances.
- Re-check every finding against the current branch; avoid stale reports.
- Never state tests passed unless you ran them or have a matching exact-SHA CI receipt.
- Do not close an issue, approve, merge, publish or change a release as part of reviewing.
