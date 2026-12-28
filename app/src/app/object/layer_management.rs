//! Layer management: delete, merge, flatten, reparent, and move operations.

use super::*;

impl FireCraft {
    pub fn delete_layer_at(&mut self, index: usize) {
        let count = self.doc().page().layers.len();
        if index >= count || count <= 1 {
            return;
        }
        if self.doc().page().layers[index].is_web_layer {
            self.status = "Web Layer cannot be deleted".to_string();
            return;
        }
        self.push_undo("Delete Layer");
        {
            let page = self.doc_mut().page_mut();
            let inherited = page.layers[index].parent;
            page.layers.remove(index);
            for layer in page.layers.iter_mut() {
                layer.parent = match layer.parent {
                    Some(parent) if parent == index => inherited,
                    Some(parent) if parent > index => Some(parent - 1),
                    other => other,
                };
            }
            crate::doc::sanitize_layer_parents(&mut page.layers);
            page.sync_state();
        }
        self.selected_layer = index.saturating_sub(1);
        self.clear_selection();
        self.doc_mut().dirty = true;
        self.status = "Deleted layer".to_string();
    }

    /// Merges layer `li` into the layer below it (objects keep draw order:
    /// the lower layer's objects first, then the merged layer's on top).
    /// Caller handles undo/status. Returns false when the merge is not valid.
    fn merge_layer_down_at(&mut self, li: usize) -> bool {
        if li == 0 {
            return false;
        }
        let page = self.doc_mut().page_mut();
        if li >= page.layers.len()
            || page.layers[li].is_web_layer
            || page.layers[li - 1].is_web_layer
        {
            return false;
        }
        let target = li - 1;
        let objs = std::mem::take(&mut page.layers[li].objects);
        page.layers[target].objects.extend(objs);
        page.layers.remove(li);
        for layer in page.layers.iter_mut() {
            layer.parent = match layer.parent {
                Some(parent) if parent == li => Some(target),
                Some(parent) if parent > li => Some(parent - 1),
                other => other,
            };
        }
        crate::doc::sanitize_layer_parents(&mut page.layers);
        page.sync_state();
        true
    }

    /// Modify > Merge Down (Ctrl+E): merge the selected layer into the one below.
    pub fn merge_selected_layer_down(&mut self) {
        let li = self.selected_layer;
        if li == 0 {
            self.status = "Merge Down needs a layer above the bottom layer".to_string();
            return;
        }
        self.push_undo("Merge Down");
        if self.merge_layer_down_at(li) {
            self.selected_layer = li - 1;
            self.clear_selection();
            self.doc_mut().dirty = true;
            self.status = "Merged layer down".to_string();
        }
    }

