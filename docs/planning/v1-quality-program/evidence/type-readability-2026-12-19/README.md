# Compact type readability evidence

## Source and captures

- Source commit: `1cdc11d8291eec13a4229254df2cba825f120606`.
- Application: standalone native app, debug build, Xvfb with software OpenGL.
- Viewport sizes: 1360×640, 1360×860, and 1360×1100.
- States: `transform` and `filters`, six captures total in `current-source/`.
- The captures show the compact workspace at three heights after the 11px functional-text floor was applied. They are current-state evidence, not a claim that every dialog, menu, theme, or platform has been reviewed.

Build:

```sh
/home/mkinney/.local/bin/host-build-lease -- cargo build --offline --manifest-path app/Cargo.toml
```

The exact capture loop:

```sh
for spec in '1360 640 short' '1360 860 default' '1360 1100 tall'; do
  set -- $spec
  xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/debug/firecraft --screenshot "/tmp/firecraft-final-captures/transform-$3.png" --size "$1x$2" --demo --state transform
  xvfb-run -a --server-args='-screen 0 1600x1400x24' env WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 app/target/debug/firecraft --screenshot "/tmp/firecraft-final-captures/filters-$3.png" --size "$1x$2" --demo --state filters
done
```

## Verification

- `cargo fmt --manifest-path app/Cargo.toml -- --check` — passed.
- `git diff --check` — passed.
- `python3 scripts/check_docs.py` — passed, 444 files.
- `/home/mkinney/.local/bin/host-build-lease -- cargo test --offline --manifest-path app/Cargo.toml` — passed: 647 library tests, 12 CLI tests, 5 hygiene tests, 10 MCP tests; one timing test ignored.
- `/home/mkinney/.local/bin/host-build-lease -- cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings` — passed.
- `/home/mkinney/.local/bin/host-build-lease -- cargo check --offline --manifest-path app/Cargo.toml --target wasm32-unknown-unknown` — passed.
- Impeccable’s post-edit scan of `taste/firecraft-current/index.html` reported no deterministic findings.

The full native Windows/macOS, browser mobile, theme, keyboard/screen-reader, and per-feature visual audit remains open in the design and quality ledgers.
