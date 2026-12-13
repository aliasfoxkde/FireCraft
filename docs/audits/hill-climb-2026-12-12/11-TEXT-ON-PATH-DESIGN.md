# Text on Path - Implementation Design

Status: designed, not implemented. Source: `app/src/canvas.rs` text rendering,
`app/src/doc/shapes.rs` (`Shape::Text`), `app/src/panels/properties.rs`.

## Hard constraint

egui/epaint text shapes are axis-aligned: `painter.text(...)` / `TextShape`
cannot rotate a glyph. Faithful text-on-path therefore needs per-glyph meshes
rotated along the path tangent.

## Rendering approach (no new dependencies)

`egui::Context::tessellate(Vec<ClippedShape>, pixels_per_point)` is public, so:

1. For each glyph, build a one-character galley with the object's font id.
2. Wrap it in `epaint::TextShape` and tessellate it with the painter's clip rect.
3. For every produced `Primitive::Mesh`, rotate each vertex around the glyph
   origin by the path tangent angle, then `painter.add(Shape::mesh(mesh))`.

Pure helper to unit-test: `fn glyph_placements(polyline, advances) ->
Vec<(Pos2, f32)>` (position + tangent angle per glyph), clamped to the path
length, with per-glyph advance from the galley.

## Data model

- Add `text_path: Option<Vec<Vec2>>` (the attached path polyline) to
  `Shape::Text` with `#[serde(default)]`, or to `Obj` if we want to avoid
  touching every `Shape::Text` constructor.
- Keep the source path object untouched; the attachment is a snapshot so
  moving the text does not drag the path.
- `.fw.png` round-trip: serde default keeps old files readable.

## Commands and UI

- `Text > Attach to Path` (enabled when a text object and a path are selected).
- `Text > Detach from Path`.
- Properties: offset along path, start angle, baseline offset, reverse toggle.
- MCP catalog: `text.attachToPath`, `text.detachFromPath`.

## Test plan

- Unit: `glyph_placements` distributes advances along a straight line and a
  90-degree corner (angles 0 and pi/2), clamps at the path end, handles an empty
  path.
- Round-trip: attach -> save `.fw.png` -> reopen keeps the attachment.
- Render smoke: the body/canvas harness paints an attached text object without
  panicking.
- Gate: `cargo test --manifest-path app/Cargo.toml` + clippy `-D warnings`.

## Why this is staged

It touches the document model, canvas rendering, properties UI, menus, MCP and
format serialization at once; landing it in phases (helper + tests, then model,
then UI) keeps every step compiling and testable.
