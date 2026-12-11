# Execution Plan — Phases H0–H7

> **[PLAN-ATOMIC.md](PLAN-ATOMIC.md) is the authoritative atomic breakdown** (input/action/output/verify per task). This file is the phase overview and rationale; where they differ, PLAN-ATOMIC.md wins.

Format per task: **ID — Title**. *Files*, *Do*, *Acceptance*, *Verify*. Tasks inside a phase are ordered; a phase starts only when the previous phase's gate passes (except where marked parallel).

---
## Phase H0 — Repo hygiene & baseline (blocking)
**H0-1 — Prune dead worktrees.**
*Do:* from an unrestricted shell run `git worktree prune -v`. If it fails with "Invalid argument", delete `.git/worktrees/FireCraft-wt-10x-lab` and `.git/worktrees/FireCraft-wt-maintainability` manually after confirming the target dirs do not exist.
*Acceptance:* `git worktree list` shows no `prunable` entries.
*Verify:* `git worktree list`.

**H0-2 — Resolve CRLF noise in `docs/archive/planning/release-compaign/Planning.md`.**
*Do:* confirm via `git diff --ignore-cr-at-eol --stat` that only line endings differ; then `git checkout -- <file>` (only on the checkout where the diff exists) and ensure `.gitattributes` normalises `*.md text eol=lf`.
*Acceptance:* `git status` clean for that file; no content change.
*Verify:* `git diff --stat` empty.

**H0-3 — Baseline gate on `main`.**
*Do:* run the Windows gate command from README. Record pass/fail and counts in `BASELINE.md`.
*Acceptance:* `BASELINE.md` contains exact test totals, clippy result, fmt result, date, `git rev-parse HEAD`.
*Verify:* file exists; if the gate fails, each failure is a new task H3-n.

**H0-4 — Baseline wasm build.**
*Do:* `rustup target add wasm32-unknown-unknown; cargo build --locked --release --target wasm32-unknown-unknown --manifest-path app/Cargo.toml`.
*Acceptance:* build succeeds; record result in `BASELINE.md`.

**H0-5 — Docs link gate.** `python scripts/check_docs.py` on `main` currently reports ~145 pre-existing `missing link target` lines (e.g. `docs/wiki/Home.md`, `docs/planning/FIRECRAFT-1.0-CONSOLIDATION-AND-RELEASE-HANDOFF.md`, `docs/planning/ROADMAP.md`, `docs/tasks/T27-cross-platform-release.md`). *Do:* for each, repoint to the existing file, or to `docs/archive/` if moved, or remove the link; one commit per directory. *Acceptance:* script prints no `missing link target`; record before/after counts in `BASELINE.md`.

**H0-6 — Fix stale agent docs.** *Files:* `CLAUDE.md`, `AGENTS.md`, `docs/README.md`. *Do:* grep for version strings (`0.2.5`, `2026-11-07`) and any claim contradicting `app/Cargo.toml` (0.3.18). *Acceptance:* no stale version claims. *Verify:* `git grep -n "0\.2\.5" -- CLAUDE.md AGENTS.md docs/README.md` empty.

**Gate H0:** BASELINE.md committed; worktree list clean.

---
## Phase H1 — Live audit & deploy parity
**H1-1 — Deploy parity.** Fetch `https://aliasfoxkde.github.io/FireCraft/app/BUILD-INFO.txt`; compare source SHA with `main`. *Acceptance:* result recorded in `live-audit/FINDINGS.md` header; if different, check last `pages.yml` run and file a task.
**H1-2 … H1-13 — Run Sections 1–12 of [LIVE-AUDIT-PROTOCOL.md](LIVE-AUDIT-PROTOCOL.md)**, one commit per section, appending rows to `FINDINGS.md` with screenshots.
**H1-15 … H1-24 — Walk [GUI-CHECKLIST.md](GUI-CHECKLIST.md) §1–§10** (§1 menus, §2 toolbar, §3 tools, §4 inspector, §5 canvas+context menu, §6 panels, §7 dialogs, §8 shortcuts, §9 workspace modes, §10 non-GUI). Copy it to `live-audit/CHECKLIST-RESULTS.md`, fill the result column for EVERY row, one commit per section. A row without a result blocks the gate.
**H1-14 — Triage.** Convert every FAIL/PARTIAL row into a task `H3-<n>` in this file (see Phase H3 template), severity-ordered.
**Gate H1:** all 12 protocol sections have rows; every GUI-CHECKLIST row has a result; zero empty (UNVERIFIED allowed only with a stated reason).

