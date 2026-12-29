# CI speed and quality gates — 2026-12-29

## Evidence

Timing data came from the green GitHub Actions runs for PRs #435–#438 and the latest `main` run. `gh run view --json jobs` supplied job-level start/end times and step names; GitHub's job API supplied individual step timestamps. The `Full gate (xtask ci-no-fmt)` step has no historical timing output for its individual checks, so its elapsed time is reported as one measured block. This change adds elapsed seconds to each xtask CI check for future attribution.

| Revision | Run | Gate job | Full xtask gate | Notable setup/cache work |
| --- | --- | ---: | ---: | --- |
| PR #435, `259c5d7` | [52486988240](https://github.com/aliasfoxkde/FireCraft/actions/runs/52486988240) | 46m 20s | 35m 38s | Trunk install 5m 38s; llvm-cov install 47s; target cache save 3m 38s |
| PR #436, `bc2a367` | [52487014228](https://github.com/aliasfoxkde/FireCraft/actions/runs/52487014228) | 41m 58s | 30m 37s | Trunk install 5m 37s; cargo-audit install 2m 11s; target cache save 2m 12s |
| PR #437, `b047413` | [52497584072](https://github.com/aliasfoxkde/FireCraft/actions/runs/52497584072) | 46m 34s | 34m 29s | Target cache restore 3m 19s; Trunk install 7m; llvm-cov install 55s |
| PR #438, `3fafbbb` | [52564373107](https://github.com/aliasfoxkde/FireCraft/actions/runs/52564373107) | skipped | skipped | Documentation-only change; docs check completed in 4m 19s |
| `main`, `3fafbbb` | [52567573625](https://github.com/aliasfoxkde/FireCraft/actions/runs/52567573625) | skipped | skipped | Documentation-only push; docs check completed in 3m 10s |

The gate job duration includes tool installation, cache restoration, and cache upload. Across the three code runs, the longest directly measured setup cost was Trunk installation (5m 37s–7m), followed by target-cache transfer (up to 3m 38s). The serialized xtask gate itself took 30m 37s–35m 38s. Historical logs did not time individual xtask checks, so no claim is made about which inner check dominates.

## Changes

- `cargo run -p xtask -- fmt` formats the root workspace, `web/`, and standalone `app/` tree; `fmt --check` checks all three. The xtask `ci` formatting step uses the same helper. The GitHub fmt job keeps direct rustfmt calls to avoid compiling xtask in its lightweight runner.
- The format job runs `scripts/module-size.sh`. Existing files above 2,000 lines have committed measured ceilings; exceeding a ceiling fails, and any unlisted file above 2,000 lines fails. Existing files at or below their ceiling do not block merges.
- `xtask climb` reports the count of Rust files above 2,000 lines in `app/` separately. The existing `S7_godfiles` scoreboard value and TSV layout remain unchanged.
- The GitHub gate calls `ci-no-fmt --skip-wasm`. The separate `wasm32` job runs the same `xtask wasm` command against the pure crates and standalone app, and now installs Trunk so it also builds the browser bundle. This removes a duplicate full WASM pass from the gate while preserving its compile and bundle checks. Local `xtask ci` and the GitForge `xtask ci` path still include WASM.
- Trunk 0.22.3 is explicitly versioned and cached by tool version, OS, and Rust toolchain in `wasm32`, avoiding a repeated multi-minute source build while making upgrades deliberate. The existing cargo-llvm-cov cache key no longer varies with application lockfile changes because the cached executable is fixed at 0.9.4.
- Every xtask CI check now reports elapsed seconds, including failed checks, to make future gate optimization evidence specific.

## Expected impact and limits

The Trunk cache removes the measured 5m 37s–7m source-install step on cache hits. The LLVM coverage tool key can also be reused across dependency-lockfile changes. These are expected savings; a post-change hosted-run measurement is needed to establish realized wall-clock improvement. The serialized xtask check block remains intact except for the duplicate WASM pass, so coverage floors, tests, clippy, security, and the independent WASM job remain enabled.

Cache misses, runner queue time, and cache upload time remain variable. The first run with the new cache keys may pay a cold installation or save cost. Build artifacts retain Cargo's fingerprint validation; no check or coverage threshold is skipped.
