# Current native selection and transform evidence — 2026-12-19

These captures use the standalone Linux app built from the current integration
worktree at `f810d6f199d8bfdf6ec9cc18db344295b1eadffd`. The app was compiled
with Rust 1.99.1 and captured at 1280×800 with software GL under Xvfb.

| Capture | State | Visible evidence |
|---|---|---|
| [Pointer transform](transform.png) | `--new --state transform` | Selected path contour, actual bounds, corner/edge handles, and rotation handle |
| [Subselection](subselect.png) | `--new --state subselect` | Editable path anchors and selected anchor state |

Reproduce with:

```sh
host-build-lease -- cargo build --manifest-path app/Cargo.toml --bin firecraft
FIRECRAFT_BIN="$PWD/app/target/debug/firecraft" \
  scripts/gui-shot.sh docs/audits/visual/current-native-2026-12-19/transform.png \
  1280x800 -- --new --state transform
FIRECRAFT_BIN="$PWD/app/target/debug/firecraft" \
  scripts/gui-shot.sh docs/audits/visual/current-native-2026-12-19/subselect.png \
  1280x800 -- --new --state subselect
```

The screenshots contain no OS pointer. They verify geometry and tool state,
not cursor color/shape, hover behavior, native Windows/macOS behavior, or WASM
rendering. Those acceptance items remain open.
