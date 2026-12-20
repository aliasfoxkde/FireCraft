# Release Notes and Deployment Provenance

## Minimal release format

Keep the GitHub release title to the version only. Avoid extra labels such as "Release", product marketing names, build numbers, dates, emojis, "stable", or generated status prose.

The release body should contain only the information a user needs to find the human-readable change history, use the delivered application, and identify the exact source revision.

Recommended body:

~~~markdown
[Changelog](https://github.com/OWNER/REPOSITORY/blob/v0.1.0/CHANGELOG.md#010---YYYY-MM-DD)

[Open deployed app](https://DEPLOYMENT-HASH.PROJECT.pages.dev)

Commit: FULL_40_CHARACTER_COMMIT_SHA
~~~

The changelog link must point to the versioned file/anchor at the release tag, not the moving default branch. Use the actual Markdown anchor generated for the heading in the real changelog. Omit the deployed-app line when no deployable app exists. Omit deployment claims when no verified deployment exists.

If needed, add one short note for a breaking migration, known limitation, required manual upgrade, or security advisory. Link to the authoritative document. Avoid copying the entire changelog into the release body.

## Changelog practice

Maintain root CHANGELOG.md in a human-readable, curated format such as Keep a Changelog:

- [Unreleased] at the top for changes not yet published.
- A dated heading per release, e.g. [0.1.0] - 2026-12-03.
- Focused categories such as Added, Changed, Deprecated, Removed, Fixed, and Security.
- Describe user-visible effects, not every commit or internal refactor.
- Link issue/PR references where they add context.
- Keep dates ISO YYYY-MM-DD.
- Link comparison ranges when the project has a useful tag history.
- Move only included changes from Unreleased into a versioned section after confirming they are present in the release commit.

Do not paste raw git log output. Generated release notes may help identify merged PRs, but curate and review them; exclude automation churn, maintenance noise, duplicate entries, and irrelevant contributors/labels.

## Deployment links that identify a specific version

A production custom domain and a branch alias are mutable: a later deploy changes what they serve. They are useful as the normal entry point, but they do not independently identify the build included in a historical release.

For a deployed app, prefer a provider's immutable or deployment-specific URL. Record the exact source commit SHA beside it. If the provider supplies only a deployment ID/hash rather than a Git SHA in the hostname, preserve both values and verify their association in the provider's deployment record.

### Cloudflare Pages

Cloudflare Pages provides hash-based preview deployment URLs in the form:

~~~text
https://<deployment-hash>.<project>.pages.dev
~~~

Cloudflare documents these URLs as deployment-specific aliases that continue pointing to the same deployment until that deployment is deleted. Branch aliases and the production domain move to newer deployments. Cloudflare also documents retention/deletion behavior for older preview deployments; do not promise indefinite availability of a preview URL.

For every release deployment:

1. Confirm that the deployment completed successfully.
2. Inspect its deployment details and verify the source repository, branch/tag or commit.
3. Record the exact full Git commit SHA that produced the deployment.
4. Copy the hash-specific pages.dev URL from the deployment record; do not construct or guess it from the Git SHA.
5. Open the URL and smoke-test the released app.
6. Put the hash URL and commit SHA in the GitHub release body.
7. Optionally include the stable production/custom-domain URL separately, clearly labeled as the current live endpoint and not as a version-pinned reference.

If a Cloudflare deployment-specific URL is unavailable, use the strongest verified provider deployment URL and state its mutability/retention limitation. Never substitute an unverified preview link or mutable production alias while claiming it is a historical version snapshot.

## Assets, checksums, and provenance

Attach only deliverables that users need to consume: platform packages, signed installers, archives, source bundles when necessary, SBOMs, signatures/checksums. Do not attach logs, temporary zips, test outputs, duplicate binaries, raw screenshots, or internal build folders.

For downloadable binaries:

- Build from the exact release tag commit in a clean, controlled workflow.
- Use deterministic/reproducible builds where feasible.
- Publish SHA-256 checksums and validate them after upload.
- Sign artifacts where a real signing and verification process exists.
- Generate build provenance/attestations where supported; verify the subject digest and source revision.
- Keep artifact names predictable: project-v0.1.0-platform-arch.ext; include platform/architecture because they identify the deliverable, not as release-title decoration.
- Ensure each artifact has a user-facing installation/use path and supported-platform note.

Use immutable releases when available and appropriate. Draft first, finish all notes and assets, verify the tag target, then publish. Do not claim immutability merely because a repository has enabled a setting; verify the release state and repository feature.

## Release validation checklist

- [ ] No prior public release is being overwritten or duplicated.
- [ ] Version selected from actual tag history and project policy.
- [ ] Package manifests, tag and release title agree exactly.
- [ ] Tag points to the tested full commit SHA.
- [ ] Changelog contains only changes included in that commit.
- [ ] Release body contains the correct version-specific changelog link.
- [ ] Deployed URL is exact, accessible, and tied to the same commit.
- [ ] Pre-release/latest flags are correct.
- [ ] Assets are necessary, complete, tested, and checksummed/signed where applicable.
- [ ] Security, upgrade, and compatibility notes are accurate.
- [ ] Published release/tag/deployment were read back and verified.
