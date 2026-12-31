# Session Postmortem and Learnings — 2026-12-31

**Status:** audit updated at 2026-12-31 10:06 UTC. PRs #474 and #443 still have one required check running each. PR #490 has a failed Aegis gate and two checks pending. This report records observed results only; refresh after those PRs reach terminal dispositions.

## Verified progress

- PR #439's Aegis false positives came from numeric source-line ranges in prose. Removing those ranges preserved the evidence and let the local Aegis and docs checks pass. PR #439 merged at `43208eab`.
- PR #483 was merged at `f9df0f21` after its exact head `957d73af` reached 10 passed checks, 3 skipped checks and no failures. Its two-file canvas extraction stayed isolated.
- The live GitHub Pages and Cloudflare Pages build markers both report FireCraft 0.4.10 from `f9df0f21`. GitHub's latest release API still reports published, non-prerelease v0.4.10, published at `2026-12-31T02:05:15Z`, with desktop, web, CLI, package, checksum, SBOM, provenance and manifest assets. No new release was made for consolidation changes.
- PR #474 was reconciled onto current `main`. The Help menu and component-catalog test conflicted because the branch carried older labels and menu row numbers. The current #487 menu and its row positions were kept. Local Clippy caught a duplicated lint attribute introduced by the merge; it was removed.
- PR #474 local validation passed: app Clippy with warnings denied; 871 unit tests passed and 2 were ignored; 12 CLI, 5 hygiene and 10 MCP tests passed; docs links passed across 652 files; module-size reported no regressions; the standalone WASM target built.
- Chromium verified Preferences → Defaults, the Extensions panel, Marketplace cards and filters, the version switcher, and the update dialog. The dialog reported v0.4.10 both installed and latest. Captures are in `visual/extension-settings-marketplace-2026-12-31/`.
- PR #443's local PWA lifecycle capture passed reload recovery, profile reopen, dirty-page protection and simulated quota-failure preservation with no page errors. Local Aegis and docs-link checks passed after reconciling its changelog with current `main`.
- The version menu had stale v0.4.9 labels and its historical navigation callback had been dropped. PR #474 updates the release list, restores navigation, routes the current release to `/app/`, and keeps older releases on `/app/versions/<tag>/`. Local browser verification is recorded above; the new menu state has not been reverified against the live deployment.

## Current remote state at audit refresh

| PR | Exact head | Current evidence | Disposition |
|---|---|---|---|
| #474 | `376e00300adcd5003941dcaaf71f98b038ec0b40` | 10 checks passed, 3 skipped, 1 required gate still running; local app Clippy, app suites, WASM build, docs links, module-size check and browser captures passed | Do not merge until the gate is terminal green |
| #443 | `1c7e8a910143a9c7dcef581c83fbbef53efc5e84` before this documentation update | 10 checks passed, 3 skipped, 1 required gate still running; local PWA lifecycle, Aegis and docs links passed | Reconcile with latest main after #474; this update supersedes its current check run |
| #490 | `868696382b2036640d3fae78f2933f3c4978b788` | 9 checks passed, 2 skipped, 1 required check pending, and the `gate` failed. Aegis found an email-address pattern in `app/src/panels/cs6_panels.rs:453` and one stale baseline key | Owner must resolve the finding and rerun the gate; this audit did not edit its worktree |

GitHub `main` is `f9df0f21`. GitForge `main` is `dd8d5ca3` (2026-12-03); the refs share ancestor `fdc0e282` (2026-11-27), with 63 GitForge-only and 261 origin-only commits. Feature refs for #474 and #443 are present on GitForge. The default branch histories are divergent, so no merge or force update was attempted.

## Failures and near misses

