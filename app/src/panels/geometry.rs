//! Pure panel geometry: group heights, magnetic snapping and stack placement.
//!
//! No widget state and no `&mut` access — the dock code passes plain rectangles in and gets
//! plain rectangles back, so every rule here is unit-testable without a display.

use eframe::egui::{Pos2, Rect, Vec2};

/// Clamps the panel tab hit area between the leading chevron and right-side controls.
pub fn panel_tabs_clip_rect(header_rect: Rect, chevron_rect: Rect, controls_width: f32) -> Rect {
    Rect::from_min_max(
        Pos2::new(chevron_rect.right(), header_rect.top()),
        Pos2::new(
            (header_rect.right() - controls_width).max(chevron_rect.right()),
            header_rect.bottom(),
        ),
    )
}

/// Keeps an anchored popover inside the visible workspace while honoring its preferred side.
pub fn bounded_popover_rect(
    anchor: Pos2,
    desired_size: Vec2,
    viewport: Rect,
    place_above: bool,
) -> Rect {
    let size = Vec2::new(
        desired_size.x.clamp(1.0, viewport.width().max(1.0)),
        desired_size.y.clamp(1.0, viewport.height().max(1.0)),
    );
    let max_x = (viewport.right() - size.x).max(viewport.left());
    let max_y = (viewport.bottom() - size.y).max(viewport.top());
    let x = (anchor.x - size.x * 0.5).clamp(viewport.left(), max_x);
    let requested_y = if place_above {
        anchor.y - size.y
    } else {
        anchor.y
    };
    let y = requested_y.clamp(viewport.top(), max_y);
    Rect::from_min_size(Pos2::new(x, y), size)
}

/// Distance at which a floating group snaps to an edge, another window or a corner.
pub const SNAP_THRESHOLD: f32 = 12.0;
/// Looser horizontal tolerance for aligning a window into a column with another one.
pub const COLUMN_SNAP: f32 = 28.0;
/// Gap between stacked windows.
pub const STACK_GAP: f32 = 2.0;
/// Gap kept from the workspace edge after snapping.
pub const EDGE_INSET: f32 = 2.0;

/// Height of a panel group, collapsed or expanded, including its header.
pub fn group_height(collapsed: bool, body_height: f32) -> f32 {
    if collapsed {
        24.0
    } else {
        (body_height + 30.0).clamp(60.0, 480.0)
    }
}

/// A floating window's rectangle, used as a snap target.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub pos: Pos2,
    pub size: Vec2,
}

impl Slot {
    pub fn rect(self) -> Rect {
        Rect::from_min_size(self.pos, self.size)
    }
}

/// Snap `pos` (top-left of a window of `size`) to the workspace bounds and to the other
/// floating windows. Edge snapping wins over column snapping; column snapping keeps rows aligned.
pub fn snap_pos(pos: Pos2, size: Vec2, bounds: Rect, others: &[Slot]) -> Pos2 {
    let mut pos = pos;

    // 1. Workspace edges.
    if (pos.x - bounds.left()).abs() < SNAP_THRESHOLD {
        pos.x = bounds.left() + EDGE_INSET;
    }
    if ((pos.x + size.x) - bounds.right()).abs() < SNAP_THRESHOLD {
        pos.x = bounds.right() - size.x - EDGE_INSET;
    }
    if (pos.y - bounds.top()).abs() < SNAP_THRESHOLD {
        pos.y = bounds.top() + EDGE_INSET;
    }
    if ((pos.y + size.y) - bounds.bottom()).abs() < SNAP_THRESHOLD {
        pos.y = bounds.bottom() - size.y - EDGE_INSET;
    }

    // 2. Other floating windows: stack vertically, align horizontally.
    for other in others {
        let rect = other.rect();
        if (pos.x - rect.left()).abs() < COLUMN_SNAP {
            if (pos.y - rect.bottom()).abs() < SNAP_THRESHOLD {
                pos.y = rect.bottom() + STACK_GAP;
                pos.x = rect.left();
            } else if ((pos.y + size.y) - rect.top()).abs() < SNAP_THRESHOLD {
                pos.y = rect.top() - size.y - STACK_GAP;
                pos.x = rect.left();
            }
        }
        if (pos.x - rect.right()).abs() < SNAP_THRESHOLD {
            pos.x = rect.right() + STACK_GAP + 1.0;
            if (pos.y - rect.top()).abs() < SNAP_THRESHOLD {
                pos.y = rect.top();
            }
        } else if ((pos.x + size.x) - rect.left()).abs() < SNAP_THRESHOLD {
            pos.x = rect.left() - size.x - STACK_GAP - 1.0;
            if (pos.y - rect.top()).abs() < SNAP_THRESHOLD {
                pos.y = rect.top();
            }
        }
    }
    pos
}

