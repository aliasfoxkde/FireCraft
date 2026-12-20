# Native Fireworks PNG Interoperability Plan

**Status:** Experimental; Adobe compatibility has not been established.
**Branch:** fix/native-fireworks-interop
**Related issue:** https://github.com/aliasfoxkde/FireCraft/issues/289

## Objective

Make layered Fireworks PNG files exchangeable with Adobe Fireworks CS6. FireCraft-created documents must open in Fireworks with editable content; Fireworks-created documents must open in FireCraft with supported appearance and editable properties preserved. Saving must not silently destroy unsupported native data.

This is a format-compatibility task, not a claim of full Fireworks feature parity. Exclude unrelated UI and consolidation work.

## Confirmed failures

1. FireCraft-created layered files can be rejected by Fireworks: “Could not open the file. An internal error occurred.”
2. Fireworks-created rectangle documents open in FireCraft, but gradients visibly render incorrectly.
3. The current #289 reply overstates maturity. Internal parser/writer tests and flattened-image fallback do not establish Adobe interoperability. Keep the issue open and correct its status using verified facts.

## Initial code findings

- app/src/formats/fw_adapter.rs translates between app::doc and doc::Document. embed_fireworks_chunks() currently builds a fresh native tree with an empty UnknownBag and no original chunk stream.
- gradient_fill() is explicitly lossy: it writes an empty gradient vertices vector, duplicates the RGB ramp into the alpha ramp, and maps only limited gradient types (radial/diamond to radial, other types to linear).
- convert_path() rebuilds gradients from the RGB ramp and reduces the type to radial or linear; it does not restore native fill vectors/vertices or independent alpha stops.
- crates/io/src/fireworks.rs contains native chunk reading/writing. Its fresh-document writer emits IHDR, mkTS, generated mkBT tiles and IEND. Compare this against genuine CS6 output before deciding whether other chunks are required.
- detect_format() checks the FireCraft iTXt payload before native Fireworks chunks. A file containing both representations can reopen via private FireCraft JSON and mask defects in mkTS. Fireworks edits can also leave the iTXt payload stale.
- saved_fw_png_carries_native_fireworks_mkts_layers_and_text directly parses generated chunks with FireCraft's own reader; it does not invoke Adobe Fireworks. corpus_fw_png_edit_save_reopen_fidelity reopens through FireCraft's own format path.
- xtask/src/corpus.rs distinguishes generated fixtures from operator-harvested real files. Generated fixtures are regression inputs, not an independent Adobe compatibility oracle.

Re-read current code on this branch before editing and verify all findings against source and actual files.

## Implementation sequence

### Gate 0 — Independent evidence

1. Record base commit, build/version, environment and exact reproduction steps.
2. Obtain a genuine Fireworks CS6-saved .fw.png and a FireCraft-generated failing file. Prefer ZIP archives containing original bytes; record SHA-256 before/after transfer. A flattened screenshot or re-encoded image is not a native sample.
3. Create small CS6 reference documents: layered rectangles, solid fills/strokes, linear/radial gradients, multi-stop and opacity gradients, one Live Filter and text.
4. Inspect chunk types/order/lengths/CRC, inflated mkTS/mkBS trees, tile references/payloads and relevant node fields. Diff genuine Adobe output against FireCraft output.
5. Reproduce both failures before changing code. Keep private/licensed samples local where necessary.

Deliverable: an evidence report separating confirmed requirements from hypotheses. Do not assume prVW, mkBF or mkBS is mandatory merely because a synthetic fixture contains it.

### Gate 1 — FireCraft to Fireworks

1. Fix the smallest possible document first: one page, one layer, one solid rectangle; add features incrementally.
2. Correct native writer/chunk assembly using genuine CS6 references. Check root/document nodes, field defaults, chunk set/order, compression, tile references and PNG structure.
3. Open output in Adobe Fireworks. Record file hash, Fireworks version, open result, object/layer editability and screenshot.
4. Expand tests to gradients, effects, text, bitmap and multi-page/state documents.

Exit: a new FireCraft layered file opens in Fireworks CS6 without error and supported objects remain editable.

### Gate 2 — Fireworks to FireCraft

1. Preserve native gradient type/subtype, complete RGB stops, independent alpha stops, positions/midpoints where present, vector/control geometry, fill transforms and observed fill properties.
2. Map supported Live Filters; preserve exact identity, parameter names/types/values and ordering.
3. Audit contours, paths, primitives, strokes, transforms, text runs, symbols, bitmap/tile refs, masks/clips, opacity, blend modes, layers, pages and states.
4. Preserve unsupported/unmodeled data opaquely and surface limitations. Never silently coerce an unsupported gradient to linear or drop an effect.
5. Add structure assertions and golden renders from genuine CS6 samples.

Exit: the user's four-rectangle gradient sample opens with matching appearance and editable supported properties; unsupported fields survive no-op save.

### Engineering decision — retain native `FGVv` overflow

