# Audit Records and Validation

## Finding record

```text
ID: <stable within this audit>
Class: objective | documentation | architecture candidate | subjective
Evidence: <path, rule/check, observed result and commit/date>
Impact and confidence: <who is affected; confirmed or inferred>
Disposition: fix in scope | task | exception | leave with reason
Acceptance: <observable check>
```

Do not make a static scanner decide whether prose is useful or architecture is sound. A deterministic finding should include a stable rule ID and exact path/line when available. Review the relevant rule before changing a file.

## Task record

```text
Task: <stable ID and one result>
Scope / exclusions: <files and boundaries>
Depends on: <IDs or none>
Acceptance: <command or human review and expected evidence>
Risk / rollback: <failure consequence and recovery>
Owner / status: <owner>; todo | active | passed | blocked
Receipt: <commit, PR, report, or reason blocked>
```

Keep one canonical ledger or tracker. Receipts append observed results; they are not a second task queue.

## Validation sequence

1. Run the existing documentation linter, link checker, orphan check, metadata validator, or structure scanner if present.
2. Inspect every path move in diff and search old references across docs, scripts, workflows, package metadata, and release automation.
3. Validate links, anchors, frontmatter, host-native metadata and navigation.
4. Run the repository's normal gates that cover changed behavior. Documentation-only work does not justify unrelated expensive builds.
5. Report exact commands and outcomes, including skipped, unavailable, or blocked checks.

If a scanner has not measured false positives, start report-only. Exceptions should be narrow, evidenced, owned, and reviewable; do not add blanket suppression to green a gate.
