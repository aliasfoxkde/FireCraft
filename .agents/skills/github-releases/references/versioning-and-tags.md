# Versioning and Git Tags

## Canonical version model

Use Semantic Versioning 2.0.0 for the version identifier. The leading v is the project's Git tag/release-title convention; it is not part of the SemVer core value.

| Element | Rule |
|---|---|
| First public release | v0.1.0 |
| Subsequent bug-compatible fixes | Increment patch: v0.1.1, v0.1.2 |
| Backward-compatible feature set | Increment minor: v0.2.0, v0.3.0 |
| Breaking or substantial changes before 1.0 | Remain within 0.y.z; increment according to the product's established pre-1.0 policy and document compatibility impact |
| Stable MVP milestone | v1.0.0, only after the release gate below |

When no published tag/release exists, the first release is exactly v0.1.0. Do not derive the first version from dates, commit counts, issue numbers, arbitrary counters, an AI-generated suggestion, or an unrelated package. If a real published history already exists, inspect and reconcile it before selecting the next version; do not overwrite that history to force the convention.

Under SemVer, the numeric version is MAJOR.MINOR.PATCH: major for incompatible public API changes, minor for backward-compatible functionality, and patch for backward-compatible fixes. SemVer explicitly treats 0.y.z as initial development, where anything may change. This project still increments versions deliberately and documents compatibility changes; do not imply an unsupported stability guarantee during 0.x.

## Pre-release identifiers

Use a pre-release suffix only when there is a real preview channel, e.g.:

- v0.2.0-alpha.1
- v0.2.0-beta.1
- v0.2.0-rc.1

Keep the tag and release title identical, including the pre-release suffix, and mark the GitHub release as a pre-release. Do not publish multiple channels or suffix schemes without a stated testing/use case. SemVer pre-release identifiers have lower precedence than the corresponding normal version.

Avoid build metadata in public version tags unless a consumer contract explicitly needs it. Build metadata does not affect SemVer precedence and is not a substitute for deployment/source provenance.

## The v1.0.0 release gate

The version v1.0.0 is reserved for a working and relatively polished minimum viable product. It must not be used simply because a project has existed for a while, a milestone was reached, or an automated system increments a number.

Require evidence that:

1. The primary user journeys work end to end on supported platforms.
2. The advertised MVP scope is implemented; known exclusions are explicit.
3. Critical/high-severity bugs, data-loss paths, and security blockers are resolved or have an approved, disclosed mitigation.
4. Installation, configuration, operation, upgrade, troubleshooting, and support documentation are usable.
5. Public interfaces/configuration have been reviewed for stability; breaking changes and migration paths are documented.
6. CI and release validation are repeatable against a pinned commit, and packaging/deployment artifacts are tested.
7. Accessibility, privacy, performance, and recovery checks appropriate to the product have evidence.
8. There is a maintainer/support path and a way for users to report security issues.
9. Changelog, licenses/third-party notices, and distribution obligations are current.

A project may remain in 0.x for as long as these conditions are not met. The release gate should be tailored to the product and risk; do not claim every criterion is applicable without review.

## Git tags

- Use one canonical tag per version: vMAJOR.MINOR.PATCH[-prerelease].
- Point the tag at the exact commit that passed release gates.
- Prefer annotated tags; sign them where a supported signing identity and verification path exist.
- Protect release tags from force updates/deletion when repository rules allow it.
- Never move an already published version tag to another commit. Fix a bad release with a new patch version; correct prose/assets in place only when the underlying tagged source remains the same and repository policy permits it.
- Keep tag, GitHub release title, package version, artifact version metadata, and deployment provenance consistent.
- Verify the tag resolves to the intended full commit SHA after creation.

## Source-of-truth hierarchy

1. Published Git tag identifies the source revision.
2. The product's canonical package/version manifest declares the release version.
3. Root CHANGELOG.md records the curated user-visible contents.
4. GitHub release details link the exact changelog section and any pinned deployment.
5. CI/build/deployment evidence proves which artifacts came from the tagged source.

If multiple packages in a monorepo have independent lifecycles, define explicit per-package version and changelog rules. Do not invent one top-level version that misrepresents independently released components.
