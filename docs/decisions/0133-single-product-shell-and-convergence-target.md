# 0133 — Single Product Shell and Two-Tree Convergence Target (CT-10)

- **Status:** Accepted (Owner-approved 2026-12-07)
- **Baseline:** `plan/two-tree-editor-consolidation-2026-12` (`b6a6a4a`)
- **Comparison:** [CT-09 Candidate Shell Comparison](../audits/CT-09-CANDIDATE-SHELL-COMPARISON-2026-12-07.md)

## Decision

Adopt **Option A** as outlined in [TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md](../planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md):

1. **Retain the standalone `app/` UI shell** as the single user-facing FireCraft product shell (preserving its shipped CS6 workspace chrome, interactive File Browser, dialogs, live effects UI, origin-pinned WebOS `host_client.rs`, and live GitHub Pages / Cloudflare Pages deployment).
2. **Converge `app/` onto the layered root engine (`crates/{doc,engine,io,fwpng,compose,webexport}`)** so all document state, mutations, undo/redo, command dispatch, and codecs live behind one canonical core.
3. **Retain from `crates/app` / `crates/app-cli` / `web/`:**
   - `engine::Session::apply` + `Delta` history + `Journal` replay.
   - `doc` + `fwpng::fwmap` lossless Fireworks `.fw.png` node-tree preservation.
   - `io` codecs (PSD, GIF animation, WebP, SVG round-trip) and `webexport` (9 workflows).
   - `accesskit` accessibility integration (`eframe` `accesskit` feature).
   - `app-cli` (`firecraft-cli`, `boa_engine` `.jsf` scripting, `serve`, `mcp`) unified onto the same `CommandRegistry`.

## Rejected Option

- **Option B (`crates/app` + `web/` as the UI shell):** Rejected because `crates/app` relies on `EnvDialogs` (`FIRECRAFT_DOC`), marks many `crates/app/src/menus.rs` entries `Action::Inert`, lacks `app/`'s shipped dialogs/live-effects UX, and `web/src/main.rs` uses wildcard `"*"` `postMessage` targets rather than `host_client.rs` origin pinning.

## Migration Sequence

1. Complete Gate 1 ADRs (`CT-11`–`CT-15`) and Integration Contract (`INT-01`–`INT-10`).
2. Converge document & format adapters (`CT-21`–`CT-28`).
3. Replace `FireCraft.doc` / `open_docs` / global `undo` with per-document `DocumentSession` and unified `CommandRegistry` (`CT-29`–`CT-36`).
4. Decouple `app/` UI from domain/format internals (`CT-37`–`CT-42`), unify Cargo workspace + CI + SBOM (`CT-43`–`CT-47`).
5. Run platform/accessibility/recovery acceptance (`CT-48`–`CT-49`), then retire `crates/app` and `web/` (`CT-50`).

## Retirement Test & Rollback

- **Retirement gate (`CT-50`):** `crates/app` and `web/` are removed only after `app/` runs on `crates/{doc,engine,io,fwpng,compose}`, all CLI/MCP/WebOS parity tests pass, `xtask ci` covers the unified graph, and all shipped release targets build cleanly from one manifest graph.
- **Rollback:** Until `CT-50` passes, `crates/app` and `web/` remain intact in the workspace; any failed migration step reverts cleanly at the PR boundary without altering published `v0.3.18` assets.
