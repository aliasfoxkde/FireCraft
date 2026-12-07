# ADR 0004: Cubic path handles

- **Status:** Accepted
- **Date:** 2026-11-28
- **Decision owners:** FireCraft maintainers

## Context

The path document model stored only anchor coordinates and a closed flag. Pen pointer-drag was not
dispatched, and canvas painting, hit-testing, raster export, and SVG export all assumed straight
segments. This made the Path tool incapable of creating or retaining cubic curves.

## Decision

Store an incoming and outgoing `Vec2` control vector on each path anchor. These vectors are relative
to their anchor. Old serialized paths with no `handles` field deserialize to an empty vector; every
geometry consumer treats a missing handle as zero, preserving historical sharp segments. New Pen
drag gestures create symmetric controls. Subselection edits one side at a time.

Canvas paint, hit testing, and raster output use a shared adaptive cubic flattener with an explicit
document-space tolerance. SVG preserves cubic geometry as `C` commands. Operations that inherently
consume polygon contours may flatten a curve and should say so in their behavior documentation.
Adding points uses De Casteljau subdivision at `t = 0.5` to preserve the existing curve exactly.

## Consequences

- Path edits remain relative-vector operations, so translation does not require rewriting handles.
- Bounds include control points; nonuniform object resize scales handle x/y components independently.
- Path JSON shape changes add a defaulted field, so old documents remain compatible. Round-trip and
  old-payload tests are required for future serialized model changes.
- Curve quality is governed by flatten tolerance for raster/hit/render consumers; SVG remains
  vector-native.
- The current interaction is not full Fireworks Pen parity: independent handle creation, modifier-
  based coupling, platform acceptance, and curve preservation in every boolean/knife operation
  remain open.
