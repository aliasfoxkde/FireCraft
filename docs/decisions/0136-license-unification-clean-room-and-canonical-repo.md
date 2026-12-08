# 0136 — License Unification, Clean-Room Provenance, and Canonical Repository Scope (CT-14, CT-15)

- **Status:** Accepted (Owner-approved 2026-12-07)
- **Baseline:** `plan/two-tree-editor-consolidation-2026-12` (`b6a6a4a`)

## Decision (CT-14 — License & Clean-Room Provenance)

1. **License Unification:** Unify `app/Cargo.toml` (`MIT` metadata) to **`Apache-2.0`** matching the repository root [LICENSE](../../LICENSE) and all 17 workspace crates (`crates/*`, `xtask`, `web`).
2. **Clean-Room Enforcement:** Remove or replace decompiler address/function references in `app/MECHANICS.md` and `app/mechanics.json` (`Fireworks.exe` Ghidra function addresses) so repository documentation and constants comply strictly with `AGENTS.md` and [ATTRIBUTION.md](../ATTRIBUTION.md) (behavioral observation and public specifications only; zero decompiler citations).
3. **Timing:** Execute the `app/Cargo.toml` license metadata update and `app/MECHANICS.md` / `app/mechanics.json` cleanup during the Gate 3/6 manifest & clean-room pass (no code/manifest edits during Gate 1/INT design).

## Decision (CT-15 — Cross-Repository Scope)

1. **Canonical Repository:** **`aliasfoxkde/FireCraft`** is confirmed as the sole canonical product repository.
2. **Superseded Plan:** [PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md](../planning/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md) (2026-11-26, which treated `FireCraft-CraftAnything-Experiment` as canonical prior to the 2026-12-05 merge) is **superseded**. This consolidation is strictly internal to `aliasfoxkde/FireCraft`.
