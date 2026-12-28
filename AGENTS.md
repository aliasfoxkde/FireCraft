# AGENTS.md — FireCraft Operating Manual

Clean-room reimplementation of Adobe Fireworks CS6 in pure Rust (Apache-2.0).

## Repository Architecture (Two-Tree Layout)
- **`app/`** — Standalone CS6 GUI, WASM, CLI, and MCP application (`app/Cargo.toml`, `app/Cargo.lock`). Excluded from the root Cargo workspace (`Cargo.toml`). Deployed to GitHub Pages (`https://aliasfoxkde.github.io/FireCraft/app/`) and Cloudflare Pages (`https://firecraft-web.pages.dev/`) by `.github/workflows/pages.yml`.
- **Root workspace (`Cargo.toml`, `crates/*`, `xtask/`)** — Core layered engine (`L0`–`L7`) and CI/release verification tooling (`xtask`).

## Canonical Docs (Read in Order)
1. **`AGENTS.md`** — Rules, build/test commands, clean-room policy.
2. **`docs/TASKS.md`** — Repository-wide task index (active waves & open issues); scoped programs link their own atomic ledgers.
3. **`docs/tasks/REPOSITORY-QUALITY-TASKS.md`** — Cross-cutting quality, documentation, CI, accessibility and release receipts.
4. **`docs/AUDIT-AND-ATOMIC-TASKS.md`** — Verified source-backed audit & atomic task specs (`AT-01`..`AT-10`).
5. **`docs/README.md`** — Documentation map and authority index.

## Commands
- **Windows MSVC (PowerShell 5.1 — use `;`, not `&&`):**
  ```powershell
  cmd /c "`"C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat`" && cargo fmt --all && cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings && cargo test --offline --manifest-path app/Cargo.toml"
  ```
- **Full workspace CI gate (Linux/CI):** `cargo run -p xtask -- ci`
- **Docs link check:** `python scripts/check_docs.py`

## Golden Rules
- **Clean-room only:** Reference material (`source/`, git-ignored) is for behavioral observation only. Never decompile, copy Adobe code/assets, or commit anything from `source/`.
- **Safety & lints:** `unsafe_code = "forbid"`; no `unwrap()`/`expect()`/`panic!`/`unreachable!`/`unimplemented!` in non-test code; never break `wasm32-unknown-unknown`.
- **No rubber-stamping:** Never mark any feature `PASS` in `docs/planning/v1-quality-program/` without build-matched functional + visual screenshot evidence.
- **Aegis PII gate:** Avoid the standalone 3-letter word `p-a-n` in docs/comments (`xtask aegis` flags it under `pci-cardholder-data`; use `scroll` or `viewport drag`).
- **Remotes & commits:** Conventional commits (`fix(ui): ...`); push `gitforge` first (if configured), then `origin`.
- **Issue closure policy:** NEVER close GitHub issues opened by other users. Only issues created by the repo owner or by this agent may be updated or auto-closed. For user-reported issues: investigate, comment with findings, and leave them open for the reporter to verify and close. Closing a user's issue without their confirmation is a process violation.


## Architecture & integration program

- **Two-tree audit and consolidation plan:** [docs/audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md](docs/audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md), [docs/planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md](docs/planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md), [atomic task ledger](docs/tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md).
- **`app/src` modularization:** [module audit and plan](docs/planning/APP-SOURCE-MODULARIZATION-PLAN-2026-12.md). Treat it as the source-module execution blueprint; refactor by cohesive responsibility and interface, never by line count alone. Reuse `crates/engine` session/command authorities rather than creating local duplicates.
- **Official application integrations:** [docs/standards/APP-INTEGRATION-CONTRACT.md](docs/standards/APP-INTEGRATION-CONTRACT.md). Future applications should provide a canonical operation contract, official API/backend mode, SDK, CLI and MCP adapters. Local listeners are opt-in and disabled by default; remote mode requires standard authentication and authorization.
- **Agent skills:** see [.agents/skills/README.md](.agents/skills/README.md). Use app-integration-architecture for integration surfaces, codebase-design before designing/refactoring modules, and code-review for separate Standards and Spec reviews.
- **Reference research:** [VectorCraft, PhotoCraft, OxyBrush and skill audit](docs/research/two-tree-reference-project-audit-2026-12-07.md).

The root workspace architecture document describes the root implementation. It does not imply that the excluded standalone app is only a thin UI shell; the two-tree audit documents its independent editor behavior and release use. Do not retire either tree until the owner decision and migration gates pass.
