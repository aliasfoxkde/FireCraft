# Curved path rotation evidence

This receipt is tied to application source commit `8cde266f`. The Linux native
capture was rendered at 1280×800 with the `path-rotation` screenshot state. It
shows an editable three-anchor cubic path rotated 45 degrees, with its curve,
selection bounds, anchor points, and tangent controls visible.

![Selected rotated cubic path](linux-native.png)

Capture command:

```sh
xvfb-run -a app/target/debug/firecraft --new --state path-rotation \
  --screenshot docs/audits/visual/path-rotation-2026-12-19/linux-native.png \
  --size 1280x800
```

The focused arbitrary-angle path regression checks anchor and tangent-vector
rotation plus compound-hole alignment. At this source, the standalone app suite
passes (646 library, 12 CLI, 5 hygiene, and 10 MCP tests; one timing test is
ignored) and strict all-target Clippy passes. This is Linux visual evidence;
interactive pointer rotation, native Windows/macOS, and mobile-browser input
remain open.
