# img2svg Integration

**ID:** `org.firecraft.img2svg` · **Version:** 1.0.0 · **Maturity:** stable bundled integration

FireCraft's img2svg entry uses the in-tree Rust raster-to-vector pipeline. It does not download or launch either upstream project with the same name. Bitmap tracing controls and supported output come from the current application implementation.

## Workflow

Select a bitmap and use **Quick Trace** to apply the current options, or open **img2svg Studio** for the interactive trace and preview/export workflow. Generated vector objects are added through FireCraft's document operations and can be undone with the normal document history. The tool is available from the bitmap Properties section.

## Safety and limits

Tracing is local to the running app. No network, subprocess, model download or upstream executable is used. It is not a general-purpose SVG converter: it traces raster content and may simplify source detail. Keep the source bitmap if pixel-exact fidelity matters.

## Related

- [Extensions catalog](README.md)
- [img2svg upstream references and license notes](README.md#historical-references)
