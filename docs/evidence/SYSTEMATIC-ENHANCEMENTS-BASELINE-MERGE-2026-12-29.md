# Systematic enhancements current-main integration receipt — 2026-12-29

## Exact revisions

- Branch: `work/systematic-enhancements-2026-12-28`
- Updated main: `origin/main` at `3fafbbbf84965d73a289e527178feb78ea06e553`
- Initial integration merge: `e01aead9969524c0e53583aa27f36a9abe9a9cec`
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

At `6070efd795ecf3d36a98da6c5e7cf471da46ff1a`, `cargo fmt --manifest-path app/Cargo.toml -- --check` passes and the complete app test suite passes (844 library passed, 2 ignored; CLI 12, hygiene 5, MCP 10). This intermediate head was later superseded; its runs are not used as acceptance evidence for the updated-main source.

## Follow-up integration with updated main

Main advanced to `b04741328747413442ac60b85f2a289c1bcbef87` while PR #419 checks were running. A merge-tree preview found one conflict in the extension registry/launcher. The resolution retained all bundled extension entries and their handlers while adding main’s disabled-by-default Image Upscaler entry and handler. Local app suite, strict all-target Clippy, app WASM, rustfmt, docs links (612 files), workflow pins (71 refs in 9 files) and Aegis passed at source `aefb7ff3865a60d897a89aadad9bfd2b5672305a`. Exact-head CI at `cdac6d3d0b50eadb0015674ab0c079b044bbc32a` then passed the full `xtask ci-no-fmt` gate, fmt, classify-change, IDE bundle, WASM, coverage, CodeQL and Windows; macOS was skipped by workflow policy. Runs: [backup gate](https://github.com/aliasfoxkde/FireCraft/actions/runs/52554814984), [cross-platform](https://github.com/aliasfoxkde/FireCraft/actions/runs/52554815154), [coverage](https://github.com/aliasfoxkde/FireCraft/actions/runs/52554815222), [CodeQL](https://github.com/aliasfoxkde/FireCraft/actions/runs/52554815253). New exact-head checks for `78bed58088cb2fbbdf955ebf2efda0387bbad198` are running; keep acceptance open until those finish.

## Canonical adapter vertical slice

At source `f49e908859fa5f8386e695a92d0e0395e4908639`, the app-to-root adapter now emits the generated closed polygon/star contour instead of the former four-corner bounding rectangle. A two-shape round-trip test checks every vertex and order; an oversized-side test confirms rejection before expansion at the 1,024-side cap. The documented fidelity matrix names all 11 app shapes and six root object variants and records remaining losses. Verification at this source: focused polygon tests passed; app suite passed (851 library, 2 ignored; CLI 12; hygiene 5; MCP 10); strict all-target Clippy, wasm32 check, app formatting, docs links (612 files), `git diff --check`, and Aegis passed. Root workspace gate and exact-head remote checks remain open, and root/app session convergence is not claimed.

## Latest main task-index integration

Main advanced to `3fafbbbf84965d73a289e527178feb78ea06e553`. The merge had one conflict in `docs/TASKS.md`; resolution retained this branch's SE-01 entry and all of main's release, pull-request, branch, shipped-feature and issue rows. Main also added its branch/worktree audit, agent handoff and roadmap updates. The app tree was unchanged by this merge. Docs links passed for 615 Markdown files, `git diff --check` passed and Aegis covered every finding. Integration merge: `d0d35b30d399954cff8d64aa5428f92593bb23c8`. Exact-head CI for this post-merge branch is pending.

## Adapter fail-closed fidelity slice

At `754987f6bbc9a346cb701c178e431b3731c45339`, app import refuses root paths with multiple contours and text objects whose adjacent runs carry different style deltas. This closes two concrete silent-loss cases in the adapter without changing document schemas. Tests were run first and both failed against the old conversion; after the guard, both focused tests passed. The full app suite passed (856 library, 2 ignored; CLI 12; hygiene 5; MCP 10), strict all-target Clippy, WASM check, formatting, docs links, diff check and Aegis pass. This is adapter safety evidence only; it does not close shared live-document/session convergence. Exact-head remote CI remains pending.

At source `26eff1bb1b990bd08751930669ff4ea8c15b19fd`, conversion also refuses root groups with non-default group/mask/stack state and slices with polygon contours or populated root-only metadata that the app cannot represent. The group-mask and polygon-slice tests were confirmed red before the guards and green after. Full app suite: 858 library passed, 2 ignored; CLI 12, hygiene 5 and MCP 10 passed. Strict all-target Clippy and `wasm32-unknown-unknown` check passed. This advances adapter safety only; root/app session and undo convergence is still open. Formatting and the documentation/Aegis gates below were rerun after this receipt update. Remote exact-head CI for the follow-up docs commit remains to be checked.

