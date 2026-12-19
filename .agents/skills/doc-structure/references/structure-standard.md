# Documentation and Structure Reference

Use these as decision rules, not a mandatory tree. Repository instructions, language tooling, hosting behavior, and existing useful conventions take precedence.

## Root files

Keep the root README as the landing page. Preserve agent instructions, license and any required citation file. Keep manifests, lockfiles, build/lint configuration, CI, and hidden tooling where their ecosystem expects them. Put standalone documentation in `docs/` or a host-specific location only after checking consumers, package metadata, release automation, links, and scripts.

Treat host-recognized documents as integration points, not ordinary prose placement. For GitHub, `CONTRIBUTING.md` and `SECURITY.md` are supported in the repository root, `.github/`, or `docs/`. GitHub selects `.github/` first, then root, then `docs/` when duplicates exist. Choose one canonical copy; when the repository places these files under `.github/`, update local and published links and remove the old copies. Verify current GitHub behavior from official documentation before making a host-discovery claim. Apply the same check to CODEOWNERS, issue forms, PR templates, and other host-native files rather than guessing their paths.

For GitHub's supported community-file locations and precedence, see [contribution guidelines](https://docs.github.com/en/communities/setting-up-your-project-for-healthy-contributions/setting-guidelines-for-repository-contributors) and [default community health files](https://docs.github.com/en/communities/setting-up-your-project-for-healthy-contributions/creating-a-default-community-health-file). Security policy setup is documented in [Adding a security policy](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/add-security-policy).

## A useful documentation map

`docs/README.md` is the concise route to authoritative material. Inventory every maintained document and give it one clear index route. Avoid repeating the same links under a second “more” list. Add categories only when there is content for them. Common purposes include:

| Purpose | Possible location | Keep distinct from |
|---|---|---|
| System boundaries and data flow | `architecture/` | Unapproved redesign proposals |
| Durable choices and consequences | `decisions/` or established ADR path | Current implementation status |
| How to use, develop, deploy, or integrate | `guides/` | Historical receipts |
| API, CLI, protocol, schema, events | `interfaces/` | Example-only snippets |
| Verified reusable findings | `knowledge/` | Raw research notes |
| Stable lessons and pitfalls | `memories/` | Raw transcripts or task histories |
| Proposed or active future work | `planning/` | The authoritative task queue |
| Executable task specs | Existing tracker or `tasks/` | A second competing backlog |
| Dated run, audit, or implementation evidence | `progress/`, `audits/`, or established equivalents | Live state claims |
| Stable technical reference | `reference/` | Tutorials |
| Superseded but valuable records | `archive/` | Unindexed deletion |

These names are suggestions. Preserve meaningful specialized categories such as `handoffs/`, `testing/`, or `benchmarking/`. Do not merge near-duplicate folders before checking references, scripts, CI, and ownership.

Keep dated audit and run evidence separate from current procedure and status pages. Use a directory such as `docs/audits/` when there are multiple dated audits; a historical report's old conclusion must remain visibly tied to its date and evidence scope.

## Authority and freshness

Use a small authority map when readers otherwise have to guess. A repository may use a current-state page for reconciled status, a source-of-truth map for question-to-document routing, a single task ledger for work, and dated receipts for what a command or deployment actually observed. These are useful roles, not required filenames.

Every live claim must be scoped to evidence: exact commit/service, observation time, command or source, result, and limitations where relevant. A dated plan or successful old CI run describes that point in time only. Missing or inaccessible evidence is `unknown`/`blocked`, not success.

Lifecycle labels may include `draft`, `proposed`, `active`, `current`, `completed`, `superseded`, `historical`, or `archived`. Apply only the metadata the repository can maintain. Mutable status documents benefit from an owner, review date, source, and successor; historical receipts retain their original date and scope.

## README and folder navigation

The root README answers what the project is, who it serves, how to start, where details live, how to contribute/test, and its license. Keep it as an overview, not an exhaustive spec or backlog. A docs index links to the main authorities. Add a folder index when the folder has enough material that a reader needs routing; do not add empty or one-file indexes for symmetry.

## Naming, duplication, and archive

Use descriptive, predictable names for new files, following established local conventions. Prefer links to repeated content and choose a single source of truth. Keep plans, task execution, reference, and history in focused documents. Preserve valuable history: archive it with provenance and backlinks rather than deleting by age.
