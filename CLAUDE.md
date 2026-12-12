# CLAUDE.md

Guidance for AI coding agents working in `C:\Repos\FireCraft`.

- **Start here:** Read [AGENTS.md](AGENTS.md), then [docs/TASKS.md](docs/TASKS.md) and [docs/AUDIT-AND-ATOMIC-TASKS.md](docs/AUDIT-AND-ATOMIC-TASKS.md).
- **Two-tree layout:** `app/` is the standalone CS6 GUI/WASM/CLI/MCP app (`app/Cargo.toml`); root `Cargo.toml` + `crates/*` + `xtask/` is the core engine & CI gate (`cargo run -p xtask -- ci`).
- **Clean-room rule (non-negotiable):** `source/` holds proprietary Adobe Fireworks CS6 files (git-ignored). Never commit, copy, or decompile `source/` binaries or assets into the repo.
- **Verification:** Never claim a feature works or passes visual review without running the tests/build and inspecting actual rendered output.


- **Architecture consolidation:** Follow [the exact-SHA audit](docs/audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md), [consolidation plan](docs/planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md), [task ledger](docs/tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) and [agent handoff](docs/history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md). The target is this repository, aliasfoxkde/FireCraft.
- **Official integrations:** Follow [APP-INTEGRATION-CONTRACT.md](docs/standards/APP-INTEGRATION-CONTRACT.md). API, SDK, CLI and MCP must be adapters over the same application operations; local listeners are opt-in/off by default.
- **Skills:** Use .agents/skills/app-integration-architecture, .agents/skills/codebase-design and .agents/skills/code-review as appropriate. The improve-codebase-architecture skill remains the discovery entry point.
