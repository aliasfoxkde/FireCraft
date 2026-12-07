# CLAUDE.md

Guidance for AI coding agents working in `C:\Repos\FireCraft`.

- **Start here:** Read [AGENTS.md](AGENTS.md), then [docs/TASKS.md](docs/TASKS.md) and [docs/AUDIT-AND-ATOMIC-TASKS.md](docs/AUDIT-AND-ATOMIC-TASKS.md).
- **Two-tree layout:** `app/` is the standalone CS6 GUI/WASM/CLI/MCP app (`app/Cargo.toml`); root `Cargo.toml` + `crates/*` + `xtask/` is the core engine & CI gate (`cargo run -p xtask -- ci`).
- **Clean-room rule (non-negotiable):** `source/` holds proprietary Adobe Fireworks CS6 files (git-ignored). Never commit, copy, or decompile `source/` binaries or assets into the repo.
- **Verification:** Never claim a feature works or passes visual review without running the tests/build and inspecting actual rendered output.
