# Systematic enhancements current-main integration receipt — 2026-12-29

## Exact revisions

- Branch: `work/systematic-enhancements-2026-12-28`
- Updated main: `origin/main` at `2403301f9966aa011503bb260b56621f8268e8e5`
- Integration merge: `e01aead9969524c0e53583aa27f36a9abe9a9cec`
- PR #419: <https://github.com/aliasfoxkde/FireCraft/pull/419>

The branch was 12 commits behind updated main. The only merge conflict was in browser workspace persistence. The resolution retained the newer skipped-document status/signature updates and the systematic branch's dirty-document flag tracking.

## Local verification at the merged source tree

- `cargo fmt --all --check` passed.
- `cargo test --offline --manifest-path app/Cargo.toml`: 844 library passed, 2 ignored; CLI 12 passed; hygiene 5 passed; MCP 10 passed.
- Strict all-target Clippy passed.
- `cargo check --offline --manifest-path app/Cargo.toml --target wasm32-unknown-unknown` passed.
- `python3 scripts/check_docs.py` passed for 611 Markdown files.
- `cargo run -p xtask -- aegis` passed.
- `python3 scripts/validate_workflow_pins.py .github/workflows` passed, 71 references across 9 workflow files.

## Remote status

The first exact-head CI batch on `630a8fd21418b80baa237cd92d19276fe34caaa8` found that the root formatter passed while the app-specific formatter failed on three formatting-only diffs. Backup CI run [52481002010](https://github.com/aliasfoxkde/FireCraft/actions/runs/52481002010) confirmed the failure; its Agentic IDE local bundle and classify-change jobs passed. The independent coverage run [52481002092](https://github.com/aliasfoxkde/FireCraft/actions/runs/52481002092) passed. Windows, CodeQL and cross-platform runs were still active when the formatting fix was pushed.

At `6070efd795ecf3d36a98da6c5e7cf471da46ff1a`, `cargo fmt --manifest-path app/Cargo.toml -- --check` passes and the complete app test suite passes (844 library passed, 2 ignored; CLI 12, hygiene 5, MCP 10). New exact-head GitHub runs 52481823050 (backup), 52481823094 (cross-platform), 52481823036 (CodeQL) and 52481823015 (coverage) were in progress at the last check. Keep remote acceptance open until those runs reach terminal states; main CI and the configured macOS skip are not inferred from local results.

## Follow-up integration with updated main

Main advanced again to `b04741328747413442ac60b85f2a289c1bcbef87` while PR #419 checks were running. A merge-tree preview found one conflict in the extension registry/launcher. The resolution retained all five systematic extension entries and their handlers while adding main’s disabled-by-default Image Upscaler entry and handler. The complete app suite passed (850 library passed, 2 ignored; CLI 12, hygiene 5, MCP 10), strict all-target Clippy passed, the app WASM check passed, app rustfmt passed, docs links passed for 612 Markdown files, workflow pins passed (71 refs in 9 files), and Aegis reported every finding covered with no rule disabled. The source merge commit is `aefb7ff3865a60d897a89aadad9bfd2b5672305a`. Push succeeded to both configured remotes; PR #419 is recalculating mergeability and exact-head checks for this tree. Keep the new main-gate and cross-platform checks open until they finish.

## Canonical adapter vertical slice

At source `f49e908859fa5f8386e695a92d0e0395e4908639`, the app-to-root adapter now emits the generated closed polygon/star contour instead of the former four-corner bounding rectangle. A two-shape round-trip test checks every vertex and order; an oversized-side test confirms rejection before expansion at the 1,024-side cap. The documented fidelity matrix names all 11 app shapes and six root object variants and records remaining losses. Verification at this source: focused polygon tests passed; app suite passed (851 library, 2 ignored; CLI 12; hygiene 5; MCP 10); strict all-target Clippy, wasm32 check, app formatting, docs links (612 files), `git diff --check`, and Aegis passed. Root workspace gate and exact-head remote checks remain open, and root/app session convergence is not claimed.
