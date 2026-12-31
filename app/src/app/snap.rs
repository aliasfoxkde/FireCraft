//! Object-to-object, guide, and canvas-center snapping for interactive drags.

use super::*;

fn snap_temp_id() -> egui::Id {
    egui::Id::unique("firecraft_smart_snap_offset")
}

/// Find the closest snap offset `(delta, target_coord)` within `tol`.
fn closest_axis_snap(sel_coords: &[f32], targets: &[f32], tol: f32) -> Option<(f32, f32)> {
    let mut best: Option<(f32, f32)> = None;
    for &s in sel_coords {
        for &t in targets {
            let diff = t - s;
            if diff.abs() <= tol && best.is_none_or(|(bd, _)| diff.abs() < bd.abs()) {
                best = Some((diff, t));
            }
        }
    }
    best
}

impl FireCraft {
    /// Translate selected objects by the unsnapped pointer delta and then apply
    /// smart snapping (guides, canvas edges/center, object edges/centers first,
    /// then real outline vertices/edge midpoints as a fallback).
    ///
    /// Tracks the previous frame's snap offset keyed by `drag_start` so holding
    /// the pointer stationary inside tolerance stays locked to the target without
    /// frame-over-frame jitter or un-snapping.
    pub(super) fn apply_move_with_smart_snap(
        &mut self,
        drag_start: Vec2,
        drag_current: &mut Vec2,
        doc_pos: Vec2,
        locations: &[(usize, usize)],
    ) {
        let prev_snap: Vec2 = self
            .ctx
            .data(|d| d.get_temp::<(Vec2, Vec2)>(snap_temp_id()))
            .filter(|&(start, _)| (start - drag_start).length_sq() < 1e-4)
            .map_or(Vec2::ZERO, |(_, offset)| offset);
        let raw_delta = doc_pos - *drag_current;
        *drag_current = doc_pos;
        // Undo the prior frame's snap offset before snapping fresh so moving
        // the pointer slightly inside tolerance never fights the snap lock.
        let base_delta = raw_delta - prev_snap;
        if base_delta != Vec2::ZERO {
            let page = self.sessions[self.active_session].doc.page_mut();
            for &(layer, index) in locations {
                if let Some(obj) = page
                    .layers
                    .get_mut(layer)
                    .and_then(|l| l.objects.get_mut(index))
                {
                    obj.translate(base_delta);
                }
            }
            page.sync_state();
        }
        self.smart_guides_lines.clear();
        let mut applied_snap = Vec2::ZERO;
        if self.snap_to_guides || self.snap_to_objects {
            let selected_bounds: Option<(Vec2, Vec2)> = {
                let page = self.sessions[self.active_session].doc.page();
                locations
                    .iter()
                    .filter_map(|&(layer, index)| {
                        page.layers
                            .get(layer)
                            .and_then(|l| l.objects.get(index))
                            .and_then(Obj::bounds)
                    })
                    .fold(None, |bounds, (lo, hi)| {
                        Some(match bounds {
                            Some((current_lo, current_hi)) => {
                                (current_lo.min(lo), current_hi.max(hi))
                            }
                            None => (lo, hi),
                        })
                    })
            };
            if let Some((lo, hi)) = selected_bounds {
                let zoom = self.sessions[self.active_session].doc.zoom.max(0.25);
                let tol = (self.snap_tolerance.max(1.0) / zoom).clamp(1.0, 24.0);
                let page_ref = self.sessions[self.active_session].doc.page();
                let pw = page_ref.width;
                let ph = page_ref.height;
                let mut primary_x: Vec<f32> = Vec::new();
                let mut primary_y: Vec<f32> = Vec::new();
                let mut secondary_x: Vec<f32> = Vec::new();
                let mut secondary_y: Vec<f32> = Vec::new();
                if self.snap_to_canvas_center {
                    primary_x.extend([0.0, pw * 0.5, pw]);
                    primary_y.extend([0.0, ph * 0.5, ph]);
                }
                if self.snap_to_guides {
                    primary_x.extend(page_ref.guides_v.iter().copied());
                    primary_y.extend(page_ref.guides_h.iter().copied());
                }
                if self.snap_to_objects {
                    for (li, l) in page_ref.layers.iter().enumerate() {
                        if !l.visible {
                            continue;
                        }
                        for (oi, other) in l.objects.iter().enumerate() {
                            if locations.contains(&(li, oi)) || !other.visible {
                                continue;
                            }
                            if let Some((oa, ob)) = other.bounds() {
                                primary_x.extend([oa.x, (oa.x + ob.x) * 0.5, ob.x]);
                                primary_y.extend([oa.y, (oa.y + ob.y) * 0.5, ob.y]);
                            }
                            // Real outline vertices and edge midpoints act as secondary
                            // snap targets so interior nodes never hijack an edge snap.
                            let outline = Self::obj_to_polygon_points(other);
                            for (index, point) in outline.iter().enumerate() {
                                secondary_x.push(point.x);
                                secondary_y.push(point.y);
                                if let Some(next) = outline.get((index + 1) % outline.len()) {
                                    secondary_x.push((point.x + next.x) * 0.5);
                                    secondary_y.push((point.y + next.y) * 0.5);
                                }
                            }
                        }
                    }
                }
                let sel_xs = [lo.x, (lo.x + hi.x) * 0.5, hi.x];
                let sel_ys = [lo.y, (lo.y + hi.y) * 0.5, hi.y];
                let best_dx = closest_axis_snap(&sel_xs, &primary_x, tol)
                    .or_else(|| closest_axis_snap(&sel_xs, &secondary_x, tol));
                let best_dy = closest_axis_snap(&sel_ys, &primary_y, tol)
                    .or_else(|| closest_axis_snap(&sel_ys, &secondary_y, tol));
                applied_snap = Vec2::new(
                    best_dx.map_or(0.0, |(d, _)| d),
                    best_dy.map_or(0.0, |(d, _)| d),
                );
                if applied_snap != Vec2::ZERO {
                    let page = self.doc_mut().page_mut();
                    for &(layer, index) in locations {
                        if let Some(obj) = page
                            .layers
                            .get_mut(layer)
                            .and_then(|l| l.objects.get_mut(index))
                        {
                            obj.translate(applied_snap);
                        }
                    }
                    page.sync_state();
                }
                if let Some((_, tx)) = best_dx {
                    self.smart_guides_lines
                        .push((Vec2::new(tx, 0.0), Vec2::new(tx, ph)));
                }
                if let Some((_, ty)) = best_dy {
                    self.smart_guides_lines
                        .push((Vec2::new(0.0, ty), Vec2::new(pw, ty)));
                }
            }
        }
        self.ctx
            .data_mut(|d| d.insert_temp(snap_temp_id(), (drag_start, applied_snap)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_snap_locks_cleanly_to_horizontal_line_without_jitter() {
        let mut app = FireCraft::new(None);
        *app.doc_mut() = Document::new(400.0, 300.0);
        app.snap_to_objects = true;
        app.snap_to_guides = false;
        app.snap_to_grid = false;
        app.snap_to_canvas_center = false;
        app.snap_tolerance = 8.0;

        let page = app.doc_mut().page_mut();
        // Horizontal target line at y = 200.
        page.layers[0].objects.push(Obj::new(
            Shape::Line {
                a: Vec2::new(0.0, 200.0),
                b: Vec2::new(400.0, 200.0),
            },
            None,
            Some(Color32::BLACK),
        ));
        // Multi-vertex flame-like path whose bottom edge starts at y = 180.
        page.layers[0].objects.push(Obj::new(
            Shape::Path {
                points: vec![
                    Vec2::new(100.0, 100.0),
                    Vec2::new(140.0, 130.0),
                    Vec2::new(120.0, 180.0),
                    Vec2::new(80.0, 180.0),
                    Vec2::new(60.0, 130.0),
                ],
                closed: true,
                handles: Vec::new(),
            },
            Some(Color32::RED),
            None,
        ));
        app.select_single(Some(1));
        app.tool = Tool::Select;

        // Drag down by 23px (bottom moves to 203, within 8px of line at y=200).
        app.on_pointer_down(Vec2::new(100.0, 140.0), Vec2::ZERO, false, false, false);
        app.on_pointer_drag(Vec2::new(100.0, 163.0), false);
        let (_, hi1) = app.doc().page().layers[0].objects[1]
            .bounds()
            .expect("bounds after first drag");
        assert!(
            (hi1.y - 200.0).abs() < 0.01,
            "expected bottom edge snapped to y=200, got {}",
            hi1.y
        );

        // Second frame with pointer still at (100, 163): must remain locked on y=200.
        app.on_pointer_drag(Vec2::new(100.0, 163.0), false);
        let (_, hi2) = app.doc().page().layers[0].objects[1]
            .bounds()
            .expect("bounds after second stationary drag");
        assert!(
            (hi2.y - 200.0).abs() < 0.01,
            "expected snap lock to hold on y=200 without jitter, got {}",
            hi2.y
        );

        // Moving 2px further (still within 8px tolerance) stays locked on y=200.
        app.on_pointer_drag(Vec2::new(100.0, 165.0), false);
        let (_, hi3) = app.doc().page().layers[0].objects[1]
            .bounds()
            .expect("bounds after third drag");
        assert!(
            (hi3.y - 200.0).abs() < 0.01,
            "expected snap lock to hold at +5px offset, got {}",
            hi3.y
        );
        app.on_pointer_up(Vec2::new(100.0, 165.0), false);
    }
}
