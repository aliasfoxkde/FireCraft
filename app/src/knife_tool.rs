//! Knife tool implementation for cutting vector objects along a line segment.
//!
//! The knife tool allows users to split vector paths by dragging across them.
//! This module handles the geometry and object manipulation for the cut operation.

use crate::app::FireCraft;
use crate::doc::{Obj, PathHandles, Shape};
use crate::geometry_ops::*;
use egui::Vec2;

impl FireCraft {
    /// infinite line through `a -> b`.
    pub fn knife_cut_along_segment(&mut self, a: Vec2, b: Vec2) {
        let dir = b - a;
        if dir.length_sq() < 1.0 {
            return;
        }
        let seg_lo = a.min(b);
        let seg_hi = a.max(b);
        let is_vector_cuttable = |o: &Obj| {
            matches!(
                o.kind,
                Shape::Rect { .. }
                    | Shape::Ellipse { .. }
                    | Shape::Line { .. }
                    | Shape::Polygon { .. }
                    | Shape::Path { .. }
                    | Shape::Gradient { .. }
            )
        };
        let segment_hits_vector = |o: &Obj| -> bool {
            if !is_vector_cuttable(o) {
                return false;
            }
            if o.bounds().is_none_or(|(lo, hi)| {
                hi.x < seg_lo.x || lo.x > seg_hi.x || hi.y < seg_lo.y || lo.y > seg_hi.y
            }) {
                return false;
            }
            let pts = if let Some((c_pts, c_hdls)) = shape_to_closed_cubic_path(&o.kind) {
                crate::geometry::flatten_path(&c_pts, &c_hdls, true, 1.0)
            } else {
                Self::obj_to_polygon_points(o)
            };
            if pts.len() < 2 {
                return false;
            }
            let is_open = matches!(
                o.kind,
                Shape::Path { closed: false, .. } | Shape::Line { .. }
            );
            let seg_count = if is_open { pts.len() - 1 } else { pts.len() };
            let mut crossings = 0usize;
            for i in 0..seg_count {
                if segment_intersection(a, b, pts[i], pts[(i + 1) % pts.len()]).is_some() {
                    crossings += 1;
                }
            }
            if is_open {
                crossings >= 1
            } else {
                crossings >= 2
            }
        };
        let selected_target = self.selected.and_then(|sel_idx| {
            self.doc()
                .page()
                .layers
                .get(self.selected_layer)
                .and_then(|l| l.objects.get(sel_idx))
                .filter(|o| segment_hits_vector(o))
                .map(|_| (self.selected_layer, sel_idx))
        });
        let (layer, idx) = if let Some(target) = selected_target {
            target
        } else {
            // Search all visible, unlocked layers top-to-bottom so Knife works on any
            // intersected vector even when an unrelated object was previously selected.
            let layers = &self.doc().page().layers;
            let found = layers.iter().enumerate().rev().find_map(|(li, l)| {
                if !crate::doc::layer_effective_visible(layers, li) || l.locked {
                    return None;
                }
                l.objects
                    .iter()
                    .rposition(|o| o.visible && !o.locked && segment_hits_vector(o))
                    .map(|oi| (li, oi))
            });
            let Some((li, oi)) = found else {
                self.status = "Knife: drag across a vector object to cut it".to_string();
                return;
            };
            (li, oi)
        };
        let Some(orig) = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(idx))
            .cloned()
        else {
            return;
        };
        if !is_vector_cuttable(&orig) {
            self.status = "Knife tool only cuts vector shapes and paths".to_string();
            return;
        }
        if orig.bounds().is_some_and(|(lo, hi)| {
            hi.x < seg_lo.x || lo.x > seg_hi.x || hi.y < seg_lo.y || lo.y > seg_hi.y
        }) {
            self.status = "Knife drag did not intersect the selected object".to_string();
            return;
        }

