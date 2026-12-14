# Branch / PR / Issue Consolidation Plan

Date: 2026-12-12
Repo: C:\Repos\FireCraft (origin github.com/aliasfoxkde/FireCraft)
Trunk candidate: `plan/two-tree-editor-consolidation-2026-12` @ v0.3.19
(`origin/main` is 59 commits behind it)

## 1. Inventory

### Open PRs (only 5)
| PR | Branch | State | Action |
|---|---|---|---|
| 244 | plan/two-tree-editor-consolidation-2026-12 | DRAFT | This is the current trunk. Mark ready, push v0.3.19 + the welcome fix. |
| 247 | fix/ui-menus-taste-and-quality | OPEN | Review diff; cherry-pick with conflict resolution (menus.rs, layout.rs, properties.rs). |
| 246 | fix/startup-tab-restore | OPEN | Its behavior appears already present in HEAD (`persistence::tests::restore_collapses_stray_untouched_blank_tabs_to_one`, `restore_prunes_stray_blank_tabs_around_real_work`). Verify file-by-file then close as superseded. |
| 242 | research/tooling-reference-audit | DRAFT | Docs only. Rebase on trunk, merge. |
| 202 | dependabot/cargo/app/graphics-901cc78778 | OPEN | Merge after a build/test gate on app/Cargo.lock. |

### Merged PRs / stale branches
Every other branch with a PR is already merged (squash-merged, so `git branch --merged` does not show it). They can be deleted after confirmation:
fix/startup-tab-restore, fix/ui-menus-taste-and-quality, audit/maintainability,
perf/cow-pixels-and-textures, experiment/10x-performance-and-features,
work/v1-fit-finish, audit/parity-hardening-2026-11-22, release/v0.2.5,
release/v0.3.17, release/v0.3.18, release/0.3.0, release/review-preview-brand,
fix/release-pipeline-and-notes, fix/startup-tab-restore, plan/v1-quality-fit-finish,
feat/experiment-merge, feat/post-mvp-execution, review/post-mvp-execution,
plan/mobile-adaptive-workspace, research/tooling-reference-audit (after 242),
audit/handoff-2026-12-10, dependabot graphics (after 202).

Local branch `audit/handoff-2026-12-10` also holds the 99-feature GUI checklist
handoff (4 commits) - harvest the docs before deleting.

### Open issues (16)
Grouped by what can actually be done in a code-only session:
- **Actionable now (code):**
  - #249 File Picker on Windows does not like network paths - normalize
    `\\server\share` and UNC paths in the Windows file dialog wrapper.
  - #248 web: restore postMessage replies in cross-origin WebOS embeds -
    host_client reply path; covered by host_client tests.
  - #126 CI throughput - drop the docker client timeout, split the release job.
- **Needs external hosts / VMs (cannot be closed from this machine):**
  - #96 Windows MSVC artifacts + Inno Setup, #59 portable ZIP smoke,
    #60 installer upgrade/uninstall, #50/#51 AppImage inspect + smoke,
    #52/#53 Flatpak build + sandbox, #62/#63/#64 macOS DMG/build/test,
    #31 real Windows/macOS build receipts.
- **Feature/quality backlog:**
  - #95 AVIF decode, #80 quality ratchet (edge-parameter tests, coverage,
    missing_docs).

## 2. Merge queue (in order, each gated)

Gate (must pass before every merge):
```
cargo fmt --all
cargo test --manifest-path app/Cargo.toml
cargo build --manifest-path app/Cargo.toml
# wasm target when installed:
cargo build --manifest-path app/Cargo.toml --target wasm32-unknown-unknown
```

1. **Trunk** - commit the welcome-tab fix (done: c0786ec), push PR 244, mark ready.
2. **PR 246** - compare each file against HEAD; if the persistence behavior is
   already covered by HEAD's tests, close as superseded with a comment citing the
   tests. Do not cherry-pick blindly.
3. **PR 247** - cherry-pick `7362994` and `c13cf36` with `-x`; resolve conflicts in
   `app/src/menus.rs`, `app/src/layout.rs`, `app/src/panels/properties.rs` by keeping
   HEAD's newer menu structure and taking the PR's polish hunks; run the gate.
4. **PR 242** - rebase the docs branch onto trunk, resolve docs links, run
   `python scripts/check_docs.py`, merge.
5. **PR 202** - merge dependabot's graphics bump, regenerate `app/Cargo.lock`, run
   the gate; revert the bump if the Windows/WASM builds break.
6. **Issues** - fix #249, #248, #126 in separate small commits with tests.

## 3. Branch cleanup (after merges, needs owner confirmation)

```
# local branches whose PR is merged (verify each with gh first)
git branch -d <branch>            # -d refuses unmerged work
git push origin --delete <branch> # remote deletion - destructive, confirm
git fetch --prune
```
Never force-push; never `git reset --hard`; neither was used.

## 4. Working tree hygiene

- Uncommitted: `docs/archive/planning/release-compaign/Planning.md` (user edit -
  leave it alone or ask), untracked `assets/screenshots/`.
- `app/target/` is build output and must stay ignored.

## 5. Production readiness checklist

- [ ] Trunk is v0.3.19 with PR 244 ready and CI green.
- [ ] Open PR queue reduced to 0 or explicitly parked.
- [ ] Issues triaged with labels (`needs-vm`, `code`, `feature`).
- [ ] Release artifacts: Windows installer, macOS DMG, AppImage, Flatpak, PWA
  (blocked on #96, #62-#64, #50-#53 - needs hardware/VMs).
- [ ] API/MCP hardening from 04 (token never echoed at /docs, constant-time
  compare, random token regeneration, MCP JSON parser).