At code source `092c87e9d1ca4fed89de99184947e3f032b6e248`, `host-build-lease -- cargo run -p xtask -- ci` passed every root gate: Aegis, toolchain, coverage, fmt, strict Clippy, root and standalone app tests, layers, root WASM, corpus, file-format floor, scripts, render/SVG/web goldens, performance, all stable fuzz drivers, reachability, dependency audit, panel snapshot, icon survey, shortcuts, parity, scorecard, version/license stamps and changelog. Coverage measured 80.9% workspace lines and 76.9% functions above configured gates; the app report measured 66.9% lines and 71.3% functions (app coverage is informational). The gate reported no dependency vulnerabilities. It regenerated `docs/CHANGELOG.md` with 104 unreleased and 1,960 released entries; that generated ledger update is included with this receipt. The 616-file docs link check and `target/debug/xtask aegis --report` passed after updating the receipt.

Exact-head GitHub evidence for `092c87e9d1ca4fed89de99184947e3f032b6e248`: [backup CI 52574632383](https://github.com/aliasfoxkde/FireCraft/actions/runs/52574632383), [cross-platform 52574632308](https://github.com/aliasfoxkde/FireCraft/actions/runs/52574632308), [coverage 52574632307](https://github.com/aliasfoxkde/FireCraft/actions/runs/52574632307), [CodeQL 52574632344](https://github.com/aliasfoxkde/FireCraft/actions/runs/52574632344), and [marketing validation 52574632420](https://github.com/aliasfoxkde/FireCraft/actions/runs/52574632420) all passed. Windows passed; macOS was skipped by the workflow’s platform policy. The next documentation-only source SHA will get its own exact-head checks. This does not certify canonical live-session/history convergence.

## Browser snapshot dirty-guard lifecycle slice

At code source `efdd8ab8f9d4f5e1b2a4aaac856d3dc315c010a`, browser `firecraft:dirty` now covers the whole workspace snapshot lifecycle. Before the debounce expires, changed workspace/document signatures set the guard; a failed write leaves it set; a successful write clears it when no document remains dirty. The new pre-debounce test failed before the change and passed after it. All three dirty-guard tests pass. Full app suite: 861 library passed, 2 ignored; CLI 12, hygiene 5, MCP 10. Strict all-target Clippy, app WASM check, app formatting, 616-file docs link check and Aegis pass. The full root CI passed at the parent code SHA `092c87e9d1ca4fed89de99184947e3f032b6e248`; rerun exact-head remote checks for this source. PWA reload/kill/tab-discard lifecycle automation and real browser storage quota tests remain acceptance work, so SE-004 stays open.


## Current-main module-size integration slice

At source `537e62eaeb0e74f69b751aa0b2b38132625f1628`, current-main module-size regressions were resolved with focused module ownership changes rather than allowlist edits. The state/default/extension-config contract moved to `panels/code_workspace/state.rs`; pinned palette controls to `panels/tools/footer.rs`; canvas pointer normalization, touch long-press, text fitting and texture-specific tests to dedicated canvas modules; semantic adapter tests to `formats/tests_impl/adapter_tests.rs`; staged setup state to `dialogs/setup/drafts.rs`; Window menu behavior to `menus/window.rs`; bounded popover placement to the panel geometry module; and extension window orchestration to one panel composition function. Pointer selection/path-node methods and touch defaults/snapping now live in focused app modules. Callers, public command behavior, document/session/history authority and persistence remain the same.

The gate reported no file above its hard budget; previously allowlisted `app.rs` (11,642 / 11,642), `canvas.rs` (7,323 / 7,326), `layout.rs` (2,048 / 2,048), `menus.rs` (3,546 / 3,666), and `panels/mod.rs` (2,183 / 2,192) are at or below their existing ceilings. The budgets were not changed. `cargo check --tests`, full app tests (861 library passed/2 ignored, CLI 12, hygiene 5, MCP 10), strict all-target app Clippy, app `wasm32-unknown-unknown`, app formatting, `scripts/module-size.sh`, 617-file docs link check and Aegis passed. Full `cargo run -p xtask -- ci` passed all integrated gates, including root/app coverage, root/app tests, formatting, strict Clippy, WASM, corpus, format floors, deterministic render and interchange goldens, performance, stable fuzz drivers, reachability, dependency audit, snapshot, icon survey, shortcuts, parity, scorecard, stamps and changelog. The first exact-head run at `983f255150a96f3f1bde93c1eb46884b40f66e3c` exposed a workflow setup defect: the cargo-llvm-cov cache missed while the runner already contained the binary, and plain `cargo install` refused to overwrite it. The install now uses `--force`. At the fixed exact source `6f4374c89289d2279cec4270e4e01f3b50aa5f19`, the backup gate [52601834217](https://github.com/aliasfoxkde/FireCraft/actions/runs/52601834217), cross-platform [52601834132](https://github.com/aliasfoxkde/FireCraft/actions/runs/52601834132), CodeQL [52601834153](https://github.com/aliasfoxkde/FireCraft/actions/runs/52601834153), coverage [52601834156](https://github.com/aliasfoxkde/FireCraft/actions/runs/52601834156), and marketing validation [52601834278](https://github.com/aliasfoxkde/FireCraft/actions/runs/52601834278) all passed. macOS was skipped by the workflow policy. The backup run includes successful fmt/module-size, IDE bundle, WASM, Aegis, full `ci-no-fmt` gates and the web bundle step policy skip.
