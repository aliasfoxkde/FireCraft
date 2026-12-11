# FireCraft Agent Handoff — 2026-12-10

Branch: `audit/handoff-2026-12-10` (base: `main` @ `045fcc8`, app v0.3.18).
Target agent: any coding agent with shell, Rust toolchain and a browser.

## Read in this order
1. [AGENTS.md](../../../AGENTS.md) — rules, commands, clean-room policy (binding).
2. [EVIDENCE.md](EVIDENCE.md) — what was verified, how, and what was NOT verified.
3. [PLAN.md](PLAN.md) — phase overview. **[PLAN-ATOMIC.md](PLAN-ATOMIC.md) — authoritative atomic task tables** (H0..H7; H7 runs before H6 release). Execute in order.
4. [LIVE-AUDIT-PROTOCOL.md](LIVE-AUDIT-PROTOCOL.md) — exact browser audit procedure (Phase H1).
5. [GUI-CHECKLIST.md](GUI-CHECKLIST.md) — every menu item, tool, inspector control, panel control, dialog, shortcut, mode and non-GUI surface found in source (§1–§10). One row = one atomic check.
6. [FEATURE-TASKS.md](FEATURE-TASKS.md) — the 99 AT-10 receipt tasks (H2-001..H2-099), one per feature, with per-family acceptance tests.

## Definition of COMPLETE (the whole handoff is done only when ALL hold)
- Gates H0–H7 each satisfied and recorded; `BLOCKERS.md` empty or each entry owner-acknowledged.
- 0 of 99 features `UNVERIFIED_NEEDS_AUDIT`; every PASS has artifacts on disk; `docs/TASKS.md` AT-10 ticked.
- Every GUI-CHECKLIST row has a result; every FAIL has a closed H3 task with a regression test (or a documented non-goal).
- Windows gate, `python scripts/check_docs.py`, wasm32 build and `cargo run -p xtask -- ci` green on the final SHA, via GitForge first.
- Live Pages `BUILD-INFO.txt` SHA equals the release commit and the 10-minute smoke passes.

## Ground rules (no ambiguity)
- One task = one commit = one conventional-commit message. Do not batch tasks.
- A task is DONE only when every line of its **Acceptance** is satisfied and its **Verify** command output is pasted into the commit body or the task receipt.
- Never mark a feature `PASS` without build-matched functional + visual screenshot evidence (AGENTS.md).
- If blocked, write the blocker (one line: what, why, what input is needed) into `docs/handoff/2026-12-10/BLOCKERS.md`, skip to the next independent task. Do not guess.
- Push `gitforge` remote first (if configured), then `origin`.
- Windows gate command (PowerShell 5.1, use `;`):
  `cmd /c "`"C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat`" && cargo fmt --all && cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings && cargo test --offline --manifest-path app/Cargo.toml"`
- Docs gate: `python scripts/check_docs.py`.
