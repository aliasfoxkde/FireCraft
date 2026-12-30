//! Path operations: conversion, combination, masks, text attachment.

use super::*;

impl FireCraft {
    pub(crate) fn obj_to_path_with_handles(obj: &Obj) -> (Vec<Vec2>, Vec<crate::doc::PathHandles>) {
        match &obj.kind {
            Shape::Path {
                points, handles, ..
            } => {
                let mut h = handles.clone();
                if h.len() != points.len() {
                    h.resize(points.len(), crate::doc::PathHandles::default());
                }
                (points.clone(), h)
            }
            Shape::Rect {
                min,
                max,
                corner_radius,
                ..
            } => Obj::rounded_rect_path_with_handles(*min, *max, *corner_radius),
            Shape::Ellipse { center, radius, .. } => {
                let rx = radius.x.abs();
                let ry = radius.y.abs();
                let control_x = rx * 0.552_284_8;
                let control_y = ry * 0.552_284_8;
                (
                    vec![
                        *center + Vec2::new(0.0, -ry),
                        *center + Vec2::new(rx, 0.0),
                        *center + Vec2::new(0.0, ry),
                        *center + Vec2::new(-rx, 0.0),
                    ],
                    vec![
                        crate::doc::PathHandles {
                            incoming: Vec2::new(-control_x, 0.0),
                            outgoing: Vec2::new(control_x, 0.0),
                        },
                        crate::doc::PathHandles {
                            incoming: Vec2::new(0.0, -control_y),
                            outgoing: Vec2::new(0.0, control_y),
                        },
                        crate::doc::PathHandles {
                            incoming: Vec2::new(control_x, 0.0),
                            outgoing: Vec2::new(-control_x, 0.0),
                        },
                        crate::doc::PathHandles {
                            incoming: Vec2::new(0.0, control_y),
                            outgoing: Vec2::new(0.0, -control_y),
                        },
                    ],
                )
            }
            _ => {
                let pts = Self::obj_to_polygon_points(obj);
                let h = vec![crate::doc::PathHandles::default(); pts.len()];
                (pts, h)
            }
        }
    }

