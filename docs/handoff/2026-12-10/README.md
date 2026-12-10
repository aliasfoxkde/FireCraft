# FireCraft Agent Handoff — 2026-12-10

Branch: `audit/handoff-2026-12-10` (base: `main` @ `045fcc8`, app v0.3.18).
Target agent: any coding agent with shell, Rust toolchain and a browser.

## Read in this order
1. [AGENTS.md](../../../AGENTS.md) — rules, commands, clean-room policy (binding).
2. [EVIDENCE.md](EVIDENCE.md) — what was verified, how, and what was NOT verified.
3. [PLAN.md](PLAN.md) — phased atomic tasks (H0.. H6). Execute in order.
4. [LIVE-AUDIT-PROTOCOL.md](LIVE-AUDIT-PROTOCOL.md) — exact browser audit procedure (Phase H1).

## Ground rules (no ambiguity)
- One task = one commit = one conventional-commit message. Do not batch tasks.
- A task is DONE only when every line of its **Acceptance** is satisfied and its **Verify** command output is pasted into the commit body or the task receipt.
- Never mark a feature `PASS` without build-matched functional + visual screenshot evidence (AGENTS.md).
- If blocked, write the blocker (one line: what, why, what input is needed) into `docs/handoff/2026-12-10/BLOCKERS.md`, skip to the next independent task. Do not guess.
- Push `gitforge` remote first (if configured), then `origin`.
- Windows gate command (PowerShell 5.1, use `;`):
  `cmd /c "`"C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat`" && cargo fmt --all && cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings && cargo test --offline --manifest-path app/Cargo.toml"`
- Docs gate: `python scripts/check_docs.py`.