---
## Phase H2 — AT-10 per-feature receipts (99 features) — can run parallel to H3 after H1-14
Source of truth: `docs/planning/v1-quality-program/inventory/features.json`, receipts in `.../receipts/<ID>.json`.
**All 99 tasks (H2-001 … H2-099: tools 36, panels 21, menus 10, dialogs 15, formats 13, chrome 4) are enumerated one-per-row in [FEATURE-TASKS.md](FEATURE-TASKS.md)** with the per-family acceptance test. Execute them in file order. Menu/panel/dialog/tool rows must exercise every checklist item for that element in [GUI-CHECKLIST.md](GUI-CHECKLIST.md).
*Do (per feature):*
1. Run the feature in the current build (native or wasm) following the live protocol.
2. Capture ≥1 functional screenshot and ≥1 visual screenshot into `docs/planning/v1-quality-program/artifacts/<ID>/`.
3. Fill receipt `scores` (functionality, interaction, visual, consistency, robustness, evidence; 0–10 or null), set `source_sha` to the build's SHA, `artifacts` to the file list, `status` to `PASS` only if all scores ≥ 8 and evidence exists; otherwise `FAIL` with `defects` listing finding IDs.
4. Update the matching entry's `status`/`defects` in `features.json`.
*Acceptance:* receipt JSON valid; artifacts exist on disk; no `PASS` without screenshots.
*Verify:* `python scripts/check_docs.py`; a JSON validity check (`Get-ChildItem ... | % { Get-Content $_ | ConvertFrom-Json }`).
**Gate H2:** 0 features in `UNVERIFIED_NEEDS_AUDIT`. Then tick AT-10 in `docs/TASKS.md`.

---
## Phase H3 — Defect fixes (generated by H0-3 and H1-14)
Template for each task:
**H3-n — <symptom>** *Finding:* ID. *Files:* exact paths. *Do:* minimal fix. *Test:* a regression test (harness or unit) that fails before and passes after. *Acceptance:* repro steps from the finding no longer fail on a fresh build, plus Windows gate green. *Verify:* paste failing-then-passing test output.
Order: blocker → major → minor → cosmetic. Fixes never combined across findings.

### Pre-identified candidates from static review (each must first be CONFIRMED or REJECTED by reproduction; record result, then fix or close)
**H3-S1 — Two conflicting keymaps.** `docs/SHORTCUTS.md` (generated by `xtask shortcuts` from root-workspace keymap, CS6 set) disagrees with the app's menu bindings: Redo Ctrl+Shift+Z vs Ctrl+Y; Duplicate Ctrl+Alt+D vs Ctrl+D; Clone Ctrl+Shift+C vs Ctrl+Shift+D; Ctrl+U = Ungroup vs Preferences; Command palette Ctrl+P vs Ctrl+K; Arrange-front Ctrl+F vs Ctrl+Shift+↑. *Do:* decide the single source of truth (owner decision recorded in `docs/decisions/`; default: CS6 keymap per AGENTS.md CS6 parity), make `app/` read the same keymap tables, regenerate SHORTCUTS.md, add a test that fails when menu hint labels differ from dispatch tables. *Acceptance:* every shortcut in GUI-CHECKLIST §8 behaves as the menu label and SHORTCUTS.md state.
**H3-S2 — Duplicate/ambiguous menu entries.** `File ▸ Canvas Size…` duplicates `Modify ▸ Canvas ▸ Canvas Size…`; `Convert to Path` appears twice in Modify; `Ctrl+Shift+P` bound to both Modify ▸ Convert to Path and Text ▸ Convert Text to Path. *Do:* confirm dispatch; remove File ▸ Canvas Size… (CS6 has none) or justify; ensure one command per shortcut. *Acceptance:* no duplicate labels in a menu; one action per shortcut.
**H3-S3 — Disabled placeholder items.** `File ▸ Browse in Bridge… (not available)`, Shortcuts rows "Not available in this build" (Ctrl+Shift+O, Ctrl+K snap). *Do:* either hide, or show disabled with tooltip; never enabled no-op. *Acceptance:* clicking any enabled item mutates state or opens UI.
**H3-S4 — Filters menu vs Properties vs Command Palette asymmetry.** Inner Glow, Hue/Saturation/Brightness exist in Properties/Palette but not in Filters menu; Sharpen/Dodge/Burn exist in Palette only. *Do:* one shared effect registry used by all three entry points. *Acceptance:* identical effect lists in all three, plus unit test iterating the registry.
**H3-S5 — Text menu parity.** Text menu has Font, Size, Bold, Italic, Convert to Path, Spelling only. *Do:* compare to `docs/CS6-PARITY.md`; add Alignment (Left/Center/Right/Justify), Spacing (kerning, leading, tracking), Underline, Attach to Path, Orientation, Editor… as separate atomic tasks `H3-S5a…` each with a test; or record explicit non-goals in `docs/CS6-PARITY.md`.
**H3-S6 — Preferences ▸ Keyboard (keymap set chooser) missing?** SHORTCUTS.md claims Edit ▸ Preferences ▸ Keyboard selects among 5 sets (CS6, Illustrator, Photoshop, FreeHand, Web Standard); the app's Preferences dialog (UI Theme, Grid Spacing, snaps, Align relative) has no such control. *Do:* confirm; implement in the same change as H3-S1 or correct SHORTCUTS.md.
**H3-S7 — MCP/CLI parity gaps.** MCP exposes ~60 commands; GUI operations absent from MCP include Image Size, Canvas Size, rotate/flip, arrange, live effects, text edit, slice/hotspot/behaviors, symbols, distribute/match-size, layer delete/reorder/rename, import/save. *Do:* per APP-INTEGRATION-CONTRACT, add one MCP command + CLI mapping + contract test per missing operation (one task per operation: `H3-S7-<op>`).
**H3-S8 — Receipt provenance.** Receipts carry stale `source_sha` (5bee80e) and reviewer "Antigravity". *Do:* add a check in `scripts/` (or xtask) that fails CI when a receipt is `PASS` without existing artifacts or with `source_sha` not an ancestor of HEAD. *Acceptance:* check runs in CI; a PASS receipt without screenshots fails it.
**H3-S9 — Oversized-file allowlist.** `module-size-allow.txt` lists 5 files; ensure CI fails if any non-listed file exceeds 2,000 lines and the list only shrinks (ratchet).

