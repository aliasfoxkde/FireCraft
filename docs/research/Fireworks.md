# Fireworks document structure

This note introduces the node-tree vocabulary used by the detailed [Fireworks Node Types](fireworks-png-nodes.md) dictionary.

## Native document shape

A Fireworks PNG (`.fw.png`) is a PNG container with private chunks that preserve editable document data alongside the rendered preview. The `mkTS` chunk carries the node tree: typed values and nested nodes describe pages, layers, objects, paths, text, symbols, and export settings. Raster content is stored in tile-bank chunks such as `mkBT`; nodes refer to tile identifiers rather than embedding full images inline. Unknown chunks and nodes matter because a lossless editor must preserve data it does not yet understand.

The tree is not just a scene graph. It also carries application state and compatibility details that affect round-tripping, editing, and export. FireCraft's reader/writer maps recognized fields into a typed document model and retains unknown material for re-emission.

## Clipboard and editable-object interoperability

### What the current implementation proves

- FireCraft copies selected objects into an internal object clipboard, but its native OS clipboard output is a rasterized image (`arboard::Clipboard::set_image`). Pasting that image back into FireCraft is recognized as an internal copy only when its dimensions and pixel hash match; otherwise it becomes a bitmap object. The WASM clipboard bridge also writes PNG image bytes. External SVG markup can be pasted into FireCraft and imported as vector objects, but this is a separate string path, not the Fireworks native clipboard representation. See [`app/src/app/edit.rs`](../../app/src/app/edit.rs).
- FireCraft `.fw.png` save writes the page-bounded PNG plus both a versioned FireCraft document payload and native Fireworks `mkTS`/`mkBT` chunks. The existing `saved_fw_png_carries_native_fireworks_mkts_layers_and_text` test verifies that the generated chunk tree can be parsed back into pages, layers and objects. This establishes file-format output structure; it does **not** prove that Fireworks CS6 opens every emitted object feature correctly.
- FireCraft can read native Fireworks `.fw.png` files via `io::fireworks::open`, retaining unknown node and chunk data through the format adapter. Exact fidelity still depends on which object semantics the application model supports.

### Reference-app evidence and limits

The Adobe Fireworks CS6 reference guide lists Clipboard inputs including Illustrator, PNG, Windows DIB/BMP, EPS, plain text and RTF, and describes importing Fireworks PNG files into the current document layer. It does not document a Fireworks-specific Clipboard object schema or promise that copied PNG clipboard data retains the private editable document tree. A third-party `.fw.png` converter documents reading pages, layers, paths, text, symbols and effects from the native file, showing that file-based structured transfer is practical; this is independent implementation evidence, not an Adobe Clipboard contract.

The local reference executable at `source/Adobe Fireworks CS6/Fireworks.exe` was launched under Wine for behavioral verification on 2026-12-19, but stopped at Adobe's installation/configuration error 1 before opening a document. The portable launcher also could not locate its expected application layout. No Fireworks Clipboard format capture or app-open verification is claimed from this host.

### Interoperability contract and next work

Use native `.fw.png` files as the structured full-document transfer path for now. Treat ordinary OS image Clipboard data as flattened, even when its pixels originated from a Fireworks vector. Do not label raster Clipboard copy as editable cross-app transfer. The open implementation task is to capture real Fireworks copy data on a supported Windows/macOS installation, inventory registered formats/MIME types, and characterize vectors, editable text, groups/symbols, gradients/effects and web objects separately. Then add a versioned FireCraft structured Clipboard format for FireCraft-to-FireCraft, standard vector/text formats where Fireworks actually accepts them, and an explicit raster fallback with a visible flattening notice. Keep private Fireworks formats out of the implementation unless their behavior is observable through the clean-room reference app and covered by compatibility tests.

References: [Adobe Fireworks CS6 Reference, “Paste into Fireworks” and “Import a PNG file into a Fireworks document layer”](https://helpx.adobe.com/en/pdf/cs6/fireworks_reference.pdf#page=16); [fireworks.to.design format and editability notes](https://divriots.com/fireworks.to.design/docs/).

## How to read the dictionary

- A node heading identifies a node type or on-disk field.
- Child markers describe observed multiplicity: `*` means zero or more, `+` one or more, `?` optional, and `(x2)` exactly two.
- Values are observationally documented. Corpus files take precedence when they contradict a note.
- The dictionary records compatibility behavior, not permission to copy Adobe source code or artwork.

## Deeper references

- [Full node dictionary](fireworks-png-nodes.md)
- [Format and architecture plan](../archive/legacy-plans/PLANNING.md)
- [Research evidence and attribution](../ATTRIBUTION.md)
- [Document reader/writer](../../crates/fwpng/)
