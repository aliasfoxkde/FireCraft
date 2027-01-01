//! Edit operations: delete, duplicate, group, clone, nudge.

use super::*;

impl FireCraft {
    pub fn replay_last_action(&mut self) {
        if self.selected.is_some() {
            self.duplicate_selected();
            if let Some(eff) = self.last_effect.clone() {
                self.add_live_effect(eff);
            }
            self.status = "Replayed step on selection".to_string();
        } else {
            self.status = "Select an object to replay step".to_string();
        }
    }

    /// Delete the selected object rows, even when a bitmap marquee is active.
    /// Used by the Layers context menu's explicit "Delete Object" command.
    pub fn delete_selected_object(&mut self) {
        self.bitmap_selection = None;
        self.selected_group_path.clear();
        self.delete_selected();
    }

    pub fn delete_selected(&mut self) {
        // When Subselection has path nodes selected, delete those nodes instead of the whole object
        if !self.selected_path_nodes.is_empty()
            && let Some(obj) = self.selected_subselect_object()
            && matches!(&obj.kind, Shape::Path { .. } | Shape::Line { .. })
        {
            self.delete_selected_path_nodes();
            return;
        }
        if self.bitmap_selection.is_some() {
            if self.clear_bitmap_selection_pixels("Delete Pixels") {
                self.status = "Deleted selected pixels".to_string();
            } else {
                self.status = "Nothing to delete inside marquee selection".to_string();
            }
            return;
        }
        // When Subselection targets a child inside a Group, delete only that child
        // instead of destroying the entire parent group.
        if let Some(top_idx) = self.selected
            && !self.selected_group_path.is_empty()
            && self.selected_set.len() <= 1
            && self.selected_extra_layers.is_empty()
        {
            let path = self.selected_group_path.clone();
            let layer = self.selected_layer;
            self.push_undo("Delete Group Member");
            fn remove_group_child(obj: &mut Obj, path: &[usize]) -> bool {
                let Some((&idx, rest)) = path.split_first() else {
                    return false;
                };
                let Shape::Group { children } = &mut obj.kind else {
                    return false;
                };
                if idx >= children.len() {
                    return false;
                }
                if rest.is_empty() {
                    children.remove(idx);
                    true
                } else {
                    remove_group_child(&mut children[idx], rest)
                }
            }
            let (removed, top_emptied) = {
                let page = self.doc_mut().page_mut();
                let mut removed = false;
                let mut top_emptied = false;
                if let Some(top_obj) = page
                    .layers
                    .get_mut(layer)
                    .and_then(|l| l.objects.get_mut(top_idx))
                {
                    removed = remove_group_child(top_obj, &path);
                    top_emptied =
                        matches!(&top_obj.kind, Shape::Group { children } if children.is_empty());
                }
                if removed {
                    if top_emptied
                        && let Some(l) = page.layers.get_mut(layer)
                        && top_idx < l.objects.len()
                    {
                        l.objects.remove(top_idx);
                    }
                    page.sync_state();
                }
                (removed, top_emptied)
            };
            if removed {
                if top_emptied {
                    self.clear_selection();
                } else {
                    self.selected_group_path.clear();
                    self.selected_path_nodes.clear();
                }
                self.textures.clear();
                self.status = "Deleted object inside group".to_string();
                return;
            }
            self.discard_gesture_snapshot();
        }
        let mut indices = self.selected_set.clone();
        if let Some(s) = self.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        if indices.is_empty() && self.selected_extra_layers.is_empty() {
            return;
        }
        self.push_undo("Delete");
        indices.sort_unstable();
        indices.dedup();
        let layer = self.selected_layer;
        let mut removed = 0usize;
        let extra = self.selected_extra_layers.clone();
        let page = self.doc_mut().page_mut();
        if layer < page.layers.len() {
            for &idx in indices.iter().rev() {
                if idx < page.layers[layer].objects.len() {
                    page.layers[layer].objects.remove(idx);
                    removed += 1;
                }
            }
        }
        let mut by_layer: std::collections::BTreeMap<usize, Vec<usize>> =
            std::collections::BTreeMap::new();
        for (li, oi) in extra {
            if li != layer {
                by_layer.entry(li).or_default().push(oi);
            }
        }
        for (li, mut ois) in by_layer {
            ois.sort_unstable();
            ois.dedup();
            if li < page.layers.len() {
                for oi in ois.into_iter().rev() {
                    if oi < page.layers[li].objects.len() {
                        page.layers[li].objects.remove(oi);
                        removed += 1;
                    }
                }
            }
        }
        page.sync_state();
        self.clear_selection();
        self.textures.clear();
        self.status = format!("Deleted {removed} object(s)");
    }

