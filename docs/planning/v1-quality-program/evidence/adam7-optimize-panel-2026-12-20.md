# Adam7 Optimize control capture

- Source: `feat/adam7-png-export-2026-12-20` working tree, after the `app` binary build recorded in the command below.
- Command: `/home/mkinney/.local/bin/host-build-lease -- cargo build --locked --offline -p app`
- Capture: `xvfb-run -a -s '-screen 0 1600x1000x24'` with `WGPU_BACKEND=gl` and `LIBGL_ALWAYS_SOFTWARE=1`; launched `target/debug/firecraft --no-welcome`; captured the full Xvfb root after startup.
- Viewport: FireCraft window 1440×900 on a 1600×1000 Xvfb display.
- SHA-256: `dd28379501295ac67798c0b51c771f99fa5c54067f9c67a185be1c32382e2d78`.
- Result: the Optimize panel shows the PNG-only Adam7 checkbox beside the format selector. The capture demonstrates control visibility; functional behavior is verified separately by `cargo test --locked --offline -p app --test optimize_panel` and PNG round-trip tests.
- Limitation: this is a development working-tree capture and is not a per-feature `PASS` receipt. The final commit SHA and the full repository CI gate must be recorded before acceptance.
