# T28-01 — Missing CS6 canvas tools: Skew, Distort, PolygonalMarquee, Smudge

**Status:** Open · **Found:** 2026-12-12 hill-climb checklist code audit
(`docs/planning/v1-quality-program/UI-FEATURE-AND-TASTE-CHECKLIST.md` §6)

## Finding

The `Tool` enum (`app/src/app.rs:122`) exposes 37 tools. Cross-checked against
the CS6 tool inventory the checklist enumerates, four are absent with **no
implementation anywhere in `app/src`** (verified by case-insensitive grep for
`skew`, `distort`, `smudge`, `polygonal` across `app/src/**/*.rs`):

| Tool | Family | CS6 behavior expected |
|---|---|---|
| `Skew` | Select | shear selected objects along one axis |
| `Distort` | Select | free corner drag of selected objects |
| `PolygonalMarquee` | Bitmap | straight-segment lasso selection |
| `Smudge` | Bitmap | drag smears pixels along the stroke |

The remaining inventory is complete: Vector (`Line`, `Path`/Pen,
`Rectangle`, `RoundedRect`, `Ellipse`, `Polygon`, `Star`, `Text`, `Freeform`,
`Knife`), Web (`Slice`, `Hotspot`, `show_slices` toggle at `menus.rs:1057`),
Colors & View (`Picker`, `Fill`, `Gradient`, `Hand`, `Zoom`), and the rest of
the Select/Bitmap families.

## Scope

One tool per focused commit: enum variant + tool-rail glyph + canvas gesture
handler + harness regression test. `Skew`/`Distort` reuse the existing
transform-handle machinery from `Scale`; `PolygonalMarquee` reuses the
marquee hit path with segment accumulation; `Smudge` reuses the bitmap pixel
path from `Brush` with a displacement kernel.

## Stopping condition

All four tools selectable, functional under the gesture lifecycle (ADR-0135:
Begin/Preview/Commit/Cancel, one undo step), covered by harness tests, and the
checklist §6 Select/Bitmap rows checked off.