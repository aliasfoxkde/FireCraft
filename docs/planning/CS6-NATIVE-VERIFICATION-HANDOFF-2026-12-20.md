# Fireworks CS6 native-format verification handoff

**Date:** 2026-12-21
**Code baseline:** GitHub `main` at `6bc32ba7040c0c4e0a42ff9406bb1c09b08b821c` (native interoperability implementation and internal gates)
**This branch:** `handoff/cs6-native-verification` (verification handoff only; implementation is already on `main`)
**Issue:** [#289](https://github.com/aliasfoxkde/FireCraft/issues/289) (open)

## Mission

You have vision and computer use. Use them to run Adobe Fireworks CS6 as the
external authority and close the compatibility gates that FireCraft cannot
close by itself:

1. FireCraft → CS6: a `.fw.png` saved by FireCraft opens in CS6 without an
   internal error and its objects stay editable.
2. CS6 → FireCraft: a CS6 document imports with matching appearance and
   editable properties, especially gradients.
3. Native properties, Live Filters, unknown nodes and chunks survive
   round-trips.
4. Genuine cross-application round-trip tests exist and their evidence is
   recorded.
5. Format-support documentation and issue #289 match what was actually
   verified.

## Non-negotiables

- **CS6 is the oracle.** A FireCraft parser/writer round-trip is not Adobe
  compatibility. Never mark a CS6 column passed from internal tests.
- **No claim without evidence.** Every pass needs a saved file, its SHA-256, a
  screenshot, and the exact steps. Dialogs are quoted verbatim.
- **Keep both directions separate.** Opening in CS6 and importing from CS6 are
  independent gates.
- **Do not close #289** until both directions pass with evidence.
- **Clean room.** `source/` holds proprietary Adobe files and is git-ignored.
  Never commit CS6 binaries, installs, or assets into the repository. Commit
  only your own text, code, and hashes/screenshots that are legally shareable
  (when in doubt, describe the file and keep the binary out).
- **Preserve opaque data.** Unknown `mkTS` nodes and chunks must still survive
  after your fixes.

## Starting state

Read first, in this order:

1. `docs/features/native-fireworks-interop.md` - the capability matrix and
   the authority rule.
2. `docs/planning/NATIVE-FIREWORKS-INTEROP-PLAN-2026-12.md` - gates and the
   Definition of Done.
3. `docs/planning/NATIVE-FIREWORKS-INTEROP-REFERENCES-2026-12.md` - source map
   and test inventory.
4. `docs/planning/NATIVE-FIREWORKS-INTEROP-HANDOFF-2026-12.md` - original
   handoff context.

Internally verified on this branch (FireCraft tests only):

- Full RGB gradient ramp (up to 12 stops), independent alpha ramp (up to 8),
  legacy vertex ramp, fill shape mapping, and fill handles in both directions.
- Opaque chunks and unknown nodes survive an edited save; an unedited save
  reuses the original native tree.
- Native `EFLv` Live Filter records are carried verbatim through the app model.
- A recorded `mkTS` marker decides whether the native tree or the layered JSON
  is authoritative, so a CS6 edit is not hidden by stale JSON.

Not verified: every CS6 column in the matrix. There is no genuine CS6 file in
the repository; `assets/library/*.fw.png` are FireCraft-generated.

## Environment

- Windows with Fireworks CS6 installed, driven by computer use, **or** a Wine
  prefix that actually runs CS6.
- Rust `1.99.1` (pinned by `rust-toolchain.toml`).
- Build and run the desktop GUI with `cargo run -p app` (binary `firecraft`,
  eframe). The standalone app workspace entry point is `app/`.
- Keep a scratch directory **outside the repository** for CS6 originals,
  exports, and screenshots.

A previous attempt on Linux/Wine could not start CS6: it shows
**"Configuration error … Error: 1"**. Details are in the capability matrix.
Do not spend the whole budget on Wine; a real Windows CS6 install is the
reliable oracle. If CS6 cannot run at all, stop and report that, do not claim
a pass.

## Evidence protocol

For every file you use as evidence:

```
file:        name.fw.png
sha256:      <hash>
origin:      CS6 12.0.x on Windows / FireCraft <commit>
steps:       exact clicks/menu actions
screenshot:  path or attached image
result:      opened / error text / visual comparison
```

Capture screenshots at each meaningful step, including any error dialog.
When comparing appearance, put the CS6 render and the FireCraft render side by
side and describe concrete differences (geometry, color, alpha, edge).

### Evidence table template

| Case | Direction | SHA-256 | CS6 version | Steps | Screenshot | Result |
|---|---|---|---|---|---|---|
| solid rect | CS6 → FC | | | | | |
| solid rect | FC → CS6 | | | | | |
| 3-stop linear gradient | CS6 → FC | | | | | |
| 3-stop linear gradient | FC → CS6 | | | | | |
| alpha gradient | CS6 → FC | | | | | |
| alpha gradient | FC → CS6 | | | | | |
| drop shadow + blur | CS6 → FC | | | | | |
| drop shadow + blur | FC → CS6 | | | | | |
| two-run text | CS6 → FC | | | | | |
| compound path | CS6 → FC | | | | | |
| bitmap object | both | | | | | |
| symbol | both | | | | | |
| unknown chunk/node | no-op save | | | | | |

## Gate 0 - genuine references

Create them in CS6, do not reuse generated fixtures:

1. Solid rectangle, no stroke.
2. Linear gradient with 3 RGB stops and a separate opacity ramp.
3. Radial gradient with off-center handles (move the fill handles).
4. Elliptical gradient (squash with the third handle).
5. A shape with one Live Filter (drop shadow) and one with two (blur + glow).
6. Text with two runs of different color/size.
7. A compound path (two contours in one object).
8. A placed bitmap image.
9. A symbol instance.
10. One deliberately "messy" document with groups, masks, blend modes, and
    unknown/rare effects.

Save each as `.fw.png`, hash it, and open it in FireCraft. Record what
imports correctly and what does not.

## Gate 1 - CS6 → FireCraft import fidelity

For each Gate 0 file:

- Open in FireCraft (`cargo run -p app`), screenshot.
- Record gradient properties actually retained: RGB stop count/colors,
  opacity stop count, fill shape, fill handles, vertex ramp.
- Record Live Filters: the native effects are preserved verbatim even when the
  app cannot render them; the app's typed effect list is separate.
- Record text runs, contours, bitmap tiles, symbols, masks.
- Inspect the saved JSON payload only to confirm opaque data is retained, not
  as a substitute for the visual comparison.

Fix the adapter when CS6 shows a type or property FireCraft drops. The adapter
is `app/src/formats/fw_adapter.rs`; core mapping is
`crates/doc/src/fwmap/{reader,writer}.rs`.

## Gate 2 - FireCraft → CS6 editability

In FireCraft, build a document covering the same cases, save `.fw.png`, then:

1. Double-click it in CS6. Capture the exact result. A pass means no
   "An internal error occurred", no "Unexpected file format", and the layers
   and objects are editable in CS6.
2. Edit one object in CS6 (move it, change its gradient, add a filter), save.
3. Reopen in FireCraft. The CS6 edit must be visible: the `mkTS` marker rule
   should select the native tree when the JSON is stale. Verify this with a
   file that has both representations.
4. No-op open/save in both applications and compare semantic fields, opaque
   chunks, tiles and rendered output.

If CS6 refuses a file, save the exact dialog text and the file hash. Narrow the
cause by exporting progressively simpler documents (one solid rect first, then
gradient, then effects, then text).

## Gate 3 - round-trip matrix

For each feature, complete the full loop and record it:

```
CS6 original -> FireCraft import -> edit in FireCraft -> save .fw.png
  -> open in CS6 -> edit in CS6 -> save -> reopen in FireCraft
```

Compare: object count/order, geometry, fill/stroke, gradient ramps and
handles, opacity/blend, effects, text, bitmap pixels, unknown chunks.

Known lossy boundaries to confirm or fix:

- Multi-contour paths (app path model holds one contour).
- Text runs (flattened to one run with the first run's style).
- Native gradient shapes with no app counterpart: `Pinch` imports as
  `Radial`; `Diamond`, `Reflected`, `Starburst` export as `Radial`/`Linear`.
- 256×256 grayscale `mkBT` tiles are preserved but not decoded.
- Unknown nodes are spliced by container path and child index; structural
  renumbering can misplace them.
- App gradient UI edits at most two color endpoints on shapes, while the
  adapter can read/write multi-stop ramps.

## Where the code is

| Area | File | Key items |
|---|---|---|
| App adapter | `app/src/formats/fw_adapter.rs` | `detect_format`, `open_fireworks_bytes`, `attach_native_source`, `convert_path`, gradient helpers, `insert_core_object`, `native_chunks_for_save`, `splice_native_chunks`, `mkts_marker` |
| Layered save | `app/src/formats.rs` | marker embedding, `save_bytes_with_scale` |
| Open dispatch | `app/src/formats/svg_import.rs` | native/JSON/raster fallback order |
| App document | `app/src/doc/mod.rs` | `Document::native_source`, `Obj::native_effects` |
| App gradient | `app/src/doc/gradient.rs` | stops, opacity stops, vertex ramp, `third_pos` |
| Native codec | `crates/io/src/fireworks.rs` | `open`, `save`, chunk preservation |
| Node mapping | `crates/doc/src/fwmap/{reader,writer,unknown}.rs` | `FGLv`, `EFLv`, unknown bag |
| PNG chunks | `crates/fwpng/src/` | `mkTS`, `mkBT`, raw chunks |
| Adapter tests | `app/src/formats/tests.rs` | native gradient, authority, no-op, opaque chunk, effects |

## Commands

```bash
# desktop GUI
cargo run -p app

# full CI gate
cargo run -p xtask -- ci

# standalone app tests
cargo test --manifest-path app/Cargo.toml

# root app tests
cargo test -p app --features native
```

## Definition of done

Only check an item with evidence attached:

- [ ] CS6 opens a FireCraft-saved layered `.fw.png` without an internal error.
- [ ] CS6 opens a FireCraft-saved bitmap-only `.fw.png` and shows the bitmap.
- [ ] A CS6 document imports with matching appearance.
- [ ] CS6 gradients match FireCraft gradients (RGB, alpha, shape, handles).
- [ ] Live Filter metadata is mapped or preserved.
- [ ] Unknown chunks/nodes and unsupported fields survive no-op open/save.
- [ ] Fireworks edits are not masked by stale FireCraft `iTXt`.
- [ ] Cross-application edit/save/reopen passes in both directions.
- [ ] Capability documentation and #289 match verified coverage.

## Deliverables

- Code fixes with tests for every demonstrated incompatibility.
- Updated `docs/features/native-fireworks-interop.md` with real CS6 results.
- An evidence report containing hashes, screenshots, exact dialogs, and the
  cases that still fail.
- An update to #289. Close it only after both directions pass.

## First 60 minutes

1. Read the four documents listed above.
2. Confirm `cargo run -p app` works and CS6 starts on the machine.
3. Produce the solid-rectangle reference in CS6 and open it in FireCraft.
4. Produce a solid-rectangle FireCraft file and open it in CS6.
5. Record both hashes and screenshots before touching gradients.
6. Then work down the matrix, one feature at a time.
