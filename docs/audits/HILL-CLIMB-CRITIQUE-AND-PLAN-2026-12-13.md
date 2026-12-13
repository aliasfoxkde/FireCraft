# Hill-Climb Critique & Comprehensive Plan — 2026-12-13

- **Branch:** `climb/port-to-canonical-shell` @ `9420ec76` (7 commits ahead of `main` @ `15f64385` / tag `v0.3.19`)
- **Verified state:** `cargo test --manifest-path app/Cargo.toml` → 368 + 12 + 5 + 10 = **395 passed, 0 failed, 1 ignored**; `module-size.sh` green (no file above hard budget); working tree clean.

## Honest critique

### Codebase

| # | Finding | Evidence | Severity |
|---|---------|----------|----------|
| C-01 | **Two parallel editor trees still ship.** Root workspace (`crates/*`, egui 0.36, `unsafe_code = "forbid"`, `unwrap_used = "deny"`) vs standalone `app/` (egui 0.37, `unsafe_code = "deny"` only, 108 non-test `unwrap()/expect()` sites). Every subsystem duplicated. | `Cargo.toml:4` (`exclude = ["app"]`), `app/Cargo.toml:8-15` vs workspace lints | Critical (known: CT-43/44, F-01) |
| C-02 | **Command registry bridge is real but shallow.** `commands::CommandRegistry` wraps `mcp::COMMAND_CATALOG` (app-local 245-command catalog) with typed validation; production dispatch (menus, shortcuts) still calls `app.*` methods directly; `core_builtins()` is `#[cfg(test)]`-only. CT-31/32/52 reopened for exactly this. | `app/src/commands.rs:50-56`, `menus.rs:742+` direct `app.` calls, `shortcuts.rs:505+` direct `app.` calls | High |
| C-03 | **`to_core_session` is test-only.** Production mutations never enter `crates/engine::Session`; the app's own `DocumentSession` (snapshot/restore undo) is the live path. | `app/src/session.rs:91-96` (`#[cfg(test)]`) | High |
| C-04 | **Undo discipline is uneven in panels.** `panels/bodies.rs`: 36 `doc_mut()` sites, 0 `push_undo` (optimize settings — arguably workspace prefs, but `dirty = true` is set manually at :186). `panels/tabs.rs`: 28 `doc_mut()` vs 7 `push_undo` — page add/remove, state delay edits mutate without undo. | grep counts | High |
| C-05 | **God struct persists.** `FireCraft` ~185 `pub` fields, `app.rs` 6,950 lines (allowlisted). Partition into cohesive owners (TabSession, DialogState, DockState, ToolSession) is the modularization plan's C3 — not started. | `app/src/app.rs:516+` | High |
| C-06 | **`canvas.rs` 3,331 lines** — draw_page + gesture + hit-test + raster cache in one module; extraction candidates identified in MS-01 map. | module-size output | Medium |
| C-07 | **Lint floor mismatch:** app denies only `correctness`; workspace denies `unwrap_used`/`expect_used`/`panic`/`todo`. 108 unwrap/expect sites in app non-test code. | `app/Cargo.toml:8-15` | Medium |

### Documentation

| # | Finding | Evidence | Severity |
|---|---------|----------|----------|
| D-01 | **Planning sprawl:** 20 files in `docs/planning/`, several superseded (`ROADMAP.md` self-declares "polish pass is complete"; `FIRECRAFT_DEV_PLANNING.md`/`FIRECRAFT_IMPLIMENTATION.md` are escaped-markdown legacy, referenced only from archive). | ls + grep | Medium |
| D-02 | **65 task files** in `docs/tasks/`, 62 are T27-* release tickets with 0 open checkboxes — dead weight; live ledger is `TASKS.md` + consolidation ledger. | grep counts | Low |
| D-03 | **Scoreboard stale:** `docs/climb/SCOREBOARD.tsv` last row 2026-11-16; hill-climb commits since (HC-01..11, AT-10 slices, cursor sampling) are not recorded. | file | Medium |
| D-04 | **Release notes exist for v0.3.19** but 7 commits post-tag are unrecorded; no v0.3.20 notes yet. | `git log v0.3.19..HEAD` | Low |
| D-05 | README doc map is good; `docs/README.md` still points at `planning/QUALITY_AND_FIT-AND-FINISH_PLAN.md` naming that matches a file — OK. Minor: two "Archive" sections in README. | README | Low |

## Phased plan (dependency order)

### Phase 1 — Undo/dirty correctness in panels (C-04) — *first, it's a real bug class*
- Route `panels/tabs.rs` page/state mutations through `push_undo` (page add/remove, state delay, layer reorder already partially done).
- Decide optimize-settings classification: workspace pref (no undo) vs document setting (undo). Record in a decision note; make `dirty` handling consistent.
- Regression tests: undo after page add/remove restores; state delay edit is undoable.

### Phase 2 — Command dispatch convergence step (C-02, partial CT-31)
- Make menus and shortcuts call `commands::CommandRegistry::execute` where a catalog ID exists, keeping direct `app.*` calls only for UI-chrome verbs. This makes the registry the single production seam without a big-bang rewrite.
- Extend `command_registry_separates_document_mutations_from_ui_chrome` to cover a menu-dispatched command.

### Phase 3 — Lint floor alignment (C-07)
- Add `unwrap_used`/`expect_used`/`panic`/`todo` denies to `app/Cargo.toml` lints; burn down the 108 sites (most are `unwrap()` on `Option` from `find().map().unwrap_or("")` patterns and texture cache refs). Focused commits per module.

### Phase 4 — Docs hygiene (D-01..D-04)
- Archive superseded planning docs (`FIRECRAFT_DEV_PLANNING.md`, `FIRECRAFT_IMPLIMENTATION.md`, `ROADMAP.md` → `docs/archive/planning/`), fix README links.
- Move closed T27-* tickets to `docs/archive/tasks/`.
- Append hill-climb rows to `docs/climb/SCOREBOARD.tsv`.
- Draft `docs/releases/v0.3.20.md` from the 7 post-tag commits when the release is cut.

### Phase 5 — God-struct partition start (C-05, C3 of maintainability plan)
- Extract `DialogState` (the ~25 `show_*` bools + pending-close fields) into a sub-struct with accessor methods; mechanical, test-covered by the harness.

### Phase 6 — canvas.rs extraction (C-06)
- Split gesture/hit-test out of `canvas.rs` per the MS-01 ownership map; verbatim moves only.

### Phase 7 — Verification & release prep
- Full `cargo run -p xtask -- ci`, wasm build, module-size, test floors; exact-SHA receipt; propose v0.3.20.

**Constraints honored:** `app/` stays canonical GUI; engine `Session`/`History`/`Delta`/`CommandRegistry` reused, not reimplemented; no line-count-driven splits; no weakened tests; one cohesive refactor per commit.