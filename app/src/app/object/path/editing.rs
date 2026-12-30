//! Path editing: simplification, splitting, point manipulation.

use super::*;

impl FireCraft {
    pub fn convert_selected_to_path(&mut self) {
        let Some(obj) = self.selected_object() else {
            return;
        };
        let mut override_fill: Option<Option<Color32>> = None;
        let new_kind = match &obj.kind {
            Shape::Rect { .. } | Shape::Ellipse { .. } => {
                let (points, handles) = Self::obj_to_path_with_handles(&obj);
                Shape::Path {
                    points,
                    closed: true,
                    handles,
                }
            }
            Shape::Polygon {
                center,
                radius,
                sides,
                star_inner,
                angle_rad,
            } => Shape::Path {
                points: Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad),
                closed: true,
                handles: vec![],
            },
            Shape::Line { a, b } => Shape::Path {
                points: vec![*a, *b],
                closed: false,
                handles: vec![],
            },
            Shape::Gradient { min, max, from, .. } => {
                let lo = min.min(*max);
                let hi = min.max(*max);
                override_fill = Some(Some(*from));
                Shape::Path {
                    points: vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)],
                    closed: true,
                    handles: vec![],
                }
            }
            Shape::Text { .. } => {
                self.convert_selected_text_to_outlines();
                return;
            }
            Shape::Path { .. } => {
                if obj.smart_shape.is_some() {
                    self.push_undo("Convert Smart Shape to Path");
                    self.with_selected_mut(|o| {
                        o.smart_shape = None;
                    });
                    self.set_tool(Tool::Subselect);
                    self.status = "Converted Smart Shape to editable Vector Path".to_string();
                } else {
                    self.status = "Selection is already an editable Vector Path".to_string();
                }
                return;
            }
            _ => return,
        };
        self.inline_text_edit_obj = None;
        self.push_undo("Convert to Path");
        self.with_selected_mut(|o| {
            o.kind = new_kind;
            if let Some(f) = override_fill {
                o.fill = f;
            }
        });
        self.set_tool(Tool::Subselect);
        self.status = "Converted selection to editable Vector Path (Subselect nodes)".to_string();
    }

    pub fn simplify_selected_path(&mut self) {
        const TOLERANCE: f32 = 0.75;
        let Some(obj) = self.selected_object() else {
            self.status = "Select a path to simplify".to_string();
            return;
        };
        let Shape::Path {
            points,
            closed,
            handles,
        } = &obj.kind
        else {
            self.status = "Convert the selection to a path before simplifying".to_string();
            return;
        };
        let flattened = crate::geometry::flatten_path(points, handles, *closed, TOLERANCE * 0.5);
        let simplified = simplify_polyline(&flattened, *closed, TOLERANCE);
        if simplified == flattened {
            self.status = "Path is already within the simplify tolerance".to_string();
            return;
        }
        self.push_undo("Simplify Path");
        self.with_selected_mut(|obj| {
            if let Shape::Path {
                points, handles, ..
            } = &mut obj.kind
            {
                *points = simplified;
                *handles = vec![];
            }
        });
        self.selected_path_nodes.clear();
        self.status = format!("Simplified path within {TOLERANCE:.2}px tolerance");
    }

    pub fn split_selected_path(&mut self) {
        let Some(first_idx) = self.selected else {
            self.status = "Select a path or vector shape to split".to_string();
            return;
        };
        let Some(orig_obj) = self.selected_object() else {
            return;
        };
        // Case 0A: Composite path with interior holes (e.g. created by Join or Punch) ->
        // split into separate closed Path objects (exterior + each hole contour).
        if matches!(orig_obj.kind, Shape::Path { closed: true, .. })
            && !orig_obj.path_holes.is_empty()
        {
            let holes = orig_obj.path_holes.clone();
            let template = orig_obj.clone();
            self.push_undo("Split Path");
            let layer = self.selected_layer;
            let mut new_indices = vec![first_idx];
            if let Some(objs) = self
                .doc_mut()
                .page_mut()
                .layers
                .get_mut(layer)
                .map(|l| &mut l.objects)
            {
                if let Some(base) = objs.get_mut(first_idx) {
                    base.path_holes.clear();
                    base.path_triangulation_cache =
                        crate::geometry::PathTriangulationCache::default();
                }
                let mut insert_at = first_idx + 1;
                for hole in holes {
                    if hole.len() < 3 {
                        continue;
                    }
                    let mut sub = template.clone();
                    sub.kind = Shape::Path {
                        points: hole,
                        closed: true,
                        handles: vec![],
                    };
                    sub.path_holes.clear();
                    sub.smart_shape = None;
                    sub.name = "Path".to_string();
                    sub.path_triangulation_cache =
                        crate::geometry::PathTriangulationCache::default();
                    objs.insert(insert_at, sub);
                    new_indices.push(insert_at);
                    insert_at += 1;
                }
            }
            self.doc_mut().page_mut().sync_state();
            self.selected_set = new_indices.clone();
            self.selected = new_indices.last().copied();
            self.selected_path_nodes.clear();
            self.status = format!(
                "Split composite path into {} closed paths",
                new_indices.len()
            );
            return;
        }

        // Case 0B: Multi-contour composite Group -> split back into individual objects.
        if let Shape::Group { children } = &orig_obj.kind
            && !children.is_empty()
        {
            let children = children.clone();
            self.push_undo("Split Path");
            let layer = self.selected_layer;
            let mut new_indices = Vec::with_capacity(children.len());
            if let Some(objs) = self
                .doc_mut()
                .page_mut()
                .layers
                .get_mut(layer)
                .map(|l| &mut l.objects)
                && first_idx < objs.len()
            {
                objs.remove(first_idx);
                for (offset, child) in children.into_iter().enumerate() {
                    let idx = first_idx + offset;
                    objs.insert(idx, child);
                    new_indices.push(idx);
                }
            }
            self.doc_mut().page_mut().sync_state();
            self.selected_set = new_indices.clone();
            self.selected = new_indices.last().copied();
            self.selected_path_nodes.clear();
            self.status = format!("Split composite path into {} paths", new_indices.len());
            return;
        }

        let (points, closed, handles) = match &orig_obj.kind {
            Shape::Path {
                points,
                closed,
                handles,
            } => (points.clone(), *closed, handles.clone()),
            Shape::Rect { .. }
            | Shape::Ellipse { .. }
            | Shape::Polygon { .. }
            | Shape::Line { .. }
            | Shape::Gradient { .. } => {
                let (pts, hdls) = Self::obj_to_path_with_handles(&orig_obj);
                let is_closed = !matches!(orig_obj.kind, Shape::Line { .. });
                (pts, is_closed, hdls)
            }
            _ => {
                self.status = "Select a path or vector shape to split".to_string();
                return;
            }
        };
        if points.len() < 3 {
            self.status = "Split Path needs a path with at least 3 anchors".to_string();
            return;
        }
        let mut norm_handles = handles;
        norm_handles.resize(points.len(), PathHandles::default());

        let mut sel_nodes: Vec<usize> = self
            .selected_path_nodes
            .iter()
            .copied()
            .filter(|&i| i < points.len())
            .collect();
        sel_nodes.sort_unstable();
        sel_nodes.dedup();

        // Case 1: Closed path with 1 selected anchor -> open the contour at that anchor.
        if closed && sel_nodes.len() == 1 {
            let k = sel_nodes[0];
            let mut opened_pts = Vec::with_capacity(points.len() + 1);
            let mut opened_hdls = Vec::with_capacity(points.len() + 1);
            opened_pts.extend_from_slice(&points[k..]);
            opened_pts.extend_from_slice(&points[..=k]);
            opened_hdls.extend_from_slice(&norm_handles[k..]);
            opened_hdls.extend_from_slice(&norm_handles[..=k]);
            if let Some(first_h) = opened_hdls.first_mut() {
                first_h.incoming = Vec2::ZERO;
            }
            if let Some(last_h) = opened_hdls.last_mut() {
                last_h.outgoing = Vec2::ZERO;
            }
            self.push_undo("Split Path");
            self.with_selected_mut(|o| {
                o.smart_shape = None;
                o.kind = Shape::Path {
                    points: opened_pts,
                    closed: false,
                    handles: opened_hdls,
                };
                o.path_triangulation_cache = crate::geometry::PathTriangulationCache::default();
            });
            self.selected_path_nodes.clear();
            self.status = format!("Opened closed path at anchor {}", k + 1);
            return;
        }

        // Case 2: Closed path with 2+ selected anchors -> split into the two arcs between them.
        let (first_half, first_handles, second_half, second_handles) =
            if closed && sel_nodes.len() >= 2 {
                let a = sel_nodes[0];
                let b = sel_nodes[1];
                let fh = points[a..=b].to_vec();
                let fhd = norm_handles[a..=b].to_vec();
                let mut sh = points[b..].to_vec();
                sh.extend_from_slice(&points[..=a]);
                let mut shd = norm_handles[b..].to_vec();
                shd.extend_from_slice(&norm_handles[..=a]);
                (fh, fhd, sh, shd)
            } else {
                // Open path (or closed path with no specific node selected): split at selected
                // interior anchor if present, otherwise at the midpoint. For closed paths, keep
                // the closing segment back to `points[0]` so no edge is dropped.
                let split_at = sel_nodes
                    .iter()
                    .copied()
                    .find(|&k| k > 0 && k + 1 < points.len())
                    .unwrap_or(points.len() / 2);
                let mut sh = points[split_at..].to_vec();
                let mut shd = norm_handles[split_at..].to_vec();
                if closed {
                    sh.push(points[0]);
                    shd.push(norm_handles[0]);
                }
                (
                    points[..=split_at].to_vec(),
                    norm_handles[..=split_at].to_vec(),
                    sh,
                    shd,
                )
            };

        self.push_undo("Split Path");
        self.with_selected_mut(|o| {
            o.smart_shape = None;
            o.kind = Shape::Path {
                points: first_half,
                closed: false,
                handles: first_handles,
            };
            o.path_triangulation_cache = crate::geometry::PathTriangulationCache::default();
        });
        let mut second_obj = orig_obj;
        second_obj.smart_shape = None;
        second_obj.kind = Shape::Path {
            points: second_half,
            closed: false,
            handles: second_handles,
        };
        second_obj.path_triangulation_cache = crate::geometry::PathTriangulationCache::default();
        second_obj.name = "Split Path".to_string();
        let second_idx = self.push_object(second_obj);
        self.selected = Some(first_idx);
        self.selected_set = vec![first_idx, second_idx];
        self.selected_path_nodes.clear();
        self.status = "Split path into two contiguous contours".to_string();
    }

    pub fn toggle_selected_path_closed(&mut self) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select a path first".to_string();
            return;
        };
        let Shape::Path { points, closed, .. } = &obj.kind else {
            self.status = "Convert the selection to a path first".to_string();
            return;
        };
        if !closed && points.len() < 3 {
            self.status = "A closed path needs at least three anchors".to_string();
            return;
        }
        self.push_undo("Toggle Path Closure");
        self.with_selected_mut(|obj| {
            if let Shape::Path { closed, .. } = &mut obj.kind {
                *closed = !*closed;
            }
        });
        self.status = if *closed {
            "Opened path contour".to_string()
        } else {
            "Closed path contour".to_string()
        };
    }

    pub fn expand_selected_bounds(&mut self, delta: f32) {
        if let Some((lo, hi)) = self.selected_bounds() {
            self.push_undo("Alter Path Bounds");
            self.set_selected_bounds(lo - Vec2::splat(delta), hi + Vec2::splat(delta));
            self.status = if delta >= 0.0 {
                format!("Expanded path bounds by +{delta:.0}px")
            } else {
                format!("Inset path bounds by {delta:.0}px")
            };
        }
    }

    pub fn reverse_selected_path(&mut self) {
        if !self
            .selected_object()
            .is_some_and(|obj| matches!(obj.kind, Shape::Path { .. }))
        {
            self.convert_selected_to_path();
        }
        if !self
            .selected_object()
            .is_some_and(|obj| matches!(obj.kind, Shape::Path { .. }))
        {
            return;
        }
        self.push_undo("Reverse Path");
        self.with_selected_mut(|obj| {
            if let Shape::Path {
                points, handles, ..
            } = &mut obj.kind
            {
                points.reverse();
                handles.reverse();
                for handle in handles {
                    std::mem::swap(&mut handle.incoming, &mut handle.outgoing);
                }
            }
        });
        self.status = "Reversed path contour direction".to_string();
    }

    pub fn add_points_to_selected_path(&mut self) {
        self.convert_selected_to_path();
        self.push_undo("Add Path Points");
        self.with_selected_mut(|obj| {
            if let Shape::Path {
                points,
                closed,
                handles,
            } = &mut obj.kind
                && points.len() >= 2
                && points.len() < 128
            {
                let original_points = points.clone();
                let mut original_handles = handles.clone();
                original_handles.resize(original_points.len(), PathHandles::default());
                let segment_count = if *closed {
                    original_points.len()
                } else {
                    original_points.len() - 1
                };
                let mut midpoints = Vec::with_capacity(segment_count);

                // Split each cubic at t=0.5 using De Casteljau. This inserts one anchor per
                // existing segment while retaining the exact curve, instead of flattening a
                // curved path into hundreds of accidental anchors.
                for index in 0..segment_count {
                    let next = (index + 1) % original_points.len();
                    let start = original_points[index];
                    let end = original_points[next];
                    let start_control = start + original_handles[index].outgoing;
                    let end_control = end + original_handles[next].incoming;
                    let first = (start + start_control) * 0.5;
                    let middle_controls = (start_control + end_control) * 0.5;
                    let last = (end_control + end) * 0.5;
                    let left_middle = (first + middle_controls) * 0.5;
                    let right_middle = (middle_controls + last) * 0.5;
                    let anchor = (left_middle + right_middle) * 0.5;

                    original_handles[index].outgoing = first - start;
                    original_handles[next].incoming = last - end;
                    midpoints.push((
                        anchor,
                        PathHandles {
                            incoming: left_middle - anchor,
                            outgoing: right_middle - anchor,
                        },
                    ));
                }

                let mut subdivided_points =
                    Vec::with_capacity(original_points.len() + segment_count);
                let mut subdivided_handles = Vec::with_capacity(subdivided_points.capacity());
                for index in 0..segment_count {
                    subdivided_points.push(original_points[index]);
                    subdivided_handles.push(original_handles[index]);
                    let (midpoint, midpoint_handles) = midpoints[index];
                    subdivided_points.push(midpoint);
                    subdivided_handles.push(midpoint_handles);
                }
                if !*closed {
                    subdivided_points.push(*original_points.last().expect("path has anchors"));
                    subdivided_handles.push(*original_handles.last().expect("handles resized"));
                }
                *points = subdivided_points;
                *handles = subdivided_handles;
            }
        });
        self.status = "Subdivided path segments with new anchor points".to_string();
    }

    pub fn delete_point_from_selected_path(&mut self) {
        let Some(obj) = self.selected_subselect_object() else {
            self.status = "Select a path and anchor point first".to_string();
            return;
        };
        let Shape::Path { points, closed, .. } = &obj.kind else {
            self.status = "Convert the selection to a path first".to_string();
            return;
        };
        let mut selected = self.selected_path_nodes.clone();
        selected.retain(|&index| index < points.len());
        selected.sort_unstable();
        selected.dedup();
        if selected.is_empty() {
            self.status = "Click an anchor with Subselection, then choose Delete Point".to_string();
            return;
        }
        let min_points = if *closed { 3 } else { 2 };
        if points.len().saturating_sub(selected.len()) < min_points {
            let path_kind = if *closed {
                "A closed path"
            } else {
                "An open path"
            };
            self.status = format!("{path_kind} needs at least {min_points} anchors");
            return;
        }
        self.push_undo("Delete Path Point");
        self.with_selected_subselect_mut(|obj| {
            if let Shape::Path {
                points, handles, ..
            } = &mut obj.kind
            {
                for index in selected.iter().rev() {
                    points.remove(*index);
                    if *index < handles.len() {
                        handles.remove(*index);
                    }
                }
            }
        });
        self.selected_path_nodes.clear();
        self.status = format!("Deleted {} selected anchor(s)", selected.len());
    }

    /// Makes sure the selection is an editable path (converting auto shapes once)
    /// and returns its anchor count, or `None` with a status message.
    fn editable_path_point_count(&mut self) -> Option<usize> {
        let Some(obj) = self.selected_object() else {
            self.status = "Select a path first".to_string();
            return None;
        };
        if !matches!(obj.kind, Shape::Path { .. }) {
            self.convert_selected_to_path();
        }
        match self.selected_object().map(|o| o.kind) {
            Some(Shape::Path { points, .. }) => Some(points.len()),
            _ => {
                self.status = "The selection has no editable points".to_string();
                None
            }
        }
    }

    pub fn select_all_path_points(&mut self) {
        if let Some(count) = self.editable_path_point_count() {
            self.selected_path_nodes = (0..count).collect();
            self.set_tool(Tool::Subselect);
            self.status = format!("Selected all {count} path point(s)");
        }
    }

    pub fn invert_path_point_selection(&mut self) {
        if let Some(count) = self.editable_path_point_count() {
            self.selected_path_nodes = (0..count)
                .filter(|index| !self.selected_path_nodes.contains(index))
                .collect();
            self.set_tool(Tool::Subselect);
            self.status = format!(
                "Inverted point selection ({} selected)",
                self.selected_path_nodes.len()
            );
        }
    }

    pub fn select_first_path_point(&mut self) {
        if self.editable_path_point_count().is_some() {
            self.selected_path_nodes = vec![0];
            self.set_tool(Tool::Subselect);
            self.status = "Selected the first point on the contour".to_string();
        }
    }

    fn cycle_path_point_selection(&mut self, backwards: bool) {
        let Some(count) = self.editable_path_point_count() else {
            return;
        };
        if count == 0 {
            return;
        }
        let current = self
            .selected_path_nodes
            .iter()
            .copied()
            .min()
            .unwrap_or(if backwards { 0 } else { count - 1 });
        let next = if backwards {
            (current + count - 1) % count
        } else {
            (current + 1) % count
        };
        self.selected_path_nodes = vec![next];
        self.set_tool(Tool::Subselect);
        self.status = format!("Selected point {} of {count}", next + 1);
    }

    pub fn select_previous_path_point(&mut self) {
        self.cycle_path_point_selection(true);
    }

    pub fn select_next_path_point(&mut self) {
        self.cycle_path_point_selection(false);
    }

    /// Zeroes the Bezier handles of the selected anchors, turning them into
    /// sharp corners.
    pub fn convert_selected_path_points_to_corner(&mut self) {
        let selected = self.selected_path_nodes.clone();
        if selected.is_empty() {
            self.status = "Select one or more anchors with Subselection first".to_string();
            return;
        }
        self.push_undo("Convert to Corner Point");
        self.with_selected_subselect_mut(|obj| {
            if let Shape::Path { handles, .. } = &mut obj.kind {
                for &index in &selected {
                    if let Some(handle) = handles.get_mut(index) {
                        handle.incoming = Vec2::ZERO;
                        handle.outgoing = Vec2::ZERO;
                    }
                }
            }
        });
        self.status = format!("Converted {} point(s) to corner", selected.len());
    }

    /// Gives the selected anchors smooth, tangent-aligned handles derived from
    /// their neighbours.
    pub fn convert_selected_path_points_to_smooth(&mut self) {
        let selected = self.selected_path_nodes.clone();
        if selected.is_empty() {
            self.status = "Select one or more anchors with Subselection first".to_string();
            return;
        }
        self.push_undo("Convert to Smooth Point");
        self.with_selected_subselect_mut(|obj| {
            if let Shape::Path {
                points,
                handles,
                closed,
                ..
            } = &mut obj.kind
            {
                let len = points.len();
                for &index in &selected {
                    if index >= len {
                        continue;
                    }
                    let prev = if index > 0 {
                        index - 1
                    } else if *closed {
                        len - 1
                    } else {
                        index
                    };
                    let next = if index + 1 < len {
                        index + 1
                    } else if *closed {
                        0
                    } else {
                        index
                    };
                    let tangent = points[next] - points[prev];
                    let tangent_len = tangent.length();
                    if tangent_len <= f32::EPSILON {
                        continue;
                    }
                    let dir = tangent / tangent_len;
                    let in_len = (points[index] - points[prev]).length() / 3.0;
                    let out_len = (points[next] - points[index]).length() / 3.0;
                    if let Some(handle) = handles.get_mut(index) {
                        handle.incoming = -dir * in_len;
                        handle.outgoing = dir * out_len;
                    }
                }
            }
        });
        self.status = format!("Converted {} point(s) to smooth", selected.len());
    }

    /// Cuts each selected anchor into two corner points on its adjacent edges,
    /// producing a chamfered corner.
    pub fn chamfer_selected_path_points(&mut self, amount: f32) {
        let selected = self.selected_path_nodes.clone();
        if selected.is_empty() {
            self.status = "Select one or more anchors with Subselection first".to_string();
            return;
        }
        self.push_undo("Chamfer Path Points");
        self.with_selected_mut(|obj| {
            if let Shape::Path {
                points,
                handles,
                closed,
            } = &mut obj.kind
            {
                let original_len = points.len();
                let mut targets: Vec<usize> = selected
                    .iter()
                    .copied()
                    .filter(|&index| index < original_len)
                    .collect();
                targets.sort_unstable();
                targets.dedup();
                // Descending order so insertions never invalidate a pending index.
                for &index in targets.iter().rev() {
                    let prev = if index > 0 {
                        Some(index - 1)
                    } else if *closed {
                        Some(original_len - 1)
                    } else {
                        None
                    };
                    let next = if index + 1 < original_len {
                        Some(index + 1)
                    } else if *closed {
                        Some(0)
                    } else {
                        None
                    };
                    let (Some(prev), Some(next)) = (prev, next) else {
                        continue;
                    };
                    let anchor = points[index];
                    let in_dir = points[prev] - anchor;
                    let out_dir = points[next] - anchor;
                    let in_len = in_dir.length();
                    let out_len = out_dir.length();
                    if in_len <= f32::EPSILON || out_len <= f32::EPSILON {
                        continue;
                    }
                    let cut = amount.min(in_len * 0.45).min(out_len * 0.45);
                    if cut < 0.5 {
                        continue;
                    }
                    points[index] = anchor + in_dir / in_len * cut;
                    if let Some(handle) = handles.get_mut(index) {
                        *handle = PathHandles::default();
                    }
                    points.insert(index + 1, anchor + out_dir / out_len * cut);
                    handles.insert(index + 1, PathHandles::default());
                }
            }
        });
        self.status = format!("Chamfered {} point(s)", selected.len());
    }

    /// Appends one segment to the end of the selected open path, continuing in
    /// the direction of its last segment, and selects the new endpoint.
    pub fn extend_selected_path(&mut self) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select an open path first".to_string();
            return;
        };
        match &obj.kind {
            Shape::Path { points, closed, .. } if !*closed && points.len() >= 2 => {}
            Shape::Path { .. } => {
                self.status = "Extend Path needs an open path with at least two points".to_string();
                return;
            }
            _ => {
                self.status = "Convert the selection to a path first".to_string();
                return;
            }
        }
        self.push_undo("Extend Path");
        let mut new_len = 0usize;
        self.with_selected_mut(|obj| {
            if let Shape::Path {
                points, handles, ..
            } = &mut obj.kind
            {
                let Some(&tail) = points.last() else {
                    return;
                };
                let prev = points[points.len().saturating_sub(2)];
                points.push(tail + (tail - prev));
                handles.push(PathHandles::default());
                new_len = points.len();
            }
        });
        if new_len > 0 {
            self.selected_path_nodes = vec![new_len - 1];
            self.set_tool(Tool::Subselect);
            self.status = "Extended path by one segment".to_string();
        }
    }
}
