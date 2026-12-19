> **Historical snapshot:** This receipt predates consolidation PR [#288](https://github.com/aliasfoxkde/FireCraft/pull/288) and records an earlier set of PR heads/checks. Its statuses are retained as historical evidence only. For current integration state, blockers and validation, use [CONSOLIDATION-AUDIT-2026-12-18.md](CONSOLIDATION-AUDIT-2026-12-18.md).

# PR Reconciliation Receipt — 2026-12-19

This receipt records the open-PR integration gate for **PR-01** in
[`docs/TASKS.md`](../TASKS.md). It is a point-in-time CI snapshot, not a merge
approval or a claim that the listed work is complete.

## Current integration head

| PR | Head SHA | Base | State at review |
|---|---|---|---|
| [#280 — design/UI convergence](https://github.com/aliasfoxkde/FireCraft/pull/280) | `99ea4f7c29ee8863b0a1089b36e43eb6e31b3c57` | `main` | The focused tools-rail label fix is covered by a passing Rust coverage job. Six checks remain in progress: macOS, Windows, Analyze Rust, desktop/web Docker builds, and the full gate. |
| [#284 — reference-informed roadmap](https://github.com/aliasfoxkde/FireCraft/pull/284) | `d5b607b9` | `fix/panel-ux-improvements` | Docs-only checks passed after refreshing the generated icon survey and adding this reconciliation receipt. |
| [#285 — extension metadata foundation](https://github.com/aliasfoxkde/FireCraft/pull/285) | `7bc5cd0e` | `fix/panel-ux-improvements` | Open; CodeRabbit skipped; CI workflows do not run for this base branch. |
| [#286 — canonical model migration order](https://github.com/aliasfoxkde/FireCraft/pull/286) | `05c3db25` | `fix/panel-ux-improvements` | Open; CodeRabbit skipped; CI workflows do not run for this base branch. |

## Confirmed failures on dependent PRs

- **#280, prior head `07bdc2d6`:** coverage reported
  `panels::tools::tests::narrow_category_labels_fit_the_collapsed_tools_rail`
  failing because the `VIEW` label measured 25.8125 px in a 24 px text area.
  The `VIEW` narrow label is now `NAV`; coverage passed on `99ea4f7c`, confirming
  this regression test passes on the corrected head.
- **#279, prior head `36f7c2f4`:** Rust coverage reported four failing app interaction tests
  (mobile version switcher, menu-bar actions, shortcut editor, inline text
  editing); formatting failed on `xtask/src/aegis.rs`. macOS also failed; its
  failure cause still needs review. A rustfmt-only fix was pushed as
  `fcfe68da`; the new coverage, macOS and other checks are running. Do not treat
  the app interaction failures as fixed until the branch is evaluated against
  the integrated head.
- **#281:** coverage reported the same four app interaction failures. Its
  classifier also rejected mutable Docker action tags (`@v5`); #280 contains
  pinned-action changes, but the combined branch has not been rechecked.
- **#282:** coverage reported the same four app interaction failures. Docker
  desktop could not find `/build/web/Cargo.toml`; Docker web could not find
  57 shipped icon files. #280 contains Docker/context changes and had successful
  Docker checks at its earlier head; the current combined result is pending.

## Required order

1. Wait for #280 at `99ea4f7c` to finish all required checks. Fix every failure
   on that exact head before treating it as an integration base.
2. Re-evaluate #279, #281 and #282 against the updated base. Preserve their
   unique work, resolve conflicts deliberately, and rerun each affected check.
3. Keep #284–#286 open until their base is integrated and their applicable
   review/build checks have run. The extension crate's Rust tests are not yet
   evidenced by CI on its current feature-branch base.

The standalone app and root workspace remain distinct until the migration
gates and owner acceptance in the two-tree task ledger are complete.