    fn join_contours_with_handles(
        mut contours: Vec<(Vec<Vec2>, Vec<crate::doc::PathHandles>)>,
    ) -> (Vec<Vec2>, Vec<crate::doc::PathHandles>) {
        contours.retain(|(points, _)| points.len() >= 2);
        if contours.len() < 2 {
            return contours.pop().unwrap_or_default();
        }
        let reverse_contour = |(pts, handles): &mut (Vec<Vec2>, Vec<crate::doc::PathHandles>)| {
            pts.reverse();
            handles.reverse();
            for h in handles.iter_mut() {
                std::mem::swap(&mut h.incoming, &mut h.outgoing);
            }
        };
        let append_contour =
            |joined_pts: &mut Vec<Vec2>,
             joined_h: &mut Vec<crate::doc::PathHandles>,
             mut pts: Vec<Vec2>,
             mut handles: Vec<crate::doc::PathHandles>| {
                if let (Some(tail), Some(head)) = (joined_pts.last(), pts.first())
                    && (*tail - *head).length() < 0.01
                {
                    if let (Some(jh), Some(nh)) = (joined_h.last_mut(), handles.first()) {
                        jh.outgoing = nh.outgoing;
                    }
                    pts.remove(0);
                    if !handles.is_empty() {
                        handles.remove(0);
                    }
                }
                joined_pts.extend(pts);
                joined_h.extend(handles);
            };

        let mut closest_pair: Option<(f32, usize, usize, bool, bool)> = None;
        for first in 0..contours.len() {
            for second in first + 1..contours.len() {
                for reverse_first in [false, true] {
                    let Some(first_endpoint) = (if reverse_first {
                        contours[first].0.first().copied()
                    } else {
                        contours[first].0.last().copied()
                    }) else {
                        continue;
                    };
                    for reverse_second in [false, true] {
                        let Some(second_endpoint) = (if reverse_second {
                            contours[second].0.last().copied()
                        } else {
                            contours[second].0.first().copied()
                        }) else {
                            continue;
                        };
                        let candidate = (
                            (first_endpoint - second_endpoint).length(),
                            first,
                            second,
                            reverse_first,
                            reverse_second,
                        );
                        let is_better = closest_pair.is_none_or(|best| {
                            candidate
                                .0
                                .total_cmp(&best.0)
                                .then_with(|| candidate.1.cmp(&best.1))
                                .then_with(|| candidate.2.cmp(&best.2))
                                .then_with(|| candidate.3.cmp(&best.3))
                                .then_with(|| candidate.4.cmp(&best.4))
                                .is_lt()
                        });
                        if is_better {
                            closest_pair = Some(candidate);
                        }
                    }
                }
            }
        }

        let Some((_, first, second, reverse_first, reverse_second)) = closest_pair else {
            return (Vec::new(), Vec::new());
        };
        let mut first_c = contours.remove(first);
        if reverse_first {
            reverse_contour(&mut first_c);
        }
        let mut next_c = contours.remove(second - 1);
        if reverse_second {
            reverse_contour(&mut next_c);
        }
        let (mut joined_pts, mut joined_h) = first_c;
        append_contour(&mut joined_pts, &mut joined_h, next_c.0, next_c.1);

        while !contours.is_empty() {
            let Some(tail) = joined_pts.last().copied() else {
                break;
            };
            let mut closest: Option<(f32, usize, bool)> = None;
            for (index, (points, _)) in contours.iter().enumerate() {
                for reverse in [false, true] {
                    let Some(head) = (if reverse {
                        points.last().copied()
                    } else {
                        points.first().copied()
                    }) else {
                        continue;
                    };
                    let candidate = ((tail - head).length(), index, reverse);
                    let is_better = closest.is_none_or(|best| {
                        candidate
                            .0
                            .total_cmp(&best.0)
                            .then_with(|| candidate.1.cmp(&best.1))
                            .then_with(|| candidate.2.cmp(&best.2))
                            .is_lt()
                    });
                    if is_better {
                        closest = Some(candidate);
                    }
                }
            }
            let Some((_, index, reverse)) = closest else {
                break;
            };
            let mut next_c = contours.remove(index);
            if reverse {
                reverse_contour(&mut next_c);
            }
            append_contour(&mut joined_pts, &mut joined_h, next_c.0, next_c.1);
        }
        (joined_pts, joined_h)
    }

