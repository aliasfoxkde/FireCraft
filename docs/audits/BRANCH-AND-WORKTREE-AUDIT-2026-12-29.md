# Branch and Worktree Audit — 2026-12-29

**Baseline `origin/main`:** `b0474132` (`feat(ext): add Image Upscaler extension, Application Bridge MVP, enhanced File Info, and movable dialogs (#437)`)  
**Latest published GitHub release:** `v0.4.9` (2026-12-28T19:35:04Z; `origin/main` is **20 commits ahead** of `v0.4.9`).  
**Open PRs:** `#419` (draft, `work/systematic-enhancements-2026-12-28`), `#422` (Dependabot, `dependabot/cargo/app/base64-0.23.1`).  
**Open Issues:** `#289` (real-world FW PNG files), `#254` (Windows: two minor bugs and a request), `#249` (Windows file picker UNC/network paths).

> **Safety rule:** Never force-push or delete a branch with unmerged commits until its unique work is verified as merged, cherry-picked, or tagged with an `archive/<name>-<sha>` tag.

---

## 1. Active Feature & Quality Branches (Merge / Cherry-Pick / Review)

| Branch | Behind / Ahead | Last Commit | Diff vs `origin/main` | Recommended Disposition |
|---|---:|---|---|---|
| `origin/work/systematic-enhancements-2026-12-28` | `0 / 63` | `cdac6d3d` | 102 files (+6,135 / −184) | **PRIORITY 1 — Review & integrate PR `#419`.** Already merged cleanly with `origin/main`; includes extension policy persistence across reloads, OxyBrush interop docs, and CI ledger updates. |
| `origin/dependabot/cargo/app/base64-0.23.1` | `16 / 1` | `4c1df1a1` | 3 files (+6 / −12) | **PRIORITY 2 — Merge PR `#422`** once CI passes after `main` update. |
| `origin/work/v0.4.10-quality-audit-2026-12-28` | `19 / 9` | `bc520a37` | 72 files (+14,769 / −26,935) | **PRIORITY 3 — Audit & rebase/cherry-pick.** Extracts over-budget modules toward the 2,000-line budget, fixes clippy/dead-code warnings, adds orphan module checker & Q-01/Q-04/Q-11 receipts. Supersedes `origin/review/v0.4.10-quality-audit-2026-12-28`. |
| `origin/work/orbit-context-menu-integration-2026-12-29` | `7 / 7` | `3afa4f76` | 55 files (+3,513 / −1,247) | **PRIORITY 4 — Rebase & review.** Opt-in Orbit radial context menu integrated on recent `main` with emulated touch input evidence. Supersedes `origin/work/orbit-context-menu-extension-2026-12-26`. |
| `origin/plan/two-tree-editor-consolidation-2026-12` | `59 / 11` | `446c1758` | 16 files (+4,693 / −3,163) | **Cherry-pick test split.** Splits `at10.rs` into 12 workflow-focused test modules + MS-02 receipt. |
| `origin/work/mobile-experience-2026-12-26` | `44 / 3` | `60f3f575` | 19 files (+1,218 / −25) | **Audit & cherry-pick.** Responsive mobile editor shell & dynamic viewport sizing; verify no regression against PR `#424`–`#437` responsive dock changes. |
| `origin/work/agentic-ide-extension-2026-12-27` | `39 / 69` | `b488c63a` | 111 files (+33,124 / −29,483) | **Hold / selective cherry-pick.** Monaco IDE & hybrid editor + layout submodule extraction. Large divergence — do not blind-merge; extract cohesive pieces after `v0.4.10` modularization. |
| `origin/work/simple-sculpt3d-extension-2026-12-27` | `39 / 46` | `c854fe9b` | 57 files (+16,962 / −15,978) | **Archive / do not merge.** Per Roadmap explicit non-goal: do not merge the old SimpleSculpt3D launcher as a substitute for Sculta. |

---

## 2. Superseded / Docs-Only Remote Branches (Archive Tag → Delete)