    /// Modify > Flatten Layers (Ctrl+Alt+E): merge every non-web layer into
    /// the bottom non-web layer in one undo step.
    pub fn flatten_all_layers(&mut self) {
        let page = self.doc().page();
        let non_web: Vec<usize> = page
            .layers
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.is_web_layer)
            .map(|(i, _)| i)
            .collect();
        if non_web.len() < 2 {
            self.status = "Flatten Layers needs at least two layers".to_string();
            return;
        }
        self.push_undo("Flatten Layers");
        // Merge top-down so indices below the current one stay valid; skip
        // only the bottom non-web layer itself.
        for &li in non_web.iter().rev().take(non_web.len() - 1) {
            // Each layer merges into the next non-web layer below it; the
            // repeated merge_layer_down_at walks objects to the bottom.
            let mut cur = li;
            while cur > non_web[0] && self.merge_layer_down_at(cur) {
                cur -= 1;
                if self
                    .doc()
                    .page()
                    .layers
                    .get(cur)
                    .is_none_or(|l| l.is_web_layer)
                {
                    break;
                }
            }
        }
        self.selected_layer = 0;
        self.clear_selection();
        self.doc_mut().dirty = true;
        self.status = "Layers flattened".to_string();
    }

    /// Text > Reverse Direction: reverses the selected path's node order
    /// (handles swap in/out), or reverses a text object's on-path points.
    pub fn reverse_selected_direction(&mut self) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select a path or attached text to reverse".to_string();
            return;
        };
        let on_path = obj
            .effects
            .iter()
            .any(|e| matches!(e, LiveEffect::TextOnPath { .. }));
        let is_path = matches!(obj.kind, Shape::Path { .. });
        if !on_path && !is_path {
            self.status = "Select a path or attached text to reverse".to_string();
            return;
        }
        self.push_undo("Reverse Direction");
        self.with_selected_mut(|obj| {
            if on_path {
                for eff in obj.effects.iter_mut() {
                    if let LiveEffect::TextOnPath { points, .. } = eff {
                        points.reverse();
                    }
                }
            }
            if let Shape::Path {
                points, handles, ..
            } = &mut obj.kind
            {
                points.reverse();
                handles.reverse();
                for h in handles.iter_mut() {
                    std::mem::swap(&mut h.incoming, &mut h.outgoing);
                }
            }
        });
        self.status = "Direction reversed".to_string();
        self.doc_mut().dirty = true;
    }

    /// Modify > Convert Path to Marquee: turns the selected path into a
    /// bitmap selection on the first bitmap object of its layer. Closed
    /// paths fill their interior; open paths select a 1px stroke band.
    pub fn convert_selected_path_to_marquee(&mut self) {
        let layer = self.selected_layer;
        let Some(obj) = self.selected_object() else {
            self.status = "Select a vector path to convert to a marquee".to_string();
            return;
        };
        let Shape::Path {
            points,
            handles,
            closed,
        } = &obj.kind
        else {
            self.status = "Select a vector path to convert to a marquee".to_string();
            return;
        };
        if points.len() < 2 {
            self.status = "Path needs at least two points".to_string();
            return;
        }
        let flat = crate::geometry::flatten_path(points, handles, *closed, 0.5);
        if flat.len() < 2 {
            self.status = "Path has no outline".to_string();
            return;
        }
        let bmp_idx = self.doc().page().layers.get(layer).and_then(|l| {
            l.objects
                .iter()
                .position(|o| matches!(o.kind, Shape::Bitmap { .. }))
        });
        let Some(bmp_idx) = bmp_idx else {
            self.status =
                "No bitmap object on this layer to hold the marquee selection".to_string();
            return;
        };
        let (bmin, bsize, ps) = {
            let o = &self.doc().page().layers[layer].objects[bmp_idx];
            let Shape::Bitmap {
                at,
                size,
                pixel_size,
                ..
            } = &o.kind
            else {
                return;
            };
            (*at, *size, *pixel_size)
        };
        let pw = (ps.x.round() as usize).max(1);
        let ph = (ps.y.round() as usize).max(1);
        let scale = Vec2::new(
            bsize.x / (pw as f32).max(1.0),
            bsize.y / (ph as f32).max(1.0),
        );
        let inside = |pt: Vec2| -> bool {
            if *closed {
                // Ray-cast point-in-polygon over the flattened outline.
                let mut inside = false;
                let mut j = flat.len() - 1;
                for i in 0..flat.len() {
                    let (a, b) = (flat[i], flat[j]);
                    if (a.y > pt.y) != (b.y > pt.y)
                        && pt.x < (b.x - a.x) * (pt.y - a.y) / (b.y - a.y) + a.x
                    {
                        inside = !inside;
                    }
                    j = i;
                }
                inside
            } else {
                // Open path: nearest-segment distance within one pixel.
                flat.windows(2)
                    .any(|seg| point_segment_distance(pt, seg[0], seg[1]) <= scale.x.max(scale.y))
            }
        };
        let mut mask = vec![false; pw * ph];
        for y in 0..ph {
            for x in 0..pw {
                let pt = bmin + Vec2::new((x as f32 + 0.5) * scale.x, (y as f32 + 0.5) * scale.y);
                mask[y * pw + x] = inside(pt);
            }
        }
        if !mask.iter().any(|m| *m) {
            self.status = "Path produced an empty marquee".to_string();
            return;
        }
        let lo = flat
            .iter()
            .copied()
            .reduce(|a, b| a.min(b))
            .unwrap_or(Vec2::ZERO);
        let hi = flat
            .iter()
            .copied()
            .reduce(|a, b| a.max(b))
            .unwrap_or(Vec2::ZERO);
        self.bitmap_selection = Some(BitmapSelection {
            layer,
            object: bmp_idx,
            width: pw,
            height: ph,
            mask,
            outline: BitmapSelectionOutline::PixelBounds { min: lo, max: hi },
        });
        self.status = "Path converted to marquee selection".to_string();
        self.doc_mut().dirty = true;
    }

    /// Select > Border Marquee: shrink the bitmap selection to a 2px band
    /// just inside its current edge (mask AND NOT erode(mask, 2)).
    pub fn border_selected_bitmap_selection(&mut self) {
        let Some(sel) = self.bitmap_selection.as_mut() else {
            self.status = "Make a bitmap selection first (Marquee tool)".to_string();
            return;
        };
        let (w, h, mask) = (sel.width, sel.height, sel.mask.clone());
        let eroded = dilate_mask(&mask, w, h, false, 2);
        for (m, e) in sel.mask.iter_mut().zip(eroded.iter()) {
            *m = *m && !*e;
        }
        if !sel.mask.iter().any(|m| *m) {
            self.status = "Border marquee consumed the whole selection".to_string();
        } else {
            self.status = "Bitmap selection bordered (2 px inside edge)".to_string();
        }
    }

    /// Select > Smooth Marquee: two 3x3 box-blur passes over the mask,
    /// thresholded at 50% so jagged marching-ants edges soften.
    pub fn smooth_selected_bitmap_selection(&mut self) {
        let Some(sel) = self.bitmap_selection.as_mut() else {
            self.status = "Make a bitmap selection first (Marquee tool)".to_string();
            return;
        };
        let (w, h) = (sel.width, sel.height);
        let mut cur: Vec<f32> = sel
            .mask
            .iter()
            .map(|m| if *m { 1.0 } else { 0.0 })
            .collect();
        for _ in 0..2 {
            let src = cur.clone();
            for y in 0..h as i32 {
                for x in 0..w as i32 {
                    let mut sum = 0.0f32;
                    let mut n = 0.0f32;
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            let (nx, ny) = (x + dx, y + dy);
                            if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                                sum += src[ny as usize * w + nx as usize];
                                n += 1.0;
                            }
                        }
                    }
                    cur[y as usize * w + x as usize] = sum / n.max(1.0);
                }
            }
        }
        for (m, v) in sel.mask.iter_mut().zip(cur.iter()) {
            *m = *v >= 0.5;
        }
        self.status = "Bitmap selection smoothed".to_string();
    }

    /// Window > Duplicate Window: opens a copy of the current document in a
    /// new tab (edits after this point are independent).
    pub fn duplicate_window(&mut self) {
        let id = self.allocate_session_id();
        let mut doc = self.doc().clone();
        doc.name = self.next_untitled_document_name();
        self.sessions
            .push(crate::session::DocumentSession::new(id, doc));
        self.active_session = self.sessions.len() - 1;
        self.status = format!("Duplicated window: {}", self.doc().name);
    }

    /// Window > Cascade: staggers floating panel groups diagonally.
    pub fn cascade_floating_panels(&mut self) {
        let mut i = 0usize;
        for group in self.panel_groups.iter_mut() {
            if group.zone == DockZone::Floating {
                group.floating_pos =
                    egui::pos2(120.0 + (i as f32) * 36.0, 90.0 + (i as f32) * 36.0);
                i += 1;
            }
        }
        self.status = if i == 0 {
            "No floating panels to cascade (drag a tab out of the dock first)".to_string()
        } else {
            format!("Cascaded {i} floating panel(s)")
        };
    }

    /// File > Save As Template: keeps a session copy of the current document
    /// in the New from Template submenu.
    pub fn save_current_as_template(&mut self) {
        let name = self
            .doc()
            .name
            .trim_end_matches(".fw.png")
            .trim_end_matches(".png")
            .to_string();
        let name = if name.is_empty() {
            "My Template".to_string()
        } else {
            name
        };
        let doc = self.doc().clone();
        self.user_templates.retain(|(n, _)| n != &name);
        self.user_templates.push((name.clone(), doc));
        self.status = format!("Saved '{name}' as a template (this session)");
    }

    /// Opens a user template saved this session in a new tab.
    pub fn open_user_template(&mut self, idx: usize) {
        let Some((name, mut doc)) = self.user_templates.get(idx).cloned() else {
            return;
        };
        doc.name = self.next_untitled_document_name();
        let id = self.allocate_session_id();
        self.sessions
            .push(crate::session::DocumentSession::new(id, doc));
        self.active_session = self.sessions.len() - 1;
        self.status = format!("Opened template '{name}' as {}", self.doc().name);
    }

    /// Text > Orientation submenu: 0 rotate around path, 1 vertical,
    /// 2 skew vertical, 3 skew horizontal (see text_on_path::paint_text_on_path).
    pub fn set_text_path_orientation(&mut self, orientation: u8) {
        let has = self.selected_object().is_some_and(|obj| {
            obj.effects
                .iter()
                .any(|e| matches!(e, LiveEffect::TextOnPath { .. }))
        });
        if !has {
            self.status = "Select attached text to set orientation".to_string();
            return;
        }
        self.push_undo("Text Path Orientation");
        self.with_selected_mut(|obj| {
            for eff in obj.effects.iter_mut() {
                if let LiveEffect::TextOnPath { orientation: o, .. } = eff {
                    *o = orientation;
                }
            }
        });
        self.doc_mut().dirty = true;
        self.status = format!("Text orientation: {}", text_orientation_label(orientation));
    }

    /// Hides every selected object (CS6 View > Hide Selection).
    pub fn hide_selected_objects(&mut self) {
        if self.selected.is_none() && self.selected_set.is_empty() {
            self.status = "Select an object to hide".to_string();
            return;
        }
        self.push_undo("Hide Selection");
        self.with_selection_mut(|obj| obj.visible = false);
        self.doc_mut().page_mut().sync_state();
        self.doc_mut().dirty = true;
        self.status = "Hid selection".to_string();
    }

    /// Makes every object and layer visible again (CS6 View > Show All).
    pub fn show_all_objects(&mut self) {
        self.push_undo("Show All");
        for layer in self.doc_mut().page_mut().layers.iter_mut() {
            layer.visible = true;
            for obj in layer.objects.iter_mut() {
                obj.visible = true;
            }
        }
        self.doc_mut().page_mut().sync_state();
        self.doc_mut().dirty = true;
        self.status = "Showing all objects and layers".to_string();
    }

    /// Nests `child` under `parent`, refusing cycles (a layer cannot become a
    /// descendant of itself) and recording one undo entry.
    pub fn set_layer_parent(&mut self, child: usize, parent: usize) {
        let count = self.doc().page().layers.len();
        if child >= count || parent >= count || child == parent {
            return;
        }
        let mut current = Some(parent);
        let mut guard = 0usize;
        while let Some(index) = current {
            if index == child {
                self.status = "Cannot nest a layer inside its own sublayer".to_string();
                return;
            }
            if guard > count {
                break;
            }
            current = self.doc().page().layers[index].parent;
            guard += 1;
        }
        self.push_undo("Nest Layer");
        if let Some(layer) = self.doc_mut().page_mut().layers.get_mut(child) {
            layer.parent = Some(parent);
        }
        self.doc_mut().page_mut().sync_state();
        self.doc_mut().dirty = true;
        self.selected_layer = child;
        self.status = "Nested layer".to_string();
    }

    /// Moves an object inside a layer to another index in one undoable step.
    pub fn move_object(&mut self, layer: usize, from: usize, to: usize) {
        let count = self
            .doc()
            .page()
            .layers
            .get(layer)
            .map(|l| l.objects.len())
            .unwrap_or(0);
        if from >= count || to >= count || from == to {
            return;
        }
        self.push_undo("Reorder Objects");
        if let Some(l) = self.doc_mut().page_mut().layers.get_mut(layer) {
            let obj = l.objects.remove(from);
            l.objects.insert(to, obj);
        }
        self.doc_mut().page_mut().sync_state();
        self.doc_mut().dirty = true;
        self.selected_layer = layer;
        self.selected = Some(to);
        self.selected_set.clear();
        self.status = format!("Moved object to position {}", to + 1);
    }
}