    pub fn combine_paths_op(&mut self, op: &str) {
        let mut indices = self.selected_set.clone();
        if let Some(s) = self.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        indices.sort_unstable();
        indices.dedup();
        if indices.is_empty() {
            self.status = "Select 1 or 2 objects first".to_string();
            return;
        }
        if op == "split" {
            self.split_selected_path();
            return;
        }
        self.push_undo("Combine Paths");
        if indices.len() == 1 {
            self.convert_selected_to_path();
            if op == "join" {
                let len = self
                    .selected_object()
                    .and_then(|o| match &o.kind {
                        Shape::Path { points, .. } => Some(points.len()),
                        _ => None,
                    })
                    .unwrap_or(0);
                if len < 3 {
                    self.session_mut().undo.pop();
                    self.status =
                        "Join Paths needs at least 3 anchors to close a single path, or select 2+ paths"
                            .to_string();
                    return;
                }
                self.with_selected_mut(|obj| {
                    if let Shape::Path { closed, .. } = &mut obj.kind {
                        *closed = true;
                    }
                });
                self.status = "Closed path endpoints (Join)".to_string();
            } else {
                self.status = format!("Select 2+ objects to apply {op}");
            }
            return;
        }
        let layer = self.selected_layer;
        let first_idx = indices[0];
        let page = self.doc_mut().page_mut();
        let Some(objs) = page.layers.get_mut(layer).map(|l| &mut l.objects) else {
            return;
        };
        if *indices.last().unwrap_or(&0) >= objs.len() {
            return;
        }

        let mut failure: Option<String> = None;
        let all_closed_shapes = indices.iter().all(|&idx| {
            matches!(
                objs[idx].kind,
                Shape::Rect { .. }
                    | Shape::Ellipse { .. }
                    | Shape::Polygon { .. }
                    | Shape::Gradient { .. }
                    | Shape::Path { closed: true, .. }
                    | Shape::Group { .. }
            )
        });
        if op == "join" && !all_closed_shapes {
            let (mut joined, mut joined_handles) = Self::join_contours_with_handles(
                indices
                    .iter()
                    .map(|&idx| Self::obj_to_path_with_handles(&objs[idx]))
                    .collect(),
            );
            if joined.len() < 2 {
                failure = Some("Join needs at least one path with two points".to_string());
            } else {
                let endpoints_meet =
                    joined.len() >= 3 && (joined[0] - joined[joined.len() - 1]).length() <= 10.0;
                if endpoints_meet {
                    joined.pop();
                    if joined_handles.len() > joined.len() {
                        joined_handles.pop();
                    }
                }
                let has_nonzero_handle = joined_handles
                    .iter()
                    .any(|h| h.incoming != Vec2::ZERO || h.outgoing != Vec2::ZERO);
                objs[first_idx].kind = Shape::Path {
                    points: joined,
                    closed: endpoints_meet,
                    handles: if has_nonzero_handle {
                        joined_handles
                    } else {
                        vec![]
                    },
                };
                objs[first_idx].path_holes.clear();
                objs[first_idx].smart_shape = None;
                objs[first_idx].path_triangulation_cache =
                    crate::geometry::PathTriangulationCache::default();
                for &other_idx in indices[1..].iter().rev() {
                    objs.remove(other_idx);
                }
            }
        } else {
            let mut acc_mp = Self::obj_to_geo_multipolygon(&objs[first_idx]);
            if acc_mp.0.is_empty() {
                failure = Some(format!("{op} needs two closed, non-degenerate paths"));
            } else {
                for &other_idx in &indices[1..] {
                    let other_mp = Self::obj_to_geo_multipolygon(&objs[other_idx]);
                    if other_mp.0.is_empty() {
                        failure = Some(format!("{op} needs two closed, non-degenerate paths"));
                        break;
                    }
                    let next = apply_geo_boolean(&acc_mp, &other_mp, op);
                    if next.0.is_empty() {
                        failure = Some(format!("{op} produced an empty path"));
                        break;
                    }
                    acc_mp = next;
                }
            }
            if failure.is_none() {
                let regions = multipolygon_to_regions(&acc_mp);
                match regions.len() {
                    0 => {
                        failure = Some(format!("{op} produced an empty path"));
                    }
                    1 => {
                        let (ext, holes) = regions.into_iter().next().unwrap_or_default();
                        if objs[first_idx].fill.is_none() {
                            objs[first_idx].fill =
                                indices[1..].iter().find_map(|&idx| objs[idx].fill);
                        }
                        objs[first_idx].kind = Shape::Path {
                            points: ext,
                            closed: true,
                            handles: vec![],
                        };
                        objs[first_idx].path_holes = holes;
                        objs[first_idx].smart_shape = None;
                        objs[first_idx].path_triangulation_cache =
                            crate::geometry::PathTriangulationCache::default();
                        for &other_idx in indices[1..].iter().rev() {
                            objs.remove(other_idx);
                        }
                    }
                    _ => {
                        let template = objs[first_idx].clone();
                        let children: Vec<Obj> = regions
                            .into_iter()
                            .map(|(ext, holes)| {
                                let mut child = template.clone();
                                child.kind = Shape::Path {
                                    points: ext,
                                    closed: true,
                                    handles: vec![],
                                };
                                child.path_holes = holes;
                                child.smart_shape = None;
                                child.path_triangulation_cache =
                                    crate::geometry::PathTriangulationCache::default();
                                child.name = "Path".to_string();
                                child
                            })
                            .collect();
                        objs[first_idx].kind = Shape::Group { children };
                        objs[first_idx].path_holes.clear();
                        objs[first_idx].smart_shape = None;
                        objs[first_idx].path_triangulation_cache =
                            crate::geometry::PathTriangulationCache::default();
                        for &other_idx in indices[1..].iter().rev() {
                            objs.remove(other_idx);
                        }
                    }
                }
            }
        }
        page.sync_state();
        if let Some(err) = failure {
            // The undo snapshot was pushed before validation; discard the empty snapshot so a
            // failed boolean operation cannot be undone into a duplicate state.
            self.session_mut().undo.pop();
            self.status = format!("Combine Paths failed: {err}");
            return;
        }
        self.select_single(Some(first_idx));
        self.status = format!("Applied Combine Paths: {op}");
    }

