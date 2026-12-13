# Nested Layer Groups - Implementation Plan

Status: designed, not implemented. Next hill-climb step.
Owner-visible behavior: CS6 sublayers - a layer can contain child layers, shown
indented in the Layers tree with its own disclosure triangle.

## Data model (minimal, backwards compatible)

`app/src/doc/mod.rs`:
```rust
pub struct Layer {
    // existing fields...
    /// Parent layer index for sublayer organization. Flat layer order still
    /// drives paint order; nesting only affects the Layers tree.
    #[serde(default)]
    pub parent: Option<usize>,
}
```
- `Layer::new` / `web_layer` set `parent: None`.
- Old workspace and `.fw.png` payloads load unchanged (serde default).
- Add `pub fn layer_depth(layers: &[Layer], index: usize) -> usize` with a
  cycle guard (depth capped at `layers.len()`).

## Invariants

- `parent` never points to itself or a descendant; `move_layer` and delete must
  preserve that (reparent children to the deleted/removed layer's parent).
- Paint order stays the flat `layers` vector order (no render changes).
- A collapsed group hides its objects *and* its descendant layers.
- Web Layer stays a root.

## UI (`app/src/panels/tabs.rs`)

1. Hoist the group-open id out of the row closure:
   `let open_id = ui.make_persistent_id(("layer_open", li));`
   so ancestors and the row read the same state.
2. At the top of the layers loop:
   - `let depth = crate::doc::layer_depth(&layers, li);`
   - skip when any ancestor's `open_id` state is false.
3. Indent: `ui.add_space(depth as f32 * 10.0)` after the Lock cell, before the
   disclosure triangle (keeps Eye/Lock columns aligned).
4. Add a *New Sublayer* footer action next to "+ Layer":
   `let mut l = Layer::new("Sublayer"); l.parent = Some(app.selected_layer);`
   push it, select it, `push_undo("New Sublayer")`.
5. Drag/drop: dropping a layer onto another row sets `parent = Some(target)`
   when the pointer is horizontally indented past the target's name column,
   otherwise reorders as today.

## Tests

- `layer_depth_counts_nesting_and_stops_on_cycles`
- `deleting_a_parent_reparents_its_children`
- `moving_a_sublayer_updates_parent_indices`
- UI smoke: existing `body_render_tests` render the tree with a child layer.

## Gate

`cargo test --manifest-path app/Cargo.toml` plus
`cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings`.
