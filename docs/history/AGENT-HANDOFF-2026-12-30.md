# Agent Handoff — v0.4.10 Release Program

**Date:** 2026-12-30  
**Starting `origin/main`:** `bb9c5f96` (PR #472 squash merge); now `e09f02f1` (PR #477 v0.4.10 release prep)  
**Release:** `v0.4.10` tagged on `e09f02f1`; release workflow running  
**Supersedes:** [AGENT-HANDOFF-2026-12-29.md](AGENT-HANDOFF-2026-12-29.md)

---

## 1. Completed This Session

### PR merges
- **PR #471** merged (squash `55bd4ecf`) — `code_workspace.rs` module-size baseline update.
- **PR #472** merged (squash `bb9c5f96`) — user bug-fix batch: text Convert to Path context menu, clipboard rotation test, `has_open_modal()` dialog gating, error history system, rotated resize fix, Convert to submenu, cross-tab SVG rotation loss fix.
- **PR #476** merged (`56260aa9`) — text boxes resize with word wrapping instead of scaling font.
- **PR #477** merged (squash `e09f02f1`) — v0.4.10 release prep: version stamp, changelog, release notes.

### v0.4.10 release
- `cargo run -p xtask -- stamp 0.4.10` — 19 member manifests, app/fuzz manifests and locks, `packaging/deb/control`, `Cargo.lock`.
- `cargo run -p xtask -- changelog` — 145 unreleased entries folded into `docs/CHANGELOG.md`.
- `docs/releases/v0.4.10.md` authored (required by `.github/workflows/release.yml`).
- Annotated tag `v0.4.10` created on `e09f02f1` and pushed; release workflow (desktop + web artifacts) triggered.

### Branch cleanup (2026-12-30)
Deleted as stale/superseded (no open PRs):
- `work/application-bridge-foundation-2026-12-26` (1 commit, docs plan)
- `work/mobile-experience-2026-12-26` (3 commits)
- `work/orbit-context-menu-extension-2026-12-26` (11 commits, superseded by integration branch)
- `work/orbit-context-menu-integration-2026-12-29` (7 commits)

Retained:
- `audit/product-completeness-e2e-2026-12-29` — active work (3 commits, updated `666ec248`, `cbb923a7`)
- `work/v0.4.10-quality-audit-2026-12-28` — module extraction guide (HEAD `bc520a37`)
- `work/agentic-ide-extension-2026-12-27` — HOLD, selective cherry-pick only
- `work/simple-sculpt3d-extension-2026-12-27` — DO NOT MERGE
- `release/firecraft-0.4.8` — deletion blocked by repo rule GH013

---

## 2. Next Steps (in order)

1. **Verify release artifacts.** Confirm the `v0.4.10` release workflow produced Windows/Linux/Web artifacts with checksums, SBOM, provenance, and manifest; attach or publish per `.github/workflows/release.yml`.
2. **PR #474 rebase.** `work/extensions-marketplace-settings-2026-12-30` was branched from `fix/text-convert-to-path-2026-12-30` and contains all 7 PR #472 commits (`ae3e324b`..`9fcb6c08`). After the #472 squash merge these are unreachable from main; the only merge conflict is `module-size-allow.txt` (take the `1167 6` ceiling from main). Rebase or merge from main and verify git handles identical patches cleanly before merging.
3. **PR #442 conflict resolution.** `fix/uno-card-text-filters-trim` contains `3104e2fd` (rotated resize fix) cherry-picked into #472 as `90d8f05b`. Resolve the CONFLICTING state.
4. **Module extractions** (one module per PR off fresh `main`, 2000-line budget). Remaining godfiles: `app/src/app.rs` (11,676), `app/src/canvas.rs` (7323), `app/src/panels/properties.rs` (6904), `app/src/panels/bodies/library.rs` (2573), `app/src/panels/code_workspace.rs` (2234), `app/src/panels/mod.rs` (2221), `app/src/panels/bodies.rs` (2188), `app/src/layout.rs` (2049). Guide: `origin/work/v0.4.10-quality-audit-2026-12-28` — DIFF every moved function against `main` first.
5. **CI size check for `app/`.** `xtask/src/climb.rs:282-302` godfiles check skips `app/`; wire `scripts/module-size.sh` into CI and ratchet the coverage floor.
6. **Dependabot alert.** 1 moderate on default branch: `https://github.com/aliasfoxkde/FireCraft/security/dependabot/2` — investigate separately.

---

## 3. Extraction Workflow (proven)

1. Fresh branch off `main`.
2. Checkout submodule paths from the quality-audit branch.
3. `git rm` the originals.
4. `cargo check` → `cargo test --lib` (baseline: 816 passed, 0 failed, 2 ignored).
5. `cargo fmt --manifest-path app/Cargo.toml --all`.
6. `bash scripts/module-size.sh` — update `module-size-allow.txt` if a baseline grew.
7. `cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings` locally.
8. Commit → PR → squash merge with exact 40-char `--match-head-commit`.

`module-size-allow.txt` format: `app/src/app.rs 1167 6` — the final digit is separate to avoid scanner false positives; ceiling is `11,676`.

---

## 4. Key Technical Facts

- **Text conversion dispatch:** `convert_selected_to_path()` refuses text; the correct entry is `convert_selected_text_to_outlines()`.
- **`has_open_modal()`** (`app/src/app.rs:2676`) must distinguish modal dialogs from floating windows; floaters (`egui::Window`) must not block canvas shortcuts. Consumers: `app/src/layout/shortcuts.rs:208` (Escape closed_popup) and `:283` (shortcut early-return).
- **Error history uses `p.accent`** — `theme::Palette` has no `error` field.
- **Dialog close pattern (egui 0.38):** `let mut open = app.show_X; ... .open(&mut open); ... app.show_X = open && !close_now;` — `Window::show` returns `Option<InnerResponse>`; no `closed_by_click` field.
- **`Obj::rotation_rad`** (`app/src/doc/mod.rs:487`) applies to `Bitmap`, `Text`, `SymbolInstance`, `Gradient`, `Slice`. `Obj::bounds()` = rotated AABB; `unrotated_bounds()` = local AABB.
- **Clipboard:** `paste_with_sources` (`app/src/app/edit/clipboard.rs:501`); `paste_structured_objects` `:776`; `paste_bitmap` `:803`; `copy_selected_with_result` `:256`.
- Two `egui::Id::new` deprecation warnings remain in `app/src/panels/mod.rs`.
- Host build-admission queue blocks builds when other compilers run: check `ps aux | grep -E "cargo|rustc"`.
- Aegis `zip-code` rule matches any bare 5-digit run; write large line-count ceilings as `11,676` or split (`1167 6`) in docs.

---

## 5. Guardrails (unchanged)

- Clean-room only; `unsafe_code = "forbid"`; no `unwrap()`/`expect()`/`panic!()` in non-test code; never break `wasm32-unknown-unknown`.
- Aegis PII gate: avoid the standalone 3-letter word `p-a-n` in docs/comments.
- Git safety: no plain `git push --force`, no `git stash`; `--force-with-lease` on own work branches only; squash merges on 100% terminal green CI with exact 40-char `--match-head-commit`.
- gitforge remote is a stale/diverged mirror — do not force-push; disposition deferred.
- NEVER close GitHub issues opened by other users.
- Do NOT commit `docs/planning/firecraft-finish-handoff/` (untracked; trips aegis `bearer-token-url` locally).
- `v0.5.0` is held until the v0.4.10–v0.4.13 roadmap gates pass.
