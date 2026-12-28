# Sprite & Character Sheet Creator

**ROADMAP PREVIEW · NOT IMPLEMENTED**

## Purpose and MVP

Generate game-ready sprite sheets from FireCraft pages, animation states or selected layers.

- Choose source frames, order and names.
- Configure cell size, transparent padding, trim-to-content, extrusion and per-frame pivot/origin.
- Preview deterministic grid or shelf/bin atlas packing and frame bounds.
- Preview animation with frame rate, loop mode and frame stepping.
- Export PNG atlas files plus versioned JSON metadata (frame rectangle, source ID, duration, pivot and pack settings).
- Include common engine presets while keeping the base metadata schema documented.

## Deferred

AI generation, skeletal/bone animation, inverse kinematics and every engine-specific metadata format.

## Architecture and acceptance

Reuse the existing page/state/layer render path and leave the source document untouched. Packing must be deterministic. Test frame completeness/order, trim/padding/pivot parity between preview and metadata, transparency/alpha edges, large atlas limits and native/WASM parity.
