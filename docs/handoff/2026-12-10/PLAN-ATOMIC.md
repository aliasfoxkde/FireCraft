# Atomic Decomposition (supersedes the one-line tasks in PLAN.md where both exist)

Rules: one task = one commit; commit message `<type>(<scope>): <task id> <subject>`; each task lists *Input → Action → Output → Verify*. Run the Windows gate (README) after every task that touches `app/` code. If a task's *Verify* fails twice, write the failure in `BLOCKERS.md` and go on to the next independent task.
Notation: `⟂` = independent of siblings (may run in parallel in separate worktrees); `→` = must follow the named task.

---
## H0 — Hygiene & baseline (all sequential unless ⟂)
| ID | Input | Action | Output | Verify |
|---|---|---|---|---|
| H0-1a | repo | `git worktree list` | list saved to `BASELINE.md` | file has list |
| H0-1b | list | `git worktree prune -v`; if "Invalid argument", delete `.git/worktrees/FireCraft-wt-10x-lab` and `...-maintainability` dirs | no prunable entries | `git worktree list` clean |
| H0-2a | `Planning.md` | `git diff --ignore-cr-at-eol --stat -- docs/archive/planning/release-compaign/Planning.md` | empty ⇒ EOL-only | output empty |
| H0-2b ⟂ | H0-2a | `git checkout -- <file>` (only if 2a empty) | clean file | `git status` |
| H0-2c ⟂ | `.gitattributes` | ensure `*.md text eol=lf` | line present | `git diff` shows only that line |
| H0-3a | main | run `cargo fmt --all -- --check` | pass/fail in BASELINE.md | exit code recorded |
| H0-3b → 3a | main | `cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings` | result + warning list | recorded |
| H0-3c → 3b | main | `cargo test --offline --manifest-path app/Cargo.toml` | pass/fail/ignored counts | recorded |
| H0-3d | main | `cargo run -p xtask -- ci` (Linux/CI box) | result | recorded; each failure → `H3-B<n>` task |
| H0-4 | main | `cargo build --locked --release --target wasm32-unknown-unknown --manifest-path app/Cargo.toml` | result + `.wasm` size in bytes | recorded |
| H0-5a | script output | `python scripts/check_docs.py > docs/handoff/2026-12-10/docs-gate-before.txt` | file; count of `missing link target` | count in BASELINE.md |
| H0-5b..n | before.txt | one commit per directory in this order: `docs/wiki`, `docs/planning`, `docs/tasks`, other. For each broken link: target exists elsewhere ⇒ repoint; moved to `docs/archive` ⇒ repoint; gone ⇒ delete link text keep prose | fewer broken links | script count decreases monotonically |
| H0-5z | after n | rerun script | count 0 | `check_docs.py` exit 0 |
| H0-6a | `CLAUDE.md`, `AGENTS.md`, `docs/README.md` | `git grep -n -E "0\.2\.5|2026-11-07" -- CLAUDE.md AGENTS.md docs/README.md` | hit list | list |
| H0-6b → 6a | hit list | rewrite each stale claim to match `app/Cargo.toml` version / current TASKS.md | no stale hits | grep empty |
| H0-7 | — | create `BLOCKERS.md` with header only | file | exists |
**Gate H0:** BASELINE.md has results for 3a–3d, 4, 5a; worktrees clean.

