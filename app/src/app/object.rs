//! Object commands: paths and booleans, symbols, styles, auto-shapes, slices, filters and flatten.

use super::*;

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
            gradient_end: obj.gradient.map(|g| g.end),
            stroke: obj.stroke,
            stroke_width: obj.width,
            effects: obj.effects.clone(),
        });
        self.style_library = crate::doc::StyleLibrary::CurrentDocument;
        self.selected_style_idx = Some(self.doc().styles.len() - 1);
        self.doc_mut().dirty = true;
        self.status = format!("Saved new style preset: {name}");
    }

    pub fn insert_auto_shape(&mut self, kind: AutoShapeKind) {
        self.push_undo("Insert Auto Shape");
        let c = Vec2::new(
            self.doc().page().width * 0.5,
            self.doc().page().height * 0.5,
        );
        let params = crate::doc::SmartShapeParams::default_for(kind, c);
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

    pub(super) fn ellipse_to_path_with_handles(
        center: Vec2,
        radius: Vec2,
    ) -> (Vec<Vec2>, Vec<crate::doc::PathHandles>) {
        let rx = radius.x.abs();
        let ry = radius.y.abs();
        let kx = rx * 0.552_284_8;
        let ky = ry * 0.552_284_8;
        (
            vec![
                center + Vec2::new(0.0, -ry),
                center + Vec2::new(rx, 0.0),
                center + Vec2::new(0.0, ry),
                center + Vec2::new(-rx, 0.0),
            ],
            vec![
                crate::doc::PathHandles {
                    incoming: Vec2::new(-kx, 0.0),
                    outgoing: Vec2::new(kx, 0.0),
                },
                crate::doc::PathHandles {
                    incoming: Vec2::new(0.0, -ky),
                    outgoing: Vec2::new(0.0, ky),
                },
                crate::doc::PathHandles {
                    incoming: Vec2::new(kx, 0.0),
                    outgoing: Vec2::new(-kx, 0.0),
                },
                crate::doc::PathHandles {
                    incoming: Vec2::new(0.0, ky),
                    outgoing: Vec2::new(0.0, -ky),
                },
            ],
        )
    }

    pub(super) fn rect_to_path_with_handles(
        min: Vec2,
        max: Vec2,
        corner_radius: f32,
    ) -> (Vec<Vec2>, Vec<crate::doc::PathHandles>) {
        let lo = min.min(max);
        let hi = min.max(max);
        let radius = corner_radius
            .min((hi.x - lo.x) * 0.5)
            .min((hi.y - lo.y) * 0.5);
        if radius <= 0.5 {
            return (
                vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)],
                vec![crate::doc::PathHandles::default(); 4],
            );
        }
        let k = 0.552_284_8 * radius;
        (
            vec![
                Vec2::new(lo.x + radius, lo.y),
                Vec2::new(hi.x - radius, lo.y),
                Vec2::new(hi.x, lo.y + radius),
                Vec2::new(hi.x, hi.y - radius),
                Vec2::new(hi.x - radius, hi.y),
                Vec2::new(lo.x + radius, hi.y),
                Vec2::new(lo.x, hi.y - radius),
                Vec2::new(lo.x, lo.y + radius),
            ],
            vec![
                crate::doc::PathHandles {
                    incoming: Vec2::new(-k, 0.0),
                    outgoing: Vec2::ZERO,
                },
                crate::doc::PathHandles {
                    incoming: Vec2::ZERO,
                    outgoing: Vec2::new(k, 0.0),
                },
                crate::doc::PathHandles {
                    incoming: Vec2::new(0.0, -k),
                    outgoing: Vec2::ZERO,
                },
                crate::doc::PathHandles {
                    incoming: Vec2::ZERO,
                    outgoing: Vec2::new(0.0, k),
                },
                crate::doc::PathHandles {
                    incoming: Vec2::new(k, 0.0),
                    outgoing: Vec2::ZERO,
                },
                crate::doc::PathHandles {
                    incoming: Vec2::ZERO,
                    outgoing: Vec2::new(-k, 0.0),
                },
                crate::doc::PathHandles {
                    incoming: Vec2::new(0.0, k),
                    outgoing: Vec2::ZERO,
                },
                crate::doc::PathHandles {
                    incoming: Vec2::ZERO,
                    outgoing: Vec2::new(0.0, -k),
                },
            ],
        )
    }

    pub(super) fn obj_to_path_with_handles(obj: &Obj) -> (Vec<Vec2>, Vec<crate::doc::PathHandles>) {
        match &obj.kind {
            Shape::Rect {
                min,
                max,
                corner_radius,
                ..
            } => Self::rect_to_path_with_handles(*min, *max, *corner_radius),
            Shape::Ellipse { center, radius, .. } => {
                Self::ellipse_to_path_with_handles(*center, *radius)
            }
            Shape::Path {
                points, handles, ..
            } => {
                let mut h = handles.clone();
                if h.len() != points.len() {
                    h.resize(points.len(), crate::doc::PathHandles::default());
                }
                (points.clone(), h)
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
                        objs[first_idx].kind = Shape::Path {
                            points: ext,
                            closed: true,
                            handles: vec![],
                        };
                        objs[first_idx].path_holes = holes;
                        objs[first_idx].smart_shape = None;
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
                                child.name = "Path".to_string();
                                child
                            })
                            .collect();
                        objs[first_idx].kind = Shape::Group { children };
                        objs[first_idx].path_holes.clear();
                        objs[first_idx].smart_shape = None;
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
            Shape::Rect {
                min,
                max,
                corner_radius,
                ..
            } => {
                let (points, handles) = Self::rect_to_path_with_handles(*min, *max, *corner_radius);
                Shape::Path {
                    points,
                    closed: true,
                    handles,
                }
            }
            Shape::Ellipse { center, radius, .. } => {
                let (pts, hdls) = Self::ellipse_to_path_with_handles(*center, *radius);
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: hdls,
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

    /// Slices the selected object (or topmost object crossed by `a..b`) into two pieces along the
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
        let (layer, idx) = if let Some(sel_idx) = self.selected {
            (self.selected_layer, sel_idx)
        } else {
            // Search all visible, unlocked layers top-to-bottom so Knife works on any visible vector.
            let layers = &self.doc().page().layers;
            let found = layers.iter().enumerate().rev().find_map(|(li, l)| {
                if !crate::doc::layer_effective_visible(layers, li) || l.locked {
                    return None;
                }
                l.objects
                    .iter()
                    .rposition(|o| {
                        o.visible
                            && !o.locked
                            && is_vector_cuttable(o)
                            && o.bounds().is_some_and(|(lo, hi)| {
                                hi.x >= seg_lo.x
                                    && lo.x <= seg_hi.x
                                    && hi.y >= seg_lo.y
                                    && lo.y <= seg_hi.y
                            })
                    })
                    .map(|oi| (li, oi))
            });
            let Some((li, oi)) = found else {
                self.status = "Knife: drag across a vector object to cut it".to_string();
                return;
            };
            self.selected_layer = li;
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
        let mut second = orig.clone();
        second.name = format!("{} (Cut)", orig.name);
        second.smart_shape = None;
        second.kind = Shape::Path {
            points: right_pts,
            closed: true,
            handles: right_hdls,
        };
        second.path_triangulation_cache = crate::geometry::PathTriangulationCache::default();
        if let Some(l) = self.doc_mut().page_mut().layers.get_mut(layer) {
            l.objects[idx].smart_shape = None;
            l.objects[idx].kind = Shape::Path {
                points: left_pts,
                closed: true,
                handles: left_hdls,
            };
            l.objects[idx].path_triangulation_cache =
                crate::geometry::PathTriangulationCache::default();
            l.objects.insert(idx + 1, second);
        }
        self.select_single(Some(idx));
        self.doc_mut().page_mut().sync_state();
        self.textures.clear();
        self.status = "Knife cut object into 2 pieces".to_string();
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
        if let Some((lo, hi)) = self.selected_object().and_then(|o| o.bounds()) {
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
        let Some(obj) = self.selected_object() else {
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
        self.with_selected_mut(|obj| {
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
        self.with_selected_mut(|obj| {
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
        self.with_selected_mut(|obj| {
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

    /// Deletes a layer, reparenting its sublayers to its own parent and keeping
    /// the remaining parent indices valid.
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
        let doc = self.doc().clone();
        self.sessions
            .push(crate::session::DocumentSession::new(id, doc));
        self.active_session = self.sessions.len() - 1;
        self.status = "Duplicated window".to_string();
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
        let Some((name, doc)) = self.user_templates.get(idx).cloned() else {
            return;
        };
        let id = self.allocate_session_id();
        self.sessions
            .push(crate::session::DocumentSession::new(id, doc));
        self.active_session = self.sessions.len() - 1;
        self.status = format!("Opened template '{name}'");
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

    /// Moves a layer to another index in one undoable step, keeping it selected.
    pub fn move_layer(&mut self, from: usize, to: usize) {
        let count = self.doc().page().layers.len();
        if from >= count || to >= count || from == to {
            return;
        }
        self.push_undo("Reorder Layers");
        {
            let page = self.doc_mut().page_mut();
            let layer = page.layers.remove(from);
            page.layers.insert(to, layer);
            // Parent links are indices: remap them through the same permutation.
            let remap = |index: usize| -> usize {
                if index == from {
                    to
                } else if from < to && index > from && index <= to {
                    index - 1
                } else if to < from && index >= to && index < from {
                    index + 1
                } else {
                    index
                }
            };
            for layer in page.layers.iter_mut() {
                layer.parent = layer.parent.map(remap);
            }
            crate::doc::sanitize_layer_parents(&mut page.layers);
            page.sync_state();
        }
        self.doc_mut().dirty = true;
        self.selected_layer = to;
        self.status = format!("Moved layer to position {}", to + 1);
    }

    /// Returns whether the currently selected layer can move up in the Layers stack
    /// (higher z-order, without crossing above a pinned Web Layer).
    pub fn can_move_selected_layer_up(&self) -> bool {
        let layers = &self.doc().page().layers;
        let li = self.selected_layer;
        li + 1 < layers.len() && !layers[li].is_web_layer && !layers[li + 1].is_web_layer
    }

    /// Returns whether the currently selected layer can move down in the Layers stack.
    pub fn can_move_selected_layer_down(&self) -> bool {
        let layers = &self.doc().page().layers;
        let li = self.selected_layer;
        li > 0 && li < layers.len() && !layers[li].is_web_layer && !layers[li - 1].is_web_layer
    }

    /// Move the selected layer one slot higher in the Layers panel (towards front).
    pub fn move_selected_layer_up(&mut self) {
        if self.can_move_selected_layer_up() {
            let li = self.selected_layer;
            self.move_layer(li, li + 1);
        }
    }

    /// Move the selected layer one slot lower in the Layers panel (towards back).
    pub fn move_selected_layer_down(&mut self) {
        if self.can_move_selected_layer_down() {
            let li = self.selected_layer;
            self.move_layer(li, li - 1);
        }
    }

    /// Duplicate the currently selected non-web layer directly above itself.
    pub fn duplicate_selected_layer(&mut self) {
        let li = self.selected_layer;
        let layers = &self.doc().page().layers;
        let Some(orig) = layers.get(li).cloned() else {
            return;
        };
        if orig.is_web_layer {
            self.status = "Web Layer cannot be duplicated".to_string();
            return;
        }
        self.push_undo("Duplicate Layer");
        let mut copy = orig;
        copy.name = format!("{} copy", copy.name);
        let insert_at = li + 1;
        {
            let page = self.doc_mut().page_mut();
            page.layers.insert(insert_at, copy);
            for layer in page.layers.iter_mut() {
                if let Some(parent) = layer.parent
                    && parent >= insert_at
                {
                    layer.parent = Some(parent + 1);
                }
            }
            crate::doc::sanitize_layer_parents(&mut page.layers);
            page.sync_state();
        }
        self.doc_mut().dirty = true;
        self.selected_layer = insert_at;
        self.clear_selection();
        self.status = format!("Duplicated layer at position {}", insert_at + 1);
    }

    /// Hide every other non-web layer so only the active layer is visible.
    pub fn solo_selected_layer(&mut self) {
        let li = self.selected_layer;
        self.push_undo("Solo Layer");
        {
            let page = self.doc_mut().page_mut();
            for (idx, layer) in page.layers.iter_mut().enumerate() {
                if !layer.is_web_layer {
                    layer.visible = idx == li;
                }
            }
            page.sync_state();
        }
        self.doc_mut().dirty = true;
        self.status = "Soloed selected layer".to_string();
    }

    /// Make every layer on the active page visible.
    pub fn show_all_layers(&mut self) {
        self.push_undo("Show All Layers");
        {
            let page = self.doc_mut().page_mut();
            for layer in &mut page.layers {
                layer.visible = true;
            }
            page.sync_state();
        }
        self.doc_mut().dirty = true;
        self.status = "All layers visible".to_string();
    }

    pub fn round_selected_path_points(&mut self, delta_radius: f32) {
        let Some(obj) = self.selected_object() else {
            return;
        };
        if let Shape::Rect { corner_radius, .. } = obj.kind {
            let next = (corner_radius + delta_radius).clamp(0.0, 120.0);
            self.set_selected_corner_radius(next);
            self.status = format!("Adjusted corner roundness to {next:.0}px");
        } else {
            self.status =
                "Freeform corner rounding is unavailable; the path was left unchanged".to_string();
        }
    }

    /// Replaces each corner of the selected path with a tangent circular arc.
    pub fn fillet_selected_path_points(&mut self, radius: f32) {
        let path = self.selected_object().and_then(|obj| match &obj.kind {
            Shape::Path { points, closed, .. } => Some((points.clone(), *closed)),
            _ => None,
        });
        let Some((points, closed)) = path else {
            self.status = "Convert the selection to a path first".to_string();
            return;
        };
        if points.len() < 3 {
            self.status = "A fillet needs at least three path points".to_string();
            return;
        }
        let mut work = points.clone();
        if closed {
            work.push(points[0]);
        }
        let mut filleted = crate::geometry::fillet_polyline(&work, radius, 4);
        if closed && filleted.len() > 1 {
            filleted.pop();
        }
        self.push_undo("Fillet Points");
        self.with_selected_mut(|obj| {
            if let Shape::Path {
                points, handles, ..
            } = &mut obj.kind
            {
                *points = filleted.clone();
                handles.clear();
            }
        });
        self.status = format!("Filleted path corners (radius {radius:.0} px)");
    }

    pub fn align_selected_path_points(&mut self, horizontal: bool) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select two or more path anchors to align".to_string();
            return;
        };
        let Shape::Path { points, .. } = &obj.kind else {
            self.status = "Convert the selection to a path first".to_string();
            return;
        };
        let mut selected = self.selected_path_nodes.clone();
        selected.retain(|&index| index < points.len());
        selected.sort_unstable();
        selected.dedup();
        if selected.len() < 2 {
            self.status = "Shift-click at least two path anchors to align them".to_string();
            return;
        }
        let avg = selected
            .iter()
            .map(|&index| {
                if horizontal {
                    points[index].y
                } else {
                    points[index].x
                }
            })
            .sum::<f32>()
            / selected.len() as f32;
        self.push_undo("Align Path Points");
        self.with_selected_mut(|obj| {
            if let Shape::Path { points, .. } = &mut obj.kind {
                for &index in &selected {
                    if horizontal {
                        points[index].y = avg;
                    } else {
                        points[index].x = avg;
                    }
                }
            }
        });
        self.status = if horizontal {
            "Aligned path points horizontally".to_string()
        } else {
            "Aligned path points vertically".to_string()
        };
    }

    pub fn snap_selected_to_pixel(&mut self) {
        self.push_undo("Snap to Pixel");
        self.with_selected_mut(|obj| {
            if let Shape::Path { points, .. } = &mut obj.kind {
                for p in points {
                    p.x = p.x.round();
                    p.y = p.y.round();
                }
            } else if let Some((lo, hi)) = obj.bounds() {
                obj.set_bounds(
                    Vec2::new(lo.x.round(), lo.y.round()),
                    Vec2::new(hi.x.round(), hi.y.round()),
                );
            }
        });
        self.status = "Snapped selection coordinates to pixel grid".to_string();
    }

    pub fn convert_stroke_to_fill(&mut self) {
        self.push_undo("Convert Stroke to Fill");
        let default_stroke = self.stroke;
        self.with_selected_mut(|obj| {
            let sc = obj.stroke.unwrap_or(default_stroke);
            obj.fill = Some(sc);
            obj.stroke = None;
        });
        self.status = "Converted stroke outline to filled shape".to_string();
    }

    pub fn apply_color_command(&mut self, cmd: &str) {
        if self.selected.is_none() {
            self.status = "Select an object first".to_string();
            return;
        }
        self.push_undo("Adjust Color");
        let xform = |c: Color32| -> Color32 {
            let (r, g, b, a) = (c.r() as f32, c.g() as f32, c.b() as f32, c.a());
            match cmd {
                "brighten" => Color32::from_rgba_unmultiplied(
                    (r * 1.18).min(255.0) as u8,
                    (g * 1.18).min(255.0) as u8,
                    (b * 1.18).min(255.0) as u8,
                    a,
                ),
                "darken" => Color32::from_rgba_unmultiplied(
                    (r * 0.82) as u8,
                    (g * 0.82) as u8,
                    (b * 0.82) as u8,
                    a,
                ),
                "contrast" => {
                    let f = |v: f32| ((v - 128.0) * 1.25 + 128.0).clamp(0.0, 255.0) as u8;
                    Color32::from_rgba_unmultiplied(f(r), f(g), f(b), a)
                }
                "invert" => {
                    Color32::from_rgba_unmultiplied(255 - c.r(), 255 - c.g(), 255 - c.b(), a)
                }
                "grayscale" => {
                    let y = (0.299 * r + 0.587 * g + 0.114 * b).round() as u8;
                    Color32::from_rgba_unmultiplied(y, y, y, a)
                }
                "sepia" => {
                    let tr = (0.393 * r + 0.769 * g + 0.189 * b).min(255.0) as u8;
                    let tg = (0.349 * r + 0.686 * g + 0.168 * b).min(255.0) as u8;
                    let tb = (0.272 * r + 0.534 * g + 0.131 * b).min(255.0) as u8;
                    Color32::from_rgba_unmultiplied(tr, tg, tb, a)
                }
                _ => c,
            }
        };
        self.with_selected_mut(|obj| {
            obj.fill = obj.fill.map(xform);
            obj.stroke = obj.stroke.map(xform);
            if let Shape::Bitmap { pixels, .. } = &mut obj.kind {
                for px in pixels.as_chunks_mut::<4>().0 {
                    let c = xform(Color32::from_rgba_unmultiplied(px[0], px[1], px[2], px[3]));
                    px[0] = c.r();
                    px[1] = c.g();
                    px[2] = c.b();
                }
            }
        });
        self.textures.clear();
        self.status = format!("Applied color filter: {cmd}");
    }

    pub fn flatten_selected_to_bitmap(&mut self) {
        let mut indices = if !self.selected_set.is_empty() {
            self.selected_set.clone()
        } else if let Some(idx) = self.selected {
            vec![idx]
        } else {
            return;
        };
        indices.sort_unstable();
        let layer = self.selected_layer;
        let objs: Vec<Obj> = {
            let Some(l) = self.doc().page().layers.get(layer) else {
                return;
            };
            indices
                .iter()
                .filter_map(|&i| l.objects.get(i).cloned())
                .collect()
        };
        if objs.is_empty() {
            return;
        }
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = Vec2::splat(f32::NEG_INFINITY);
        for o in &objs {
            if let Some((mut a, mut b)) = o.bounds() {
                if o.stroke.is_some() && o.width > 0.0 {
                    let sw = (o.width * 0.5).ceil();
                    a -= Vec2::splat(sw);
                    b += Vec2::splat(sw);
                }
                let orig_a = a;
                let orig_b = b;
                for eff in &o.effects {
                    if !eff.is_enabled() {
                        continue;
                    }
                    match eff {
                        crate::doc::LiveEffect::DropShadow {
                            distance,
                            angle_deg,
                            blur,
                            ..
                        } => {
                            let rad = angle_deg.to_radians();
                            let dx = distance * rad.cos();
                            let dy = distance * rad.sin();
                            let pad = blur.max(0.0) * 1.5 + 2.0;
                            a.x = a.x.min(orig_a.x + dx - pad);
                            a.y = a.y.min(orig_a.y + dy - pad);
                            b.x = b.x.max(orig_b.x + dx + pad);
                            b.y = b.y.max(orig_b.y + dy + pad);
                        }
                        crate::doc::LiveEffect::Glow {
                            radius,
                            inner: false,
                            ..
                        }
                        | crate::doc::LiveEffect::GaussianBlur { radius, .. } => {
                            let pad = radius.max(0.0) * 1.5 + 2.0;
                            a -= Vec2::splat(pad);
                            b += Vec2::splat(pad);
                        }
                        _ => {}
                    }
                }
                lo = lo.min(a);
                hi = hi.max(b);
            }
        }
        if !lo.x.is_finite() || !hi.x.is_finite() {
            return;
        }
        self.push_undo("Flatten Selection");
        let img = crate::formats::rasterize_selection(&objs, lo, hi, &self.doc().symbols);
        let (w, h) = (img.width() as f32, img.height() as f32);
        let first_idx = indices[0];
        if let Some(l) = self.doc_mut().page_mut().layers.get_mut(layer) {
            for &i in indices.iter().rev() {
                if i < l.objects.len() {
                    l.objects.remove(i);
                }
            }
            let mut flat = Obj::new(
                Shape::Bitmap {
                    at: lo,
                    pixels: img.into_raw().into(),
                    size: Vec2::new(w, h),
                    pixel_size: Vec2::new(w, h),
                },
                None,
                None,
            );
            flat.name = format!("Flattened Bitmap ({:.0}×{:.0})", w, h);
            let insert_at = first_idx.min(l.objects.len());
            l.objects.insert(insert_at, flat);
            self.select_single(Some(insert_at));
        }
        self.doc_mut().page_mut().sync_state();
        self.textures.clear();
        self.status = format!(
            "Flattened {} object(s) to Bitmap ({:.0}×{:.0})",
            objs.len(),
            w,
            h
        );
    }

    pub fn copy_selected_css(&mut self) {
        if let Some(obj) = self.selected_object() {
            let css = crate::formats::generate_css_for_object(&obj);
            self.ctx.copy_text(css);
            self.library_tab = 4; // Focus CSS tab
            self.status = "Copied CSS3 rules to clipboard".to_string();
        }
    }

    /// Runs one saved command by name.
    ///
    /// An unknown name is reported in the status line: replaying the last
    /// action instead would do something the user never asked for.
    pub fn execute_saved_command(&mut self, cmd: &str) {
        match cmd {
            "Add Drop Shadow Card" => self.command_add_shadow_card(),
            "Add Picture Frame" => self.command_add_picture_frame(),
            "Distribute 3×3 Guides" => self.command_add_thirds_guides(),
            "Convert Selection to Grayscale" => self.apply_color_command("grayscale"),
            "Create Slice from Selection" => self.create_slice_from_selection(),
            other => self.status = format!("Unknown saved command: {other}"),
        }
    }

    pub fn command_add_picture_frame(&mut self) {
        self.push_undo("Add Picture Frame");
        let (w, h) = (self.doc().page().width, self.doc().page().height);
        let mut frame = Obj::new(
            Shape::Rect {
                min: Vec2::new(16.0, 16.0),
                max: Vec2::new(w - 16.0, h - 16.0),
                corner_radius: 6.0,
                filled: false,
            },
            None,
            Some(self.stroke),
        );
        frame.name = "Picture Frame".to_string();
        frame.width = 8.0;
        let idx = self.push_object(frame);
        self.select_single(Some(idx));
        self.status = "Added Picture Frame".to_string();
    }

    pub fn command_add_shadow_card(&mut self) {
        self.push_undo("Add Shadow Card");
        let c = Vec2::new(
            self.doc().page().width * 0.5,
            self.doc().page().height * 0.5,
        );
        let mut card = Obj::new(
            Shape::Rect {
                min: c - Vec2::new(120.0, 75.0),
                max: c + Vec2::new(120.0, 75.0),
                corner_radius: 12.0,
                filled: true,
            },
            Some(self.fill),
            Some(self.stroke),
        );
        card.name = "UI Card".to_string();
        card.effects.push(LiveEffect::DropShadow {
            distance: 6.0,
            angle_deg: 45.0,
            blur: 8.0,
            color: Color32::from_black_alpha(150),
            enabled: true,
        });
        let idx = self.push_object(card);
        self.select_single(Some(idx));
        self.status = "Added UI Card with Drop Shadow".to_string();
    }

    pub fn command_add_thirds_guides(&mut self) {
        let page = self.doc_mut().page_mut();
        let (w, h) = (page.width, page.height);
        page.guides_v = vec![w / 3.0, w * 2.0 / 3.0];
        page.guides_h = vec![h / 3.0, h * 2.0 / 3.0];
        self.show_guides = true;
        self.status = "Added 3×3 rule-of-thirds guides".to_string();
    }
}

fn segment_intersection(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> Option<Vec2> {
    let r = a2 - a1;
    let s = b2 - b1;
    let denom = r.x * s.y - r.y * s.x;
    if denom.abs() < 1e-6 {
        return None;
    }
    let diff = b1 - a1;
    let t = (diff.x * s.y - diff.y * s.x) / denom;
    let u = (diff.x * r.y - diff.y * r.x) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(a1 + r * t)
    } else {
        None
    }
}

fn eval_cubic(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let u = 1.0 - t;
    p0 * (u * u * u) + p1 * (3.0 * u * u * t) + p2 * (3.0 * u * t * t) + p3 * (t * t * t)
}

fn lerp_vec2(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    a + (b - a) * t
}

type CubicSeg = (Vec2, Vec2, Vec2, Vec2);

fn split_cubic(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> (CubicSeg, CubicSeg) {
    let q0 = lerp_vec2(p0, p1, t);
    let q1 = lerp_vec2(p1, p2, t);
    let q2 = lerp_vec2(p2, p3, t);
    let r0 = lerp_vec2(q0, q1, t);
    let r1 = lerp_vec2(q1, q2, t);
    let s = lerp_vec2(r0, r1, t);
    ((p0, q0, r0, s), (s, r1, q2, p3))
}

fn shape_to_closed_cubic_path(kind: &Shape) -> Option<(Vec<Vec2>, Vec<PathHandles>)> {
    match kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            let lo = min.min(*max);
            let hi = min.max(*max);
            let cr = (*corner_radius)
                .min((hi.x - lo.x) * 0.5)
                .min((hi.y - lo.y) * 0.5);
            if cr > 0.5 {
                let k = 0.552_284_8 * cr;
                let pts = vec![
                    Vec2::new(lo.x + cr, lo.y),
                    Vec2::new(hi.x - cr, lo.y),
                    Vec2::new(hi.x, lo.y + cr),
                    Vec2::new(hi.x, hi.y - cr),
                    Vec2::new(hi.x - cr, hi.y),
                    Vec2::new(lo.x + cr, hi.y),
                    Vec2::new(lo.x, hi.y - cr),
                    Vec2::new(lo.x, lo.y + cr),
                ];
                let hdls = vec![
                    PathHandles {
                        incoming: Vec2::new(-k, 0.0),
                        outgoing: Vec2::ZERO,
                    },
                    PathHandles {
                        incoming: Vec2::ZERO,
                        outgoing: Vec2::new(k, 0.0),
                    },
                    PathHandles {
                        incoming: Vec2::new(0.0, -k),
                        outgoing: Vec2::ZERO,
                    },
                    PathHandles {
                        incoming: Vec2::ZERO,
                        outgoing: Vec2::new(0.0, k),
                    },
                    PathHandles {
                        incoming: Vec2::new(k, 0.0),
                        outgoing: Vec2::ZERO,
                    },
                    PathHandles {
                        incoming: Vec2::ZERO,
                        outgoing: Vec2::new(-k, 0.0),
                    },
                    PathHandles {
                        incoming: Vec2::new(0.0, k),
                        outgoing: Vec2::ZERO,
                    },
                    PathHandles {
                        incoming: Vec2::ZERO,
                        outgoing: Vec2::new(0.0, -k),
                    },
                ];
                Some((pts, hdls))
            } else {
                Some((
                    vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)],
                    vec![PathHandles::default(); 4],
                ))
            }
        }
        Shape::Ellipse { center, radius, .. } => {
            let rx = radius.x.abs();
            let ry = radius.y.abs();
            let kx = rx * 0.552_284_8;
            let ky = ry * 0.552_284_8;
            let pts = vec![
                *center + Vec2::new(0.0, -ry),
                *center + Vec2::new(rx, 0.0),
                *center + Vec2::new(0.0, ry),
                *center + Vec2::new(-rx, 0.0),
            ];
            let hdls = vec![
                PathHandles {
                    incoming: Vec2::new(-kx, 0.0),
                    outgoing: Vec2::new(kx, 0.0),
                },
                PathHandles {
                    incoming: Vec2::new(0.0, -ky),
                    outgoing: Vec2::new(0.0, ky),
                },
                PathHandles {
                    incoming: Vec2::new(kx, 0.0),
                    outgoing: Vec2::new(-kx, 0.0),
                },
                PathHandles {
                    incoming: Vec2::new(0.0, ky),
                    outgoing: Vec2::new(0.0, -ky),
                },
            ];
            Some((pts, hdls))
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts = Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
            let n = pts.len();
            Some((pts, vec![PathHandles::default(); n]))
        }
        Shape::Path {
            points,
            closed: true,
            handles,
        } => {
            let mut h = handles.clone();
            h.resize(points.len(), PathHandles::default());
            Some((points.clone(), h))
        }
        Shape::Gradient { min, max, .. } => {
            let lo = min.min(*max);
            let hi = min.max(*max);
            Some((
                vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)],
                vec![PathHandles::default(); 4],
            ))
        }
        _ => None,
    }
}

/// Split a closed cubic Bézier contour against the half-plane defined by `(a, b)`, preserving
/// exact curve tangents along the kept arcs and closing with straight chords along the cut line.
fn clip_cubic_path_halfplane(
    points: &[Vec2],
    handles: &[PathHandles],
    a: Vec2,
    b: Vec2,
    keep_left: bool,
) -> (Vec<Vec2>, Vec<PathHandles>) {
    let n = points.len();
    if n < 3 {
        return (Vec::new(), Vec::new());
    }
    let dir = b - a;
    let len = dir.length().max(1.0);
    let side = |p: Vec2| -> f32 {
        let cross = (dir.x * (p.y - a.y) - dir.y * (p.x - a.x)) / len;
        if keep_left { cross } else { -cross }
    };

    // Subdivide any segment crossing the cut line into monotonic atomic cubic pieces.
    let mut pieces: Vec<(Vec2, Vec2, Vec2, Vec2)> = Vec::with_capacity(n + 4);
    for i in 0..n {
        let j = (i + 1) % n;
        let h0 = handles.get(i).copied().unwrap_or_default();
        let h1 = handles.get(j).copied().unwrap_or_default();
        let p0 = points[i];
        let p1 = p0 + h0.outgoing;
        let p3 = points[j];
        let p2 = p3 + h1.incoming;

        let mut roots = Vec::new();
        const SAMPLES: usize = 24;
        let mut t_prev = 0.0_f32;
        let mut d_prev = side(p0);
        for s in 1..=SAMPLES {
            let t_cur = s as f32 / SAMPLES as f32;
            let d_cur = side(eval_cubic(p0, p1, p2, p3, t_cur));
            if (d_prev > 1e-4 && d_cur < -1e-4) || (d_prev < -1e-4 && d_cur > 1e-4) {
                let mut lo = t_prev;
                let mut hi = t_cur;
                let mut d_lo = d_prev;
                for _ in 0..16 {
                    let mid = 0.5 * (lo + hi);
                    let d_mid = side(eval_cubic(p0, p1, p2, p3, mid));
                    if (d_lo > 0.0 && d_mid > 0.0) || (d_lo < 0.0 && d_mid < 0.0) {
                        lo = mid;
                        d_lo = d_mid;
                    } else {
                        hi = mid;
                    }
                }
                let t_root = 0.5 * (lo + hi);
                if t_root > 1e-3 && t_root < 1.0 - 1e-3 {
                    roots.push(t_root);
                }
            }
            t_prev = t_cur;
            d_prev = d_cur;
        }

        let mut cur = (p0, p1, p2, p3);
        let mut t_offset = 0.0_f32;
        for r in roots {
            let local_t = ((r - t_offset) / (1.0 - t_offset)).clamp(1e-4, 1.0 - 1e-4);
            let (first, rest) = split_cubic(cur.0, cur.1, cur.2, cur.3, local_t);
            pieces.push(first);
            cur = rest;
            t_offset = r;
        }
        pieces.push(cur);
    }

    // Keep pieces whose midpoint is on the kept side of the half-plane.
    let kept: Vec<(Vec2, Vec2, Vec2, Vec2)> = pieces
        .into_iter()
        .filter(|&(p0, p1, p2, p3)| side(eval_cubic(p0, p1, p2, p3, 0.5)) >= -1e-3)
        .collect();
    if kept.is_empty() {
        return (Vec::new(), Vec::new());
    }

    // Chain contiguous kept cubic pieces into a closed contour; gaps across the cut line become
    // straight chords (zero handles at those endpoints).
    let mut out_pts: Vec<Vec2> = Vec::with_capacity(kept.len() + 2);
    let mut out_hdls: Vec<PathHandles> = Vec::with_capacity(kept.len() + 2);
    for idx in 0..kept.len() {
        let (p0, p1, p2, p3) = kept[idx];
        let prev = kept[(idx + kept.len() - 1) % kept.len()];
        let prev_connected = (prev.3 - p0).length_sq() <= 0.25;

        if out_pts.is_empty() || !prev_connected {
            out_pts.push(p0);
            out_hdls.push(PathHandles {
                incoming: Vec2::ZERO,
                outgoing: p1 - p0,
            });
        } else if let Some(last_h) = out_hdls.last_mut() {
            last_h.outgoing = p1 - p0;
        }

        out_pts.push(p3);
        out_hdls.push(PathHandles {
            incoming: p2 - p3,
            outgoing: Vec2::ZERO,
        });
    }

    // Avoid duplicating the start point when the last segment closes cleanly back to out_pts[0].
    if out_pts.len() >= 2 && (out_pts[0] - out_pts[out_pts.len() - 1]).length_sq() <= 0.25 {
        let last_h = out_hdls.pop().unwrap_or_default();
        out_pts.pop();
        if let Some(first_h) = out_hdls.first_mut() {
            first_h.incoming = last_h.incoming;
        }
    }
    (out_pts, out_hdls)
}

fn clip_polygon_halfplane(poly: &[Vec2], a: Vec2, b: Vec2, keep_left: bool) -> Vec<Vec2> {
    if poly.len() < 3 {
        return Vec::new();
    }
    let side = |p: Vec2| -> f32 {
        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if keep_left { cross } else { -cross }
    };
    let mut out = Vec::with_capacity(poly.len() + 2);
    let Some(mut prev) = poly.last().copied() else {
        return Vec::new();
    };
    let mut prev_d = side(prev);
    for &cur in poly {
        let cur_d = side(cur);
        if cur_d >= -1e-4 {
            if prev_d < -1e-4 {
                let t = prev_d / (prev_d - cur_d);
                out.push(prev + (cur - prev) * t);
            }
            out.push(cur);
        } else if prev_d >= -1e-4 {
            let t = prev_d / (prev_d - cur_d);
            out.push(prev + (cur - prev) * t);
        }
        prev = cur;
        prev_d = cur_d;
    }
    out
}

/// Simplify a linear contour while keeping every retained anchor within the given
/// perpendicular-distance tolerance of the original polyline. Closed contours are split
/// at a farthest pair and simplified as two open chains so the seam remains stable.
fn simplify_polyline(points: &[Vec2], closed: bool, tolerance: f32) -> Vec<Vec2> {
    if points.len() <= if closed { 3 } else { 2 } {
        return points.to_vec();
    }
    if !closed {
        return simplify_open_polyline(points, tolerance);
    }

    let start = points[0];
    let split = points
        .iter()
        .enumerate()
        .skip(1)
        .max_by(|(_, a), (_, b)| {
            (**a - start)
                .length_sq()
                .total_cmp(&(**b - start).length_sq())
        })
        .map(|(index, _)| index)
        .unwrap_or(1);
    if split == 0 || split == points.len() - 1 {
        return points.to_vec();
    }

    let mut first = simplify_open_polyline(&points[..=split], tolerance);
    let mut second_chain = points[split..].to_vec();
    second_chain.push(start);
    let second = simplify_open_polyline(&second_chain, tolerance);
    first.extend(
        second
            .into_iter()
            .skip(1)
            .take_while(|point| *point != start),
    );
    if first.len() < 3 {
        points.to_vec()
    } else {
        first
    }
}

fn simplify_open_polyline(points: &[Vec2], tolerance: f32) -> Vec<Vec2> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut spans = vec![(0, points.len() - 1)];
    while let Some((first, last)) = spans.pop() {
        if last <= first + 1 {
            continue;
        }
        let a = points[first];
        let b = points[last];
        let direction = b - a;
        let length_sq = direction.length_sq();
        let mut farthest = (0usize, 0.0f32);
        for (index, point) in points.iter().enumerate().take(last).skip(first + 1) {
            let distance = if length_sq <= f32::EPSILON {
                (*point - a).length()
            } else {
                let t = ((*point - a).dot(direction) / length_sq).clamp(0.0, 1.0);
                (*point - (a + direction * t)).length()
            };
            if distance > farthest.1 {
                farthest = (index, distance);
            }
        }
        if farthest.1 > tolerance {
            keep[farthest.0] = true;
            spans.push((first, farthest.0));
            spans.push((farthest.0, last));
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(point, keep)| keep.then_some(*point))
        .collect()
}

/// Build a consistently oriented `geo::Polygon` from an exterior ring and optional holes.
fn build_oriented_polygon(exterior: &[Vec2], holes: &[Vec<Vec2>]) -> Option<geo::Polygon<f64>> {
    use geo::{LineString, Orient, Polygon, orient::Direction};
    if exterior.len() < 3 || polygon_area(exterior).abs() < 0.5 {
        return None;
    }
    let to_ring = |pts: &[Vec2]| -> LineString<f64> {
        let mut coords: Vec<(f64, f64)> = pts.iter().map(|p| (p.x as f64, p.y as f64)).collect();
        if coords.first() != coords.last() {
            coords.push(coords[0]);
        }
        LineString::from(coords)
    };
    let interiors: Vec<LineString<f64>> = holes
        .iter()
        .filter(|h| h.len() >= 3 && polygon_area(h).abs() >= 0.5)
        .map(|h| to_ring(h))
        .collect();
    let poly = Polygon::new(to_ring(exterior), interiors);
    Some(poly.orient(Direction::Default))
}

impl FireCraft {
    /// Convert any closed vector object (including compound paths with holes and groups)
    /// into an oriented `geo::MultiPolygon<f64>` suitable for `geo::BooleanOps`.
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

/// Apply a boolean path operation between two oriented `geo::MultiPolygon`s.
/// For `"punch"` when `a` is completely inside `b` (so `a - b` is empty), falls back
/// to `b - a` so punching nested shapes works regardless of z-order.
fn apply_geo_boolean(
    a: &geo::MultiPolygon<f64>,
    b: &geo::MultiPolygon<f64>,
    op: &str,
) -> geo::MultiPolygon<f64> {
    use geo::BooleanOps;
    match op {
        "intersect" | "crop" => a.intersection(b),
        "join" => a.xor(b),
        "punch" => {
            let diff = a.difference(b);
            if multipolygon_to_regions(&diff).is_empty() {
                let rev = b.difference(a);
                if !multipolygon_to_regions(&rev).is_empty() {
                    return rev;
                }
            }
            diff
        }
        _ => a.union(b),
    }
}

/// Extract clean `(exterior, holes)` contours from a `geo::MultiPolygon<f64>`.
fn multipolygon_to_regions(mp: &geo::MultiPolygon<f64>) -> Vec<(Vec<Vec2>, Vec<Vec<Vec2>>)> {
    let extract_ring = |ls: &geo::LineString<f64>| -> Option<Vec<Vec2>> {
        let mut pts: Vec<Vec2> =
            ls.0.iter()
                .map(|c| Vec2::new(c.x as f32, c.y as f32))
                .collect();
        if pts.len() > 1 && (pts[0] - *pts.last().unwrap_or(&pts[0])).length_sq() <= 1e-10 {
            pts.pop();
        }
        if pts.len() >= 3 && polygon_area(&pts).abs() >= 0.5 {
            Some(pts)
        } else {
            None
        }
    };
    let mut regions = Vec::new();
    for polygon in &mp.0 {
        let Some(ext) = extract_ring(polygon.exterior()) else {
            continue;
        };
        let holes: Vec<Vec<Vec2>> = polygon
            .interiors()
            .iter()
            .filter_map(extract_ring)
            .collect();
        regions.push((ext, holes));
    }
    regions
}

/// Polygon boolean operations backed by `geo`. `join` is handled separately because it is an
/// endpoint operation, not an area operation.
#[cfg(test)]
pub(super) fn polygon_boolean(a: &[Vec2], b: &[Vec2], op: &str) -> Option<Vec<Vec2>> {
    use geo::MultiPolygon;
    let pa = MultiPolygon::new(vec![build_oriented_polygon(a, &[])?]);
    let pb = MultiPolygon::new(vec![build_oriented_polygon(b, &[])?]);
    let result = apply_geo_boolean(&pa, &pb, op);
    let mut regions = multipolygon_to_regions(&result);
    if regions.len() == 1 && regions[0].1.is_empty() {
        Some(regions.remove(0).0)
    } else {
        None
    }
}

pub(super) fn polygon_area(pts: &[Vec2]) -> f64 {
    let mut area = 0.0_f64;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        area += (a.x as f64) * (b.y as f64) - (b.x as f64) * (a.y as f64);
    }
    area * 0.5
}

#[cfg(test)]
#[path = "object_tests.rs"]
mod tests;
