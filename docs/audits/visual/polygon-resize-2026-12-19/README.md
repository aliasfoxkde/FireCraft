# Non-uniform polygon resize evidence

This receipt is tied to application source commit `e668efa5`. The Linux native
capture was rendered at 1280×800 with the screenshot harness state
`polygon-resize`, which inserts and selects a five-point star, then resizes it
through `FireCraft::set_selected_bounds`. The resulting star is a vector path,
and its selected contour and eight resize handles share the same requested
rectangular bounds.

![Selected non-uniformly resized star](linux-native.png)

Capture command:

```sh
xvfb-run -a app/target/debug/firecraft --new --state polygon-resize \
  --screenshot docs/audits/visual/polygon-resize-2026-12-19/linux-native.png \
  --size 1280x800
```

The object-level test failed before the fix because the previous implementation
used the target's shorter dimension as the polygon radius. The app-level
selection regression and uniform-resize preservation test pass after the fix.
This is Linux-only visual evidence; rotated-path, ellipse, Windows, macOS,
mobile and manual pointer-drag coverage remain open.