---
## H1 — Live audit (needs a browser; Playwright or agent)
| ID | Action | Output | Verify |
|---|---|---|---|
| H1-1a | GET `https://aliasfoxkde.github.io/FireCraft/app/BUILD-INFO.txt` | version + SHA in `live-audit/FINDINGS.md` header | present |
| H1-1b → 1a | compare SHA to `git rev-parse main` | MATCH / MISMATCH line | present |
| H1-1c → 1b (if MISMATCH) | open latest `pages.yml` run; record conclusion | finding row | present |
| H1-2 … H1-13 | protocol §1–§12, one commit each | rows + screenshots | every section ≥1 row |
| H1-15 | CHECKLIST §1 Menus: for each of 10 menus: open by click, by Alt+mnemonic, keyboard navigate, then each item | 1 row per item | no empty result cell |
| H1-16 | §2 Toolbar: each button; compact-header overflow at 420/800/1280 px | rows | complete |
| H1-17a…f | §3 Tools by category (SELECT, BITMAP, VECTOR, WEB, COLORS, VIEW) — six commits, tool-by-tool: rail click, shortcut, primary action, undo/redo, each option | rows | complete |
| H1-17g | rail mechanics (collapse, float, flyouts, footer wells, overflow) | rows | complete |
| H1-18a…f | §4 Inspector modes: Document, Single object (shape, text, bitmap), Slice, Hotspot, Group, Multi-select, Symbol — one commit per mode | rows | complete |
| H1-19 | §5 Canvas interactions + context menu: one row per listed item and context (object vs empty canvas) | rows | complete |
| H1-20a…u | §6 Panels, one commit per panel (21) — mechanics + each control | rows | complete |
| H1-21a…u | §7 Dialogs, one commit per dialog (21) — Cancel/Esc/OK semantics | rows | complete |
| H1-22 | §8 Shortcuts: every row of the in-app list AND of `docs/SHORTCUTS.md` (CS6 set) | agree/disagree table | complete |
| H1-23 | §9 Workspace modes + reload persistence | rows | complete |
| H1-24 | §10 non-GUI surfaces (feeds H7) | rows | complete |
| H1-25 | Triage: every FAIL/PARTIAL → new `H3-F<n>` task (template in PLAN.md), sorted blocker→cosmetic | tasks appended below "H3 backlog" in this file | count equals number of FAIL rows |
**Gate H1:** `CHECKLIST-RESULTS.md` has 0 blank result cells.

---
## H2 — Receipts (99): see FEATURE-TASKS.md. Atomic sub-steps for each row (do in this order):
1. H2-n.a Build matching the audited SHA; record SHA.
2. H2-n.b Execute family acceptance test; note raw observations.
3. H2-n.c Save ≥1 functional + ≥1 visual screenshot (PNG, ≥1000 px wide, named `NN-what.png`).
4. H2-n.d Fill receipt JSON (all six scores integers 0-10; list artifacts; reviewer; no null left).
5. H2-n.e Set status PASS (all ≥8 & acceptance met) or FAIL (+defect ids).
6. H2-n.f Mirror to `features.json`; `ConvertFrom-Json` both files; commit.
Order of execution: chrome(4) → menus(10) → dialogs(15) → panels(21) → tools(36) → formats(13) (cheap-to-expensive; blockers found early feed H3).
**Gate H2:** 0 `UNVERIFIED_NEEDS_AUDIT`; AT-10 ticked in `docs/TASKS.md` in its own commit.