    pub fn duplicate_selected(&mut self) {
        let locations = self.selected_object_locations();
        let copies: Vec<(usize, Obj)> = locations
            .iter()
            .filter_map(|&(layer, index)| {
                self.doc()
                    .page()
                    .layers
                    .get(layer)
                    .and_then(|l| l.objects.get(index))
                    .cloned()
                    .map(|object| (layer, object))
            })
            .collect();
        if copies.is_empty() {
            return;
        }

        self.push_undo("Duplicate");
        let new_locations = {
            let page = self.doc_mut().page_mut();
            let mut created = Vec::with_capacity(copies.len());
            for (layer_index, mut copy) in copies {
                copy.translate(Vec2::new(14.0, 14.0));
                if let Some(layer) = page.layers.get_mut(layer_index) {
                    layer.objects.push(copy);
                    created.push((layer_index, layer.objects.len() - 1));
                }
            }
            page.sync_state();
            created
        };

        let mut primary_layer = self.selected_layer;
        if !new_locations
            .iter()
            .any(|(layer, _)| *layer == primary_layer)
            && let Some((layer, _)) = new_locations.first()
        {
            primary_layer = *layer;
            self.selected_layer = primary_layer;
        }
        let primary_indices: Vec<usize> = new_locations
            .iter()
            .filter_map(|(layer, index)| (*layer == primary_layer).then_some(*index))
            .collect();
        self.selected = primary_indices.last().copied();
        self.selected_set = primary_indices;
        self.selected_extra_layers = new_locations
            .into_iter()
            .filter(|(layer, _)| *layer != primary_layer)
            .collect();
        self.clear_nested_selection();
        self.bitmap_selection = None;
        self.status = format!("Duplicated {} object(s)", locations.len());
    }

    pub fn group_selected(&mut self) {
        let mut indices = self.selected_set.clone();
        if let Some(s) = self.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        indices.sort_unstable();
        indices.dedup();
        if indices.len() < 2 {
            self.status = "Select 2 or more objects (Shift-click or Marquee) to Group".to_string();
            return;
        }
        self.push_undo("Group");
        let layer = self.selected_layer;
        let page = self.doc_mut().page_mut();
        let Some(objs) = page.layers.get_mut(layer).map(|l| &mut l.objects) else {
            return;
        };
        let mut children = Vec::new();
        for &idx in &indices {
            if let Some(o) = objs.get(idx) {
                children.push(o.clone());
            }
        }
        for &idx in indices.iter().rev() {
            if idx < objs.len() {
                objs.remove(idx);
            }
        }
        let grp = Obj::new(Shape::Group { children }, None, None);
        objs.push(grp);
        let new_idx = objs.len() - 1;
        page.sync_state();
        self.select_single(Some(new_idx));
        self.status = format!("Grouped {} objects", indices.len());
    }

