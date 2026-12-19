---
name: repo-hygiene
description: Audit and improve a repository's structure, documentation, ownership, lifecycle, and quality controls. Use for repository cleanup and onboarding; use doc-structure for documentation-only work.
---

# Repository Hygiene

Produce a verified repository inventory, fix in-scope hygiene defects, and leave a concise record of findings and remaining risks. Keep source architecture and application behavior stable unless the user asks to change them.

## Workflow

1. Read repository instructions, status, remotes, manifests, CI, and existing documentation indexes. Establish the repository identity and current revision from Git, not a stale document.
2. Classify root files and documentation by purpose, authority, audience, owner, and lifecycle. Treat templates and historical records as distinct from current instructions.
3. Compare the actual tree with local policy and host behavior. Check links and references before moving files; inspect scripts, workflows, metadata, and consumers for path assumptions.
4. Create atomic changes. Preserve useful history, avoid empty standard folders, retain required manifests and tool configuration, and update canonical indexes when moving maintained docs.
5. Run focused structure/link checks and the repository's existing quality gates. Record verified results separately from inaccessible, stale, or unverified state.

For a documentation-focused pass, use [doc-structure](../doc-structure/SKILL.md). For a measured, multi-phase quality remediation, use [baseline-audit](../baseline-audit/SKILL.md). For the extracted repository rules and source boundaries, read [hygiene audit guidance](references/hygiene-audit.md).

## Completion

Every in-scope finding has a disposition and evidence. The tree, links, indexes, and configuration references agree, or unresolved items name the exact blocker and next action.
