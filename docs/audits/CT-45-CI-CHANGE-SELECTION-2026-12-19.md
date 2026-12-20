# CT-45 — CI change-selection matrix and cold-run receipt

- **Date:** 2026-12-19
- **Branch:** `plan/two-tree-editor-consolidation-2026-12`
- **Task:** [CT-45 — Improve CI selection only after graph completeness](../tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md)
- **Baseline SHA:** `cca96b237c7153f2041f94cdb57da5eb05f8976b`

## Finding — the GitForge `skip_if` gates were broken (critical)

GitForge's `skip_if` is a **pure-Rust expression language**
(`crates/gitforge-ci/src/engine.rs::eval_skip_if`), not shell. It:

- returns `true` = run, `false` = skip;
- **rejects** `$`, `'`, `[`, `]`, `;`, backtick, backslash
  (`has_disallowed_chars`);
- supports only `files_changed()` and `path_changed("path")` — it
  **cannot read** the `CI_CHANGE_INCLUDE_*` flags that
  `scripts/detect-changes.sh` publishes;
- fails closed on `path_changed()` without `CI_CHANGE_PATHS`.

Every gated job in `.gitforge.yml` carried
`skip_if: '[[ "$CI_CHANGE_INCLUDE_CODE" == "1" || ... ]]'`. That
expression contains `$`, `'` and `[`, so the parser **rejected it on
every run** — and even if it had parsed, the logic was **inverted**:
it would skip the gates on code changes and run them on docs-only
diffs, the opposite of the stated intent ("Every other Cargo job in
this pipeline is skipped for a docs-only diff").

A docs-only fast path is **not expressible** in GitForge's expression
language. The correct division of labour:

- **GitForge (primary):** validates every push. No `skip_if`.
- **GitHub backup CI:** provides the docs-only fast path via the
  `changes` job's `docs_only` / `code_changed` outputs; the heavy
  `fmt`/`wasm32`/`gate` jobs are gated on `code_changed`, and the
  `docs` job runs the cheap checks on `docs_only`.

## Change-selection matrix

| Change class | GitForge (primary) | GitHub backup CI |
|---|---|---|
| Code (`*.rs`, `crates/*`, `app/*`, `Cargo.*`, `xtask/*`, `web/*`) | all jobs run | `fmt`, `wasm32`, `gate` run; `docs` skipped |
| Docs-only (`docs/*`, `README.md`, `CHANGELOG.md`, …) | all jobs run (no fast path expressible) | `docs` runs (cheap checks + aegis); heavy jobs skipped |
| Tests (`tests/*`, `*/tests/*`, `*_test.rs`, `*.fw.png`, `corpus/*`, `*/fixtures/*`) | all jobs run | `gate` runs (code_changed=true) |
| Infra (`.github/*`, `.gitforge.yml`, `scripts/*`, `docker/*`) | all jobs run | `gate` runs (code_changed=true) |
| Tag push | all jobs run | `gate` runs (fail-closed) |
| Empty/unknown diff | fail closed (`CODE=1`) | fail closed (`code_changed=true`) |

## Changes made

1. **`.gitforge.yml`** — removed all nine broken `skip_if` lines;
   added a change-selection policy comment at the top and corrected
   the `aegis` job comment (it claimed the other jobs were skipped on
   docs-only diffs, which was never true).
2. **`scripts/detect-changes.sh`** — publishes `CI_CHANGE_PATHS`
   (comma-joined changed paths) so `path_changed("path")` expressions
   can gate jobs on specific paths in future; previously the
   evaluator failed closed with no path data.
3. **`scripts/validate_gitforge_pipeline.py`** — added a `skip_if`
   syntax check that rejects shell syntax (`$`, `'`, `[`, `]`, `;`,
   backtick, backslash), so this bug class cannot recur. Verified:
   the old `[[ "$CI_CHANGE_INCLUDE_CODE" == "1" ]]` form is rejected
   (exit 1); the current pipeline passes (exit 0).

## Verification

- `python3 scripts/validate_gitforge_pipeline.py .gitforge.yml` →
  `✓ structurally valid`, exit 0.
- `bash -n scripts/detect-changes.sh` → syntax OK; run publishes
  `CI_CHANGE_FILE_COUNT`, `CI_CHANGE_PATHS`, and the
  `CI_CHANGE_INCLUDE_*` flags.
- Validator regression: a pipeline with the old shell-syntax
  `skip_if` is rejected (exit 1).

## Cold-run receipt

The GitForge fleet is not reachable from this workstation, so the
cold-run receipt is the GitHub backup CI on a code-change push:
PR #290 (integration branch, 360 commits ahead of `main`) at
`658c3fc0` classified `code_changed=true` and queued the full
`fmt`/`wasm32`/`gate`/coverage/CodeQL/platform matrix
(run `50562650034` et al.). Local verification at `658c3fc0`:
`cargo check --manifest-path app/Cargo.toml` pass (17s),
`cargo check -p xtask` pass (9s). The change-selection matrix above
is the durable proof; attach the GitForge run receipt when the fleet
next completes a code-change push.

## Remaining risk

- The GitForge pipeline now runs all heavy jobs on every push,
  including docs-only pushes. This is the correct fail-closed
  behaviour for the primary pipeline; the per-job Cargo caches keep
  repeat runs warm. If docs-only pushes become a throughput problem,
  the fix is a GitForge-side feature (path-aware scheduling), not a
  `skip_if` expression.