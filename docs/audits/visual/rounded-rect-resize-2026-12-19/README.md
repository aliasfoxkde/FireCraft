# Rounded rectangle resize evidence

This receipt is tied to application source commit `f689481d`. The Linux native
capture was rendered at 1280×800 with the `rounded-rect-resize` screenshot
state. It shows a non-uniformly resized rounded rectangle as a cubic path, with
its selection contour and resize/rotation handles visible.

![Selected non-uniformly resized rounded rectangle](linux-native.png)

Capture command:

```sh
FIRECRAFT_BIN=/nas/Temp/repos/FireCraft/app/target/debug/firecraft \
  scripts/gui-shot.sh \
  docs/audits/visual/rounded-rect-resize-2026-12-19/linux-native.png \
  1280x800 -- --new --state rounded-rect-resize
```

Two regressions cover the transform contract: uniform resizing scales the
editable rectangle's corner radius, and non-uniform resizing converts to a
cubic path whose horizontal and vertical corner handles receive their separate
scale factors. Both failed before the fix and pass on this source. Full app
tests, strict Clippy, WASM and Windows GNU checks pass. Native Windows/macOS and
direct pointer-drag verification remain open.
