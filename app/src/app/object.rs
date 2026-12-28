//! Object commands: paths and booleans, symbols, styles, auto-shapes, slices, filters and flatten.

mod boolean;
use boolean::{apply_geo_boolean, multipolygon_to_regions};

#[path = "object/path_editing.rs"]
mod path_editing;

#[path = "object/layer_management.rs"]
mod layer_management;

#[path = "object/path_operations.rs"]
mod path_operations;
#[cfg(test)]
pub(super) use path_operations::polygon_boolean;

use super::*;
use crate::geometry_ops::*;

/// Binary dilation (`grow=true`) or erosion of a row-major mask by a
/// square radius, clamped at the edges.
pub fn dilate_mask(mask: &[bool], w: usize, h: usize, grow: bool, radius: usize) -> Vec<bool> {
    let mut out = vec![false; w * h];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut acc = !grow;
            'outer: for dy in -(radius as i32)..=(radius as i32) {
                for dx in -(radius as i32)..=(radius as i32) {
                    let (nx, ny) = (x + dx, y + dy);
                    let inside = nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32;
                    let v = inside && mask[ny as usize * w + nx as usize];
                    if grow && v {
                        acc = true;
                        break 'outer;
                    }
                    if !grow && !v {
                        acc = false;
                        break 'outer;
                    }
                }
            }
            out[y as usize * w + x as usize] = acc;
        }
    }
    out
}

/// Union bounds of a symbol definition's objects (its local origin/size).
pub fn symbol_union_bounds(objects: &[crate::doc::Obj]) -> Option<(egui::Vec2, egui::Vec2)> {
    let mut lo = egui::Vec2::splat(f32::INFINITY);
    let mut hi = egui::Vec2::splat(f32::NEG_INFINITY);
    let mut any = false;
    for obj in objects {
        if let Some((olo, ohi)) = obj.bounds() {
            lo = lo.min(olo);
            hi = hi.max(ohi);
            any = true;
        }
    }
    any.then_some((lo, hi))
}

pub fn text_orientation_label(orientation: u8) -> &'static str {
    match orientation {
        1 => "Vertical",
        2 => "Skew Vertical",
        3 => "Skew Horizontal",
        _ => "Rotate Around Path",
    }
}

impl FireCraft {
    pub fn delete_state(&mut self) {
        let state_count = self.doc().page().states.len();
        if state_count <= 1 {
            self.status = "Cannot delete the last animation state".to_string();
            return;
        }
        self.push_undo("Delete State");
        let page = self.doc_mut().page_mut();
        page.sync_state();
        let cur = page.current_state.min(page.states.len() - 1);
        let removed = page.states.remove(cur);
        let next = cur.min(page.states.len() - 1);
        page.select_state(next);
        self.selected = None;
        self.selected_set.clear();
        self.status = format!("Deleted {}", removed.name);
    }

    pub fn duplicate_state(&mut self) {
        self.push_undo("Duplicate State");
        let page = self.doc_mut().page_mut();
        page.sync_state();
        let cur = page.current_state.min(page.states.len() - 1);
        let mut copy = page.states[cur].clone();
        copy.name = format!("State {}", page.states.len() + 1);
        page.states.push(copy);
        let last = page.states.len() - 1;
        page.select_state(last);
        self.status = "Duplicated current animation state".to_string();
    }

    pub fn tween_selected_across_states(&mut self) {
        self.push_undo("Tween States");
        let Some(obj) = self.selected_object() else {
            self.status = "Select an object to tween across 3 animation states".to_string();
            return;
        };
        let page = self.doc_mut().page_mut();
        page.sync_state();
        for step in 1..=3 {
            let mut next_st = page.states[page.current_state].clone();
            next_st.name = format!("State {}", page.states.len() + 1);
            let mut moved = obj.clone();
            moved.translate(Vec2::new(step as f32 * 36.0, step as f32 * 14.0));
            moved.opacity = (1.0 - step as f32 * 0.18).max(0.25);
            if let Some(first_layer) = next_st.layers.first_mut() {
                first_layer.objects.push(moved);
            }
            page.states.push(next_st);
        }
        self.status = "Generated 3 motion-tween animation states".to_string();
    }