    pub fn ungroup_selected(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        let layer = self.selected_layer;
        let Some(children) = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(index))
            .and_then(|o| match &o.kind {
                Shape::Group { children } => Some(children.clone()),
                _ => None,
            })
        else {
            self.status = "Selected object is not a Group".to_string();
            return;
        };
        self.push_undo("Ungroup");
        let page = self.doc_mut().page_mut();
        let objs = &mut page.layers[layer].objects;
        objs.remove(index);
        let mut new_set = Vec::new();
        let count = children.len();
        for ch in children {
            objs.push(ch);
            new_set.push(objs.len() - 1);
        }
        page.sync_state();
        self.selected = new_set.last().copied();
        self.selected_set = new_set;
        self.selected_group_path.clear();
        self.selected_path_nodes.clear();
        self.status = format!("Ungrouped into {count} objects");
    }

    pub fn clone_selected(&mut self) {
        if let Some(index) = self.selected {
            self.push_undo("Clone");
            let layer = self.selected_layer;
            let page = self.doc_mut().page_mut();
            if layer < page.layers.len() && index < page.layers[layer].objects.len() {
                let copy = page.layers[layer].objects[index].clone();
                page.layers[layer].objects.push(copy);
                let new_idx = page.layers[layer].objects.len() - 1;
                page.sync_state();
                self.selected = Some(new_idx);
                self.status = "Cloned object in place".to_string();
            }
        }
    }

    fn delete_selected_path_nodes(&mut self) {
        let Some(top_idx) = self.selected else {
            return;
        };
        let path = self.selected_group_path.clone();
        let layer = self.selected_layer;

        // Navigate to the target object (currently only top-level or single-level group children)
        let mut current_idx = top_idx;
        for &child_idx in &path {
            let page = self.doc().page();
            let Some(obj) = page
                .layers
                .get(layer)
                .and_then(|l| l.objects.get(current_idx))
            else {
                self.status = "Cannot delete path nodes from nested group children yet".to_string();
                return;
            };
            let Shape::Group { children } = &obj.kind else {
                self.status = "Cannot delete path nodes from nested group children yet".to_string();
                return;
            };
            if child_idx >= children.len() {
                self.status = "Cannot delete path nodes from nested group children yet".to_string();
                return;
            }
            current_idx = child_idx;
        }

        self.push_undo("Delete Path Node");
        let mut deleted_count = 0usize;

        // Clone selected_path_nodes before mutable borrow
        let mut sorted_nodes = self.selected_path_nodes.clone();
        sorted_nodes.sort_unstable();
        sorted_nodes.dedup();

        {
            let page = self.doc_mut().page_mut();
            let Some(obj) = page
                .layers
                .get_mut(layer)
                .and_then(|l| l.objects.get_mut(current_idx))
            else {
                return;
            };

            match &mut obj.kind {
                Shape::Path {
                    points,
                    closed,
                    handles,
                } => {
                    if points.len() < 3 {
                        self.status =
                            "Cannot delete nodes: Path needs at least 3 points".to_string();
                        return;
                    }

                    // Clone to avoid borrow conflict
                    let mut new_points = points.clone();
                    let mut new_handles = handles.clone();

                    // Remove nodes in reverse order to avoid index shifting
                    for &node_idx in sorted_nodes.iter().rev() {
                        if node_idx < new_points.len() {
                            new_points.remove(node_idx);
                            if node_idx < new_handles.len() {
                                new_handles.remove(node_idx);
                            }
                            deleted_count += 1;
                        }
                    }

                    // Guard: closed paths need at least 3 points after deletion
                    if *closed && new_points.len() < 3 {
                        self.status =
                            "Cannot delete nodes: closed Path needs at least 3 points".to_string();
                        return;
                    }

                    *points = new_points;
                    *handles = new_handles;
                }
                Shape::Line { .. } => {
                    self.status = "Cannot delete nodes from a Line object".to_string();
                    return;
                }
                _ => {
                    self.status = "Selected object is not a Path or Line".to_string();
                    return;
                }
            }
        }

        self.selected_path_nodes.clear();
        self.status = format!("Deleted {} path node(s)", deleted_count);
    }
}
