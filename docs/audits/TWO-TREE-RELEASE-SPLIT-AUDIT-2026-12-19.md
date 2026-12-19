# Two-tree release split and production dispatch audit — 2026-12-19

- **Repository:** aliasfoxkde/FireCraft
- **Branch audited:** `fix/panel-ux-improvements` (PR #280 integration base)
- **Exact source SHA:** `6e6c2f0a59c84c83a90de372732fefa14ed6ade8`
- **Parent audit:** [TWO-TREE-EDITOR-AUDIT-2026-12-07.md](TWO-TREE-EDITOR-AUDIT-2026-12-07.md)
- **Task ledger:** [TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md](../tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) (CT-31/CT-32 reopened 2026-12-12; CT-52 tracks production dispatch)
- **Decision:** [ADR-0133](../decisions/0133-single-product-shell-and-convergence-target.md) (retain `app/` shell, converge onto root engine)

Static source and workflow audit at the exact SHA above. No application run, browser test, or release build was performed in this session; workflow claims cite the workflow files as committed.

## 1. Release split confirmed at current SHA

The 2026-12-07 audit's finding F-02 (platform release matrix selects different editors) is **still true** at `6e6c2f0a`:

| Release target | Build source | Evidence |
|---|---|---|
| Linux native (tar.gz, DEB, AppImage) | Root workspace `crates/app` + `crates/app-cli` via `xtask dist --native` | `.github/workflows/release.yml:150`; `xtask/src/dist.rs` `native()` builds `-p app -p app-cli` |
| Windows native (zip, MSI) | Standalone `app/Cargo.toml` | `release.yml:335` `cargo build --manifest-path app/Cargo.toml --locked --release` |
| macOS native (tar.gz) | Standalone `app/Cargo.toml` | `release.yml:374` same manifest |
| GitHub Pages / Cloudflare browser app | Standalone `app/` WASM | `pages.yml` `working-directory: app`; `release.yml:199` wasm32 build in `app/` |
| `firecraft-cli` (Linux only) | Root workspace `crates/app-cli` | `dist.rs` stages `firecraft-cli`; **absent from Windows/macOS artifacts** |

Consequences at this SHA:

1. **Same version, different engines.** `crates/app` (egui/eframe 0.36) and `app/` (egui/eframe 0.38) are independent implementations. A defect fixed in one tree ships broken in the other under the same version string.
2. **CLI parity gap.** `firecraft-cli` (root engine, `engine::Session` path) ships on Linux only. Windows/macOS users get no CLI at all; the standalone `app/` has its own CLI surface that is not the shipped `firecraft-cli`.
3. **SBOM under-represents shipped code.** `xtask dist --sbom` runs `cargo metadata` at the workspace root only. The committed SBOM (`dist/sbom/firecraft-0.3.0-sbom.cdx.json`, 562 components) contains `app-cli` and egui **0.36.2** but not the standalone `firecraft` package or its egui **0.38.1** (`app/Cargo.lock:938-939`). The SBOM does not describe the Windows/macOS/browser dependency graph that actually ships.
4. **Coverage gate scope.** `xtask/src/coverage.rs` runs `cargo llvm-cov --all` at the workspace root; standalone `app/` is excluded from the coverage floor (its tests run in the `test` step via `--manifest-path app/Cargo.toml`, but coverage numbers do not include it).

## 2. Production dispatch gap (CT-31/CT-32/CT-52) confirmed

The ARCH-1 reopen notes are accurate at this SHA:

- **App-local catalog is the production path.** `app/src/mcp.rs:31` `COMMAND_CATALOG` (195 entries) is executed by `execute_catalog_command` (`mcp.rs:285`), a hand-written match. Production callers:
  - Menus: `app/src/menus.rs:117` (`dispatch` → `CommandRegistry::execute`), `menus.rs:2922` (direct `execute_catalog_command` for the Document submenu), `menus.rs:2480+` (`CommandRegistry::run`).
  - Command palette: `app/src/dialogs/commands.rs:433`.
  - WebOS host bridge: `app/src/app.rs:7929` (`apply_host_request` → `CommandRegistry::execute`), reached from `layout.rs:43` on wasm32.
  - Inline terminal: `app/src/panels/code_workspace.rs:799`.
- **`crates/engine::CommandRegistry` is test-only in `app/`.** `app/src/commands.rs:62-66` `core_builtins()` is `#[cfg(test)]`; `app/src/session.rs:113` `to_core_session()` has no production caller (only `commands.rs:238` test). Commit `be5fcc8c` moved `engine` to `[dev-dependencies]` in `app/Cargo.toml`, making the test-only status structural.
- **`CommandRegistry::execute` (`commands.rs:122`) delegates to `mcp::execute_catalog_command`** — the app-local catalog — after scope validation and texture-cache invalidation. So menus/palette/WebOS/terminal all converge on the app-local catalog, not the engine registry.
- **Root CLI is the only surface on `engine::Session`.** `crates/app-cli/src/ops.rs:58` `Session::new(loaded.document)`; journal replay and mutations go through `engine::Session::apply`. This is the canonical path CT-32 requires `app/` to join.

**Net:** two registries and two mutation/undo paths exist in shipped code. `app/` mutations run on `app/src/session.rs` snapshot undo (`step_undo`/`step_redo`, `session.rs:87-110`; 168 `push_undo*` call sites) and never enter `crates/engine::Session`. CT-52 (wire production dispatch through the canonical engine) remains open and blocked on the ADR-0134 migration-order decision.

## 3. What is already converged (do not redo)

- `app/` already depends on root crates in production: `doc`, `fwpng`, `geom`, `io` (`app/Cargo.toml:19-22`). `fw_adapter.rs` uses `io::fireworks::open/save` and `to_core_document` for `.fw.png` chunk embedding (`formats.rs:1786` production path).
- Gesture lifecycle (CT-33), hit testing (CT-34), automation adapter conformance tests (CT-35), background jobs (CT-36), shell migration (CT-37), canvas/panel consolidation (CT-38/39), module-size gates (CT-42) are complete with receipts in the ledger.
- `xtask ci` covers all three manifests: workspace clippy/test, `web/` clippy, `app/` clippy/test (`xtask/src/main.rs:250-295`). CI `gate` job runs `xtask ci-no-fmt` (`ci.yml:308`).

## 4. Recommended next steps (dependency order)

1. **CT-43 (unify package/workspace graph)** — decide the egui/eframe version policy (0.36 root vs 0.38 standalone) and whether `crates/app` retires before or after `app/` converges. This unblocks CT-46/47.
2. **CT-47 (SBOM/manifest/provenance)** — extend `dist --sbom` to merge `app/Cargo.lock` metadata so the SBOM describes every shipped graph (Windows/macOS/browser). Low risk, high value, no code migration needed.
3. **CT-46 (package helper inputs)** — add `firecraft-cli` to Windows/macOS artifacts or document its Linux-only scope; fix `scripts/package-linux.sh` drift noted in the 2026-12-07 audit.
4. **CT-52 (production dispatch)** — the large migration; requires the ADR-0134 owner decision on engine-model vs app-doc-model order. Until then, keep the app-local catalog as the single *app* registry and treat `crates/engine` as the *root* registry; do not add a third.

## 5. Risks

- **R1 (High):** Platform divergence persists until CT-50; any bug fix must be applied to both trees or shipped platforms behave differently. Track every fix in both trees until convergence.
- **R2 (Medium):** SBOM/provenance claims under-represent shipped dependencies (CT-47). A compliance audit against the current SBOM would miss the standalone graph.
- **R3 (Medium):** `firecraft-cli` absence on Windows/macOS is an undocumented parity gap for automation users (CT-46).
- **R4 (Low):** `engine` as dev-dependency only in `app/` is correct for the current test-only bridge, but CT-52 must flip it back to a production dependency when dispatch converges.