# Agent handoff — FireCraft repository quality program

**Date:** 2026-12-21
**Repository:** aliasfoxkde/FireCraft (GitHub `origin`, GitForge mirror `gitforge` at `http://localhost:42782/mkinney/FireCraft.git`)
**Base SHA:** `3a8a7d62` (main)
**Handoff branch:** `docs/agent-handoff-2026-12-21`
**Task ledger:** [../tasks/REPOSITORY-QUALITY-TASKS.md](../tasks/REPOSITORY-QUALITY-TASKS.md)
**Coverage receipt:** [../audits/COVERAGE-BASELINE-2026-12-20.md](../audits/COVERAGE-BASELINE-2026-12-20.md)
**Document register:** [../inventory/DOCUMENT-REGISTER.csv](../inventory/DOCUMENT-REGISTER.csv)

## Copy/paste execution instructions

You are working in aliasfoxkde/FireCraft. Read `AGENTS.md`, `CLAUDE.md`, `docs/TASKS.md`, `docs/architecture.md`, and the full task ledger `docs/tasks/REPOSITORY-QUALITY-TASKS.md` before editing. Treat the ledger as the current source of truth: `[x]` done, `[~]` in progress with a recorded receipt, `[ ]` open, `[!]` blocked on an external decision. Verify receipts against the actual checkout; do not repeat completed work unless the source changed.

### Hard constraints

1. Never commit `source/` (proprietary Adobe Fireworks CS6 files, git-ignored) or `capture/` (untracked screenshot scratch).
2. No stubs, placeholders, mocks or fake data in shipped code. Planning docs may contain example code.
3. No agent-authored version bumps, tags or releases (owner-gated).
4. Never bless an Aegis scan wholesale; review each baseline entry.
5. Keep exact-SHA test/build evidence. Do not present cross-compilation as platform acceptance.
6. Do not lower coverage thresholds or weaken required checks.
7. Preserve unrelated user changes and active worktrees; never `git add -A` at repo root (line-ending noise in `docs/archive/planning/release-compaign/Planning.md` keeps reappearing).
8. The app crate is excluded from the root workspace (`exclude = ["app"]`); run its tests from inside `app/`. Workspace-wide cargo runs go through `cargo run -p xtask -- ci`.
9. Build environment: `export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/nas/Temp/firecraft-target-cov`.
10. Do not publish, merge, tag, force-push or delete existing branches/tags without the owner's call. Merging a green PR you own is fine; merging others' PRs is not.

### Current state (verified 2026-12-21)

- `main` at `3a8a7d62`; local main was reset to `origin/main` after squash-merge reconciliation (trees were identical).
- Open PRs:
  - **#324** (draft) `fix/group-transform-reliability-2026-12-21` — grouped rounded-rect resize fix, rebased onto main, app tests green (689 unit + 12 CLI + 5 hygiene + 10 MCP), visual evidence committed at `aa2db27a` (`docs/audits/visual/group-transform-resize-2026-12-21/`). Ready for owner review; do not merge without owner sign-off (draft).
  - **#326** `chore/qp37-stale-test-cleanup-2026-12-21` — removes the stale `#[ignore]`d Lucide-license icon test; `cargo test -p xtask iconsurvey` 4 passed / 0 ignored; fmt + clippy clean.
- Worktrees (all under `/nas/Temp/worktrees/` or `.worktrees/`): `firecraft-group-transform-2026-12-21`, `firecraft-qp37-cleanup`, `firecraft-agent-handoff-2026-12-21` (this branch), plus older feature/doc branches listed by `git worktree list`.
- The hill-climb branch (`climb/full-feature-audit-2026-12-12`, PR #250) was closed; its work landed via the merged port-forward PR #260. Do not resurrect it.

### Remaining work, in priority order

1. **QP-3.6 / QP-3.1 — coverage ratchet to 99%** (P0). Root clears floors at 80.9% lines / 77.0% functions; app is ~68% lines. Highest-risk low-coverage app areas: canvas rendering (50.26%), API server (67.36%), color-management dialog (2.48%), extension/notebook workspace (24.04%), properties UI (50.17%). Write behavior-oriented tests, not line-count padding.
2. **QP-3.2 / QP-3.3 / QP-3.4 — feature-to-test mapping, high-risk interface inventory, property/fuzz tests** (P0). Map every feature row to named tests or an explicit blocked status; add bounded fuzz targets for hostile parsers (PNG chunks, FW source, JSON payloads).
3. **QP-6.3 — WCAG 2.1 AAA matrix execution** (P1). The request matrix exists (`docs/audits/WCAG-REQUEST-MATRIX-2026-12-20.md`); every row is NOT ASSESSED. Needs browser/AT execution and evidence.
4. **QP-7.2 — CLI/MCP/WebOS adapter exercise** (P1): malformed/oversized input, retries, cancellation against the canonical operations path.
5. **QP-8.1–8.5 — two-tree audit refresh, migration gates, module plan, cleanup, dependency audit** (P1). Follow `docs/planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md` and its task ledger.
6. **QP-10 — release closeout** (P1, owner-gated): reconcile ledger/changelog/SBOM, run gates on the protected release commit, create the release only when criteria apply.
7. **Blocked items** (`[!]`): QP-0.4 Aegis managed scan receipt (manager access), QP-4.10 GitForge default-branch reconciliation (runner auth 403/401). Report blockers; do not fabricate receipts.

### Verification commands

```sh
# root workspace gate
cargo run -p xtask -- ci            # or: ci-no-fmt for the fast path
# app suite (from app/)
cd app && cargo test -q
cd app && cargo clippy --all-targets -- -D warnings && cargo fmt --all -- --check
# docs
python3 scripts/check_docs.py
git diff --check
# visual capture (isolated Xvfb; fails if the app writes no image)
FIRECRAFT_BIN=<path-to-binary> scripts/gui-shot.sh <out.png> 1280x800 -- --new --state <state>
```

Deterministic `--state` values for captures: `menu|flyout|find-replace|component-catalog|tools-floating|transform|group-transform|filters|light|custom|file-dialog|canvas-size` (see `app/src/lib.rs`).

### Working style

- One focused change per commit with its own evidence and exit condition.
- Commit and push at the end of every work session; keep the ledger updated in the same commit as the work it describes.
- Report only verification you ran; mark unobserved claims `[INFERENCE]`.
- Stop and ask on unresolved license, provenance, data-loss or ownership decisions.