    /// Groups the selection and turns the group into a mask group, where the
    /// topmost object masks the objects below it.
    pub fn group_selected_as_mask(&mut self) {
        self.group_selected();
        let is_group = matches!(
            self.selected_object().map(|o| o.kind),
            Some(Shape::Group { .. })
        );
        if is_group {
            self.add_live_effect(LiveEffect::MaskGroup {
                enabled: true,
                luminance: false,
                invert: false,
            });
            self.status = "Mask group: the top object masks the rest".to_string();
        }
    }

    /// Modify > Mask > Reveal All / Hide All: creates or updates a vector mask on the selection.
    pub fn add_mask_reveal_or_hide(&mut self, reveal: bool) {
        let Some((lo, hi)) = self.selected_bounds() else {
            return;
        };
        let layer = self.selected_layer;
        let Some(idx) = self.selected else {
            return;
        };
        self.push_undo(if reveal {
            "Mask Reveal All"
        } else {
            "Mask Hide All"
        });
        // Always use an opaque mask rect so `invert: false` reveals (alpha = 1)
        // and `invert: true` hides (1 - alpha = 0) consistently.
        let mask_color = Color32::WHITE;
        let mut mask_rect = Obj::new(
            Shape::Rect {
                min: lo,
                max: hi,
                corner_radius: 0.0,
                filled: true,
            },
            Some(mask_color),
            None,
        );
        mask_rect.name = if reveal {
            "Mask (Reveal All)".to_string()
        } else {
            "Mask (Hide All)".to_string()
        };
        if let Some(obj) = self
            .doc_mut()
            .page_mut()
            .layers
            .get_mut(layer)
            .and_then(|l| l.objects.get_mut(idx))
        {
            if let Shape::Group { children } = &mut obj.kind
                && obj
                    .effects
                    .iter()
                    .any(|e| matches!(e, LiveEffect::MaskGroup { .. }))
            {
                if children.len() >= 2 {
                    if let Some(last) = children.last_mut() {
                        *last = mask_rect;
                    }
                } else {
                    children.push(mask_rect);
                }
                for eff in &mut obj.effects {
                    if let LiveEffect::MaskGroup {
                        enabled,
                        luminance,
                        invert,
                    } = eff
                    {
                        *enabled = true;
                        *luminance = false;
                        *invert = !reveal;
                    }
                }
            } else {
                let mut target = obj.clone();
                let preserved_opacity = target.opacity;
                target.opacity = 1.0;
                let mut group = Obj::new(
                    Shape::Group {
                        children: vec![target, mask_rect],
                    },
                    None,
                    None,
                );
                group.opacity = preserved_opacity;
                group.effects.push(LiveEffect::MaskGroup {
                    enabled: true,
                    luminance: false,
                    invert: !reveal,
                });
                *obj = group;
            }
        }
        self.doc_mut().page_mut().sync_state();
        self.textures.clear();
        self.status = if reveal {
            "Mask: Reveal All applied".to_string()
        } else {
            "Mask: Hide All applied".to_string()
        };
    }

    /// Modify > Selective JPEG > Save Selection as JPEG Mask.
    pub fn save_selection_as_jpeg_mask(&mut self) {
        if let Some(sel) = self.bitmap_selection.clone() {
            self.selective_jpeg_mask = Some(sel);
            self.status = "Saved active pixel selection as Selective JPEG Mask".to_string();
            return;
        }
        let Some(target_idx) = self.selected else {
            self.status = "Select a bitmap or pixel selection for Selective JPEG Mask".to_string();
            return;
        };
        let Some((lo, hi, pixel_w, pixel_h)) = self
            .doc()
            .page()
            .layers
            .get(self.selected_layer)
            .and_then(|l| l.objects.get(target_idx))
            .and_then(|o| match o.kind {
                Shape::Bitmap { pixel_size, .. } => o.bounds().map(|(lo, hi)| {
                    (
                        lo,
                        hi,
                        pixel_size.x.round().clamp(1.0, 2000.0) as usize,
                        pixel_size.y.round().clamp(1.0, 2000.0) as usize,
                    )
                }),
                _ => None,
            })
        else {
            self.status =
                "Selective JPEG Mask requires a bitmap object or pixel selection".to_string();
            return;
        };
        let mask_len = pixel_w.saturating_mul(pixel_h).min(4_000_000);
        self.selective_jpeg_mask = Some(crate::app::BitmapSelection {
            layer: self.selected_layer,
            object: target_idx,
            width: pixel_w,
            height: pixel_h,
            mask: vec![true; mask_len],
            outline: crate::app::BitmapSelectionOutline::Rect { min: lo, max: hi },
        });
        self.status = "Saved bitmap bounds as Selective JPEG Mask".to_string();
    }

