//! Layer management operations: reordering, duplication, solo, and visibility.
//!
//! These methods handle layer-level operations that affect the document's layer structure.

use crate::app::FireCraft;

impl FireCraft {
    pub fn move_layer(&mut self, from: usize, to: usize) {
        let count = self.doc().page().layers.len();
        if from >= count || to >= count || from == to {
            return;
        }
        self.push_undo("Reorder Layers");
        {
            let page = self.doc_mut().page_mut();
            let layer = page.layers.remove(from);
            page.layers.insert(to, layer);
            // Parent links are indices: remap them through the same permutation.
            let remap = |index: usize| -> usize {
                if index == from {
                    to
                } else if from < to && index > from && index <= to {
                    index - 1
                } else if to < from && index >= to && index < from {
                    index + 1
                } else {
                    index
                }
            };
            for layer in page.layers.iter_mut() {
                layer.parent = layer.parent.map(remap);
            }
            crate::doc::sanitize_layer_parents(&mut page.layers);
            page.sync_state();
        }
        self.doc_mut().dirty = true;
        self.selected_layer = to;
        self.status = format!("Moved layer to position {}", to + 1);
    }

    /// Returns whether the currently selected layer can move up in the Layers stack
    /// (higher z-order, without crossing above a pinned Web Layer).
    pub fn can_move_selected_layer_up(&self) -> bool {
        let layers = &self.doc().page().layers;
        let li = self.selected_layer;
        li + 1 < layers.len() && !layers[li].is_web_layer && !layers[li + 1].is_web_layer
    }

    /// Returns whether the currently selected layer can move down in the Layers stack.
    pub fn can_move_selected_layer_down(&self) -> bool {
        let layers = &self.doc().page().layers;
        let li = self.selected_layer;
        li > 0 && li < layers.len() && !layers[li].is_web_layer && !layers[li - 1].is_web_layer
    }

    /// Move the selected layer one slot higher in the Layers panel (towards front).
    pub fn move_selected_layer_up(&mut self) {
        if self.can_move_selected_layer_up() {
            let li = self.selected_layer;
            self.move_layer(li, li + 1);
        }
    }

    /// Move the selected layer one slot lower in the Layers panel (towards back).
    pub fn move_selected_layer_down(&mut self) {
        if self.can_move_selected_layer_down() {
            let li = self.selected_layer;
            self.move_layer(li, li - 1);
        }
    }

    /// Duplicate the currently selected non-web layer directly above itself.
    pub fn duplicate_selected_layer(&mut self) {
        let li = self.selected_layer;
        let layers = &self.doc().page().layers;
        let Some(orig) = layers.get(li).cloned() else {
            return;
        };
        if orig.is_web_layer {
            self.status = "Web Layer cannot be duplicated".to_string();
            return;
        }
        self.push_undo("Duplicate Layer");
        let mut copy = orig;
        copy.name = format!("{} copy", copy.name);
        let insert_at = li + 1;
        {
            let page = self.doc_mut().page_mut();
            page.layers.insert(insert_at, copy);
            for layer in page.layers.iter_mut() {
                if let Some(parent) = layer.parent
                    && parent >= insert_at
                {
                    layer.parent = Some(parent + 1);
                }
            }
            crate::doc::sanitize_layer_parents(&mut page.layers);
            page.sync_state();
        }
        self.doc_mut().dirty = true;
        self.selected_layer = insert_at;
        self.clear_selection();
        self.status = format!("Duplicated layer at position {}", insert_at + 1);
    }

    /// Hide every other non-web layer so only the active layer is visible.
    pub fn solo_selected_layer(&mut self) {
        let li = self.selected_layer;
        self.push_undo("Solo Layer");
        {
            let page = self.doc_mut().page_mut();
            for (idx, layer) in page.layers.iter_mut().enumerate() {
                if !layer.is_web_layer {
                    layer.visible = idx == li;
                }
            }
            page.sync_state();
        }
        self.doc_mut().dirty = true;
        self.status = "Soloed selected layer".to_string();
    }

    /// Make every layer on the active page visible.
    pub fn show_all_layers(&mut self) {
        self.push_undo("Show All Layers");
        {
            let page = self.doc_mut().page_mut();
            for layer in &mut page.layers {
                layer.visible = true;
            }
            page.sync_state();
        }
        self.doc_mut().dirty = true;
        self.status = "All layers visible".to_string();
    }

    pub fn round_selected_path_points(&mut self, delta_radius: f32) {
        let Some(obj) = self.selected_object() else {
            return;
        };
}
