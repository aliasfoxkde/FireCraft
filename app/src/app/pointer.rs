//! Pointer-driven selection and path-node gesture behavior.

use super::*;

impl FireCraft {
    /// Selects the object under `pos` when nothing is selected, so transform
    /// tools work on the first click like CS6.
    pub(super) fn ensure_selection_at(&mut self, pos: Vec2) -> bool {
        if self.selected.is_some() || !self.selected_set.is_empty() {
            return true;
        }
        if let Some((layer, index)) = canvas::hit_test(self, pos) {
            self.selected_layer = layer;
            self.select_single(Some(index));
            true
        } else {
            false
        }
    }

    pub(super) fn selected_path_node_at_for_pointer(
        &self,
        pos: Vec2,
        touch: bool,
    ) -> Option<usize> {
        let obj = self.selected_subselect_object()?;
        let points = match &obj.kind {
            Shape::Path { points, .. } => points.clone(),
            Shape::Line { a, b } => vec![*a, *b],
            _ => return None,
        };
        let tolerance = (if touch { 20.0 } else { 14.0 }) / self.doc().zoom.max(0.1);
        points
            .iter()
            .enumerate()
            .filter(|(_, point)| (**point - pos).length() <= tolerance)
            .min_by(|(_, left), (_, right)| {
                (**left - pos)
                    .length_sq()
                    .total_cmp(&(**right - pos).length_sq())
            })
            .map(|(index, _)| index)
    }

    pub(super) fn begin_path_node_drag(&mut self, node_idx: usize, doc_pos: Vec2, shift: bool) {
        if shift {
            if let Some(position) = self
                .selected_path_nodes
                .iter()
                .position(|&selected| selected == node_idx)
            {
                self.selected_path_nodes.remove(position);
                self.status = format!("Deselected anchor {}", node_idx + 1);
                return;
            }
            self.selected_path_nodes.push(node_idx);
        } else if !self.selected_path_nodes.contains(&node_idx) {
            self.selected_path_nodes.clear();
            self.selected_path_nodes.push(node_idx);
        }
        self.push_undo("Move Path Node");
        self.drag = Some(Drag {
            kind: DragKind::MoveNode(node_idx),
            start: doc_pos,
            current: doc_pos,
            orig_bounds: None,
            path: vec![],
        });
    }
}
