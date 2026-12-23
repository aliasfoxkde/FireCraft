# Native Fireworks interoperability

> **Status: experimental, externally unverified.** Adobe Fireworks CS6 is the
> compatibility authority. No CS6 check is recorded here, so no row is claimed
> as Adobe-compatible. Internal parser/writer round-trips are regression tests,
> not proof of interoperability.

Related issue: [#289](https://github.com/aliasfoxkde/FireCraft/issues/289)
(reopened while compatibility remains unverified).

## Capability matrix

`Read`, `Write`, `Edit` and `Preserve` are what the code does, verified by
FireCraft's own tests. `CS6 verified` requires an actual Fireworks CS6 result
and is empty until one exists.

| Feature | Read | Write | Edit | Preserve | CS6 verified |
|---|---|---|---|---|---|
| `mkTS` node tree / layers / pages / states | Yes | Yes | Yes | Unknown nodes spliced back | No |
| `mkBT` tile rasters (128×128 ARGB) | Yes | Yes | Yes | Unchanged tiles kept verbatim | No |
| `mkBT` 256×256 grayscale tiles | Skipped at load | No | No | Kept verbatim | No |
| `.fw.png` opaque chunks (`prVW`, `mkBS`, `mkBF`, ancillary) | Scanned | Re-emitted | No | Yes, on native saves | No |
| Linear / radial gradients (RGB ramp) | Yes | Yes | Yes | Full ramp | No |
| Multi-stop RGB ramp | Yes | Yes | UI-limited | Up to 12 stops | No |
| Independent opacity ramp | Yes | Yes | UI-limited | Up to 8 stops | No |
| Legacy `FGVv` vertex ramp | Stored | Re-emitted | No | Yes | No |
| Gradient fill handles (`PSXf`…`PFYf`) | Yes, normalized | Yes, from object bounds | Axis handles only | Third handle kept | No |
| Gradient shapes (cone, satin, folds, ellipse, rectangle, bars, ripples, waves, contour) | Mapped to the app kind | Written from the app kind | Yes | Nearest base for pinch/diamond/reflected/starburst | No |
| Live Filters / effects (`EFLv`) | Typed core model | Core model | App effects are typed; native `EFLv` is not edited | Native effect records carried verbatim through the app model | No |
| Text runs and per-run styles | First-run style flattened | One run | Yes | Unknown nodes bagged | No |
| Multi-contour paths | First contour only | First contour | No | Extra contours not preserved | No |
| Symbols, bitmap objects, slices | Yes | Yes | Yes | Unknown nodes bagged | No |
| Flattened PNG fallback | Yes | n/a | n/a | n/a | n/a |

The fallback row is recovery only: it imports the PNG composite when the
native tree cannot be decoded. It preserves no editability and is not an
interoperability fix.

## Representation authority

A `.fw.png` can carry both Fireworks' `mkTS` tree and FireCraft's `iTXt` JSON.
The rule is deterministic:

1. FireCraft records a marker (`firecraft_native_mkts`: `mkTS` length plus a
   64-bit FNV-1a over its chunks) in the JSON payload whenever it saves.
2. On open, if the payload's marker equals the file's current `mkTS` marker,
   the JSON representation is authoritative (they were written together).
3. If the markers differ, the native tree was edited after the JSON was
   written (for example by Fireworks), so the native tree is authoritative.
4. A legacy file with no marker keeps the historic JSON precedence. This is a
   documented ambiguity: such a file edited by Fireworks cannot be
   distinguished from an older FireCraft save.

Saves keep the original opaque chunk stream and the unknown-node bag, so
opaque native data survives editing. An unedited document reuses its original
native chunks verbatim.

## Known lossy boundaries

- The app path model holds one contour; native multi-contour paths lose the
  rest on import.
- Text is flattened to one run with the first run's style.
- Live effects are mapped by the core model but the standalone app model has
  no full effect parameter surface; unmodeled children ride the unknown bag.
- App gradient kinds without a native equivalent (`Diamond`, `Reflected`,
  `Starburst`) degrade to `Radial`/`Linear` on native export. Native `Pinch`
  imports as `Radial`.
- The app gradient UI edits at most two color endpoints on shapes even though
  the adapter can read and write multi-stop ramps.
- Unknown nodes are spliced by container path and child index. A structural
  edit that renumbers objects can move a bagged node to a different object.

## Evidence record

### Gate 0 inspection (2026-12-21, genuine CS6 sample vs FireCraft output)

Branch note: `fix/native-fireworks-interop` no longer exists on `origin` (its
prior work and planning docs are already merged into `main`). This Gate 0 audit
and the resulting fixes were applied on `feat/consolidate-2026-12-21` (PR #329).

Local files inspected read-only (never committed):

| File | Size | SHA-256 | Chunk sequence |
|---|---|---|---|
| `Fw_layer_test.fw.png` (Adobe Fireworks CS6) | 140,345 B | `c7d9c919026362d62ded28ad95ed9252bd6a3a4b7cf533652a00ed9ea4403aa5` | `IHDR`, `sBIT`, `pHYs`, `tEXt`×2, `prVW`, `mkBF` (72 B), `mkTS` (19,478 B), `mkBS` (190 B), `mkBT`×26, `iTXt` (`XML:com.adobe.xmp`), `IDAT`×3, `IEND` |
| `Layer_test.fw.png` (FireCraft) | 49,412 B | `48730c5bb084df71d346efd71c10972547767e01266b45365881b822ae7c506c` | `IHDR`, `IDAT`, `iTXt` (`FireCraft`), `mkTS` (645 B), `IEND` |
| `Checkersboard.fw.png` (FireCraft) | 93,403 B | `85e088ebe9acdaf747a79fa802870664d0584d006c5d0c7519ec4359891ebb57` | `IHDR`, `IDAT`, `iTXt` (`FireCraft`), `mkTS` (2,319 B), `IEND` |

Verified structural & encoding defects fixed in code:

1. **Missing `VRSi`/`VRMi` and transparent `BGCi` in `MKBv`:** CS6 emits
   `MKBv{VRSi{a}VRMi{1}...BGCi{ffffffff}...}`. `app/src/formats/fw_adapter.rs`
   (`to_core_document`) previously left `version`/`revision` as `None` and set
   `background_raw` to `0x00FF_FFFF`. Fixed to emit `version: Some(10)`,
   `revision: Some(1)`, and `background_raw: 0xFFFF_FFFF`.
2. **Missing `mkBF` chunk on fresh saves:** CS6 emits a 72-byte `mkBF` chunk
   starting with `FA DE CA FE 00 00 00 04` before `mkTS`.
   `crates/io/src/fireworks.rs` (`save`, `original.is_empty()`) now emits it.
3. **Chunk order after `IDAT`:** CS6 emits `prVW`, `mkBF`, `mkTS`, `mkBS`,
   `mkBT` **before** `IDAT`. `precedes_idat` in `app/src/formats/fw_adapter.rs`
   previously omitted them, placing all Fireworks chunks after `IDAT`. Fixed.
4. **Swapped Red/Blue channel order (`ARGB` vs `ABGR`):** In genuine CS6
   `Fw_layer_test.fw.png`, `FCLi`/`BCLi`/`FGCi` are `0xAARRGGBB` (`ARGB`):
   - `BCLi{ffdeb40d}` matches the `#DEB40D` gold rectangle.
   - `RedGreenBlue` gradient stops are `ffff0000` (red), `ff00ff00` (green),
     `ff0000ff` (blue); `Copper` starts at `ff97461a`; `VioletOrange` is
     `ff290a59` -> `ffff7c00`.
   `abgr_to_color32` and `color32_to_abgr` in `app/src/formats/fw_adapter.rs`
   previously swapped R and B. Fixed to decode/encode `0xAARRGGBB`.

Prior baseline record:

- Base commit: `a6ad4a58c217453d4b8316c178c11aa4194f20d0`
  (`fix/native-fireworks-interop`).
- Environment: Linux x86_64, Wine 10.0, 32-bit Wine prefix, Xvfb.
- Genuine CS6 reference files: none available at that time.

## External verification

**Still pending on the rebuilt binary.** Although a genuine CS6 reference file
(`Fw_layer_test.fw.png`) was inspected for Gate 0, bidirectional open/edit/save
verification inside Adobe Fireworks CS6 has not yet been re-run against the
rebuilt FireCraft output. Issue #289 must remain open until both directions
pass in CS6 with SHA-256 hashes, verbatim dialogs, and screenshots.

### How to verify when CS6 is available

For each file, record the SHA-256, the Fireworks version and a screenshot:

1. Open a FireCraft-saved layered `.fw.png` in CS6. It must open without an
   internal error, and objects/layers must remain editable.
2. Save a CS6 document with solid rectangles, linear/radial/multi-stop and
   opacity gradients, one Live Filter, text and a bitmap. Open it in FireCraft
   and compare appearance and editable properties.
3. In CS6, edit the native tree of a FireCraft-saved file without touching the
   `iTXt` payload. Reopen in FireCraft: the CS6 edit must win.
4. No-op open/save in both applications, then compare semantic fields, opaque
   chunks, tiles and rendered output.
