# Native collapsed Tools category tooltip — 2026-11-28

## Build and source

- Base commit: `564671b2f46f9fa3a09f261fc465b8d89b3b9ef5` (`fix/product-copy-claims`).
- Native Linux debug binary: `app/target/debug/firecraft`, SHA-256 `f0b9e346deb0e934c43dae4cb20f465b32bbc6681bff44d059bb547e9d62f822`.
- The Rust source edit at capture time had SHA-256 `6afc791b876d0553a5cb83e0fe80502ad68ef31d64352f7eed3ede703d528de1` when represented as `git diff -- app/src/panels/tools.rs`.
- The binary was built with `cargo build --locked --all-features` from `app/` using the host build lease.

## User workflow exercised

1. Start the native editor with `--demo --size 1360x860` under Fedora/Xvfb using llvmpipe.
2. Click the Tools rail collapse control.
3. Hover the collapsed `SEL` category band and wait for its tooltip.
4. Capture the running app window.

The tooltip “Selection tools” appeared over the compact rail. The captured screenshot is
[tools-tooltip.png](../testing/evidence/native-tools-category-tooltip-2026-11-28/tools-tooltip.png).
A UI regression also drives an egui frame, hovers `SEL`, and checks the rendered tooltip text.

## Verification and limits

- Full Rust suite on this source: 263 passed, zero failed, one timing benchmark ignored.
- Strict Clippy and the native debug build passed.
- The live native interaction verifies the Selection category only. The other five names are
  wired through the same mapping, but their native hover states were not individually exercised.
  It does not validate every tool, grouped-tool selection, or the overall Tools rail design; task
  51.2 and the broader widget audit remain open.
- This capture is from a local native build, not the v0.3.13 release or a Windows 11 build.