        let is_open_path = matches!(
            orig.kind,
            Shape::Path { closed: false, .. } | Shape::Line { .. }
        );
        if is_open_path {
            let pts = Self::obj_to_polygon_points(&orig);
            let mut hit: Option<(usize, Vec2)> = None;
            for i in 0..pts.len().saturating_sub(1) {
                if let Some(ip) = segment_intersection(a, b, pts[i], pts[i + 1]) {
                    hit = Some((i, ip));
                    break;
                }
            }
            let Some((seg_i, ip)) = hit else {
                self.status = "Knife line did not cross the path".to_string();
                return;
            };
            self.push_undo("Knife Cut");
            let mut left = pts[..=seg_i].to_vec();
            left.push(ip);
            let mut right = vec![ip];
            right.extend_from_slice(&pts[seg_i + 1..]);
            let mut second = orig.clone();
            second.name = format!("{} (Cut)", orig.name);
            second.kind = Shape::Path {
                points: right,
                closed: false,
                handles: vec![],
            };
            second.path_triangulation_cache = crate::geometry::PathTriangulationCache::default();
            if let Some(l) = self.doc_mut().page_mut().layers.get_mut(layer) {
                l.objects[idx].kind = Shape::Path {
                    points: left,
                    closed: false,
                    handles: vec![],
                };
                l.objects[idx].path_triangulation_cache =
                    crate::geometry::PathTriangulationCache::default();
                l.objects.insert(idx + 1, second);
            }
            self.selected_layer = layer;
            self.select_single(Some(idx));
            self.doc_mut().page_mut().sync_state();
            self.textures.clear();
            self.status = "Knife cut path into 2 segments".to_string();
            return;
        }

        let (left_pts, left_hdls, right_pts, right_hdls) =
            if let Some((c_pts, c_hdls)) = shape_to_closed_cubic_path(&orig.kind) {
                let (lp, lh) = clip_cubic_path_halfplane(&c_pts, &c_hdls, a, b, true);
                let (rp, rh) = clip_cubic_path_halfplane(&c_pts, &c_hdls, a, b, false);
                (lp, lh, rp, rh)
            } else {
                let poly = Self::obj_to_polygon_points(&orig);
                if poly.len() < 3 {
                    self.status = "Knife: object cannot be cut".to_string();
                    return;
                }
                let lp = clip_polygon_halfplane(&poly, a, b, true);
                let rp = clip_polygon_halfplane(&poly, a, b, false);
                let lh = vec![PathHandles::default(); lp.len()];
                let rh = vec![PathHandles::default(); rp.len()];
                (lp, lh, rp, rh)
            };
        if left_pts.len() < 3 || right_pts.len() < 3 {
            self.status = "Knife line must cross completely through the object".to_string();
            return;
        }
        self.push_undo("Knife Cut");
        let orig_holes = orig.path_holes.clone();
        let preserved_fill = orig.fill.or(match orig.kind {
            Shape::Gradient { from, .. } => Some(from),
            _ => None,
        });
        let mut second = orig.clone();
        second.name = format!("{} (Cut)", orig.name);
        second.smart_shape = None;
        second.fill = preserved_fill;
        second.kind = Shape::Path {
            points: right_pts,
            closed: true,
            handles: right_hdls,
        };
        second.path_triangulation_cache = crate::geometry::PathTriangulationCache::default();
        if let Some(l) = self.doc_mut().page_mut().layers.get_mut(layer) {
            l.objects[idx].smart_shape = None;
            l.objects[idx].fill = preserved_fill;
            l.objects[idx].kind = Shape::Path {
                points: left_pts,
                closed: true,
                handles: left_hdls,
            };
            l.objects[idx].path_triangulation_cache =
                crate::geometry::PathTriangulationCache::default();
            // All holes stay with the left piece (documented limitation: holes are not split by the cut line)
            l.objects[idx].path_holes = orig_holes;
            second.path_holes = vec![];
            l.objects.insert(idx + 1, second);
        }
        self.selected_layer = layer;
        self.select_single(Some(idx));
        self.doc_mut().page_mut().sync_state();
        self.textures.clear();
        self.status = "Knife cut object into 2 pieces".to_string();
    }
}
