# Rounded rectangle rotation evidence

This receipt is tied to application source commit `73947321`. The Linux native
capture was rendered at 1280×800 with the `rounded-rect-rotation` screenshot
state. It shows a rounded rectangle rotated 45 degrees with its curved corners,
selected contour and transform handles visible.

![Selected rotated rounded rectangle](linux-native.png)

Capture command:

```sh
FIRECRAFT_BIN=/nas/Temp/repos/FireCraft/app/target/debug/firecraft \
  scripts/gui-shot.sh \
  docs/audits/visual/rounded-rect-rotation-2026-12-19/linux-native.png \
  1280x800 -- --new --state rounded-rect-rotation
```

The regression verifies eight path anchors with cubic handles after rotation.
The full app suite and strict all-target Clippy pass on this source. Windows,
macOS and direct pointer-drag verification remain open.
