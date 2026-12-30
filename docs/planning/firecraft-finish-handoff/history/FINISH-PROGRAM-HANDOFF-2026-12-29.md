# Handoff: finish program

**Goal:** take FireCraft from broadly feature-complete to release quality.

**Baseline:** `8d2fc0a6`. The repository moves quickly, so verify each finding on current `main` before changing code.

## Read in order
1. `AGENTS.md`
2. [Findings](../audits/FINISH-PROGRAM-FINDINGS-2026-12-29.md)
3. [Task ledger](../tasks/FINISH-PROGRAM-TASKS-2026-12-29.md)
4. [History design](../planning/HISTORY-AND-BITMAP-STORAGE-DESIGN-2026-12-29.md)
5. [Spec](../planning/FINISH-PROGRAM-SPEC-2026-12-29.md)

## Rules
- Follow `AGENTS.md`: clean-room, no `unsafe`, no `unwrap`/`expect`/`panic!` in non-test code, keep wasm building.
- Work on a new branch in your own worktree. Never reset, clean or force-push someone else's work.
- Other agents are active. Before editing a file, check the open branches for changes to it.
- Write a failing test first for each bug.
- Report what you did not or could not verify. A source read is not a UI validation.

## Verify before each PR
```sh
cargo fmt --all --check --manifest-path app/Cargo.toml
cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path app/Cargo.toml
python3 scripts/check_unreachable_sources.py
python3 scripts/check_docs.py
cargo run -p xtask -- ci
```
The unreachable-source check is expected to fail until FIN-01 is done. Also run the project's wasm build.

## Start here
FIN-00, then FIN-01 and FIN-02. FIN-01 comes first because agents can edit dead files and believe the work shipped.

## End of session
Update the ledger, then append below: date, commit, what changed, checks run with results, what remains, blockers.

## Session log

## FIN-00 inventory (checked 2026-12-29 after `git fetch --all`)

- `origin/main`: `8d2fc0a6` (`fix(persistence): preserve extension policies across workspace reloads (#419)`), checked out in a separate worktree. The original `/nas/Temp/repos/FireCraft` checkout was at `3fafbbbf`, four commits behind, with unrelated local edits in `app/src/app.rs`, `app/src/panels/code_workspace/notebook_terminal_ext.rs`, `app/src/panels/mod.rs`, `app/src/panels/tools.rs`, and this handoff pack. Those edits were left untouched.
- Open PRs at fetch time: #442 (`fix/uno-card-text-filters-trim`, editor/effects work across `app/src`); #443 (`work/systematic-enhancements-2026-12-28`, enhancement receipts, E2E test and Aegis baseline); #444 (`work/v0.4.10-phase0-2026-12-29`, UI/panel work in `app/src` and module-size ratchet); #439 (`audit/perf-and-windows-triage-2026-12-29`, audit docs and screenshots).
- Other checked-out worktrees were clean except:
  - `/nas/Temp/worktrees/firecraft-v0.4.10-baseline-2026-12-28`: modified `docs/CHANGELOG.md` (release baseline work).
  - `/nas/Temp/worktrees/firecraft-whiteboard-poc`: modified `app/src/layout.rs`, `app/src/menus.rs`, `app/src/panels/code_workspace.rs`, `app/src/panels/mod.rs`, `docs/architecture.md`; untracked `app/src/panels/whiteboard.rs` and `docs/planning/WHITEBOARD-EXTENSION-POC-2026-12-27.md` (whiteboard experiment).
- Relevant active branches/worktrees also include `work/orbit-context-menu-integration-2026-12-29`, `work/mobile-experience-2026-12-26`, `work/responsive-mobile-tablet-2026-12-27-followup`, `work/simple-sculpt3d-extension-2026-12-27`, `work/systematic-enhancements-2026-12-28`, `work/v0.4.10-phase0-2026-12-29`, `fix/svg-import-fidelity-phase1`, and `audit/perf-and-windows-triage-2026-12-29`. Their checkouts were clean at inspection except where noted above; PR ownership is inferred from branch/PR metadata, not agent identity.
- A remote branch `origin/audit/product-completeness-e2e-2026-12-29` exists without a checked-out worktree or open PR in the fetched state. Treat its ownership as unknown and inspect it before touching matching files.
- This work proceeds in `/nas/Temp/worktrees/firecraft-finish-program` on `docs/finish-program-handoff-2026-12-29`, created from `origin/main`. No other worktree uses this branch or path.

