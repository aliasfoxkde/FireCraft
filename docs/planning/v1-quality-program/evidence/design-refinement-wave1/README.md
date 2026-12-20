# Workspace refinement wave 1

Implementation source SHA: `3d4c91411221330241973e8b52ddb8b2466b0dd5`.

## Scope delivered

- Pages, States, Layers, object, and Live Filters rows now respond over their row content area, including blank row space. The eye, lock, disclosure, timing, checkbox, reorder grip, and row action controls remain individual widgets.
- Right-clicking an unselected object selects it before its menu opens. Right-clicking an already selected object retains the multi-selection. Page and state rows select before their existing context menus open.
- Expanded Layers rows omit the visible child count because the child rows already enumerate those objects; collapsed rows retain the count.
- Live Filters uses the inspector space left after its controls, with a vertical scroll area for longer lists.
- Current panel placement remains intact. Path + Align is a viable candidate pair because both are vector-operation panels, but their jobs differ: Path changes geometry and Align changes placement. This wave makes no grouping decision; compare both arrangements with real use before moving tabs.

## Screenshot evidence

All captures use Xvfb and the app's `--screenshot` capture path. Each image is 1× at its listed viewport size.

`branch-before/` records the workspace at branch HEAD `f1dfb243d1a160c5049f3ea593086a2f7bf98b1d`, before the implementation. It used the release executable and `--state transform`.

`same-build-before/` and `same-build-after/` are paired captures from the same debug executable built from the implementation source SHA above. Before uses `--state transform` (selected object, no added filters); after uses `--state filters` (the same object with three Live Filters and an inspector height set for each viewport). The three paired viewport dimensions are 1360×640, 1360×860, and 1360×1100.

Capture setup:

```sh
/home/mkinney/.local/bin/host-build-lease -- cargo build --offline --manifest-path app/Cargo.toml
```

Before implementation, the release build command was:

```sh
xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/release/firecraft --screenshot /tmp/firecraft-refinement-before/short-transform.png --size 1360x640 --demo --state transform
xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/release/firecraft --screenshot /tmp/firecraft-refinement-before/transform.png --size 1360x860 --demo --state transform
xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/release/firecraft --screenshot /tmp/firecraft-refinement-before/tall-transform.png --size 1360x1100 --demo --state transform
```

Same-build before/after captures used these exact commands:

```sh
xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/debug/firecraft --screenshot /tmp/firecraft-refinement-after/transform-short.png --size 1360x640 --demo --state transform
xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/debug/firecraft --screenshot /tmp/firecraft-refinement-after/short.png --size 1360x640 --demo --state filters
xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/debug/firecraft --screenshot /tmp/firecraft-refinement-after/transform-default.png --size 1360x860 --demo --state transform
xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/debug/firecraft --screenshot /tmp/firecraft-refinement-after/default.png --size 1360x860 --demo --state filters
xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/debug/firecraft --screenshot /tmp/firecraft-refinement-after/transform-tall.png --size 1360x1100 --demo --state transform
xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/debug/firecraft --screenshot /tmp/firecraft-refinement-after/tall.png --size 1360x1100 --demo --state filters
```

## Verification

Commands run from the repository root:

```sh
cargo fmt --manifest-path app/Cargo.toml -- --check
git diff --check
/home/mkinney/.local/bin/host-build-lease -- cargo test --offline --manifest-path app/Cargo.toml --lib panels::tabs::tests
/home/mkinney/.local/bin/host-build-lease -- cargo test --offline --manifest-path app/Cargo.toml --lib panels::properties::tests
/home/mkinney/.local/bin/host-build-lease -- cargo test --offline --manifest-path app/Cargo.toml
/home/mkinney/.local/bin/host-build-lease -- cargo build --offline --manifest-path app/Cargo.toml
/home/mkinney/.local/bin/host-build-lease -- cargo check --offline --manifest-path app/Cargo.toml --target wasm32-unknown-unknown
```

The full app suite passed earlier in this wave: 633 library tests, 12 CLI integration tests, 5 hygiene tests, and 10 MCP tests. Final focused panel suites passed against source commit `3d4c914`: 9 tab tests and 6 property tests. The WASM target check passed with one existing warning for unused update-download fields in `app/src/app.rs`.

## Remaining items

- The specifically requested `docs/design-references/WORKSPACE-REFINEMENT-BRIEF.md` does not exist in this branch checkout, and `docs/design-references/` is absent. Implementation follows the task scope, the available design plan and ledger, and the existing Fireworks CS6 workspace.
- The short viewport keeps the full-width inspector controls and exposes a smaller filter viewport; the properties area remains vertically scrollable. Review the short capture for the host application's desired minimum inspector height.
- Path + Align remains an unselected candidate grouping.
- No taste canvas or final panel arrangement was created in this interaction wave.
