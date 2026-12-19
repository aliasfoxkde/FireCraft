---
name: github-repository
description: Establish, audit, or maintain a GitHub repository's structure, community health files, collaboration workflow, ownership, labels, dependency automation, and branch governance. Use for GitHub repository setup or hygiene, not routine code changes.
---

# GitHub Repository Standards

Apply the project's documented GitHub conventions consistently. Read [the operating standard](../../../docs/GITHUB_OPERATING_STANDARD.md) first; use the focused references below only for the parts in scope.

## Workflow

1. **Discover before editing.** Confirm the owner/repository, default branch, remote and exact HEAD, access level, rulesets/branch protections, existing releases/tags, README, license, contribution/security guidance, `.github/` contents, workflows, issue/PR templates, labels, Dependabot, and current docs authority. Preserve unrelated working changes.
2. **Map the current state.** Record which files and host settings already exist, their actual locations, what GitHub recognizes, and what is absent. Do not treat a file name or checked-in YAML as proof that a host setting or workflow is active.
3. **Choose the smallest coherent scope.** Prefer the standard locations in the operating standard. Do not create every possible file, duplicate a community file in multiple locations, move established files without checking links/consumers, or add placeholders for nonexistent maintainers, support channels, funding accounts, or policies.
4. **Implement repository metadata.** Where justified, add issue forms/templates, PR template(s), ownership rules, community health documents, Dependabot configuration, labeler configuration only when its action is installed, and concise repository navigation. Make every template collect useful information without burdening contributors.
5. **Configure host controls separately.** Recommend or configure branch rulesets, required checks, merge policy, security features, and Actions settings only when access and intent permit. Clearly distinguish checked-in configuration from settings that require GitHub's UI/API.
6. **Validate.** Check paths and file names, YAML syntax, CODEOWNERS owner validity and ordering, issue-form schema, local Markdown links, template rendering, Dependabot ecosystem/directory coverage, and required CI names. Verify active settings through GitHub after changes.
7. **Report evidence.** Summarize files changed, settings actually verified, checks run, unresolved decisions, and the commit/PR. Never claim enforcement from documentation alone.

## Required invariants

- Keep the root README concise and navigational. Keep GitHub-specific automation and collaboration metadata in `.github/` by default.
- Keep root-level product documents discoverable: `README.md`, `LICENSE`, `CHANGELOG.md`, and `THIRD-PARTY-NOTICES.md` normally remain at the repository root. Link third-party notices from the README.
- GitHub recognizes supported community health files in `.github/`, the repository root, or `docs/` (with documented precedence). Use one canonical copy only.
- A GitHub Wiki is a separately managed feature/repository. A folder named `wiki/` in the source repository is ordinary tracked content unless an explicit publishing process syncs it.
- Do not manufacture people, teams, contact addresses, funding destinations, support URLs, or policy commitments.
- Branch rulesets and repository settings are host-side controls; a workflow file or a JSON template does not prove that they are enabled.

## Conditional references

- Read [repository file placement](references/repository-files-and-community.md) when adding or moving `.github/` content.
- Read [collaboration and governance](references/repository-governance.md) when working on branches, PRs, labels, CODEOWNERS, access, or protection.
- For a version/tag/release operation use [GitHub Releases](../github-releases/SKILL.md).
- For Actions workflows, local actions, or CI/CD security use [GitHub Actions](../github-actions/SKILL.md).
