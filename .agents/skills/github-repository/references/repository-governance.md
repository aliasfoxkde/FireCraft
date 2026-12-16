# Collaboration and Repository Governance

## Branch and merge model

Use a small, explicit branch model:

- main is the default integration branch and must remain releasable or meet the project's stated development policy.
- Use short-lived task branches such as feat/<topic>, fix/<topic>, docs/<topic>, refactor/<topic>, and chore/<topic>.
- Avoid permanent personal branches, unbounded feature branches, and branch names carrying arbitrary dates/build numbers.
- Use release branches only when the maintenance/support model actually requires parallel release lines.

Prefer pull requests for reviewable changes. A PR should be scoped to one cohesive outcome, link its issue/task where appropriate, state impact/risk, summarize important decisions, and include exact test evidence. Keep PR titles and descriptions factual; do not add release-version strings to a PR title unless the change is specifically a release-management PR.

Choose a merge strategy deliberately. Squash merge is useful for a clean mainline when individual branch commits are implementation steps; preserve merge commits when branch topology or signed history matters. Rebase merge is appropriate only when linear history and commit preservation are both desired. Document the chosen strategy and align commit rules with it.

## Commit conventions

Conventional Commits is an optional convention, not a GitHub requirement. Adopt it when consistent history, release automation, or changelog generation benefits from it:

~~~text
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
~~~

Typical types include feat, fix, docs, refactor, perf, test, build, and chore. A BREAKING CHANGE: footer marks a breaking change. Do not mix incompatible commit styles in one repository or assume commit prefixes prove the final user-visible effect. Review the merged PR and actual diff before assigning a release category.

## Labels and triage

Keep labels small and action-oriented. A practical starter taxonomy is:

| Purpose | Example label |
|---|---|
| Change type | type: bug, type: feature, type: docs, type: maintenance |
| Priority | priority: critical, priority: high, priority: normal, priority: low |
| Status | status: triage, status: blocked, status: needs-info |
| Release impact | release: breaking, release: feature, release: fix, release: ignore |
| Contributor discovery | good first issue, help wanted |

Do not create near-duplicate labels or labels no workflow consumes. Reserve good first issue and help wanted for work that is genuinely scoped and supported. If automatic PR labeling is desired, install/configure a labeler action and commit its config; labeler.yml alone does nothing. Ensure automatic labeling does not override a maintainer's intentional classification.

## CODEOWNERS

- Prefer .github/CODEOWNERS for a GitHub-focused repository.
- Use the actual GitHub usernames or teams with explicit write access; validate every owner.
- Put broad defaults first and specific overrides later. The last matching pattern wins.
- Keep patterns case-correct; CODEOWNERS does not support every gitignore feature (notably negation and character classes).
- Use one owner line for all owners of a pattern.
- Keep the file small and validate GitHub's parsed errors after updating it.
- CODEOWNERS only requests reviews; configure branch rules/rulesets to require code-owner review when required.
- The CODEOWNERS file on the PR base branch controls review requests.

Avoid a catch-all owner until a valid default reviewer is chosen. Do not invent placeholder accounts or teams.

## Rulesets and branch protections

GitHub branch protections/rulesets are configured in repository or organization settings, not by adding a magic YAML file to .github/. A checked-in configuration file may describe intended policy but is not itself enforcement.

Select controls based on project risk and contributor model. Common controls for a maintained application/library:

- Prevent branch deletion and force-push for protected branches/tags.
- Require a pull request before changes to the default/release branches.
- Require meaningful review; request CODEOWNERS where owner coverage is real.
- Require the exact CI checks that apply to the project.
- Dismiss stale approvals or require approval of the most recent reviewable push when risk warrants.
- Require conversation resolution where inline review is used.
- Require linear history only when compatible with the chosen merge method.
- Restrict creation/update/deletion of release tags where the project has a stable release process.

Do not blindly enable every toggle. Confirm the CI job names and event triggers first; required checks with unstable names or matrix variations create friction. Avoid required workflows that do not run for the PR event. For a small single-maintainer project, set controls that meaningfully reduce accidental damage without creating an impossible approval gate.

After configuring rulesets, inspect their active enforcement status, target branches/tags, bypass list, required checks and source apps through GitHub. A successful API write or a checked-in Safeguards JSON is not proof the rule is active.

## Security and access baseline

- Grant least-privilege repository roles; review collaborators, deploy keys, GitHub Apps and tokens.
- Require MFA for maintainers where available and appropriate.
- Enable Dependabot alerts/security updates when available; configure version updates only for real package ecosystems/directories.
- Enable secret scanning and push protection where available; do not assume plan/visibility entitlement.
- Use private vulnerability reporting and a reviewed SECURITY.md.
- Keep secrets in the GitHub environment/repository secret store, not workflows, issues, logs, caches, artifacts or documentation.
- Protect production deployments with an environment, reviewer gates where appropriate, and narrowly scoped credentials.
- Treat external actions, apps, bots, reusable workflows and third-party skill sources as supply-chain dependencies.

## Completion checklist

- [ ] Branch names, merge strategy, and PR requirements are documented.
- [ ] Issue/PR template questions are relevant and concise.
- [ ] Labels have clear owners and use cases.
- [ ] CODEOWNERS paths and identities are valid.
- [ ] Dependabot entries match manifests and directories.
- [ ] Branch/ruleset settings were checked on GitHub, not merely described.
- [ ] Security settings and reporting routes were verified or explicitly left unverified.