Initial unreachable-source check: `python3 docs/planning/firecraft-finish-handoff/scripts/check_unreachable_sources.py` returned exit 1 and listed 15 files / 11,712 lines. This confirms the static reachability report, not that each file is safe to delete; FIN-01 must diff each copy against compiled code first. The handoff's requested root command path does not exist yet; the checker is currently inside this handoff pack and FIN-01a is responsible for making the CI gate authoritative.

### Session log — 2026-12-29

- Branch/worktree: `docs/finish-program-handoff-2026-12-29` at `/nas/Temp/worktrees/firecraft-finish-program`, based on `origin/main` `8d2fc0a6`.
- Confirmed static finding F1 with the checker: 15 unreachable files / 11,712 lines; no files were deleted or ported in this docs step.
- Verification on current main: `cargo fmt --all --check --manifest-path app/Cargo.toml` passed; app clippy passed; app tests passed (861 unit passed, 2 ignored; 12 CLI; 5 hygiene; 10 MCP; doc tests passed); wasm build passed; `python3 scripts/check_docs.py` passed (623 files).
- `cargo run -p xtask -- ci` remains unrun: this host requires workspace-wide validation through the managed queue, and the configured profiles expose no FireCraft `xtask ci` profile. Do not record the full workspace gate as passed; arrange an approved matching queue profile before merge.
- Checker path note: the supplied script is at `docs/planning/firecraft-finish-handoff/scripts/check_unreachable_sources.py`, so that exact path was run and returned exit 1 as expected. The requested root path `scripts/check_unreachable_sources.py` is not present in the supplied pack. FIN-01a must install and gate the root script (or explicitly resolve this path discrepancy).
- Current blocker: FIN-01 edits overlap open PR #442 and #444 in `app/src`; wait for those to settle, then re-fetch and diff every unreachable file against live code before any port or deletion. No feature has been deleted and no product behavior or file format has been selected.

### Follow-up status — 2026-12-29

- PR #446 is open. Latest check poll: 1 passed, 4 pending, 6 skipped/cancelled; `gh pr checks --required` reported no required checks configured for this branch. No merge was attempted.
- FIN-01 is BLOCKED pending PR #442 and #444 because those branches edit live parent files needed to compare and port unreachable copies (`app/edit.rs`, `canvas.rs`, `menus.rs`, `panels/properties.rs`, `app.rs`, `panels/mod.rs`). The open PRs and exact changed paths were checked with `gh pr view`; deleting or porting now would risk overlapping their work.
- FIN-02 is BLOCKED for the same `app/src/app.rs` overlap. The source finding is not yet confirmed by a test that captures child-process arguments; no fix was made.