- One main-integration command ran from the root checkout instead of the new PR #483 worktree. It merged current `main` into the clean, unpushed local code-workspace refactor branch. The branch's unique extraction remained intact and was not pushed. Future branch operations must print and verify both `pwd` and `git branch --show-current` immediately before merge, reset, delete or push.
- The #474 merge's duplicate lint attribute was not visible in textual conflict output. Run all-target Clippy after every conflict resolution, then run the complete local app suite before pushing.
- The #443 changelog conflict had unique entries on both sides. Keeping the whole file from either parent would have dropped real release history; the merge retained both sets and passed Aegis.
- A cold standalone WASM compile took about 6 minutes and waited for host I/O admission. The lease protected other builds. The follow-up incremental build completed in about a minute; local browser evidence was then gathered without deploying.
- The local browser server omitted `BUILD-INFO.txt`, producing an expected 404 while the updater still read GitHub's release API correctly. Future local browser fixtures should supply a build marker to keep console output clean.
- A release audit caught an old stable-version menu label that existing checks had not flagged. Verify linked release tags and deployed routes against the live release API and HTTP status, not only source assertions.
- A command intended for an isolated worktree was run from the root checkout earlier in the session. Verify repository root, branch and worktree before mutations; the same check found GitForge `main` is divergent and must not be advanced with a blind push.

## Worktree, branch and release handling

- The v0.4.10 release is published with platform packages, web bundle, checksums, SBOM, provenance and manifests. Its protected `release/v0.4.10` branch rejected deletion under GitHub rules and remains preserved.
- Closed release-prep PRs #395 and #399 each had three unique commits. Their exact tips were archived as `archive/pr-395-v0.4.8-3c65430b` and `archive/pr-399-v0.4.8-current-f635bc6f` on GitForge and GitHub; their clean worktrees and local/GitForge branch refs were then removed. The protected `release/firecraft-0.4.8` branch remains.
- The extension worktree has an uncommitted `docs/CHANGELOG.md` change, the v0.4.10 baseline worktree has a changelog edit, and the whiteboard POC worktree has code and docs edits. They were left untouched. Clean worktrees with unique mobile, responsive, IDE, SVG, quality-audit, Orbit and SimpleSculpt3D work remain for explicit triage rather than mass deletion.
- AAK reported no assigned `YOUR STEP` in its current driver state. Its worktree has active edits to `aak/climb.py`, `tests/test_climb.py` and new `aak/languages.py`; those edits were not touched. The AAK instruction requires an assigned step and restricts the agent to its allowed files.

## Process changes to carry forward

1. Keep a single exact-head state table for each PR: base SHA, head SHA, merge status, active check state, local receipts and unique worktree data. Refresh it after every merge because `main` may advance while a run is active. Record the failing job and source location, not just the red status.
2. Reconcile each PR in its own explicitly named worktree, resolve conflicts by comparing both sides' behavior, then run formatting, all-target Clippy, relevant suites and browser checks before pushing.
3. Keep visual evidence tied to the source SHA and viewport. Screenshots prove the captured state only; mark live-deployment items complete only after checking the live build marker and live UI.
4. Do not treat a successful release upload as proof that version links or updater comparisons are correct. Verify asset inventory, latest-tag API, build marker and each linked route.
5. Leave unrelated dirty worktrees and protected branches alone. Clean only refs whose merged disposition and lack of unique work are verified.
6. Treat GitForge and GitHub refs as separate inventories. Confirm ancestry before syncing a default branch; archive unique closed-PR tips before deleting their last branch ref.

## Remaining work at this checkpoint

- PR #474 and #443 still need terminal green checks and merge disposition. PR #490 is blocked on the Aegis finding. PR #483 and #439 are merged. The current open PR set is #474, #443 and #490.
- The session ledger's hardening work remains: restore 24 deleted `edit.rs` tests; identify and remove 13 orphan duplicate files with a CI guard; inspect the missing `pending_version_nav` behavior; and finish live verification of remaining ledger items.
- The `pending_version_nav` behavior is restored in #474 but awaits merge and live verification. Independent branches and worktrees still need triage, including the quality audit, mobile/responsive, SVG, Orbit, IDE, SimpleSculpt3D and dirty whiteboard work. Do not delete unique work until its owner and intended disposition are established.
