# Evidence Ledger (2026-12-10)

## Verified (observed from git / source on `main` @ 045fcc8)
| Fact | How observed |
|---|---|
| App version is `0.3.18`; eframe/egui `0.37` | `app/Cargo.toml` |
| Last 3 merged items: #245 release zip fix, #243 Edit>Preferences + About centering, #241 v0.3.18 prep; #240 completed AT-08/AT-09 | `git log main` |
| `docs/TASKS.md`: AT-01..AT-09 checked; **AT-10 open** (per-feature audit of 99 features) | `docs/TASKS.md` |
| 99 features in inventory: tools 36, panels 21, menus 10, dialogs 15, formats 13, chrome 4 (sum 99) | `docs/planning/v1-quality-program/inventory/features.json` |
| Receipts were invalidated; sampled receipt `MENU-EDIT.json` has `status: UNVERIFIED_NEEDS_AUDIT`, null scores, empty `artifacts`, stale `source_sha` (5bee80e) | receipt file |
| Files over the 2,000-line budget (allowlisted): `app/src/app.rs`, `canvas.rs`, `layout.rs`, `menus.rs`, `panels/mod.rs` | `module-size-allow.txt` |
| Largest sources (bytes): app.rs 301k, canvas.rs 155k, layout.rs 116k, panels/bodies.rs 86k, harness.rs 81k, app/object.rs 79k, panels/properties.rs 74k | `git ls-tree -l` |
| `unwrap()`/`expect(` occurrences (includes tests, NOT yet split into prod vs test): app.rs 56, harness.rs 23, object.rs 23, canvas.rs 21, formats/tests.rs 17, files.rs 14, file_browser.rs 11, tools.rs 9 | `git grep -c` |
| No `TODO/FIXME/HACK/todo!/unimplemented` strings in `app/src` | `git grep` |
| Pages deploy workflow builds wasm on push to `main` touching `app/**`; publishes to GitHub Pages `/app` | `.github/workflows/pages.yml` |
| Two-tree consolidation plan exists on branch `plan/two-tree-editor-consolidation-2026-12` (not merged; 45 commits ahead of main) | `git rev-list --count` |
| Local repo state: stale `.git/sequencer` (3 pending cherry-picks) was cleared with `git cherry-pick --quit` | session |
| Two dead worktree registrations: `C:/Repos/FireCraft-wt-10x-lab`, `C:/Repos/FireCraft-wt-maintainability` (prunable; prune failed with "Invalid argument" in sandbox) | `git worktree list` |
| GUI surface enumerated from source: 10 menus (~120 items + submenus), 36 `Tool` variants, 21 `PanelId`, 21 dialog fns, ~90 canvas context-menu entries, CLI flags `--about --demo --new --screenshot --size --splash --state --tab`, MCP tools `firecraft.apply/info/export/undo/redo` with ~55 apply-commands | `app/src/menus.rs`, `app.rs`, `panels/*`, `dialogs/*`, `canvas.rs`, `main.rs`, `mcp.rs` via label extraction (labels copied; control behavior NOT executed) |
| `docs/SHORTCUTS.md` (generated from the root-workspace keymap, 5 sets) disagrees with in-app menu bindings (Redo, Duplicate, Clone, Ctrl+U, Command Palette) | compared file vs `menus.rs` labels; behavior at runtime not tested |
| Menu duplicates/placeholders: File▸Canvas Size… duplicates Modify▸Canvas; Convert to Path listed twice in Modify; Ctrl+Shift+P on two commands; "Browse in Bridge… (not available)" | `menus.rs` labels; runtime unverified |
| `scripts/check_docs.py` on `main`: ~145 pre-existing `missing link target` lines | ran script in worktree |

## NOT verified (must be done by the executing agent)
- **Everything about the live site's behavior.** The browser audit agent failed twice with `RESOURCE_EXHAUSTED (429)` before producing any observation. No claim in this handoff is based on the live app. Run [LIVE-AUDIT-PROTOCOL.md](LIVE-AUDIT-PROTOCOL.md).
- Whether the deployed Pages build equals `main` HEAD (check `BUILD-INFO.txt` at `<site>/app/BUILD-INFO.txt`).
- Whether `unwrap`/`expect` hits are in non-test code (AGENTS.md forbids them there).
- Whether `cargo clippy`/`cargo test` currently pass on `main` (not run this session).
- Whether `CLAUDE.md`/docs still contain stale version claims.
