# Repository hygiene audit guidance

Use these rules when reviewing a whole repository or planning a rollout. Adapt the categories to the project's real needs; consistency does not justify empty folders or broken tooling.

## Inventory and authority

- Record canonical owner/repository, checkout, visibility, status, default branch, exact revision, project type, instructions, docs map, CI, security controls, open changes, and access limits.
- Deduplicate by canonical repository identity while retaining distinct checkout paths where they matter.
- Mark inaccessible or stale evidence `unverified` or `blocked`; never infer health or completion from an old registry.
- Identify one authoritative copy for each maintained policy. Link to it from indexes rather than duplicating its content.

## Structure and lifecycle

- Keep the root README as the landing page. Keep language/package manifests, build and tool configuration, lockfiles, and host-required metadata where their tooling expects them.
- Put community health and collaboration documents in the host-supported location. Verify current host behavior before moving files.
- Give maintained docs an index, purpose, and lifecycle. Separate current instructions from dated audits, plans, research, and archives.
- Before a move, search tracked references, workflow paths, package metadata, generated links, and external publication sources. Preserve history when possible.

## Rollout and quality gates

- Define the standard before a fleet rollout. Start with verified active repositories; inventory deferred or legacy repositories without silently applying the active-repo workload to them.
- Separate documentation organization, architectural refactoring, and functional/security fixes so each change remains reviewable.
- Prefer deterministic checks for links, required files, naming contracts, and metadata. Use scanners for findings they can actually model; do not force structural semantics into a regex-only rule engine.
- Make gates reflect project type and risk. A workflow declaration is not a passing run; preserve commit, command, runner, status, and relevant artifact evidence.

## Ownership and exceptions

- Keep one canonical task ledger per repository. Native issue/project views are projections, not a second hand-maintained backlog.
- Keep provider-neutral policy in `AGENTS.md`. When a client-specific root instruction file exists, declare precedence in both files and verify every referenced skill directory exists.
- Record a policy exception with its rule, evidence-backed reason, owner, path scope, and review or expiry condition. Do not use broad exceptions to hide unrelated findings.
- Label mutable status and dated receipts with their observation date. A historical receipt proves only what was observed then, at that revision and scope.

## Source provenance

This guidance generalizes the repository inventory, canonical documentation, lifecycle, and rollout rules in the Platform-Architecture hygiene audit (`docs/handoffs/PLATFORM_WIDE_REPOSITORY_HYGIENE_AUDIT.md`) and the repository standards stored beside it. The source snapshot is not publicly linkable; see the [AStack source audit](../../../../docs/research/SYSTEM_SKILL_AUDIT_2026-12-04.md) for revision and scope. Those documents describe a specific estate; their counts, paths, statuses, and mandatory fleet work do not transfer to a consuming project.