Full checked-out branch/worktree map from the initial inventory (besides this finish-program worktree):
- `main` — `/nas/Temp/repos/FireCraft` (has pre-existing local edits listed above).
- Detached: `/nas/Temp/repos/FireCraft/.worktrees/ref-agentic-ide`, `/nas/Temp/worktrees/firecraft-responsive-baseline`, `/nas/Temp/worktrees/firecraft-v0.4.10-baseline-2026-12-28` (the last has a changelog edit).
- `work/orbit-context-menu-extension-2026-12-26` — `/nas/Temp/worktrees/FireCraft-orbit-context-menu-2026-12-27`.
- `work/agentic-ide-extension-2026-12-27` — `/nas/Temp/worktrees/firecraft-agentic-ide-extension`.
- `fix/ci-tooling-review` — `/nas/Temp/worktrees/firecraft-ci-review`.
- `docs/ci-speed-postrun-evidence` — `/nas/Temp/worktrees/firecraft-ci-tooling`.
- `work/mobile-experience-2026-12-26` — `/nas/Temp/worktrees/firecraft-mobile-experience`.
- `work/orbit-context-menu-integration-2026-12-29` — `/nas/Temp/worktrees/firecraft-orbit-context-menu-integration-2026-12-29`.
- `audit/perf-and-windows-triage-2026-12-29` — `/nas/Temp/worktrees/firecraft-perf-and-windows-triage-2026-12-29`.
- `work/prepare-firecraft-v0.4.8`, `work/prepare-firecraft-v0.4.8-current`, and `work/prepare-firecraft-v0.4.8-latest` — the three matching `/nas/Temp/worktrees/firecraft-release-0.4.8*` paths.
- `docs/release-workflow-runbook-2026-12` — `/nas/Temp/worktrees/firecraft-release-runbook`.
- `work/responsive-mobile-tablet-2026-12-27-followup` — `/nas/Temp/worktrees/firecraft-responsive-mobile-tablet`.
- `work/simple-sculpt3d-extension-2026-12-27` — `/nas/Temp/worktrees/firecraft-simple-sculpt3d-extension`.
- `fix/svg-import-fidelity-phase1` — `/nas/Temp/worktrees/firecraft-svg-fidelity`.
- `work/systematic-enhancements-2026-12-28` — `/nas/Temp/worktrees/firecraft-systematic-enhancements-2026-12-28`.
- `work/v0.4.10-phase0-2026-12-29` — `/nas/Temp/worktrees/firecraft-v0.4.10-phase0`.
- `work/v0.4.10-quality-audit-2026-12-28` — `/nas/Temp/worktrees/firecraft-v0.4.10-quality`.
- `review/v0.4.10-quality-audit-2026-12-28` — `/nas/Temp/worktrees/firecraft-v0.4.10-review`.
- `work/whiteboard-extension-poc-2026-12-27` — `/nas/Temp/worktrees/firecraft-whiteboard-poc` (has the whiteboard edits listed above).

### Follow-up status — 2026-12-30

- PR #446 merged at `5672fab14d2beb38443d89fbd66ba9509fdc3adb` after all 7 reported checks passed. FIN-00 remains complete.
- FIN-09 is confirmed complete: PR #444 merged at `7b49f8de1edcf5965b7eb1cc1dca8c993b6c18ca`; all 11 reported checks passed.
- Current `origin/main` is `5672fab14d2beb38443d89fbd66ba9509fdc3adb`. PR #442 remains open. Its `fmt` job fails at the app module-size baseline step; Rust, web and app formatting steps passed. It overlaps FIN-01 source parents and FIN-02 `app/src/app.rs`; the active `work/v0.4.10-object-extraction-2026-12-30` branch also edits object files needed by FIN-01.
- FIN-10 is blocked while PR #445 changes `.github/workflows/ci.yml`, `scripts/module-size.sh`, and `xtask/src/main.rs`. FIN-12 and FIN-15 overlap active extension and glyph worktrees. FIN-14 and FIN-16 overlap source branches noted in the ledger.
- FIN-13 is waiting for the owner’s choice of preset data-file format. No format change has been made. FIN-18 is waiting for the owner’s companion-app choice. No product behavior or feature deletion has been chosen.
- Remaining tasks are marked BLOCKED in the ledger with their current overlap or prerequisite. No source files were changed in this follow-up.

- Re-ran the supplied unreachable-source checker on `origin/main` `5672fab1` after PR #444 merged. It still exits 1 with 15 unreachable files, now 12,017 lines. The set changed: `app/src/app/edit/clipboard.rs` is no longer listed, while `app/src/app/object_tests.rs` is now listed. PR #442 and the object-extraction branch touch files in the current orphan set, so FIN-01 remains blocked pending their resolution and a fresh diff of all 15 files.

- CI detail for #442: run `52673533550` failed only at `Check app module size baselines` (`scripts/module-size.sh`), not at formatting. The check report shows the coverage and CodeQL jobs passed.
