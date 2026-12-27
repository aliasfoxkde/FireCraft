//! Path editing methods: point manipulation, subdivision, and path operations.

use super::*;

impl FireCraft {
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
