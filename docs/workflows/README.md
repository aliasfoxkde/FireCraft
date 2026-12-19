# Workflow catalog

Stable IDs for the GitHub Actions workflows in `.github/workflows`. Use these IDs
in the evidence receipts described by
[workflow-evidence-template.md](../testing/workflow-evidence-template.md).

| ID | Workflow file | Name | Trigger | Purpose |
|---|---|---|---|---|
| `ci` | `ci.yml` | CI (backup) | pull_request, push to `main`, version tag | The repository gate on GitHub runners: fmt, clippy, tests, docs. |
| `ci-cross` | `ci-cross.yml` | CI (cross-platform) | push | Builds and tests on the other supported platforms. |
| `codeql` | `codeql.yml` | CodeQL | push | Static security analysis. |
| `coverage` | `coverage.yml` | Code coverage | push, pull_request | Measures and reports coverage. |
| `deploy-site` | `deploy-site.yml` | Deploy FireCraft marketing review preview | pull_request | Preview deployment of the site for review. |
| `pages` | `pages.yml` | Deploy latest app to GitHub Pages | push | Publishes the app and documentation to GitHub Pages. |
| `refresh-pages-docs` | `refresh-pages-docs.yml` | Refresh GitHub Pages documentation | workflow_dispatch | Manual refresh of the documentation on Pages. |
| `release` | `release.yml` | Release | push | Builds and publishes release artifacts. |

The local equivalent of the `ci` workflow is `cargo run -p xtask -- ci`.