/// Where the child window goes when stacked below a target.
pub fn stacked_below(target: Slot) -> Pos2 {
    target.pos + Vec2::new(0.0, target.size.y + STACK_GAP)
}

/// Where a target moves when another window is stacked above it.
pub fn shifted_for_window_above(target_pos: Pos2, child_height: f32) -> Pos2 {
    target_pos + Vec2::new(0.0, child_height + STACK_GAP)
}

/// Renders a miniature silhouette of `obj` (recursing into `Shape::Group`) inside `doc_thumb`.
pub fn paint_doc_thumb_obj(
    painter: &eframe::egui::Painter,
    obj: &crate::doc::Obj,
    doc_thumb: Rect,
    scale: f32,
) {
    paint_doc_thumb_obj_depth(painter, obj, doc_thumb, scale, 0);
}

fn paint_doc_thumb_obj_depth(
    painter: &eframe::egui::Painter,
    obj: &crate::doc::Obj,
    doc_thumb: Rect,
    scale: f32,
    depth: u8,
) {
    use crate::doc::Shape;
    use eframe::egui::{Color32, Shape as EShape, Stroke, pos2};

    if !obj.visible || depth > 12 {
        return;
    }
    let map = |v: Vec2| {
        pos2(
            doc_thumb.left() + v.x * scale,
            doc_thumb.top() + v.y * scale,
        )
    };
    let fill_col = obj.gradient.as_ref().map(|g| g.sample_t(0.5)).or(obj.fill);
    let stroke = obj.stroke.map(|c| Stroke::new(0.8, c));
    match &obj.kind {
        Shape::Group { children } => {
            for child in children {
                paint_doc_thumb_obj_depth(painter, child, doc_thumb, scale, depth + 1);
            }
        }
        Shape::Ellipse { center, radius, .. } => {
            let c = map(*center);
            let r = Vec2::new((radius.x * scale).abs(), (radius.y * scale).abs());
            if let Some(f) = fill_col {
                painter.add(EShape::ellipse_filled(c, r, f));
            }
            if let Some(s) = stroke {
                painter.add(EShape::ellipse_stroke(c, r, s));
            }
        }
        Shape::Line { a, b } => {
            if let Some(s) = stroke {
                painter.line_segment([map(*a), map(*b)], s);
            }
        }
        Shape::Path { points, closed, .. } if points.len() >= 2 => {
            let pts: Vec<Pos2> = points.iter().map(|&pt| map(pt)).collect();
            if *closed && let Some(f) = fill_col {
                painter.add(EShape::convex_polygon(pts.clone(), f, Stroke::NONE));
            }
            if let Some(s) = stroke {
                painter.add(if *closed {
                    EShape::closed_line(pts, s)
                } else {
                    EShape::line(pts, s)
                });
            }
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts: Vec<Pos2> = crate::doc::Obj::polygon_vertices(
                *center,
                *radius,
                *sides,
                *star_inner,
                *angle_rad,
            )
            .into_iter()
            .map(map)
            .collect();
            if let Some(f) = fill_col {
                painter.add(EShape::convex_polygon(pts.clone(), f, Stroke::NONE));
            }
            if let Some(s) = stroke {
                painter.add(EShape::closed_line(pts, s));
            }
        }
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            let r = Rect::from_min_max(map(*min), map(*max));
            let cr = (*corner_radius * scale).max(0.0);
            if let Some(f) = fill_col {
                painter.rect_filled(r, cr, f);
            }
            if let Some(s) = stroke {
                painter.rect_stroke(r, cr, s, eframe::egui::StrokeKind::Inside);
            }
        }
        _ => {
            if let Some((lo, hi)) = obj.bounds() {
                let r = Rect::from_min_max(map(lo), map(hi));
                let fallback_fill =
                    fill_col.unwrap_or(Color32::from_rgba_unmultiplied(128, 128, 128, 96));
                if matches!(obj.kind, Shape::Bitmap { .. }) || fill_col.is_some() {
                    painter.rect_filled(r, 0.0, fallback_fill);
                }
                if let Some(s) = stroke {
                    painter.rect_stroke(r, 0.0, s, eframe::egui::StrokeKind::Inside);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 900.0))
    }

    #[test]
    fn panel_tabs_clip_ends_before_right_side_controls() {
        let header = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(100.0, 24.0));
        let chevron = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(18.0, 24.0));

        let clip = panel_tabs_clip_rect(header, chevron, 40.0);

        assert_eq!(clip.left(), 28.0);
        assert_eq!(clip.right(), 70.0);
        assert!(clip.right() <= header.right() - 40.0);
    }

    #[test]
    fn group_height_is_clamped_and_headers_are_compact() {
        assert_eq!(group_height(true, 500.0), 24.0);
        assert_eq!(group_height(false, 0.0), 60.0);
        assert_eq!(group_height(false, 100.0), 130.0);
        assert_eq!(group_height(false, 1_000.0), 480.0);
    }

    #[test]
    fn workspace_edges_snap_within_the_threshold_only() {
        let size = Vec2::new(200.0, 150.0);
        assert_eq!(
            snap_pos(Pos2::new(5.0, 300.0), size, bounds(), &[]),
            Pos2::new(2.0, 300.0)
        );
        assert_eq!(
            snap_pos(Pos2::new(60.0, 300.0), size, bounds(), &[]),
            Pos2::new(60.0, 300.0)
        );
        assert_eq!(
            snap_pos(Pos2::new(1195.0, 300.0), size, bounds(), &[]),
            Pos2::new(1400.0 - 200.0 - 2.0, 300.0)
        );
        assert_eq!(
            snap_pos(Pos2::new(300.0, 4.0), size, bounds(), &[]),
            Pos2::new(300.0, 2.0)
        );
        assert_eq!(
            snap_pos(Pos2::new(300.0, 747.0), size, bounds(), &[]),
            Pos2::new(300.0, 900.0 - 150.0 - 2.0)
        );
    }

    #[test]
    fn window_stacks_below_a_neighbour_and_aligns_the_column() {
        let other = Slot {
            pos: Pos2::new(300.0, 200.0),
            size: Vec2::new(220.0, 160.0),
        };
        // Dropped just under the neighbour: snaps flush beneath it, same left edge.
        let snapped = snap_pos(
            Pos2::new(305.0, 366.0),
            Vec2::new(200.0, 120.0),
            bounds(),
            &[other],
        );
        assert_eq!(snapped, Pos2::new(300.0, 362.0));
        assert_eq!(stacked_below(other), Pos2::new(300.0, 362.0));
    }

    #[test]
    fn window_snaps_to_the_left_of_a_neighbour_without_overlapping() {
        let other = Slot {
            pos: Pos2::new(600.0, 200.0),
            size: Vec2::new(220.0, 160.0),
        };
        let size = Vec2::new(180.0, 140.0);
        let snapped = snap_pos(Pos2::new(425.0, 202.0), size, bounds(), &[other]);
        assert_eq!(snapped.x, 600.0 - 180.0 - 3.0);
        assert_eq!(snapped.y, 200.0);
        assert!(
            snapped.x + size.x <= other.pos.x,
            "snapped window overlaps its neighbour"
        );
    }

    #[test]
    fn stacking_above_moves_the_target_down_by_the_child_height() {
        let target = Pos2::new(100.0, 100.0);
        assert_eq!(
            shifted_for_window_above(target, 120.0),
            Pos2::new(100.0, 222.0)
        );
    }

    #[test]
    fn a_window_far_from_everything_is_left_alone() {
        let pos = Pos2::new(500.0, 400.0);
        let size = Vec2::new(200.0, 150.0);
        let other = Slot {
            pos: Pos2::new(100.0, 100.0),
            size: Vec2::new(100.0, 100.0),
        };
        assert_eq!(snap_pos(pos, size, bounds(), &[other]), pos);
    }
}