    /// Flash/Animate-style eased motion tweening & keyframe generation across `tween_frames`.
    pub fn tween_selected_keyframes(&mut self) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select an object to generate Motion Tween keyframes".to_string();
            return;
        };
        let frames = self.tween_frames.clamp(2, 60);
        let easing = self.tween_easing;
        let delta = self.tween_delta;
        let end_opacity = self.tween_end_opacity.clamp(0.05, 1.0);
        let end_scale = self.tween_end_scale.clamp(0.1, 4.0);
        let delay_cs = (100 / self.anim_fps.clamp(1, 60)).max(2);
        let start_opacity = obj.opacity;
        let orig_bounds = obj.bounds();
        self.push_undo("Motion Tween Keyframes");
        let page = self.doc_mut().page_mut();
        page.sync_state();
        let base_state = page.states[page.current_state].clone();
        for step in 1..=frames {
            let t = easing.sample(step as f32 / frames as f32);
            let mut next_st = base_state.clone();
            next_st.name = format!("KF {}", page.states.len() + 1);
            next_st.delay_cs = delay_cs;
            let mut tweened = obj.clone();
            if (end_scale - 1.0).abs() > 1e-3
                && let Some((lo, hi)) = orig_bounds
            {
                let c = (lo + hi) * 0.5;
                let s = 1.0 + (end_scale - 1.0) * t;
                let half = (hi - lo) * 0.5 * s;
                tweened.set_bounds(c - half, c + half);
            }
            tweened.translate(delta * t);
            tweened.opacity = start_opacity + (end_opacity - start_opacity) * t;
            if let Some(first_layer) = next_st.layers.first_mut() {
                first_layer.objects.push(tweened);
            }
            page.states.push(next_st);
        }
        self.status = format!(
            "Generated {frames} Motion Tween keyframes ({}, {} fps)",
            easing.label(),
            self.anim_fps
        );
    }

    pub fn convert_selection_to_symbol(&mut self) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select an object to convert to a Symbol".to_string();
            return;
        };
        self.push_undo("Convert to Symbol");
        let id = self.doc().symbols.len();
        let name = format!("{} Symbol", obj.name);
        let (at, _) = obj
            .bounds()
            .unwrap_or((Vec2::new(100.0, 100.0), Vec2::new(164.0, 164.0)));
        let inst_size = symbol_union_bounds(std::slice::from_ref(&obj))
            .map_or(Vec2::splat(64.0), |(lo, hi)| hi - lo);
        self.doc_mut().symbols.push(SymbolDef {
            id,
            name: name.clone(),
            kind: "Graphic".to_string(),
            objects: vec![obj],
        });
        let inst = Obj::new(
            Shape::SymbolInstance {
                symbol_id: id,
                at,
                scale: Vec2::splat(1.0),
                size: inst_size,
            },
            Some(self.fill),
            Some(self.stroke),
        );
        let idx = self.push_object(inst);
        self.select_single(Some(idx));
        self.status = format!("Converted to symbol: {name}");
    }

    pub fn create_default_button_symbol(&mut self) {
        if !self.doc().symbols.is_empty() {
            return;
        }
        let btn = Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::new(120.0, 40.0),
                corner_radius: 8.0,
                filled: true,
            },
            Some(Color32::from_rgb(232, 163, 61)),
            Some(Color32::from_rgb(30, 30, 36)),
        );
        self.doc_mut().symbols.push(SymbolDef {
            id: 0,
            name: "Primary CTA Button".to_string(),
            kind: "Button".to_string(),
            objects: vec![btn],
        });
    }

    pub fn place_symbol_instance(&mut self, symbol_id: usize) {
        self.push_undo("Place Symbol");
        let size = self
            .doc()
            .symbols
            .get(symbol_id)
            .and_then(|def| symbol_union_bounds(&def.objects))
            .map_or(Vec2::splat(64.0), |(lo, hi)| hi - lo);
        let center = Vec2::new(
            self.doc().page().width * 0.5 - size.x * 0.5,
            self.doc().page().height * 0.5 - size.y * 0.5,
        );
        let inst = Obj::new(
            Shape::SymbolInstance {
                symbol_id,
                at: center,
                scale: Vec2::splat(1.0),
                size,
            },
            Some(self.fill),
            Some(self.stroke),
        );
        let idx = self.push_object(inst);
        self.select_single(Some(idx));
        self.status = format!("Placed Symbol #{} instance", symbol_id + 1);
    }

    pub fn apply_style_preset_value(&mut self, preset: &StylePreset) {
        if self.selected.is_none() && self.selected_set.is_empty() {
            self.fill = preset.fill.unwrap_or(self.fill);
            self.stroke = preset.stroke.unwrap_or(self.stroke);
            self.status = format!("Loaded style colors: {}", preset.name);
            return;
        }
        self.push_undo("Apply Style");
        let name = preset.name.clone();
        let preset_clone = preset.clone();
        fn apply_to_obj(obj: &mut Obj, preset: &StylePreset, include_effects: bool) {
            if matches!(obj.kind, Shape::Slice { .. }) {
                return;
            }
            if let Shape::Gradient { from, to, .. } = &mut obj.kind
                && let Some(c) = preset.fill
            {
                *from = c;
                *to = preset.gradient_end.unwrap_or(c);
            }
            if let Shape::Group { children } = &mut obj.kind {
                for child in children.iter_mut() {
                    apply_to_obj(child, preset, false);
                }
            }
            obj.fill = preset.fill;
            obj.stroke = preset.stroke;
            obj.width = preset.stroke_width;
            if include_effects {
                obj.effects = preset.effects.clone();
            }
            obj.gradient = match (preset.fill, preset.gradient_end) {
                (Some(start), Some(end)) => Some(GradientFill::new(start, end)),
                _ => None,
            };
            obj.fill_texture = preset.fill_texture;
            obj.fill_texture_amount = preset.fill_texture_amount;
            obj.fill_texture_transparent = preset.fill_texture_transparent;
            obj.style_name = Some(preset.name.clone());
        }
        self.with_selection_mut(|obj| apply_to_obj(obj, &preset_clone, true));
        self.status = format!("Applied style: {name}");
    }

    pub fn clear_selected_style(&mut self) {
        if self.selected.is_none() && self.selected_set.is_empty() {
            return;
        }
        self.push_undo("Clear Style");
        self.with_selection_mut(|obj| {
            obj.style_name = None;
            obj.effects.clear();
            obj.gradient = None;
            obj.fill_texture = crate::doc::FillTexture::None;
            obj.fill_texture_amount = 0.0;
        });
        self.status = "Cleared style (No Style)".to_string();
    }

    pub fn set_selected_fill_edge(&mut self, edge: crate::doc::FillEdge, feather: f32) {
        let clamped = feather.clamp(0.0, 100.0);
        self.with_selection_mut(|obj| {
            obj.fill_edge = edge;
            obj.fill_feather = if edge == crate::doc::FillEdge::Feather {
                clamped
            } else {
                0.0
            };
        });
    }

    pub fn set_selected_fill_texture(
        &mut self,
        texture: crate::doc::FillTexture,
        amount: f32,
        transparent: bool,
    ) {
        let clamped = amount.clamp(0.0, 100.0);
        self.with_selection_mut(|obj| {
            obj.fill_texture = texture;
            obj.fill_texture_amount = clamped;
            obj.fill_texture_transparent = transparent;
        });
    }

    pub fn set_selected_fill_texture_angle(&mut self, angle_deg: f32) {
        let clamped = angle_deg.clamp(-180.0, 180.0);
        self.with_selection_mut(|obj| {
            obj.fill_texture_angle = clamped;
        });
    }

    pub fn set_selected_stroke_position(&mut self, pos: crate::doc::StrokePosition) {
        self.push_undo("Stroke Position");
        self.with_selection_mut(|obj| {
            obj.stroke_position = pos;
        });
    }

    pub fn set_selected_stroke_style(&mut self, style: crate::doc::StrokeStyle) {
        self.push_undo("Stroke Style");
        self.with_selection_mut(|obj| {
            obj.stroke_style = style;
            if style == crate::doc::StrokeStyle::PixelSoft && obj.width <= 0.0 {
                obj.width = 1.0;
            }
        });
    }

    pub fn set_selected_stroke_edge(&mut self, edge: f32) {
        let clamped = edge.clamp(0.0, 100.0);
        self.with_selection_mut(|obj| {
            obj.stroke_edge = clamped;
        });
    }

    /// Parses an array of style presets from JSON and appends them to the
    /// current document's style library in one undoable step.
    pub fn import_styles_json(&mut self, json: &str) -> Result<usize, String> {
        let presets: Vec<StylePreset> =
            serde_json::from_str(json).map_err(|e| format!("Invalid styles JSON: {e}"))?;
        if presets.is_empty() {
            return Err("No styles found in the JSON".to_string());
        }
        self.push_undo("Import Styles");
        let added = presets.len();
        self.doc_mut().styles.extend(presets);
        self.style_library = crate::doc::StyleLibrary::CurrentDocument;
        self.selected_style_idx = None;
        self.doc_mut().dirty = true;
        self.status = format!("Imported {added} style(s)");
        Ok(added)
    }

    pub fn delete_selected_style(&mut self) {
        if self.style_library != crate::doc::StyleLibrary::CurrentDocument {
            return;
        }
        if let Some(idx) = self.selected_style_idx
            && idx < self.doc().styles.len()
        {
            self.push_undo("Delete Style");
            let removed = self.doc_mut().styles.remove(idx);
            self.selected_style_idx = None;
            self.doc_mut().dirty = true;
            self.status = format!("Deleted style: {}", removed.name);
        }
    }

    pub fn save_selection_as_style(&mut self) {
        let Some(obj) = self.selected_object() else {
            return;
        };
        self.push_undo("Save Style");
        let name = format!("Style {}", self.doc().styles.len() + 1);
        self.doc_mut().styles.push(StylePreset {
            name: name.clone(),
            fill: obj.fill,
            gradient_end: obj.gradient.as_ref().map(|g| g.end),
            stroke: obj.stroke,
            stroke_width: obj.width,
            effects: obj.effects.clone(),
            fill_texture: obj.fill_texture,
            fill_texture_amount: obj.fill_texture_amount,
            fill_texture_transparent: obj.fill_texture_transparent,
        });
        self.style_library = crate::doc::StyleLibrary::CurrentDocument;
        self.selected_style_idx = Some(self.doc().styles.len() - 1);
        self.doc_mut().dirty = true;
        self.status = format!("Saved new style preset: {name}");
    }

    pub fn insert_auto_shape(&mut self, kind: AutoShapeKind) {
        let c = Vec2::new(
            self.doc().page().width * 0.5,
            self.doc().page().height * 0.5,
        );
        self.insert_auto_shape_at(kind, c);
    }

    pub fn insert_auto_shape_at(&mut self, kind: AutoShapeKind, center: Vec2) {
        self.push_undo("Insert Auto Shape");
        let params = crate::doc::SmartShapeParams::default_for(kind, center);
        let shape = params.build_shape();
        let mut obj = Obj::new(shape, Some(self.fill), Some(self.stroke));
        obj.name = kind.label().to_string();
        obj.width = 2.0;
        obj.smart_shape = Some(params);
        let idx = self.push_object(obj);
        self.select_single(Some(idx));
        self.status = format!("Inserted Auto Shape: {}", kind.label());
    }

    /// Apply updated `SmartShapeParams` to the selected object and regenerate its vector geometry.
    pub fn update_selected_smart_shape(&mut self, smart: crate::doc::SmartShapeParams) {
        self.push_undo("Update Smart Shape");
        self.with_selected_mut(|obj| {
            obj.kind = smart.build_shape();
            obj.smart_shape = Some(smart);
        });
        self.status = format!("Updated {}", smart.kind.label());
    }

    pub fn insert_special_glyph(&mut self, glyph: &str) {
        if let Some(obj) = self.selected_object()
            && let Shape::Text { mut text, .. } = obj.kind
        {
            text.push_str(glyph);
            self.push_undo("Insert Character");
            self.set_selected_text(text);
            self.status = format!("Appended '{glyph}' to selected text");
            return;
        }
        self.push_undo("Insert Character");
        let c = Vec2::new(
            self.doc().page().width * 0.5,
            self.doc().page().height * 0.5,
        );
        let obj = Obj::new(
            Shape::Text {
                at: c,
                text: glyph.to_string(),
                size: 36.0,
                bold: false,
                italic: false,
                font_family: "Sans-Serif".to_string(),
            },
            Some(self.fill),
            None,
        );
        let idx = self.push_object(obj);
        self.select_single(Some(idx));
        self.status = format!("Inserted special character '{glyph}'");
    }

    pub fn insert_slice(&mut self, is_hotspot: bool) {
        self.push_undo(if is_hotspot {
            "Add Hotspot"
        } else {
            "Add Slice"
        });
        let (lo, hi) = self
            .selected_object()
            .and_then(|o| o.bounds())
            .unwrap_or_else(|| {
                let c = Vec2::new(
                    self.doc().page().width * 0.5,
                    self.doc().page().height * 0.5,
                );
                (c - Vec2::new(80.0, 30.0), c + Vec2::new(80.0, 30.0))
            });
        let obj = Obj::new(
            Shape::Slice {
                min: lo,
                max: hi,
                url: "https://github.com/aliasfoxkde/FireCraft".to_string(),
                alt: "FireCraft Slice".to_string(),
                target: "_self".to_string(),
                format: "PNG32".to_string(),
                is_hotspot,
                hotspot_shape: crate::doc::HotspotShape::Rectangle,
                behaviors: Vec::new(),
            },
            None,
            None,
        );
        let idx = self.push_object(obj);
        self.select_single(Some(idx));
        self.show_slices = true;
        self.status = if is_hotspot {
            "Web Hotspot created on Web Layer".to_string()
        } else {
            "Web Slice created on Web Layer".to_string()
        };
    }

    pub fn create_slice_from_selection(&mut self) {
        self.insert_slice(false);
    }

    // ---- Path, Alignment, Color & Document Commands ------------------------

    pub(crate) fn obj_to_polygon_points(obj: &Obj) -> Vec<Vec2> {
        match &obj.kind {
            Shape::Rect { min, max, .. } => {
                let lo = min.min(*max);
                let hi = min.max(*max);
                vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)]
            }
            Shape::Ellipse { center, radius, .. } => (0..24)
                .map(|i| {
                    let t = i as f32 / 24.0 * std::f32::consts::TAU;
                    *center + Vec2::new(radius.x * t.cos(), radius.y * t.sin())
                })
                .collect(),
            Shape::Polygon {
                center,
                radius,
                sides,
                star_inner,
                angle_rad,
            } => Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad),
            Shape::Path {
                points,
                closed,
                handles,
            } => crate::geometry::flatten_path(points, handles, *closed, 0.5),
            Shape::Line { a, b } => vec![*a, *b],
            _ => obj
                .bounds()
                .map(|(lo, hi)| vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)])
                .unwrap_or_default(),
        }
    }

    pub(super) fn obj_to_path_with_handles(obj: &Obj) -> (Vec<Vec2>, Vec<crate::doc::PathHandles>) {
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
                self.status = "Text outlines are not available; the text object was left unchanged"
                    .to_string();
                return;
            }
            Shape::Path { .. } => {
                self.status = "Selection is already an editable Vector Path".to_string();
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
}

#[cfg(test)]
#[path = "object_tests.rs"]
mod tests;
