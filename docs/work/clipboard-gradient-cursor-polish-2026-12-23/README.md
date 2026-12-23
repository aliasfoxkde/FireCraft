# Clipboard, Gradient and Cursor Polish

**Branch:** `work/clipboard-gradient-cursor-polish-2026-12-23`
**Audit baseline:** `da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba`

## Private clipboard format

FireCraft writes one versioned JSON payload under
`application/x-firecraft-objects+json`. Version 1 contains selected `Obj` values
and the source document's symbol definitions. Keeping the existing app model in
the payload preserves gradients, path handles and holes, groups, effects,
symbols, and bitmap pixels without introducing a second object model.

The receiver checks the serialized byte limit (32 MiB), version, selected and
symbol counts (4,096 each), total nested object count (16,384), object nesting
(64), finite geometry/effect values, symbol references, bitmap dimensions (up
to 64 million pixels), and expanded bitmap bytes (128 MiB). RLE bitmap sizes
are checked in a JSON preflight before deserialization so a small payload cannot
expand into an unbounded allocation. Invalid private data falls through to SVG,
then image data.

Native publication uses `clipboard-rs` multi-format `set` with the private JSON,
`image/svg+xml`, `image/png`, and the native image representation. The
implementation is intended for Windows, macOS, and X11/Wayland Linux. A separate
process test is included; its runtime receipt is still pending.

The browser writes `web application/x-firecraft-objects+json` when supported,
plus `image/svg+xml` when supported and the required `image/png` fallback. Read
collects those flavors as one bounded bundle and selects private data, SVG, then
PNG. Browser Cut waits for the write promise result before deleting source data.

## SVG gradient boundary

Standard linear and radial gradients export every active color and opacity
offset, including effective SVG stop alpha. FireCraft SVG metadata also retains
the independent color alpha and opacity ramps so FireCraft can restore the
editable `GradientFill` state exactly. Radial center, radius and focal
coordinates are represented when available. FireCraft-only gradient kinds
remain exact in the private payload; SVG export uses an explicitly reported
flat-fill fallback for those kinds.

## Evidence

The atomic acceptance ledger is
[`docs/tasks/CLIPBOARD-GRADIENT-CURSOR-TASKS-2026-12-23.md`](../../tasks/CLIPBOARD-GRADIENT-CURSOR-TASKS-2026-12-23.md).
Screenshots, native/browser runtime information and exact source SHAs will be
recorded under this directory as those checks complete. No visual or
cross-platform runtime acceptance is claimed by this design note.