Confirm zero missing commits vs `origin/main` before deleting:

- `origin/review/v0.4.10-quality-audit-2026-12-28` (`19/5`, `92e880b1`) — superseded by `origin/work/v0.4.10-quality-audit-2026-12-28`.
- `origin/work/orbit-context-menu-extension-2026-12-26` (`59/11`, `6505d0f7`) — superseded by `origin/work/orbit-context-menu-integration-2026-12-29`.
- `origin/work/application-bridge-foundation-2026-12-26` (`42/1`, `744b9bf9`) — docs-only bridge MVP plan (working MVP already shipped in PR `#437`); cherry-pick any unique design notes into `docs/`.
- `origin/chore/site-visual-tweaks-2026-12-25` (`76/1`) — superseded by later site redesign PRs.
- `origin/release/firecraft-0.4.8` (`40/1`), `origin/chore/release-v0.4.9` (`22/3`) — historical release branches; verify tags exist, then archive/delete.

---

## 3. Already Squash-Merged Feature/Fix Remote Branches (Safe to Prune)

Because GitHub squash-merges PRs, these show non-zero "ahead" counts even though their changes are in `origin/main`. Spot-check `git patch-id` or PR merge commit before deleting:

- `origin/feat/css-panel-svg-download` (PR `#430`)
- `origin/feat/dynamic-sizing-and-emojis` (PR `#424`)
- `origin/feat/image-upscaler-extension` (PR `#437`)
- `origin/feat/optimize-formats` (PR `#434`)
- `origin/feat/properties-panel-polish` (PR `#428`)
- `origin/feat/shapes-scale-img2svg` (PR `#431`)
- `origin/feat/site-docs-redesign`
- `origin/feat/ux-batch-polish`
- `origin/fix/align-popup-stuck-open` (PR `#427`)
- `origin/fix/brush-cursor-ruler-clip`
- `origin/fix/color-picker-eyedropper` (PR `#429`)
- `origin/fix/color-picker-polish`
- `origin/fix/doc-preview-orientation` (PR `#433`)
- `origin/fix/escape-selection-and-pct-boxes` (PR `#436`)
- `origin/fix/extensions-tab-layout`
- `origin/fix/panel-layout-and-css-ide`
- `origin/fix/site-open-app-and-home`
- `origin/fix/smart-shapes-audit` (PR `#435`)
- `origin/fix/swatch-borders-and-styling` (PR `#432`)
- `origin/fix/toolbar-and-chrome-final`

---

## 4. Local Worktrees to Reconcile

| Path | Branch | Dirty State | Action |
|---|---|---|---|
| `C:/Repos/FireCraft` | `fix/css-copy-gradients` (`64be7525`) | 6 modified files (`app/src/app/find_replace.rs`, `canvas.rs`, `dialogs/find_replace.rs`, `doc/effects.rs`, `formats.rs`, `panels/properties.rs`, +384/−30) + untracked `assets/screenshots/` | Inspect diff against `origin/main`, save any unique fixes on a branch or archive patch, then switch root checkout back to `main`. |
| `C:/Repos/FireCraft-wt-audit` | `audit/handoff-2026-12-10` (`09d27b49`) | `M docs/archive/planning/release-compaign/Planning.md` | Archive/remove once verified nothing unique remains. |
| `C:/Repos/FireCraft-wt-polish2` | `docs/release-v048-notes` (`026911f4`) | `M Cargo.lock`, `M app/Cargo.lock` | Remove (`docs/releases/v0.4.8.md` is already on `origin/main`). |
| `C:/Repos/FireCraft-wt-textures-tools` | `fix/edit-stroke-and-narrow-properties` (`71eb0945`) | `M app/src/panels/properties.rs` | Inspect diff against `origin/main`, save unique filter color-picker/border fixes if missing, then remove. |
| `C:/Repos/FireCraft-wt-cleanup` | `chore/v0.4.10-cleanup-and-handoff` | Clean (created from `b0474132`) | Active cleanup/docs/handoff branch. |
