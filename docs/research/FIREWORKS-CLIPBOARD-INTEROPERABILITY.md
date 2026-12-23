# Fireworks clipboard interoperability

Research snapshot: 2026-12-19. This records the format boundary and the source-supported behavior. It does not claim that FireCraft has been tested against a running Fireworks installation.

## Findings

Fireworks PNG is the native editable document format. Adobe's archived CS6 reference says saved source PNG retains application-specific information, while exported PNG contains image data without layers, slices, interactivity, Live Filters, or other editable content. Therefore a flattened PNG clipboard payload cannot preserve Fireworks' dynamic document tree. The authoritative workflow for preserving a whole Fireworks document is opening and saving its native Fireworks PNG file, subject to FireCraft's parser/writer support and feature fidelity.

Adobe's CS6 clipboard section lists FreeHand 7+, Illustrator, PNG, PICT, DIB, BMP, ASCII text, EPS, WBMP, TXT, and RTF as pasteable formats. It does not promise that copying a Fireworks object exposes the complete native Fireworks PNG structure on the OS clipboard. A format being accepted by Fireworks also does not establish that FireCraft can currently decode it as editable objects.

FireCraft currently has two distinct clipboard paths:

| Path | Payload | Preserved in FireCraft | Cross-app result |
|---|---|---|---|
| Regular object Copy/Cut | Internal cloned `Obj` values plus OS/browser-rendered RGBA/PNG | Full FireCraft object structure for internal paste | Raster pixels; Fireworks can accept PNG, but editability is not guaranteed |
| Copy as SVG | Standalone SVG text generated from selected objects | SVG vector elements supported by the importer | Potential editable vectors when the receiving app accepts SVG text; unsupported FireCraft features may be simplified or lost |
| Native `.fw.png` open/import | File bytes, not clipboard | Whatever the FireCraft Fireworks PNG reader supports | Best candidate for preserving layers and dynamic data; needs format and fixture coverage |

These behaviors are visible in `app/src/app/edit.rs` (`copy_selected`, `paste_with_text`) and `app/src/app/files.rs` (`copy_selected_svg`). Browser clipboard writes currently publish PNG for regular Copy. Native regular Copy uses `arboard::set_image`. The normal path does not publish an SVG representation alongside the rendered pixels. SVG copy is an explicit separate command.

## Compatibility and fidelity boundary

- FireCraft-to-Fireworks regular Copy currently sends a rendered image. It should be described as pixel transfer, not dynamic object transfer.
- Fireworks-to-FireCraft can preserve vectors/text only when the external application exposes a supported structured clipboard format and FireCraft has a corresponding reader. If only image data is exposed, import as bitmap and report that result clearly.
- SVG is a realistic structured interchange candidate for supported vectors and text, but it cannot represent every Fireworks feature (for example application-specific Live Filters, web objects, behaviors, symbols, or arbitrary editable bitmap operations) without explicit extensions or sidecar metadata.
- Whole-document `.fw.png` support is separate from selection clipboard support. Do not infer clipboard payload format from the filename or native-file behavior.
- Lossy fallback should be visible in status/UI; never imply that a rasterized paste remains dynamically editable.

## Evidence and references

- Adobe, [Fireworks CS6 Reference](https://help.adobe.com/archive/en/fireworks/cs6/fireworks_reference.pdf): “Paste into Fireworks” lists accepted clipboard formats; “Saving Fireworks files” describes editable native PNG; the PNG format section distinguishes Fireworks source PNG from exported PNG. Relevant extracted sections are pages 9–10, 15–16 and 230 in the manual (PDF pages may differ from printed page numbers).
- FireCraft implementation: `app/src/app/edit.rs`, `app/src/app/files.rs`, and `app/src/harness_tests/clipboard.rs`.

## Next implementation and validation steps

1. Add an export/import capability matrix for FireCraft object variants, including SVG representation, unsupported features and expected fallback.
2. Test real clipboard payloads on Windows, Linux and macOS for Fireworks-to-FireCraft and FireCraft-to-Fireworks; record the formats actually offered by each platform/application pair. This requires an available Fireworks installation and cannot be inferred from documentation alone.
3. Evaluate multi-format OS clipboard publication (SVG plus PNG) on each native backend and browser. Keep PNG as a compatibility fallback and make structured data take precedence only when the receiver supports it.
4. Add exact-source tests for structured clipboard import/export and fallback messaging. Capture screenshots or diagnostic payload reports without including proprietary documents.
5. Validate `.fw.png` whole-document parsing/writing independently with representative, legally usable fixtures and explicit unsupported-feature reporting.

The external Fireworks interoperability matrix and its application-specific evidence remain open; this research closes only the initial format-feasibility investigation.


## Re-audit addendum — 2026-12-23

The standalone application's current Copy/Paste implementation was rechecked against main at da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba.

### Confirmed current behavior

- Regular Copy in app/src/app/edit.rs stores full Obj values only in the current FireCraft process, then publishes a raster image to the external clipboard. Native uses arboard::Clipboard::set_image; WASM writes an image/png ClipboardItem.
- A second FireCraft process/tab cannot read the first process's clipboard_set. It receives the image and creates a Bitmap object.
- The browser clipboard reader prefers a non-SVG image/* representation before image/svg+xml. The native paste path also returns immediately when a raster image is available. Multi-format publishing must be accompanied by changed read precedence.
- Copy Selection as SVG in app/src/app/files.rs is a separate command using formats::export_svg.
- formats::object_gradient_svg currently exports only a two-stop linearGradient from GradientFill.start/end. It does not serialize active color stops, opacity stops or GradientKind. Therefore the explicit SVG route also loses editable multi-stop gradient state.

### Required design

Use a versioned FireCraft-private clipboard representation for exact FireCraft-to-FireCraft editing, standard image/svg+xml for supported vector interchange and image/png as a visual fallback. Publish multiple formats simultaneously where the native/browser backend supports it. Paste priority must be FireCraft-private, then valid SVG, then raster, then text.

The private payload must preserve object/gradient data and required symbol/resource closure, be schema/size validated, and never execute content. Do not emit a private marker as ordinary visible text. Native and browser fallback behavior must be explicit.

Standard SVG gradient export/import must preserve all represented linear/radial color stops and opacity. FireCraft's non-standard gradient kinds must remain exact through the private format; external SVG output must identify approximation or use a deliberate fallback rather than silently mapping everything to a two-stop linear gradient.

Detailed implementation tasks, cursor precision and Gradient Editor/color-picker work are tracked in the [Clipboard, Gradient and Cursor Accuracy Audit](../audits/CLIPBOARD-GRADIENT-CURSOR-AUDIT-2026-12-23.md), [plan](../planning/CLIPBOARD-GRADIENT-CURSOR-PLAN-2026-12-23.md) and [task ledger](../tasks/CLIPBOARD-GRADIENT-CURSOR-TASKS-2026-12-23.md).

No implementation is claimed by this research addendum. Native simultaneous-format support must be proved separately on Windows, macOS and Linux; browser MIME/permission behavior must be validated in supported browsers.