---
## Phase H4 — Code-health (AGENTS.md golden rules)
**H4-1 — Classify `unwrap()`/`expect(` hits.** Produce `docs/handoff/2026-12-10/unwrap-report.md` listing each hit as `test` or `prod` (use `#[cfg(test)]` and `tests.rs` boundaries). *Acceptance:* every hit classified.
**H4-2 — Remove prod `unwrap`/`expect`/`panic!`/`unreachable!`/`unimplemented!`** one file per commit (start with `app/src/app.rs`, `object.rs`, `canvas.rs`, `files.rs`, `file_browser.rs`, `tools.rs`). *Acceptance:* `git grep` over non-test code returns 0 for that file; gate green; `wasm32` build green.
**H4-3 — Module-size reduction** per `docs/planning/APP-SOURCE-MODULARIZATION-PLAN-2026-12.md` (exists only on branch `plan/two-tree-editor-consolidation-2026-12`; do H5-1 first or read it via `git show plan/two-tree-editor-consolidation-2026-12:docs/planning/APP-SOURCE-MODULARIZATION-PLAN-2026-12.md`): one cohesive-responsibility extraction per commit for `app.rs`, `canvas.rs`, `layout.rs`, `menus.rs`, `panels/mod.rs`; remove each file from `module-size-allow.txt` once ≤ 2,000 lines. *Acceptance:* no behavior change; tests unchanged and green.
**H4-4 — Aegis gate.** `cargo run -p xtask -- aegis`; fix any finding without weakening patterns (avoid the standalone word for panning).

---
## Phase H5 — Two-tree consolidation (only after H0–H3 gates)
Execute `docs/tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md` (read via `git show plan/two-tree-editor-consolidation-2026-12:docs/tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md`) from the branch `plan/two-tree-editor-consolidation-2026-12`. Do NOT retire either tree until the owner decision and migration gates in that plan pass. First task: **H5-1** merge/rebase that plan branch's docs into this line (resolve conflicts, no code deletions).

---
## Phase H7 — Surface parity (after H3; one task per row of GUI-CHECKLIST §10)
**H7-1 CLI:** for each flag (`--about --demo --new --screenshot --size --splash --state --tab`) add/confirm a test in `app/src/harness.rs` or `tests/` asserting output/exit code; document in `docs/USAGE.md`.
**H7-2 MCP:** for each MCP method and apply-command in GUI-CHECKLIST §10, add a contract test asserting JSON result + resulting document state; failing ones → H3 tasks.
**H7-3 SDKs:** run `sdk/js` and `sdk/python` examples in CI against the built app; fix README drift.
**H7-4 Formats:** one round-trip test per format in `app/src/formats/tests.rs` (fixture doc with text, gradient, live effect, bitmap, slice); unsupported formats must return an explicit error surfaced in UI status.
**H7-5 PWA/web:** test install, offline reload, wasm load time budget (record number), no-WebGL fallback message, clipboard denied path.
**H7-6 Persistence:** test that settings/recent/theme/layout/tabs/welcome flag survive restart and that the AI key is not written to storage in plaintext (inspect persisted blob).

---
## Phase H6 — Release
**H6-1** Update `docs/CHANGELOG.md` and `docs/TASKS.md` (Wave C closed). **H6-2** bump version per `docs/RELEASING.md`. **H6-3** Run `cargo run -p xtask -- ci` on Linux/CI via GitForge first, then GitHub. **H6-4** After Pages deploy, repeat H1-1 and a 10-minute smoke of Sections 1, 2, 5. *Acceptance:* BUILD-INFO SHA == release commit.

---
## Open tracked issues (from TASKS.md; packaging track, independent)
`#31, #50–#53, #59–#64, #80, #95, #96, #126` — cross-platform packaging/DMG/Flatpak/AVIF/CI throughput. Triage each into a Phase H6-side task after reading its GitHub issue body.
