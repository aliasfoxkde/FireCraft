# 0138 — Write PNG Adam7 passes through the existing export path

- **Status:** Accepted (2026-12-20)
- **Deciders:** Codex (implementation decision under the active repository goal)
- **Supersedes:** the interlace refusal posture in decisions 0010 and 0095; all other clauses remain in force
- **Scope:** Root workspace RGBA8 PNG export (`fwpng`, `io`, engine `page.setExport`, and the root app Optimize panel)

## Problem and observable failure

A page can preserve `EXPv/GFIb = true`, but exporting it fails because the
encoder refuses interlace. The Optimize panel also disables the control, so
the recorded setting cannot be honored through the current export pipeline.

## Current owner and call flow

`doc::ExportOptions` owns the persisted field. `page.setExport` mutates it,
`io::expv::png_options` resolves it, `io::png::encode_with` dispatches the
format, and `fwpng::image` writes the PNG. The root app's
`crates/app/src/shell/optimize.rs` owns the Optimize control and preview.

## Decision and interface

Add a private `fwpng::adam7` module. Its internal writer accepts validated
RGBA8 dimensions and bytes, writes each non-empty pass's filtered rows into
an existing `Write` sink, and returns the sink's I/O error. Pass order,
pixel spacing, and per-pass filter history follow the PNG specification.
The module does not own image storage or expose a second codec interface.

`fwpng::image::encode_rgba8_interlaced` validates non-zero PNG dimensions,
checked RGBA8 byte length, writes the filtered scanlines into the existing
pure-Rust zlib dependency, and emits PNG chunks with a valid CRC. Invalid
dimensions or buffer lengths return `UnsupportedImage`; compression or
framing failures return `PngEncode`. The current `io::Plane` contract is
RGBA8, so RGB and indexed-output encoders are outside this change.

`io::png::encode_with` selects the normal or interlaced RGBA8 writer from
`PngOptions`. The Optimize panel exposes Adam7 only for PNG. Its command
payload sets the flag for PNG and clears it when the format changes to one
that cannot use it; absent `page.setExport` fields remain untouched.

## What the module hides

Callers do not know Adam7 pass coordinates, row gathering, PNG filter
selection, zlib framing, or chunk CRC construction. They continue to use
`PngOptions` and the same `page.setExport` command.

## Dependencies and classification

Pass generation and filtering are deterministic, in-process computation.
The writer uses the existing `flate2` Rust backend and existing PNG chunk
writer; no C dependency, platform adapter, or external service is added.

## Call flow change

- **Before:** stored flag → `PngOptions` → `io::png` refuses export; Optimize shows a disabled control.
- **After:** stored flag → `PngOptions` → `fwpng` streams Adam7 rows into zlib and writes a standard interlaced PNG; Optimize edits the flag only while PNG is selected.

## Verification

Unit tests cover pass geometry, one-pixel and thin images, PNG IHDR method,
valid chunk CRCs, invalid sizes, and decode equality across several image
dimensions. `io` and app integration tests verify export option resolution,
round-trip pixels, and clearing the PNG-only option when the format changes.

## Migration and rollback

No file schema changes. Existing `GFIb` values become honored by PNG export.
If a future decoder or interoperability test reveals a defect, revert the
encoder dispatch and restore the disabled UI row while retaining the stored
field, as decision 0095 specified.

## Deletion test

Removing `fwpng::adam7` without another pass encoder returns the current
failure: a PNG document recording interlace cannot export. Keeping the pass
logic private to `fwpng` prevents callers from duplicating it.

## Rejected alternatives

- **Leave the option disabled:** preserves a known export failure for documents that already record `GFIb`.
- **Write only the IHDR interlace flag:** creates a corrupt or undecodable PNG because the seven pass rows are absent.
- **Add a C-backed encoder:** violates the pure-Rust and WASM portability constraints for an operation the existing Rust zlib dependency supports.
