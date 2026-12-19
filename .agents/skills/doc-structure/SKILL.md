---
name: doc-structure
description: Audit or improve a repository's documentation system, file placement, navigation, authority, or lifecycle. Use for repository documentation and structure work, not ordinary prose edits or code-only architecture changes.
---

# AStack Documentation and Structure

Make a repository understandable and maintainable without forcing a one-size-fits-all directory tree. Read [the structure reference](references/structure-standard.md) when deciding where material belongs or whether a new category is justified.

## Procedure

1. **Discover the target.** Record repository root, remote, branch, HEAD, working-tree state, project type, instructions, manifests, and existing docs/checks. Treat the target repository's policy as authoritative.
2. **Find its authorities.** Read root instructions, README, docs indexes, current-state and source-of-truth pages, active plans, task ledger, decisions, and relevant receipts. Distinguish current claims from dated observations.
3. **Inventory before judging.** Map root files, every maintained document, docs categories, major source boundaries, GitHub-native metadata, links/orphans, duplicate navigation, validators, and CI. For each document identify its purpose, audience, canonical authority, current/historical status, location, and index entry. Use scoped searches; avoid repeated whole-tree scans.
4. **Audit with evidence.** Compare each document's location with repository policy, actual readers, host discovery behavior, and nearby source-of-truth material. For each finding record path, observed condition, authority/rule, impact, confidence, and evidence. Separate objective violations, clarity improvements, architectural candidates, and subjective preferences.
5. **Plan a bounded change.** Give every task a stable ID when the initiative is multi-step, scope, dependency, acceptance check, and status. Reuse the existing task ledger; do not create a competing backlog.
6. **Change conservatively.** Before moving a file, search all local and published references, update links and automation, preserve history, then verify old paths and duplicate copies are gone. Keep one canonical document and link to it. Keep dated evidence in an audit/history category and preserve its original scope and date.
7. **Validate.** Run the repository's existing documentation/link/orphan checks, skill validation, lint, tests, or CI that cover the edit. Verify host-supported file locations against current official documentation when host discovery matters. Verify the index covers each maintained document and has no duplicate route to the same authority. Do not weaken gates to make a move pass.
8. **Report.** State changed paths, checks actually run, remaining findings, exceptions, and blockers. A structure score or polished index does not establish product health.

## Constraints

- Treat the category list as a menu, not a quota. Add a directory or index only when real content needs it.
- Keep architecture refactors and functional security fixes separate from documentation-only changes where practical. Architecture recommendations are candidates until in scope.
- Move files because their purpose and existing tooling support the destination, not to satisfy a visual preference. Never move manifests, lockfiles, CI config, or required hidden tooling.
- Do not delete a document solely because it is old or misplaced. Archive valuable history with provenance and navigation.
- Leave the target repository's unusual but working conventions intact unless an evidence-backed migration is part of the task.

## Supporting references

- Read [the structure standard](references/structure-standard.md) for root policy, documentation categories, authority, lifecycle, and GitHub locations.
- Read [audit records and validation](references/audit-records.md) for finding, task, and completion schemas.
- If the requested work is a broad quality-baseline audit and systematic remediation, use [AStack Baseline Audit](../baseline-audit/SKILL.md).
- If the requested work turns session lessons into maintained project knowledge, use [AStack Memory Curation](../memory-curation/SKILL.md).
