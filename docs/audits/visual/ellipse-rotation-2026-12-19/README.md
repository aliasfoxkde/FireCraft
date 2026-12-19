# Smooth ellipse rotation evidence

This receipt is tied to application source commit `a86f82e1`. The Linux native
capture was rendered at 1280×800 with the `ellipse-rotation` screenshot state.
It shows a 45-degree rotated ellipse as a smooth four-segment cubic path, with
the selected contour and transform handles visible.

![Selected rotated ellipse](linux-native.png)

Capture command:

```sh
xvfb-run -a app/target/debug/firecraft --new --state ellipse-rotation \
  --screenshot docs/audits/visual/ellipse-rotation-2026-12-19/linux-native.png \
  --size 1280x800
```

The regression first failed because arbitrary-angle rotation created 24 straight
nodes. It now verifies four anchors with nonzero cubic handles. The screenshot
confirms smooth rendering on Linux; native Windows/macOS and pointer-drag
verification remain open.
