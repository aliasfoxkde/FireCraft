# Coverage baseline — 2026-12-20

This receipt records separate coverage measurements for the standalone app and root workspace. The app source is `c485bc804d65f056a9f938bf8bd4d38e6c9bcfe6`; the surrounding consolidation branch at `91f63972` contains only later documentation changes. The local root gate passed at the cleanup tree committed as `95386e2e`. These denominators are not combined.

## Standalone app

Host: Debian 13, `x86_64-unknown-linux-gnu`. The tested app tree uses `Cargo.lock` and runs offline. All non-ignored targets completed: 648 library tests, 12 CLI tests, 5 hygiene tests and 10 MCP tests passed; one timing benchmark was ignored because it is run in isolation.

| Instrumentation | Toolchain | Regions | Lines | Functions | Branches |
|---|---|---:|---:|---:|---:|
| Stable | Rust 1.99.1 / LLVM 23.1.1 | 68.82% (76,545 / 111,232) | 67.76% (45,911 / 67,751) | 72.39% (2,976 / 4,111) | Not emitted by stable instrumentation |
| Branch | Rust 1.101.0-nightly (`1c3a65069`, 2026-11-02) | 69.77% (66,665 / 81,215) | 68.46% (45,199 / 66,022) | 72.27% (3,059 / 4,233) | 45.74% (6,095 / 13,325) |

Commands:

```sh
host-build-lease -- cargo llvm-cov --offline --manifest-path app/Cargo.toml \
  --all-targets --summary-only
RUSTUP_TOOLCHAIN=nightly host-build-lease -- cargo llvm-cov --offline \
  --manifest-path app/Cargo.toml --all-targets --branch --summary-only
```

The nightly branch flag is unstable, so the stable and nightly line/function denominators differ. Report them separately. The pinned stable test and production toolchain remains Rust 1.99.1; nightly was used only to collect branch instrumentation. The nightly toolchain installed `llvm-tools-preview` on first use.

The largest measured gaps include:

| Module | Lines | Branches | Follow-up focus |
|---|---:|---:|---|
| `panels/code_workspace.rs` | 24.04% | 7.35% | Exercise disabled/enabled extension lifecycle, notebook actions, and failure/cancel states through actual panel boundaries. |
| `panels/bodies_intelligence.rs` | 17.56% | 11.67% | Cover unavailable, configured, loading, error and response states without fabricated provider success. |
| `dialogs/color_management.rs` | 2.48% | 3.85% | Add deterministic state and configuration tests around the real OCIO integration. |
| `canvas.rs` | 50.26% | 41.64% | Prioritize transform, hit-test, input routing and rendering fallbacks not already exercised by the harness. |
| `panels/properties.rs` | 50.17% | 31.34% | Cover property edits, invalid inputs, multi-selection and undo at command boundaries. |
| `menus.rs` | 54.79% | 42.37% | Exercise remaining menu actions and unavailable/error paths through dispatch. |
| `api_server.rs` | 67.36% | 57.69% | Extend origin, authorization, quota, malformed payload and lifecycle checks. |

These are prioritization signals, not a reason to add tests that only execute lines. Some UI code is platform-specific or dependent on external systems; any exclusion needs a reason and separate evidence. The 99% app target is not met.

## Root workspace

The root `xtask ci-no-fmt` gate passed on the cleanup tree before the generated changelog-only follow-up commit. Its existing coverage gate measured 80.9% lines and 77.0% functions across 188 files and 6,758 lines, with three reviewed exclusions. Root branch coverage and script coverage remain unmeasured. The CI gate thresholds remain unchanged at 80% lines and 77% functions; the separate 99% quality objective remains open.

## Next actions

1. Generate and retain machine-readable app coverage output, with line and branch reports tied to exact app source SHAs.
2. Map low-coverage behavior to AT-10 feature rows and the codec, authorization, persistence, clipboard and command interface risks in QP-3.2/3.3.
3. Add behavior-level tests in small batches, starting with high-risk authorization and persistence boundaries, then improve UI state coverage.
4. Add mutation checks for selected security and document-operation contracts; coverage percentage alone does not show assertion strength.
5. Rerun both trees and update the coverage ratchet only after review. Never lower an existing gate to accommodate the results.