    /// Modify > Selective JPEG > Restore JPEG Mask as Selection.
    pub fn restore_jpeg_mask_as_selection(&mut self) {
        let Some(mask) = self.selective_jpeg_mask.clone() else {
            self.status = "No Selective JPEG Mask saved".to_string();
            return;
        };
        self.bitmap_selection = Some(mask);
        self.status = "Restored Selective JPEG Mask as pixel selection".to_string();
    }

    /// Attaches the selected text object to the selected path (Text > Attach to Path).
    pub fn attach_selected_text_to_path(&mut self) {
        let layer = self.selected_layer;
        let mut indices: Vec<usize> = if self.selected_set.is_empty() {
            self.selected.into_iter().collect()
        } else {
            self.selected_set.clone()
        };
        indices.sort_unstable();
        let Some(objects) = self.doc().page().layers.get(layer).map(|l| &l.objects) else {
            return;
        };
        let text_idx = indices.iter().copied().find(|&index| {
            matches!(
                objects.get(index).map(|o| &o.kind),
                Some(Shape::Text { .. })
            )
        });
        let path_points =
            indices
                .iter()
                .find_map(|&index| match objects.get(index).map(|o| &o.kind) {
                    Some(Shape::Path { points, .. }) => Some(points.clone()),
                    _ => None,
                });
        let (Some(text_idx), Some(points)) = (text_idx, path_points) else {
            self.status = "Select a text object and a vector path to attach".to_string();
            return;
        };
        self.push_undo("Attach Text to Path");
        if let Some(obj) = self
            .doc_mut()
            .page_mut()
            .layers
            .get_mut(layer)
            .and_then(|l| l.objects.get_mut(text_idx))
        {
            obj.effects.push(LiveEffect::TextOnPath {
                points,
                offset: 0.0,
                orientation: 0,
                enabled: true,
            });
        }
        self.selected = Some(text_idx);
        self.selected_set.clear();
        self.selected_path_nodes.clear();
        self.status = "Attached text to path".to_string();
    }

