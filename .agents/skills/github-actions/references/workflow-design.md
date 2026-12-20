# Workflow Design and Reuse

## Organize workflows by outcome

Use a small number of clearly named workflow files in .github/workflows/. Examples include:

- ci.yml: required formatting, lint/type, tests, build and documentation checks.
- security.yml: code/dependency/security scans when supported and enabled.
- release.yml: tag-driven artifact build, checksums, attestations, and release publication.
- deploy.yml: deploy a tested revision to a named environment.
- scheduled.yml: bounded periodic maintenance or deeper validation.

Do not create one workflow per tiny command or combine unrelated deployment and CI trust domains into a monolithic workflow. Give jobs stable, semantic names; required status checks should not change casually.

## Triggers and trust context

Choose only necessary triggers: push, pull_request, workflow_dispatch, schedule, release, and tag pushes as appropriate. Avoid running expensive full deployment jobs on every event. Ensure required checks run on pull requests and on the branch events that protection expects.

Fork pull requests are untrusted. They commonly run under restricted tokens without secrets; preserve that model. A workflow running on pull_request_target uses trusted base-branch workflow content and has elevated context. Do not check out, build, install, or execute pull-request head code in that privileged context. Prefer pull_request for CI that needs to build/test contributor code. Separate untrusted validation from trusted publishing.

## Reusable workflow vs composite action

| Mechanism | Use when | Location |
|---|---|---|
| Regular workflow | Owns event triggers, jobs, permissions, environments, orchestration | .github/workflows/*.yml |
| Reusable workflow | Reuses a complete job/pipeline, potentially multiple jobs and outputs | .github/workflows/<name>.yml with workflow_call |
| Composite action | Reuses steps as one step in a job | .github/actions/<name>/action.yml |
| JavaScript/Docker action | Requires a packaged runtime or containerized execution | Dedicated action repository or local action folder |

Do not use a composite action when the work needs independent jobs, job-level permissions, matrix strategy, or a workflow environment. Do not use a reusable workflow just to hide one or two trivial steps. Reusable workflows and composite actions have different inputs, secret handling, logging, and invocation semantics.

Reusable workflows must declare on: workflow_call, typed inputs, required secrets only when needed, and useful outputs. Treat a called workflow as code running with the caller's context; pin cross-repository references to an immutable revision.

## Deterministic CI

- Use a pinned toolchain/runtime and project lockfiles.
- Use the repository's package manager and locked install mode.
- Set explicit job/step timeout-minutes to bound hangs.
- Use concurrency groups to cancel superseded PR runs when safe; do not cancel deployment/release workflows that must complete.
- Cache only reproducible dependency inputs. Do not cache secrets, credentials, mutable build output across trust boundaries, or untrusted data that could poison privileged builds.
- Upload artifacts with descriptive names tied to run/commit/platform; set retention intentionally.
- Keep logs useful but redact secrets/PII; do not dump environment variables or tokens.
- Make failures fail the workflow. Avoid continue-on-error on required gates unless the result is clearly treated as advisory and not required.
- Separate quick PR checks from scheduled/release-only expensive tests when the required PR contract is explicit.
- Preserve test reports, coverage, mutation results, accessibility evidence, and provenance as artifacts only when they are useful and safe.

## Deployment workflow

- Build once from the exact commit and promote the same artifact when the platform supports it.
- Separate untrusted PR preview deployment from production deployment.
- Use environment-level protection and secrets for production.
- Require successful build/test, a protected tag/branch, and any required approval before publishing.
- Record deployment ID/URL and source commit SHA.
- Smoke-test the exact deployment after publishing.
- Keep rollback procedure and ownership documented.

## Release automation

A tag-triggered workflow should validate tag format, verify that the tag points to an approved commit, run release gates, build artifacts once, calculate checksums, create provenance/attestations where supported, and publish a draft release for review. Publishing the release should occur only after notes/assets have been verified.

Do not automatically derive a release version from workflow run count, current time, random IDs, branch aliases, or the LLM's guess. The canonical version comes from product policy and tag history. See the release skill.

## Required check integration

Before changing a job's name:

1. Inspect rulesets/branch-protection requirements.
2. Search for every consumer of the old job/check name.
3. Update configuration only after the new stable name exists on a representative PR.
4. Verify GitHub records the expected check from the correct app/source.
5. Do not mark an advisory job as required merely because it is green on a local run.
