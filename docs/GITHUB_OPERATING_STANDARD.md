# GitHub Operating Standard

This document defines FireCraft's GitHub repository conventions and governance.

## Repository Structure

- **Default branch**: `main` (protected)
- **Release branches**: `release/v*` (created per release)
- **Feature branches**: `feat/*`, `fix/*`, `chore/*`, `docs/*`
- **Nightly branch**: `nightly` (experimental features for testing)

## Commit Conventions

- Use conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test:`
- Keep commits atomic and focused
- Reference issues and PRs in commit messages

## Release Process

1. Create release branch from `main`
2. Update version in `Cargo.toml` and `CHANGELOG.md`
3. Run full CI gate
4. Create annotated tag `v*`
5. Create GitHub release with curated notes
6. Merge release branch back to `main`

## Branch Protection

- `main` requires PR review
- All CI checks must pass
- No force pushes
- No direct commits

## Issue and PR Templates

See `.github/ISSUE_TEMPLATE/` and `.github/PULL_REQUEST_TEMPLATE.md` for standard templates.
