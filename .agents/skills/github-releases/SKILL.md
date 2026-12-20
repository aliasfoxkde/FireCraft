---
name: github-releases
description: Plan, prepare, validate, or publish clean GitHub releases with strict version naming, SemVer tags, curated changelogs, minimal release details, deployment provenance, and artifact checksums. Use for versioning, tags, release notes, or release automation.
---

# GitHub Releases and Versioning

Create releases that are minimal, predictable, and traceable to an exact source revision and deployed build. The canonical policy is [GitHub Operating Standard](../../../docs/GITHUB_OPERATING_STANDARD.md).

## Workflow

1. **Inspect state.** Read the product version source, root changelog, Git tags/releases, last released commit, active branch/HEAD, pending changes, package manifests, build pipeline, and deployment provider. Do not infer the next version from a random filename, current date, CI run number, or generated version label.
2. **Select the version.** Apply the rules in [versioning and tags](references/versioning-and-tags.md). For a new project with no published release, start at v0.1.0. Reserve v1.0.0 for a working, relatively polished MVP that satisfies the documented release gate.
3. **Prepare the changelog.** Curate user-visible changes under the correct version in root CHANGELOG.md. Exclude internal noise, merged-PR dumps, and changes not present in the candidate commit. Keep unreleased work under [Unreleased].
4. **Build and verify the candidate.** Run the required CI gates against the exact candidate commit. Verify package versions, compatibility/migration notes, assets, security review, and release artifact provenance. If a deployment applies, wait for the actual completed deployment result within the current task and verify its source SHA.
5. **Create a clean tag and release.** Use the exact vX.Y.Z version as the Git tag and GitHub release title—no extra phrase, product tagline, date, emoji, or random suffix. Prefer an annotated, signed tag when supported. Never move an existing published tag to a different commit.
6. **Write minimal details.** Link directly to this version's changelog section. If deployed, include the immutable/version-specific deployment URL and exact source commit SHA. Add only an essential upgrade/breaking/security note or required distribution asset reference. Read [release details and deployment provenance](references/release-notes-and-deployment.md).
7. **Publish only after verification.** Prefer a draft while validating notes/assets; publish after checking tag target, full release body, pre-release state, artifacts/checksums, and the deployment URL. Do not publish a release or deploy unless the user authorized that action.
8. **Verify the published record.** Read the GitHub release/tag back and confirm exact title, tag name, commit SHA, body, assets, and prerelease/latest flags. Verify the deployment URL still resolves to the intended build. Record evidence and limitations.

## Release invariants

- First published release: v0.1.0, unless a real pre-existing release/tag history already exists.
- Version title: exactly v0.1.0, v0.1.1, etc. Version only.
- v1.0.0 is a maturity milestone, not a vanity version or an arbitrary next integer.
- Root CHANGELOG.md is the canonical curated history; a release body links the exact version entry.
- Release metadata must identify the actual commit and deployment. Never state a mutable production URL as an immutable version preview.
- Do not create duplicate releases, re-tag public versions, attach junk/temporary build output, or claim a deployment/check that did not finish and pass.

## Conditional references

- Read [versioning and tags](references/versioning-and-tags.md) for SemVer, version increments, pre-releases, and the v1.0.0 gate.
- Read [release notes and deployment provenance](references/release-notes-and-deployment.md) for the minimal body, Cloudflare Pages URLs, assets, and validation checklist.
- Use [GitHub Repository Standards](../github-repository/SKILL.md) for repo metadata, PR labels, and branch rules.
- Use [GitHub Actions](../github-actions/SKILL.md) when changing release automation.