---
## H3 — Static-review candidates, decomposed
### H3-S1 Keymap unification (largest; strictly sequential)
- S1.1 Extract the in-app binding table: list every shortcut string in `app/src/menus.rs` and the dispatch code in `app/src/layout.rs` (`shortcuts`, `shortcuts_with_deferred_close`) into `keymap-inventory.md` (columns: verb, menu label key, dispatch key, file:line).
- S1.2 Extract root-workspace keymap tables (find via `git grep -n "Fireworks CS6" -- crates xtask`) into the same file (columns: verb, CS6 key).
- S1.3 Produce the diff table (verb, app key, CS6 key, same?).
- S1.4 Write `docs/decisions/00NN-keymap-source-of-truth.md` (choose; default CS6 keymap per AGENTS.md). **If the owner has not decided, record the default and proceed; do not block.**
- S1.5 Add `app/src/keymap.rs` data table (verb → key) with unit test that every verb is unique per key (no collisions).
- S1.6 Make `layout.rs` dispatch read from the table (one verb per commit, starting with File, then Edit, Select, Modify, View, Panels, Tools).
- S1.7 Make `menus.rs` render shortcut hints from the table (one menu per commit).
- S1.8 Test: render each menu, assert every hint equals table entry (`app/src/menus.rs` tests).
- S1.9 Regenerate `docs/SHORTCUTS.md` via `cargo run -p xtask -- shortcuts --bless`; make xtask read the same table or assert equality with it.
- S1.10 Keymap sets chooser (H3-S6): add `keymap_set` enum persisted in settings (CS6, Illustrator, Photoshop, FreeHand, Web Standard); S1.10a data tables per set; S1.10b Preferences ▸ Keyboard combo; S1.10c apply live; S1.10d test each set loads with no collisions.
- Verify: GUI-CHECKLIST §8 all rows agree.
### H3-S2 Menu duplicates
S2.1 confirm each duplicate by screenshot · S2.2 decide per item (remove/keep, note in decisions) · S2.3 remove `File ▸ Canvas Size…` handler entry · S2.4 resolve `Ctrl+Shift+P` (Modify vs Text; make Text version act only when a text object is selected, or rebind) · S2.5 unit test: no duplicate (label) within a menu and no duplicate shortcut across menus.
### H3-S3 Placeholder items
S3.1 list all disabled/“not available” items · S3.2 for each: hide, or disable with tooltip explaining; never enabled no-op · S3.3 test: iterating menus, enabled items with no handler fail (add `handler_registered` assertion helper).
### H3-S4 Single effect registry
S4.1 create `EffectKind` registry (name, params, defaults, constructor) in `app/src/doc.rs` or new `effects.rs` · S4.2 Properties “Filters +” uses it · S4.3 Filters menu uses it (add Inner Glow, Hue/Saturation/Brightness) · S4.4 Command palette uses it · S4.5 MCP `filter.*` uses it · S4.6 test iterating registry: each effect renders in raster path and appears in all 3 UIs.
### H3-S5 Text menu parity (each its own task, each with a test)
S5.1 Alignment L/C/R/Justify · S5.2 Underline · S5.3 Leading · S5.4 Kerning/Tracking · S5.5 Attach to Path · S5.6 Orientation · S5.7 Text Editor… dialog · S5.8 Check Spelling real behavior (or hide). For each: data field in `doc.rs` Text shape → Properties control → Text menu entry → canvas render → `.fw.png` save/load round-trip → SVG export.
### H3-S7 MCP parity (one task per operation)
Operations: image_size, canvas_size, canvas_color, rotate_canvas, flip, rotate90, arrange.{front,forward,backward,back}, align.{h-center,v-center}, distribute.*, match_size.*, space.*, layer.{delete,rename,reorder,visible,lock,opacity,blend}, page.{delete,duplicate,rename}, state.{delete,delay}, effect.{add,remove,set}, text.{set,font,size,bold,italic}, slice.{add,set}, hotspot.{add,set}, behavior.{add,remove}, symbol.{convert,place}, style.{apply,save}, import, save, open, find_replace, zoom, view_mode. Per op: S7.n.a add handler in `mcp.rs` mapped to the same function the GUI calls · S7.n.b CLI/harness mapping if applicable · S7.n.c contract test (request → document state) · S7.n.d document in `docs/USAGE.md`.
### H3-S8 Receipt integrity check
S8.1 write checker script (`scripts/check_receipts.py`): every `PASS` receipt has all artifacts existing, six integer scores ≥8, `source_sha` ancestor of HEAD · S8.2 test with a fixture failing each rule · S8.3 call from `xtask ci` and `.gitforge.yml`.
### H3-S9 Size ratchet
S9.1 script lists files >2,000 lines · S9.2 fail if any file not in `module-size-allow.txt` · S9.3 fail if an allowlisted file got longer than recorded (store line counts in the file) · S9.4 wire into CI.

