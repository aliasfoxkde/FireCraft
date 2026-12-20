# CT-43 — Package/workspace graph reconciliation

- **Date:** 2026-12-19
- **Branch:** `plan/two-tree-editor-consolidation-2026-12`
- **Task:** [CT-43 — Unify package/workspace graph](../tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md)
- **Authority:** ADR-0133 (single product shell; standalone `app/` is canonical, root workspace is the layered engine). The two Cargo graphs are intentionally separate; "unify" here means reconcile the drift and resolve what is safe in a focused change, not merge the trees (that is CT-50).

## Method

`cargo metadata --no-deps` captured for both graphs; lockfiles and registry manifests inspected for MSRV and version drift.

## Root workspace graph (`Cargo.toml`, `exclude = ["app"]`)

18 packages, all `0.4.5`, `edition 2024`, `rust-version 1.95`:
`app`, `app-cli`, `color`, `compose`, `doc`, `engine`, `extensions`, `filters`, `firecraft-web`,
`fwpng`, `geom`, `io`, `raster`, `scripting`, `text`, `vector`, `webexport`, `xtask`.

GUI stack: `egui 0.36.2` / `eframe 0.36` (consumed by `crates/app` and `web/`).

## Standalone app graph (`app/Cargo.toml`, excluded from the workspace)

1 package: `firecraft 0.4.5`, `edition 2024`.

GUI stack: `egui 0.38.1` / `eframe 0.38`. Reuses the engine crates `doc`, `fwpng`, `geom`, `io`,
`raster` (path deps) and `engine` (dev-dep) — the canonical core per ADR-0133.

## Drift found and resolution

| Dimension | Root | App (before) | App (after) | Resolution |
|---|---|---|---|---|
| Package name | `app` (crates/app) | `firecraft` | `firecraft` | Intentional: two trees, distinct shells. No change. |
| Workspace membership | member | excluded | excluded | Intentional per ADR-0133. No change. |
| Toolchain | pinned `1.99.1` (`rust-toolchain.toml`) | inherits root pin | inherits root pin | Consistent — rustup walks up to the root pin. No change. |
| MSRV (`rust-version`) | `1.95` | **none** | `1.95` | **Fixed:** app now declares `1.95`, matching the workspace and every GUI dep (egui/eframe 0.36–0.38 all declare 1.95). |
| `unsafe_code` lint | `forbid` | `deny` | `deny` | Intentional: app has one reviewed COM-interop exception (`shell_windows.rs`, ADR-0002) via module-level `allow`; `forbid` could not be overridden. No change. |
| Lockfiles | `Cargo.lock` | `app/Cargo.lock` | unchanged | Intentional: excluded tree keeps its own lockfile. No change. |
| egui / eframe | `0.36` | `0.38` | `0.38` | **Known gap** (below). |

## Known gap — egui version divergence (0.36 root vs 0.38 app)

The root GUI shell (`crates/app`, ~1317 `egui::`/`eframe::` references; `web/`, ~5) is on egui
0.36, while the canonical standalone `app/` is on egui 0.38. Unifying would mean migrating the
root GUI shell across an egui minor version — a large, breaking-risk change that is **not** a
focused commit, and `crates/app` is the non-canonical shell slated for retirement under CT-50
(ADR-0133). Both versions share MSRV 1.95, so the toolchain floor is consistent.

**Disposition:** recorded as a known gap. The egui convergence is folded into the shell-retirement
work (CT-50) rather than forced here. The canonical product (`app/`) already runs the newer egui.

## Verification

- `cargo metadata --no-deps` parses for both graphs after the change.
- App MSRV declaration is a floor only; the pinned toolchain (1.99.1) and all GUI deps (≥1.95)
  satisfy it, so the build is unaffected.

## Next task

CT-45 — Improve CI selection only after graph completeness (gated on this reconciliation).