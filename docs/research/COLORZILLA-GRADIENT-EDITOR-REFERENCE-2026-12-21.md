# Gradient and Fireworks Compatibility — Reference Notes

**Research date:** 2026-12-21  
**Purpose:** extract relevant feature requirements from public references without copying proprietary implementation or content.

## ColorZilla Ultimate CSS Gradient Generator

Primary reference: https://www.colorzilla.com/gradient-editor/

The current page describes a Photoshop-like CSS gradient editor with:
- More than 135 gradient presets.
- Multi-stop color gradients and independent opacity stops.
- Linear and radial gradients, including diagonal orientation.
- Drag stop position, change color, add stops and delete by dragging away.
- Import existing CSS gradient syntaxes.
- Import an image-based gradient from an uploaded image or image URL.
- Output as CSS and Sass/SCSS.
- Hex, RGB, RGBA, HSL and HSLA color output.
- Hue, saturation and lightness adjustments.
- Reverse gradient.
- Persisted user presets and settings.
- Permalinks for sharing gradient states.
- Browser compatibility information and compatibility output options.

This is a workflow reference. FireCraft should implement only the useful capabilities with its own model, visual language and original preset values.

### Recommended FireCraft adaptation

1. **Preset browser:** searchable categories, compact swatch tiles, live hover preview, favorites, recent and clear selected state.
2. **Preset lifecycle:** save current gradient, name/rename, duplicate, delete, reset built-ins and persist user presets.
3. **Stops:** retain independent color/opacity tracks; add precise numeric fields, keyboard nudging, minimum stop protection, stable insertion and deterministic drag behavior.
4. **CSS import:** parse common modern linear-gradient and radial-gradient syntax, multiple stops, percentage positions, alpha formats and supported interpolation/angle data. Reject unsupported syntax with a clear diagnostic instead of silently flattening.
5. **CSS output:** support linear/radial gradients with angle/shape/position and independent alpha stop output. Provide selectable HEX/RGB/HSL formats. Non-CSS Fireworks gradient families must be approximated only with explicit labeling and a warning.
6. **Image import:** analyze a user-selected local image with bounded decoding size, alpha-aware sampling, a preview and an explicit confirmation before replacing the gradient. No remote URL fetch is required for the first implementation.
7. **Adjustments:** hue/saturation/lightness and reverse, each represented as one undoable operation.
8. **Sharing:** optional stable versioned JSON/preset URI only after schema and import validation have been designed.

### Preset data and licensing

Do not copy the ColorZilla preset database, code, artwork, CSS examples or third-party preset data into FireCraft without establishing redistribution rights and required attribution. ColorZilla's page credits the “Ultimate Web 2.0 Gradients” presets to work by deziner folio and SGlider12. Create FireCraft-authored presets with original values, descriptions and provenance. If a third-party preset pack is later considered, review its exact license and attribution requirements before importing it.

## Adobe Fireworks CS6 Live Filters

Official public manual:
https://helpx.adobe.com/en/pdf/cs6/fireworks_reference.pdf

Relevant pages include the “Create effects with Live Filters” section around printed pages 122–123.

The manual describes Live Filters as enhancements that can apply to vector objects, bitmap images and text. It explicitly calls out bevels/embossing, solid/drop shadows and glows, color correction, blur and sharpening. Users can adjust options after application, reorder filters in the stack, enable/disable individual filters or all filters, and remove filters non-destructively. Some previously destructive plug-in filters are available as Live Filters; third-party plug-ins may also participate.

Implementation implications:
- A filter catalog is not complete because menu names exist.
- Parameter data and order must survive save/load.
- The UI must support enable/disable, reorder and remove.
- Each effect needs object-type support tests and export behavior.
- Native data that cannot yet be rendered/edited should be preserved and disclosed, not silently discarded.
- Build a feature crosswalk against actual CS6 UI and genuine native EFLv samples. Do not infer the complete catalog from this short manual excerpt alone.

## PNG and native format references

Follow the W3C PNG specification for standard PNG container rules:
https://www.w3.org/TR/2025/REC-png-3-20250624/

Fireworks-specific container chunks and node-tree semantics must be derived from the repository's format dictionary and genuine sample files. Standard PNG conformance does not by itself define Fireworks metadata.

## Existing FireCraft evidence to reconcile

- docs/features/native-fireworks-interop.md
- docs/planning/NATIVE-FIREWORKS-INTEROP-PLAN-2026-12.md
- docs/planning/NATIVE-FIREWORKS-INTEROP-REFERENCES-2026-12.md
- docs/research/fireworks-png-nodes.md
- docs/research/fw-code-notes.md
- docs/CS6-PARITY.md
- docs/features/gradients.md
- docs/planning/v1-quality-program/

Treat existing receipts as dated evidence tied to their recorded source SHA. Rebuild when source changed.
