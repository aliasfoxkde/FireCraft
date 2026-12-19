# GitHub Actions Security

Treat workflow YAML, third-party actions, artifacts, caches, and credentials as production supply-chain inputs.

## GITHUB_TOKEN permissions

Set workflow-level permissions explicitly and default to least privilege. For a read-only CI workflow:

~~~yaml
permissions:
  contents: read
~~~

For a job that does not need a token:

~~~yaml
permissions: {}
~~~

Grant writes at the smallest scope and level possible, e.g. only a release job that creates a release gets contents: write; a deployment job receives only the required deployment/environment permissions. Once any explicit permissions are declared, unspecified permissions are set to none. Do not use broad write-all or grant write access to every job for convenience.

Review permission requirements of every action invoked, including hidden github.token access. Do not assume an action cannot access the token because no token input was visibly passed.

## Pin actions and reusable workflow dependencies

- Prefer an enforced GitHub workflow dependency lockfile where available and applicable.
- Otherwise pin external actions and reusable workflows to a verified full-length commit SHA, not a floating branch or mutable version tag.
- Add a comment with the human-readable release/version for maintainers.
- Verify the SHA belongs to the expected upstream repository, not a lookalike fork.
- Use Dependabot for GitHub Actions dependency updates; review the resolved SHA and upstream changelog before accepting an update.
- Keep local actions reviewed as first-party code.
- Treat action inputs, outputs, scripts, Docker images, downloaded binaries, and transitive dependencies as supply-chain surface.

A version tag is easier to read but can be moved; a full commit reference is immutable for the referenced Git object. If the repository uses a policy-enforced workflow lockfile, follow its exact supported mechanism.

## Untrusted pull requests

- Prefer pull_request to test fork contributions. GitHub restricts token permissions and withholds secrets for fork-originated pull requests under the normal model.
- Treat pull request titles, body text, branch names, labels, comments, filenames, commit messages, and generated artifacts as untrusted input.
- Never interpolate event fields directly into run: shell expressions. Pass values through environment variables and quote/validate them in the script.
- Never download and execute a script from a PR comment, branch, artifact, or external location in a privileged job.
- Never execute fork-controlled code in a privileged pull_request_target context.
- If pull_request_target is necessary for labeling or metadata-only operations, keep execution on trusted base-branch code, do not check out or run PR code, and grant only the minimum permission.
- Do not expose secrets to PR workflows, including through package install hooks, caches, artifacts, logs or dependency scripts.

GitHub's current documentation includes a policy change for public-repository pull_request_target use dated 2026-12-02. Check the repository's live Actions event policy and policy insights before relying on this event; do not infer enforcement status from the checked-in workflow alone.

## Secrets and cloud identity

- Store credentials as GitHub secrets or protected environment secrets; do not commit them or place them in workflow inputs/defaults.
- Masking is not a guarantee that every transformed secret will be redacted. Never print secrets or verbose environment dumps.
- Use OIDC federation and short-lived cloud credentials instead of long-lived static cloud keys where supported.
- Scope cloud roles to repository, branch/tag, environment and required actions.
- Put production deployment credentials behind a protected environment and approval policy where appropriate.
- Rotate exposed credentials immediately; deleting the visible string from a later commit does not remove it from history or logs.

## Cache and artifact trust

- Do not share writable caches between untrusted PR workflows and privileged release/deploy workflows without a deliberate isolation strategy.
- Key caches on dependency lockfiles, runtime/tool versions and trust context where necessary.
- Never cache credential files or deploy tokens.
- Validate downloaded artifacts and checksums before use; do not trust artifact names alone.
- Separate test artifacts from release artifacts. Promote the same verified build when possible instead of rebuilding different bytes under the same version.
- Apply intentional retention to limit sensitive data exposure and storage waste.

## Hardening and operational controls

- Set explicit timeout limits for jobs and steps that can hang.
- Restrict who can create/modify workflows, secrets and environments.
- Review Actions allowed-action policies and third-party action sources.
- Protect release tags and production environments.
- Use concurrency to prevent stale deployment races.
- Keep workflow logs and artifacts free of secrets, credentials, and personal data.
- Review permissions and behavior when any action/reusable workflow is updated.
- Test both positive and negative paths: missing secret, denied permission, fork PR, failed test, failed deployment, and cancellation/timeout as applicable.

## Security review checklist

- [ ] Workflow and job permissions are explicit and minimal.
- [ ] Actions/workflows are SHA-pinned or protected by an enforced dependency lockfile.
- [ ] Untrusted PR content never executes with write token/secrets.
- [ ] pull_request_target is avoided or metadata-only and justified.
- [ ] Shell interpolation of event data is safe.
- [ ] Cloud identity uses OIDC/short-lived credentials where practical.
- [ ] Environments, artifacts, caches and concurrency respect trust boundaries.
- [ ] Third-party updates are reviewed.
- [ ] Live GitHub settings and run evidence were verified.
