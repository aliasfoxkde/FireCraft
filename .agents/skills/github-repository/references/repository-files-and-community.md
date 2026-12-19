# Repository Files and Community Health

This reference defines where files belong and what GitHub actually recognizes. Treat the target repository's existing contracts as authoritative; this standard is a default, not a quota.

## Recommended layout

~~~text
repository/
├── README.md
├── LICENSE
├── CHANGELOG.md
├── THIRD-PARTY-NOTICES.md
├── src/                         # project-defined
├── docs/                        # product/technical documentation
└── .github/
    ├── ISSUE_TEMPLATE/
    │   ├── bug_report.yml
    │   ├── feature_request.yml
    │   └── config.yml
    ├── PULL_REQUEST_TEMPLATE.md
    ├── CODEOWNERS
    ├── CODE_OF_CONDUCT.md
    ├── CONTRIBUTING.md
    ├── SECURITY.md
    ├── SUPPORT.md
    ├── FUNDING.yml              # only when real destinations exist
    ├── dependabot.yml
    ├── labeler.yml              # only when a labeler action consumes it
    ├── release.yml              # only when GitHub generated notes are used
    ├── workflows/
    │   ├── ci.yml
    │   └── release.yml
    └── actions/
        └── action-name/
            └── action.yml
~~~

The exact contents depend on the product, stack, distribution model, project size, and actual maintainers. Do not add empty placeholders just to match this tree.

## Placement rules

| File or directory | Preferred location | Notes |
|---|---|---|
| README.md | Repository root | Product overview, quick start, status, links to deeper docs |
| LICENSE | Repository root | GitHub detects a repository license from the root; do not replace it with a pointer |
| CHANGELOG.md | Repository root | User-facing history; link to it from release details and README |
| THIRD-PARTY-NOTICES.md | Repository root | Attribution/license inventory; link from README and include where distribution requires |
| CODE_OF_CONDUCT.md | .github/ (or root/docs) | Select a standard the maintainers can enforce; include a real reporting route |
| CONTRIBUTING.md | .github/ (or root/docs) | Contributor setup, commands, review expectations, and acceptance |
| SECURITY.md | .github/ (or root/docs) | Private vulnerability-reporting path and supported response expectations |
| SUPPORT.md | .github/ (or root/docs) | Supported help channels and what belongs in public issues |
| FUNDING.yml | .github/ | Use only real supported funding destinations; never add invented handles |
| CODEOWNERS | .github/CODEOWNERS | One file per branch; owners must have repository write access |
| Issue forms/templates | .github/ISSUE_TEMPLATE/ | YAML forms, Markdown templates, and optional config.yml |
| PR template | .github/PULL_REQUEST_TEMPLATE.md | A single concise template; directory templates only when multiple are useful |
| Dependabot | .github/dependabot.yml | Required path; configuration version 2 |
| Release note categories | .github/release.yml | Only affects GitHub's automatically generated release notes |
| Workflows | .github/workflows/*.yml | GitHub Actions discovers workflow files here |
| Local actions | .github/actions/<name>/action.yml | Each local action has its own metadata file and implementation |
| Labeler config | .github/labeler.yml | Not a GitHub-native feature by itself; an installed action must read it |
| Wiki pages | GitHub Wiki repository | Not published by placing files in .github/wiki/ |

GitHub's community-health-file lookup supports multiple locations. For supported files present more than once, .github/ takes precedence over the repository root, which takes precedence over docs/. CODEOWNERS lookup has the same .github/, root, docs/ precedence. Do not keep shadow copies: maintain one authoritative file. An established root-level CONTRIBUTING.md or SECURITY.md is already valid; do not move it merely for cosmetic uniformity without updating links and consumers.

## Root README and user-facing documents

The README should answer, in this order: what the project is, who it is for, how to install/run the smallest useful path, current maturity/support status, and where to find docs, contribution instructions, security reporting, changelog, license, and third-party notices. Avoid duplicating full manuals in README.

Keep the changelog and third-party notice index at the root so they remain visible to users and package/distribution tooling. A README link to third-party notices is mandatory when the project redistributes third-party components requiring attribution. Preserve the license text and upstream attribution; do not treat the notices file as a replacement for individual license obligations.

A useful third-party notice entry records: component name, upstream project/source URL, exact version or commit, license identifier and license text/location, copyright/attribution notice, local modifications, and distribution scope. Validate entries against the actual dependency/build inventory; never infer a component is redistributed merely because it is used in development.

## Issue templates

Prefer YAML issue forms for structured reports when GitHub Forms can express the required fields. Keep the number of required fields low. A bug form should collect:

- A concise summary and affected version/commit.
- Reproducible steps and expected versus observed behavior.
- Environment details only when they affect diagnosis.
- Sanitized logs/screenshots with a warning not to include secrets or personal data.

A feature form should capture the problem/use case, proposed outcome, constraints, and acceptance criteria—not force the reporter to design the implementation.

Use .github/ISSUE_TEMPLATE/config.yml for contact links and blank-issue policy. Keep a blank issue path available when unexpected, security, or support contexts require it. Vulnerability reports must follow the private channel in SECURITY.md; do not invite sensitive exploit disclosure through public issue forms.

## Pull request templates

A PR template should prompt for the problem/outcome, material implementation notes, linked issue/task, tests and exact results, documentation/configuration updates, user-facing impact, security/accessibility/data implications where relevant, and deferred checks. Keep checkboxes meaningful and remove sections irrelevant to a small repository.

Do not require generic boilerplate such as repeated statements that code is tested when the template can capture the specific command and observed result. Templates help collect evidence; they do not validate it.

## Community policy files

- **CODE_OF_CONDUCT.md:** choose an established code and adapt required contact/response details. Adopt it only if maintainers are willing and able to apply it. Preserve attribution and license terms when a third-party code is adopted.
- **CONTRIBUTING.md:** describe the actual contribution path, supported branches, test/lint/build commands, coding conventions, issue/PR process, review expectations, and release workflow.
- **SECURITY.md:** direct reporters to a private advisory/contact route, state supported versions and response expectations only when those promises are staffed, and explain what information is safe to provide. Do not publish secrets or detailed exploit payloads in public issue templates.
- **SUPPORT.md:** distinguish bug reports, feature requests, user questions, and security reports. Link supported channels only; do not promise response times without an owner.
- **FUNDING.yml:** use valid provider-specific fields and current accounts. Omit the file if no destination exists.
- **ACCESSIBILITY.md:** consider it when the project needs an explicit accessibility statement, known barriers, or an accessible reporting route.

## Wiki distinction

GitHub Wiki content is edited through the repository's Wiki feature and stored in a separate <repository>.wiki.git repository. An ordinary wiki/ source directory can be versioned and reviewed, but GitHub does not automatically publish it as the wiki. If keeping source pages in the main repository, document the synchronization command/process, internal link conversion, and live verification step. Prefer docs/ for product documentation unless a source mirror has a clear operational purpose.
