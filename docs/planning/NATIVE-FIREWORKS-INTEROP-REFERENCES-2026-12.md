# Native Fireworks PNG Interoperability — Reference Material

Source map for NATIVE-FIREWORKS-INTEROP-PLAN-2026-12.md. Re-check every file on the active branch before implementation; paths are navigation aids, not a substitute for testing.

## External report and reproduction

- Issue #289: https://github.com/aliasfoxkde/FireCraft/issues/289
  - The reporter asks for real Fireworks files because decode errors occur.
  - A maintainer comment describes native read/write and a flattened PNG fallback. This must not be represented as proven Adobe compatibility.
  - A later comment asks whether GitHub alters the native payload in an attached file. Verify original bytes directly; a displayed image is not evidence that the Fireworks chunks survive.
- User-confirmed tests:
  - FireCraft create → layered save → Fireworks open: internal error.
  - Fireworks create → four rectangles → FireCraft open: gradients visibly wrong.
- Request original .fw.png files packaged in ZIP with SHA-256 checksums. Do not use a screenshot, flattened preview or re-encoded download as a native fixture.

## Current code paths

| Area | File / symbol | Relevance |
|---|---|---|
| Detection | app/src/formats/fw_adapter.rs — detect_format, is_fireworks_bytes | Detection checks FireCraft iTXt before native Fireworks chunks; define freshness/authority. |
| Native open | app/src/formats/fw_adapter.rs — open_fireworks_bytes, from_core_document | Maps shared core document into standalone app model. |
| Native save adapter | app/src/formats/fw_adapter.rs — to_core_document, insert_core_object, gradient_fill, embed_fireworks_chunks | Conversion and native chunk construction; inspect each mapping for loss. |
| Native chunk codec | crates/io/src/fireworks.rs — open, save and tile helpers | Reads mkTS, joins mkBT, writes native tree and tiles. |
| Native node mapping | crates/doc/src/fwmap/mod.rs, reader.rs, writer.rs, unknown.rs | Typed native property mapping and opaque-node preservation. |
| PNG container | crates/fwpng/src/chunk.rs, nodetree.rs, document.rs, tile.rs | Chunk parsing/writing, node-tree grammar, compression and tiles. |
| Save/open dispatch | app/src/formats.rs | Save path embeds FireCraft payload and native chunks; inspect suffix handling/dispatch. |
| Format research | docs/research/Fireworks.md, docs/research/fireworks-png-nodes.md | Clean-room structure notes and node dictionary. |
| CS6 derived notes | docs/research/fw-code-notes.md | Derived behavior research; useful evidence, but not a substitute for reference-file validation. |

## Specific lossy boundaries to verify

1. gradient_fill() documents that the app and core gradient models differ. Current projection writes an empty vertices vector, duplicates RGB stops into alpha stops, and maps only radial/diamond to radial; other kinds fall back to linear.
2. convert_path() reads native RGB stops and reduces type to radial or linear. It does not restore native fill vectors/vertices or an independent alpha ramp.
3. embed_fireworks_chunks() calls io::fireworks::save with UnknownBag::default() and an empty original chunk list. This cannot preserve unknown native material from an opened file.
4. detect_format() prioritizes FireCraft iTXt over Fireworks chunks. A Fireworks edit may update mkTS while leaving old iTXt data intact; detection can then return stale content.
5. The fresh-document branch in io/fireworks.rs writes IHDR, mkTS, generated mkBT tiles and IEND. Compare with genuine CS6 files. Do not assume other chunks are required.
6. An earlier format audit recorded other narrowing points: first-contour-only path import, concatenated text runs/first-run style, dropped slice behaviors/target, and symbol-instance limitations. Revalidate each against current source before treating it as current fact.

## Existing tests and fixtures

- app/src/formats/tests.rs:
  - corpus_fw_png_edit_save_reopen_fidelity opens generated fixtures, edits, saves and reopens through FireCraft.
  - saved_fw_png_carries_native_fireworks_mkts_layers_and_text checks generated native chunks and reads them with FireCraft's own io::fireworks::open; it does not invoke Adobe Fireworks.
  - Search nearby for native detection, adapter round-trip, malformed-stream and hostile-input tests.
- xtask/src/corpus.rs:
  - build_minimal() makes a synthetic file with prVW, mkBF, mkTS, mkBS and mkBT.
  - Other generated fixtures use different combinations. Presence in one fixture is not proof a chunk is mandatory.
  - build_gradient() generates gradients through the engine registry; useful for internal regression tests, not an Adobe oracle.
  - build_styles() generates gradient-backed styles and filter-bearing style data.
  - File comments distinguish committed generated fixtures from operator-harvested genuine files.
- corpus/fixtures/: generated fixtures include minimal.fw.png, composed.fw.png, filtered.fw.png, gradient.fw.png, sliced.fw.png, text.fw.png, styles.fw.png, rich.fw.png, scripted.fw.png, textpath.fw.png, tiles-split.fw.png and related pins.
- corpus/incoming/: documented location for operator-harvested samples. Check current working tree and ignore rules. Genuine files may need to stay uncommitted for licensing/privacy reasons; use local-only manifests or licensed sanitized samples.

## Documentation that currently conflicts

- docs/FEATURES.md labels .fw.png read/write “Complete” and says the mkTS tree round-trips.
- docs/audits/hill-climb-2026-12-12/04-files-formats-mcp-api.md labels native Fireworks interoperability “PARTIAL” and describes the regenerated tree as lossy.
- docs/research/Fireworks.md describes native chunks and the need to preserve unknown chunks/nodes.
- docs/features/gradients.md historically describes a narrower standalone-app gradient UI than separate root/core feature work. Re-check current architecture; do not conflate UI feature depth with native import/export fidelity.
- Reconcile claims using external compatibility evidence, not feature checklists or parser round-trip counts.

## Required external test matrix

| Reference document | Fireworks → FireCraft | FireCraft → Fireworks |
|---|---|---|
| Single solid rectangle | Open and inspect object/layer | Open generated file |
| Multi-layer rectangles | Preserve order, names, visibility and locks | Editable layers/objects |
| Linear gradient | Appearance, stops and vector | Opens and remains editable |
| Radial gradient | Geometry, stops and appearance | Opens and remains editable |
| Multi-stop + opacity gradient | Independent RGB/alpha ramps | Opens and remains editable |
| Live Filter | Effect identity, order and parameter bag | Opens and remains editable |
| Text/rich text | Text and styles | Opens with editable text |
| Bitmap/tile object | Pixels and tile references | Opens/renders correctly |
| Unknown/native-only property | Preserve on no-op save | Never emit malformed/guessed structures |

For every run record source/output hashes, application versions, steps, screenshots and outcome. A successful open must include editability and appearance inspection; “file opens” alone is insufficient.

## Status language

Until both directions pass external CS6 verification, describe support as experimental/partial. The flattened PNG fallback recovers a visible raster when native decoding fails; it does not preserve editability and is not a native interoperability fix.