- **Failure:** the core Fireworks reader accepts the complete legacy vertex ramp, but the standalone app stores only the first 12 vertices. An edited save then rebuilds `FGVv` from that truncated app model.
- **Owner and callers:** `app/src/doc/gradient.rs` owns the app gradient model; `app/src/formats/fw_adapter.rs` maps core `doc::model::Gradient` to and from it. No other renderer or adapter needs the overflow values.
- **Interface/invariant:** retain the existing fixed 12-entry array for editable UI operations and add serde-defaulted raw native records for both the editable prefix and overflow. When a prefix slot still matches its imported app representation, export reuses the original `f64` position and raw ABGR integer; changed slots export their current app value. Vertices beyond the prefix remain exact and in source order. Older FireCraft payloads deserialize with empty preservation vectors.
- **Implementation hides:** allocation and serialization of values the current UI cannot edit. It does not change rendering, UI stop limits, native chunk freshness, or Fireworks semantics.
- **Dependencies:** deterministic in-process model conversion; Fireworks file adapter is the production path. No external dependency or mock is needed.
- **Alternatives:** raising the fixed array cap wastes memory on every gradient and still imposes another arbitrary truncation limit; retaining overflow by object index in `NativeFireworksSource` breaks when objects reorder. The per-gradient overflow field keeps the data with its owner.
- **Verification:** open a native file with more than 12 `FGVv` vertices, including non-`f32` positions and a transparent RGB value, mark it edited, save through the app format path, reopen through the core Fireworks reader, and compare every position and raw color in the ordered ramp. Removing prefix or overflow preservation must make this regression fail.
- **Migration/rollback:** additive JSON field with a default; rollback removes the field and mapping but restores the known data-loss regression. No file schema bump is required for older readers because unknown fields are preserved.

### Gate 3 — Round-trip preservation and representation authority

1. Retain original chunk stream and UnknownBag for imported native documents; define stable identity/ownership rules when replacing nodes and tiles.
2. Resolve the dual-representation contract between mkTS and FireCraft iTXt. Fireworks edits must not be hidden by stale JSON. Implement a documented version/hash/freshness or deterministic merge rule; reject ambiguous destructive saves rather than guessing.
3. Keep native Fireworks PNG distinct from FireCraft's private JSON-in-PNG representation.
4. Add no-op open/save and edit/save tests comparing semantic fields, opaque data, tiles and rendered output.

Exit: both applications can perform supported edit/save/reopen workflows without structural corruption or silent loss.

### Gate 4 — Capability claims and release criteria

1. Add a capability matrix with separate read, write, edit, preserve and externally-verified status per feature.
2. Update docs/FEATURES.md, README/product claims and #289. Keep status experimental/partial until external criteria pass.
3. Label PNG fallback as flattened-image recovery only; it is not a native interoperability fix.
4. Attach reproducible evidence to the PR and document manual CS6 verification where it cannot run in CI.

## Non-negotiable rules

- Adobe Fireworks CS6 is the external compatibility oracle. FireCraft's own parser/writer is not.
- Never use a generated FireCraft fixture as proof of Adobe interoperability.
- Do not invent chunks/defaults from a single sample.
- Preserve original bytes/chunks and unknown native data; never silently discard unsupported content.
- Do not flatten vectors/gradients merely to make a file open.
- Keep Fireworks PNG and FireCraft private payloads as separate, explicitly versioned representations.
- No unrelated UI/consolidation refactor. Align with the shared document model only where it removes a demonstrated lossy boundary.
- Do not close #289 or claim compatibility until both external directions pass.

## Definition of done

- [ ] FireCraft-created layered .fw.png opens in Adobe Fireworks CS6.
- [ ] Fireworks-created .fw.png opens in FireCraft with matching supported appearance and editable structure.
- [ ] Linear, radial, multi-stop and opacity gradients are covered by genuine CS6 tests.
- [x] Live Filter metadata is mapped or preserved. (Native `EFLv` records are carried verbatim through the app model; the app's typed effects are not written back.)
- [x] Unknown chunks/nodes and unsupported fields survive no-op open/save when a valid native-tree freshness marker is present. (For legacy markerless files, saves regenerate the native tree from FireCraft's model; unmodeled native fields are not guaranteed. Opaque PNG chunks survive edited saves.)
- [x] Fireworks edits are not masked by stale FireCraft iTXt. (Recorded `mkTS` marker decides authority; see the capability matrix.)
- [ ] Cross-application edit/save/reopen passes in both directions.
- [ ] Capability documentation and #289 match verified coverage.

Status 2026-12-20: the checked items are verified by FireCraft's own tests
only. The external CS6 items remain open: CS6 could not be started in this
environment and no genuine CS6 reference file exists. See
[the capability matrix](../features/native-fireworks-interop.md) before
claiming any Adobe-compatibility result.

See NATIVE-FIREWORKS-INTEROP-REFERENCES-2026-12.md for the source map and test inventory.