---
## H4 — Code health, decomposed
### H4-1 unwrap classification
1a script: for each `.unwrap()`/`.expect(` hit, determine if inside `#[cfg(test)]` module or `tests.rs`/`tests/` · 1b emit `unwrap-report.md` table (file:line, kind, prod/test, replacement strategy) · 1c commit.
### H4-2 removal — one commit per file, in this order (prod hits only)
`app/src/app.rs` → `app/object.rs` → `canvas.rs` → `app/files.rs` → `dialogs/file_browser.rs` → `panels/tools.rs` → `panels/properties.rs` → `harness.rs` (prod only) → `persistence.rs` → `mcp.rs` → `host_client.rs` → `geometry.rs` → `main.rs` → `doc.rs` → `app/arrange.rs` → `app/edit.rs` → `dialogs/splash.rs` → `formats.rs` → `demo.rs` → `layout.rs`.
Per file: (a) list hits (b) replace with `?`/`let Some(..) else`/safe default + status message (c) add a test for each newly handled failure path (d) gate green (e) wasm build green.
### H4-3 Module splits (AGENTS: by cohesive responsibility; one extraction per commit; zero behavior change; tests untouched)
- `menus.rs` → `menus/{file,edit,view,select,modify,text,commands,filters,window,help}.rs` + `menus/nav.rs` (the `MenuNav` helper). 11 commits, each: move fn + imports, `mod` line, `cargo test`.
- `canvas.rs` → `canvas/{context_menu,render,hit_test,inline_text,objects_draw,view_modes}.rs` (candidates: `canvas_context_menu`, `render_viewport`, `draw_obj`, `inline_text_editor`, `show`).
- `layout.rs` → `layout/{toolbar,status_bar,docks,shortcuts,floating}.rs` (`main_toolbar`, `status_bar`, `dock_column`/`right_dock`/`tools_dock_contents`, `shortcuts*`, floating-canvas code).
- `panels/mod.rs` → `panels/{color_mixer,auto_shapes,common_library,url,behaviors,group_widget,registry}.rs`.
- `app.rs` → first run `git grep -n "^    pub fn\|^    fn" app/src/app.rs | wc -l`, group methods by prefix/responsibility into a table `modularization-app-rs.md`, then one `impl FireCraft` block per submodule (`app/workspace.rs`, `app/zoom_view.rs`, `app/panels_state.rs`, `app/export.rs`, …). Reuse the plan in `docs/planning/APP-SOURCE-MODULARIZATION-PLAN-2026-12.md` (on the plan branch).
- After each file ≤2,000 lines: remove from `module-size-allow.txt`.
### H4-4 Aegis: run `cargo run -p xtask -- aegis`; per finding one commit; never edit patterns to silence; avoid the standalone word for panning.

---
## H5 — Two-tree consolidation (execute the plan branch's own ledger, gate by gate)
H5-1 merge docs from `plan/two-tree-editor-consolidation-2026-12` into this line (docs only; resolve conflicts keeping newer facts; run docs gate).
H5-2 Read `docs/tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md` fully; copy its `CT-n` IDs into `PLAN-PROGRESS.md` as a checklist.
H5-3 Gate 0 (baseline/source ownership) → H5-4 Gate 1 (decisions: record each in `docs/decisions/`) → H5-5 Integration-contract track (after CT-15, before CT-16) → H5-6 Gate 2 → H5-7 Gate 3 (document/format convergence) → H5-8 Gate 4 (session/mutation/tool convergence) → H5-9 Gate 5 (shell consolidation) → H5-10 Gate 6 (workspace/CI/release).
Each Gate is a sub-list in that ledger: follow its own atomic items; do not retire either tree before its migration gates; tick items in `PLAN-PROGRESS.md` per commit.

---
## H7 — Surface parity decomposed
H7-1 CLI: 8 tasks (one per flag `--about --demo --new --screenshot --size --splash --state --tab`): run, record stdout/exit, add test, document. H7-2 MCP: per method (6) + per apply-command (~55) → contract test each (parameterised table test is fine: one commit per command family: align, autoshape, edit, filter, path, state, theme, document/page/layer/object, export/info/fonts). H7-3 SDKs: js then python: install, run README, fix, CI job. H7-4 Formats: 14 round-trip tests (13 + `.fw.png`), one per commit. H7-5 PWA: 5 tests (install, offline, SW update, no-WebGL, clipboard-denied). H7-6 Persistence: 6 tests (settings, recent, theme, layout, tabs, welcome flag) + AI-key-not-plaintext inspection.

---
## H6 — Release decomposed
H6-1 CHANGELOG entry · H6-2 TASKS.md Wave C closed · H6-3 version bump per `docs/RELEASING.md` (all files listed there) · H6-4 `cargo run -p xtask -- ci` on Linux via GitForge · H6-5 push `gitforge` then `origin` · H6-6 wait for `pages.yml` success (read run state from the API/status, do not re-trigger) · H6-7 BUILD-INFO SHA == release commit · H6-8 smoke: checklist §1 (menus), §7 (dialogs), §3 (5 tools) · H6-9 tag + release assets verified.

## H3 backlog (filled by H0-3 and H1-25)
_empty — append `H3-B<n>` (build/test failures) and `H3-F<n>` (live findings) here._
