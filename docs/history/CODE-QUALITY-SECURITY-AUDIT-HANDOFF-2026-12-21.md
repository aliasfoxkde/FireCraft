# Agent Handoff — Code Quality, Security & Harness Audit Phase

**Branch:** `work/code-quality-security-audit-2026-12-21`  
**Base SHA:** `d95e0d2bae0603a5345ef0bbda512d45beb88623` (`main`)  
**Plan:** [../planning/CODE-QUALITY-SECURITY-AUDIT-PLAN-2026-12-21.md](../planning/CODE-QUALITY-SECURITY-AUDIT-PLAN-2026-12-21.md)  
**Atomic ledger:** [../tasks/CODE-QUALITY-SECURITY-AUDIT-TASKS.md](../tasks/CODE-QUALITY-SECURITY-AUDIT-TASKS.md)  

## Prompt to paste to the next agent

> Work autonomously end to end on branch **`work/code-quality-security-audit-2026-12-21`** in `aliasfoxkde/FireCraft`.
>
> Read in order before editing:
> 1. `AGENTS.md`
> 2. `docs/planning/CODE-QUALITY-SECURITY-AUDIT-PLAN-2026-12-21.md`
> 3. `docs/tasks/CODE-QUALITY-SECURITY-AUDIT-TASKS.md`
> 4. `docs/TASKS.md`
>
> Execute Phases 0–7 systematically in dependency order without stopping per task:
> - Research, install, and run open-source local audit tools (`clippy`, `cargo-audit`, `cargo-deny`, `cargo-geiger`, `cargo-machete`, `cargo-llvm-cov`, `cargo-mutants`, `semgrep`, `gitleaks`, `shellcheck`, `actionlint`, `yamllint`, `ruff`, `eslint`/`html-validate`/`stylelint`, `xtask aegis`).
> - Integrate deterministic, fail-closed audit tooling into `xtask/` or `scripts/` and CI so future PRs catch defects automatically.
> - Fix every valid bug, edge case, deferred PR #329 CodeRabbit item (`#30`, `#35`, `#38`, `#39`, `#40`, `#44`), `img2svg` SVG import gap (spatial `<mask>` → `LiveEffect::MaskGroup`, multi-subpath `path_holes`), security/dependency issue, lint warning, and stale doc — whether pre-existing or newly discovered.
> - Run read-only analysis of `fireworks.zip` from issue `#289` inside uncommitted `corpus/incoming/` if accessible, recording concrete `.fw.png` encoder/decoder gaps.
> - Reconcile stale docs (`docs/TASKS.md`, `docs/ROADMAP.md`, `docs/README.md`) and keep `python scripts/check_docs.py` passing.
> - Update `docs/tasks/CODE-QUALITY-SECURITY-AUDIT-TASKS.md` with exact SHAs, commands, and observed counts as each phase completes.
> - At Phase 7, verify the full native + WASM + `xtask` + `site/` matrix on the final SHA, push the branch, and open a PR targeting `main` to trigger CI and CodeRabbit review.
>
> **Hard constraints:**
> - Never commit `source/`, `assets/screenshots/`, or proprietary files from `corpus/incoming/` / issue `#289`.
> - Never re-enable macOS builds (disabled in PR #330).
> - Never weaken lints, coverage floors, or `.aegis-baseline.tsv` to mask real findings.
> - Never claim Adobe Fireworks CS6 compatibility from internal tests alone.
> - Never merge the PR, close issue `#289`, delete branches, or tag/publish a release without owner review.
> - On Windows PowerShell 5.1, use `;` (not `&&`) outside `cmd /c`, and format **both** the root workspace (`cargo fmt --all`) and excluded `app/` (`cargo fmt --manifest-path app/Cargo.toml --all`).
