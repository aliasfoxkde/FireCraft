# Strict linting and stack selection

Detect the actual stack from manifests, lockfiles, build files, CI, and existing configs. A monorepo can have several profiles. Load only the profiles that apply. The goal is the strictest useful checks supported by the project and its pinned tools, with zero unexplained warnings in changed code.

## Baseline for every stack

- Format check is deterministic and non-mutating in CI.
- Lint/type/static analysis runs on changed packages and the full supported workspace where practical.
- CI fails on warnings unless a narrow, documented, expiring exception explains the rule and affected path.
- Strictness is version-pinned; lockfiles and CI use the same tool versions.
- Suppressions include a reason, smallest possible scope, and issue/expiry where the tool supports it.
- Enable security, dependency, dead-code, and unsafe-API checks supported by the existing ecosystem. Keep generated and vendored code excluded only by explicit path.

## TypeScript and JavaScript web

Use the repository's package manager and lockfile. Require formatter check, ESLint with type-aware rules where TypeScript is used, TypeScript `strict` (including `noUncheckedIndexedAccess` and `exactOptionalPropertyTypes` where compatible), framework/compiler checks, and production build. Enable unused-import/variable, promise/async, accessibility JSX, import-boundary, and unsafe `any` checks. Treat lint warnings as errors. Run browser tests on supported browsers for user-visible behavior. Do not introduce overlapping formatters or configs when the repository already has a clear owner.

## Rust

Require `cargo fmt --all -- --check`, workspace Clippy across relevant targets/features with `-D warnings`, rustdoc warnings as errors, and tests with the repository's required concurrency/admission settings. Enable `unsafe_op_in_unsafe_fn`, deny undocumented unsafe blocks, and use workspace lints for correctness, suspicious, complexity, and performance where compatible with the declared MSRV. Check `cargo deny`/audit if already configured. Do not bypass managed build admission.

## Python

Require Ruff format check and lint, strict type checking with the repository's chosen checker, and pytest with warnings treated as errors for project code. Enable import, bugbear, security, upgrade, and typing rules appropriate to supported Python versions. Keep type suppressions line-scoped with an explanation. Use coverage branch data for critical logic when available.

## Go

Require `gofmt`/`goimports` check, `go vet`, tests, race checks where supported, and a pinned `golangci-lint` set for correctness, errors, security, style, and complexity. Run `staticcheck` and module vulnerability checks where supported. Keep suppressions line-scoped and justified.

## Other or mixed stacks

Identify the official formatter, compiler/type checker, linter, test runner, and security analyzer for the declared runtime. Consult upstream primary documentation for current strict options. Write a profile only after recording tool/version and compatibility. Unknown stacks receive a discovery report, not invented commands.

## Warning policy

Fail on warnings from first-party code. Permit a baseline only when the tool cannot scope findings to changed code: version the baseline, show new-versus-existing counts in CI, block increases, and assign an owner and removal condition. Never use a blanket ignore to get green CI.