    /// Removes any path attachment from the selected text object.
    pub fn detach_selected_text_from_path(&mut self) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select a text object first".to_string();
            return;
        };
        if !obj
            .effects
            .iter()
            .any(|effect| matches!(effect, LiveEffect::TextOnPath { .. }))
        {
            self.status = "The selection has no path attachment".to_string();
            return;
        }
        self.push_undo("Detach Text from Path");
        self.with_selected_mut(|obj| {
            obj.effects
                .retain(|effect| !matches!(effect, LiveEffect::TextOnPath { .. }));
        });
        self.status = "Detached text from path".to_string();
    }

    /// Sets 9-slice insets (source pixels) on the selected object(s).
    pub fn set_selected_nine_slice(&mut self, insets: Option<[f32; 4]>) {
        self.with_selected_mut(|obj| obj.nine_slice = insets);
    }

    /// Insets (negative `delta`) or outsets (positive) a closed path by `delta`
    /// document units, flattening curves into a new editable contour.
    pub fn offset_selected_path(&mut self, delta: f32) {
        self.offset_selected_path_join(delta, crate::geometry::OffsetJoin::Miter(4.0));
    }

    /// Insets or outsets the selected closed path with an explicit join style.
    pub fn offset_selected_path_join(&mut self, delta: f32, join: crate::geometry::OffsetJoin) {
        if self.selected.is_none() && self.selected_set.is_empty() {
            self.status = "Select a path to offset".to_string();
            return;
        }
        let was_path = matches!(
            self.selected_object().map(|o| o.kind),
            Some(Shape::Path { .. })
        );
        if !self.ensure_editable_path() {
            self.status = "Select a path to offset".to_string();
            return;
        }
        let Some(obj) = self.selected_object() else {
            return;
        };
        let Shape::Path {
            points,
            handles,
            closed,
        } = &obj.kind
        else {
            return;
        };
        let flattened = crate::geometry::flatten_path(points, handles, *closed, 0.5);
        let mut offset = if *closed {
            crate::geometry::offset_polygon_join(&flattened, delta, join)
        } else {
            // Open paths offset into a closed ribbon outline.
            crate::geometry::offset_open_polyline(&flattened, delta)
        };
        if *closed {
            // Inset/outset self-intersections leave loops on the wrong side of the
            // original contour; drop them before the collapse check.
            {
                let cleaned =
                    crate::geometry::clip_offset_to_source(&flattened, &offset, delta < 0.0);
                if cleaned.len() >= 3 {
                    offset = cleaned;
                }
            }
            // A large inset can turn the contour inside out or collapse it; refuse
            // that instead of writing a self-intersecting mess.
            let signed_area = |points: &[Vec2]| -> f32 {
                let mut area = 0.0;
                for index in 0..points.len() {
                    let a = points[index];
                    let b = points[(index + 1) % points.len()];
                    area += a.x * b.y - b.x * a.y;
                }
                area * 0.5
            };
            let before = signed_area(&flattened);
            let after = signed_area(&offset);
            if before * after <= 0.0 || after.abs() < 1.0 {
                self.status = "Inset/Outset collapsed the path; nothing was applied".to_string();
                return;
            }
        }
        if offset.len() < 3 {
            self.status = "Inset/Outset produced a degenerate path".to_string();
            return;
        }
        if was_path {
            self.push_undo("Offset Path");
        }
        self.with_selected_mut(|obj| {
            obj.kind = Shape::Path {
                points: offset,
                closed: true,
                handles: Vec::new(),
            };
        });
        self.textures.clear();
        self.doc_mut().dirty = true;
        self.status = if delta < 0.0 {
            format!("Inset path by {:.0} px", -delta)
        } else {
            format!("Outset path by {delta:.0} px")
        };
    }

    /// Converts the selected text object into editable vector outlines (a group
    /// of closed paths) using the loaded font. Undo restores the text object.
    pub fn convert_selected_text_to_outlines(&mut self) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select a text object first".to_string();
            return;
        };
        let Shape::Text { font_family, .. } = &obj.kind else {
            self.status = "Convert Text to Path needs a text object".to_string();
            return;
        };
        let family = font_family.clone();
        let bytes = self
            .font_catalog
            .custom_bytes
            .get(&family)
            .cloned()
            .or_else(|| {
                self.font_catalog
                    .entries
                    .get(&family)
                    .and_then(|entry| entry.path.as_ref())
                    .and_then(|path| std::fs::read(path).ok())
            });
        let Some(bytes) = bytes else {
            self.status = format!("No font file available for {family}");
            return;
        };
        let Some(group) = crate::text_outline::text_to_outline_group(&obj, &bytes) else {
            self.status = "The font produced no outlines for this text".to_string();
            return;
        };
        self.push_undo("Convert Text to Outlines");
        self.with_selected_mut(|obj| {
            obj.name = format!("{} (outlines)", obj.name);
            obj.kind = group;
        });
        self.textures.clear();
        self.doc_mut().dirty = true;
        self.status = "Converted text to editable outlines".to_string();
    }

    pub(super) fn obj_to_geo_multipolygon(obj: &Obj) -> geo::MultiPolygon<f64> {
        use geo::{BooleanOps, MultiPolygon};
        if let Shape::Group { children } = &obj.kind {
            let mut acc = MultiPolygon::new(Vec::new());
            for child in children {
                let child_mp = Self::obj_to_geo_multipolygon(child);
                if !child_mp.0.is_empty() {
                    acc = if acc.0.is_empty() {
                        child_mp
                    } else {
                        acc.union(&child_mp)
                    };
                }
            }
            return acc;
        }
        let ext = Self::obj_to_polygon_points(obj);
        match build_oriented_polygon(&ext, &obj.path_holes) {
            Some(poly) => MultiPolygon::new(vec![poly]),
            None => MultiPolygon::new(Vec::new()),
        }
    }
}
