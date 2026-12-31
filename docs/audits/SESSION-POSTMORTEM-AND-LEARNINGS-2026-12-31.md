# Session Postmortem and Learnings — 2026-12-31

**Status:** consolidation is still in progress; update this record after the remaining open PRs reach a terminal disposition. This report records observed results only.

## Verified progress

- PR #439's Aegis false positives came from numeric source-line ranges in prose. Removing those ranges preserved the evidence and let the local Aegis and docs checks pass. PR #439 then merged at `43208eab`; the live GitHub Pages marker reported v0.4.10 from that source commit.
- PR #483 was merged at `f9df0f21` after its exact head `957d73af` reached 10 passed checks, 3 skipped checks and no failures. Its two-file canvas extraction stayed isolated.
- PR #474 was reconciled onto current `main`. The Help menu and component-catalog test conflicted because the branch carried older labels and menu row numbers. The current #487 menu and its row positions were kept. Local Clippy caught a duplicated lint attribute introduced by the merge; it was removed.
- PR #474 local validation passed: app Clippy with warnings denied; 871 unit tests passed and 2 were ignored; 12 CLI, 5 hygiene and 10 MCP tests passed; docs links passed across 652 files; module-size reported no regressions; the standalone WASM target built.
- Chromium verified Preferences → Defaults, the Extensions panel, Marketplace cards and filters, the version switcher, and the update dialog. The dialog reported v0.4.10 both installed and latest. Captures are in `visual/extension-settings-marketplace-2026-12-31/`.
- PR #443's local PWA lifecycle capture passed reload recovery, profile reopen, dirty-page protection and simulated quota-failure preservation with no page errors. Local Aegis and docs-link checks passed after reconciling its changelog with current `main`.
- GitHub's latest-release API and the live Pages build marker both reported v0.4.10. The version menu had stale v0.4.9 labels and its historical navigation callback had been dropped. PR #474 updates the release list, restores navigation, routes the current release to `/app/`, and keeps older releases on `/app/versions/<tag>/`.

## Failures and near misses

- One main-integration command ran from the root checkout instead of the new PR #483 worktree. It merged current `main` into the clean, unpushed local code-workspace refactor branch. The branch's unique extraction remained intact and was not pushed. Future branch operations must print and verify both `pwd` and `git branch --show-current` immediately before merge, reset, delete or push.
- The #474 merge's duplicate lint attribute was not visible in textual conflict output. Run all-target Clippy after every conflict resolution, then run the complete local app suite before pushing.
- The #443 changelog conflict had unique entries on both sides. Keeping the whole file from either parent would have dropped real release history; the merge retained both sets and passed Aegis.
- A cold standalone WASM compile took about 6 minutes and waited for host I/O admission. The lease protected other builds. The follow-up incremental build completed in about a minute; local browser evidence was then gathered without deploying.
- The local browser server omitted `BUILD-INFO.txt`, producing an expected 404 while the updater still read GitHub's release API correctly. Future local browser fixtures should supply a build marker to keep console output clean.
- A release audit caught an old stable-version menu label that existing checks had not flagged. Verify linked release tags and deployed routes against the live release API and HTTP status, not only source assertions.

## Worktree, branch and release handling

- The v0.4.10 release is published with platform packages, web bundle, checksums, SBOM, provenance and manifests. Its protected `release/v0.4.10` branch rejected deletion under GitHub rules and remains preserved.
- The dirty v0.4.10 changelog-baseline worktree and dirty whiteboard POC worktree were left untouched. Other clean worktrees were not mass-deleted because many belong to independent workstreams and have unique commits.
- AAK reported no assigned `YOUR STEP`; no AAK files were changed. Any proposed harness improvements need an assigned AAK step first.

## Process changes to carry forward

1. Keep a single exact-head state table for each PR: base SHA, head SHA, merge status, active check state, local receipts and unique worktree data. Refresh it after every merge because `main` may advance while a run is active.
2. Reconcile each PR in its own explicitly named worktree, resolve conflicts by comparing both sides' behavior, then run formatting, all-target Clippy, relevant suites and browser checks before pushing.
3. Keep visual evidence tied to the source SHA and viewport. Screenshots prove the captured state only; mark live-deployment items complete only after checking the live build marker and live UI.
4. Do not treat a successful release upload as proof that version links or updater comparisons are correct. Verify asset inventory, latest-tag API, build marker and each linked route.
5. Leave unrelated dirty worktrees and protected branches alone. Clean only refs whose merged disposition and lack of unique work are verified.

## Remaining work at this checkpoint

- PR #474 and #443 still need terminal green checks and merge disposition; PR #483 and #439 are merged.
- The session ledger's hardening work remains: restore 24 deleted `edit.rs` tests; identify and remove 13 orphan duplicate files with a CI guard; inspect the missing `pending_version_nav` behavior; and finish live verification of remaining ledger items.
- Independent drafts and worktrees still need triage, including #474/#443 and retained release, mobile, SVG and extension branches. Do not delete branches with unique changes until their owner and intended disposition are established.
