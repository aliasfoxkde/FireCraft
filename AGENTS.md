# AGENTS.md — FireCraft Operating Manual

Clean-room reimplementation of Adobe Fireworks CS6 in pure Rust (Apache-2.0).

## Repository Architecture (Two-Tree Layout)
- **`app/`** — Standalone CS6 GUI, WASM, CLI, and MCP application (`app/Cargo.toml`, `app/Cargo.lock`). Excluded from the root Cargo workspace (`Cargo.toml`). Deployed to GitHub Pages (`https://aliasfoxkde.github.io/FireCraft/app/`) and Cloudflare Pages (`https://firecraft-web.pages.dev/`) by `.github/workflows/pages.yml`.
- **Root workspace (`Cargo.toml`, `crates/*`, `xtask/`)** — Core layered engine (`L0`–`L7`) and CI/release verification tooling (`xtask`).

## Canonical Docs (Read in Order)
1. **`AGENTS.md`** — Rules, build/test commands, clean-room policy.
2. **`docs/TASKS.md`** — Single live task ledger (active waves & open issues).
3. **`docs/AUDIT-AND-ATOMIC-TASKS.md`** — Verified source-backed audit & atomic task specs (`AT-01`..`AT-10`).
4. **`docs/README.md`** — Map of active docs vs `docs/archive/`.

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
