//! Arrange commands: align, distribute, space, match size, flip, rotate, scale and z-order.

use super::*;

impl FireCraft {
    pub fn align_selected_to_canvas(&mut self, mode: &str) {
        if self.selected_set.is_empty() && self.selected.is_none() {
            return;
        }
        let indices: Vec<usize> = if self.selected_set.is_empty() {
            self.selected.into_iter().collect()
        } else {
            self.selected_set.clone()
        };
        let (cw, ch) = (self.doc().page().width, self.doc().page().height);
        let layer = self.selected_layer;
        let use_canvas = self.align_to_canvas || indices.len() <= 1 || mode == "center_canvas";
        let (ref_lo, ref_hi) = if use_canvas {
            (Vec2::ZERO, Vec2::new(cw, ch))
        } else {
            let mut u_lo = Vec2::splat(f32::MAX);
            let mut u_hi = Vec2::splat(f32::MIN);
            if let Some(l) = self.doc().page().layers.get(layer) {
                for &idx in &indices {
                    if let Some((lo, hi)) = l.objects.get(idx).and_then(|o| o.bounds()) {
                        u_lo = u_lo.min(lo);
                        u_hi = u_hi.max(hi);
                    }
                }
            }
            if u_lo.x > u_hi.x {
                (Vec2::ZERO, Vec2::new(cw, ch))
            } else {
                (u_lo, u_hi)
            }
        };
        let ref_size = ref_hi - ref_lo;
        self.push_undo("Align");
        let page = self.doc_mut().page_mut();
        if let Some(l) = page.layers.get_mut(layer) {
            for &idx in &indices {
                if let Some(obj) = l.objects.get_mut(idx)
                    && let Some((lo, hi)) = obj.bounds()
                {
                    let size = hi - lo;
                    let new_lo = match mode {
                        "left" => Vec2::new(ref_lo.x, lo.y),
                        "center_x" => Vec2::new(ref_lo.x + (ref_size.x - size.x) * 0.5, lo.y),
                        "right" => Vec2::new(ref_hi.x - size.x, lo.y),
                        "top" => Vec2::new(lo.x, ref_lo.y),
                        "center_y" => Vec2::new(lo.x, ref_lo.y + (ref_size.y - size.y) * 0.5),
                        "bottom" => Vec2::new(lo.x, ref_hi.y - size.y),
                        "center_canvas" | "center_both" => Vec2::new(
                            ref_lo.x + (ref_size.x - size.x) * 0.5,
                            ref_lo.y + (ref_size.y - size.y) * 0.5,
                        ),
                        _ => lo,
                    };
                    let delta = new_lo - lo;
                    if delta != Vec2::ZERO {
                        obj.translate(delta);
                    }
                }
            }
        }
        page.sync_state();
        self.status = format!(
            "Aligned {} object(s) ({mode}, {})",
            indices.len(),
            if use_canvas {
                "Relative to Canvas"
            } else {
                "Relative to Object"
            }
        );
    }

    pub fn distribute_selected(&mut self, mode: &str) {
        let indices: Vec<usize> = if self.selected_set.is_empty() {
            self.selected.into_iter().collect()
        } else {
            self.selected_set.clone()
        };
        if indices.is_empty() {
            return;
        }
        if indices.len() == 1 {
            // Single selection falls back to canvas alignment for the corresponding axis
            let fallback = match mode {
                "top" => "top",
                "center_v" => "center_y",
                "bottom" => "bottom",
                "left" => "left",
                "center_h" => "center_x",
                "right" => "right",
                _ => "center_x",
            };
            self.align_selected_to_canvas(fallback);
            return;
        }
        let layer = self.selected_layer;
        let mut items: Vec<(usize, Vec2, Vec2)> = Vec::new();
        if let Some(l) = self.doc().page().layers.get(layer) {
            for &idx in &indices {
                if let Some((lo, hi)) = l.objects.get(idx).and_then(|o| o.bounds()) {
                    items.push((idx, lo, hi));
                }
            }
        }
        if items.len() < 2 {
            return;
        }
        let vertical = matches!(mode, "top" | "center_v" | "bottom");
        items.sort_by(|a, b| {
            let ka = if vertical { a.1.y } else { a.1.x };
            let kb = if vertical { b.1.y } else { b.1.x };
            ka.partial_cmp(&kb).unwrap_or(std::cmp::Ordering::Equal)
        });
        let (cw, ch) = (self.doc().page().width, self.doc().page().height);
        let first_val = match mode {
            "top" => {
                if self.align_to_canvas {
                    0.0
                } else {
                    items.first().map(|x| x.1.y).unwrap_or(0.0)
                }
            }
            "center_v" => {
                if self.align_to_canvas {
                    items.first().map(|x| (x.2.y - x.1.y) * 0.5).unwrap_or(0.0)
                } else {
                    items.first().map(|x| (x.1.y + x.2.y) * 0.5).unwrap_or(0.0)
                }
            }
            "bottom" => {
                if self.align_to_canvas {
                    items.first().map(|x| x.2.y - x.1.y).unwrap_or(0.0)
                } else {
                    items.first().map(|x| x.2.y).unwrap_or(0.0)
                }
            }
            "left" => {
                if self.align_to_canvas {
                    0.0
                } else {
                    items.first().map(|x| x.1.x).unwrap_or(0.0)
                }
            }
            "center_h" => {
                if self.align_to_canvas {
                    items.first().map(|x| (x.2.x - x.1.x) * 0.5).unwrap_or(0.0)
                } else {
                    items.first().map(|x| (x.1.x + x.2.x) * 0.5).unwrap_or(0.0)
                }
            }
            _ => {
                if self.align_to_canvas {
                    items.first().map(|x| x.2.x - x.1.x).unwrap_or(0.0)
                } else {
                    items.first().map(|x| x.2.x).unwrap_or(0.0)
                }
            }
        };
        let last_val = match mode {
            "top" => {
                if self.align_to_canvas {
                    ch - items.last().map(|x| x.2.y - x.1.y).unwrap_or(0.0)
                } else {
                    items.last().map(|x| x.1.y).unwrap_or(ch)
                }
            }
            "center_v" => {
                if self.align_to_canvas {
                    ch - items.last().map(|x| (x.2.y - x.1.y) * 0.5).unwrap_or(0.0)
                } else {
                    items.last().map(|x| (x.1.y + x.2.y) * 0.5).unwrap_or(ch)
                }
            }
            "bottom" => {
                if self.align_to_canvas {
                    ch
                } else {
                    items.last().map(|x| x.2.y).unwrap_or(ch)
                }
            }
            "left" => {
                if self.align_to_canvas {
                    cw - items.last().map(|x| x.2.x - x.1.x).unwrap_or(0.0)
                } else {
                    items.last().map(|x| x.1.x).unwrap_or(cw)
                }
            }
            "center_h" => {
                if self.align_to_canvas {
                    cw - items.last().map(|x| (x.2.x - x.1.x) * 0.5).unwrap_or(0.0)
                } else {
                    items.last().map(|x| (x.1.x + x.2.x) * 0.5).unwrap_or(cw)
                }
            }
            _ => {
                if self.align_to_canvas {
                    cw
                } else {
                    items.last().map(|x| x.2.x).unwrap_or(cw)
                }
            }
        };
        self.push_undo("Distribute");
        let n = (items.len() - 1).max(1) as f32;
        let page = self.doc_mut().page_mut();
        if let Some(l) = page.layers.get_mut(layer) {
            for (step, (idx, lo, hi)) in items.into_iter().enumerate() {
                let target = first_val + (last_val - first_val) * (step as f32 / n);
                let size = hi - lo;
                let new_lo = match mode {
                    "top" => Vec2::new(lo.x, target),
                    "center_v" => Vec2::new(lo.x, target - size.y * 0.5),
                    "bottom" => Vec2::new(lo.x, target - size.y),
                    "left" => Vec2::new(target, lo.y),
                    "center_h" => Vec2::new(target - size.x * 0.5, lo.y),
                    _ => Vec2::new(target - size.x, lo.y),
                };
                if let Some(obj) = l.objects.get_mut(idx) {
                    let delta = new_lo - lo;
                    if delta != Vec2::ZERO {
                        obj.translate(delta);
                    }
                }
            }
        }
        page.sync_state();
        self.status = format!("Distributed selection ({mode})");
    }

    pub fn match_canvas_dimension(&mut self, match_w: bool, match_h: bool) {
        let indices: Vec<usize> = if self.selected_set.is_empty() {
            self.selected.into_iter().collect()
        } else {
            self.selected_set.clone()
        };
        if indices.is_empty() {
            return;
        }
        let layer = self.selected_layer;
        let (cw, ch) = (self.doc().page().width, self.doc().page().height);
        let use_canvas = self.align_to_canvas || indices.len() == 1;
        let (target_w, target_h) = if use_canvas {
            (cw, ch)
        } else {
            let mut max_w = 1.0f32;
            let mut max_h = 1.0f32;
            if let Some(l) = self.doc().page().layers.get(layer) {
                for &idx in &indices {
                    if let Some((lo, hi)) = l.objects.get(idx).and_then(|o| o.bounds()) {
                        max_w = max_w.max(hi.x - lo.x);
                        max_h = max_h.max(hi.y - lo.y);
                    }
                }
            }
            (max_w, max_h)
        };
        self.push_undo("Match Size");
        let page = self.doc_mut().page_mut();
        if let Some(l) = page.layers.get_mut(layer) {
            for &idx in &indices {
                if let Some(obj) = l.objects.get_mut(idx)
                    && let Some((lo, hi)) = obj.bounds()
                {
                    let new_lo = Vec2::new(
                        if match_w && use_canvas { 0.0 } else { lo.x },
                        if match_h && use_canvas { 0.0 } else { lo.y },
                    );
                    let new_hi = Vec2::new(
                        if match_w { new_lo.x + target_w } else { hi.x },
                        if match_h { new_lo.y + target_h } else { hi.y },
                    );
                    obj.set_bounds(new_lo, new_hi);
                }
            }
        }
        page.sync_state();
        self.status = format!(
            "Matched size ({})",
            if use_canvas {
                "Relative to Canvas"
            } else {
                "Relative to Largest Object"
            }
        );
    }

    pub fn space_selected(&mut self, horizontal: bool) {
        let indices: Vec<usize> = if self.selected_set.is_empty() {
            self.selected.into_iter().collect()
        } else {
            self.selected_set.clone()
        };
        if indices.len() < 2 {
            self.distribute_selected(if horizontal { "center_h" } else { "center_v" });
            return;
        }
        let fixed_gap: Option<f32> = self.space_mode.trim_end_matches(" px").parse::<f32>().ok();
        let layer = self.selected_layer;
        let mut items: Vec<(usize, Vec2, Vec2)> = Vec::new();
        if let Some(l) = self.doc().page().layers.get(layer) {
            for &idx in &indices {
                if let Some((lo, hi)) = l.objects.get(idx).and_then(|o| o.bounds()) {
                    items.push((idx, lo, hi));
                }
            }
        }
        if items.len() < 2 {
            return;
        }
        items.sort_by(|a, b| {
            let ka = if horizontal { a.1.x } else { a.1.y };
            let kb = if horizontal { b.1.x } else { b.1.y };
            ka.partial_cmp(&kb).unwrap_or(std::cmp::Ordering::Equal)
        });
        let gap = if let Some(g) = fixed_gap {
            g
        } else {
            let total_span = if horizontal {
                items.last().map(|x| x.2.x).unwrap_or(0.0)
                    - items.first().map(|x| x.1.x).unwrap_or(0.0)
            } else {
                items.last().map(|x| x.2.y).unwrap_or(0.0)
                    - items.first().map(|x| x.1.y).unwrap_or(0.0)
            };
            let sum_sizes: f32 = items
                .iter()
                .map(|(_, lo, hi)| if horizontal { hi.x - lo.x } else { hi.y - lo.y })
                .sum();
            ((total_span - sum_sizes) / (items.len() - 1) as f32).max(0.0)
        };
        self.push_undo("Space Objects");
        let mut cursor = if horizontal {
            items[0].1.x
        } else {
            items[0].1.y
        };
        let page = self.doc_mut().page_mut();
        if let Some(l) = page.layers.get_mut(layer) {
            for (idx, lo, hi) in items {
                let size = hi - lo;
                let new_lo = if horizontal {
                    Vec2::new(cursor, lo.y)
                } else {
                    Vec2::new(lo.x, cursor)
                };
                if let Some(obj) = l.objects.get_mut(idx) {
                    let delta = new_lo - lo;
                    if delta != Vec2::ZERO {
                        obj.translate(delta);
                    }
                }
                cursor += if horizontal { size.x } else { size.y } + gap;
            }
        }
        page.sync_state();
        self.status = format!(
            "Spaced objects {} ({})",
            if horizontal {
                "horizontally"
            } else {
                "vertically"
            },
            self.space_mode
        );
    }

    pub fn reorder_selected_step(&mut self, forward: bool) {
        let Some(index) = self.selected else {
            return;
        };
        let layer = self.selected_layer;
        let len = self
            .doc()
            .page()
            .layers
            .get(layer)
            .map(|l| l.objects.len())
            .unwrap_or(0);
        if len < 2 {
            return;
        }
        let target = if forward {
            (index + 1).min(len - 1)
        } else {
            index.saturating_sub(1)
        };
        if target == index {
            return;
        }
        self.push_undo(if forward {
            "Bring Forward"
        } else {
            "Send Backward"
        });
        let page = self.doc_mut().page_mut();
        page.layers[layer].objects.swap(index, target);
        page.sync_state();
        self.select_single(Some(target));
        self.status = if forward {
            "Brought selection forward one level".to_string()
        } else {
            "Sent selection backward one level".to_string()
        };
    }

    pub fn rotate_ccw_90(&mut self) {
        // Web slices should not be rotated
        if self
            .selected_object()
            .is_some_and(|o| matches!(o.kind, Shape::Slice { .. }))
        {
            self.status = "Web slices cannot be rotated".to_string();
            return;
        }
        let Some((lo, hi)) = self.selected_object().and_then(|o| o.bounds()) else {
            return;
        };
        let centre = (lo + hi) * 0.5;
        self.push_undo("Rotate 90° CCW");
        self.with_selected_mut(|obj| Self::rotate_obj_quarter(obj, centre, false));
        self.textures.clear();
        self.status = "Rotated selection 90° counter-clockwise".to_string();
    }

    /// Shears the selection by `degrees` around its centre. Non-path shapes are
    /// converted to editable paths first so the parallelogram is representable.
    pub fn skew_selected(&mut self, horizontal: bool, degrees: f32) {
        if matches!(
            self.selected_object().map(|o| o.kind),
            Some(Shape::Bitmap { .. })
        ) {
            // Raster objects shear by resampling their pixels, not by moving an
            // anchor: the transform is baked into the bitmap.
            let shear = degrees.to_radians().tan();
            self.push_undo("Skew Bitmap");
            self.with_selected_mut(|obj| {
                if let Shape::Bitmap {
                    at,
                    pixels,
                    size,
                    pixel_size,
                } = &mut obj.kind
                {
                    let w = pixel_size.x.max(1.0) as usize;
                    let h = pixel_size.y.max(1.0) as usize;
                    let matrix = if horizontal {
                        [1.0, shear, 0.0, 0.0, 1.0, 0.0]
                    } else {
                        [1.0, 0.0, 0.0, shear, 1.0, 0.0]
                    };
                    if let Some((new_pixels, nw, nh, min_x, min_y)) =
                        crate::doc::transform_bitmap_pixels(pixels, w, h, matrix)
                    {
                        let scale = Vec2::new(size.x / w as f32, size.y / h as f32);
                        *at += Vec2::new(min_x * scale.x, min_y * scale.y);
                        *pixels = new_pixels.into();
                        *pixel_size = Vec2::new(nw as f32, nh as f32);
                        *size = Vec2::new(nw as f32 * scale.x, nh as f32 * scale.y);
                    }
                }
            });
            self.textures.clear();
            self.status = format!("Skewed bitmap {degrees:.0}°");
            return;
        }
        if self.selected.is_none() && self.selected_set.is_empty() {
            self.status = "Select an object to skew".to_string();
            return;
        }
        let was_path = matches!(
            self.selected_object().map(|o| o.kind),
            Some(Shape::Path { .. })
        );
        if !self.ensure_editable_path() {
            return;
        }
        let Some((lo, hi)) = self.selected_object().and_then(|o| o.bounds()) else {
            return;
        };
        if was_path {
            self.push_undo("Skew");
        }
        self.shear_around((lo + hi) * 0.5, horizontal, degrees.to_radians().tan());
        self.status = format!("Skewed selection {degrees:.0}°");
    }

    /// Converts the selection to an editable path if needed, restoring the active
    /// tool afterwards. Returns true when a path is available.
    pub fn ensure_editable_path(&mut self) -> bool {
        if matches!(
            self.selected_object().map(|o| o.kind),
            Some(Shape::Path { .. })
        ) {
            return true;
        }
        let tool = self.tool;
        self.convert_selected_to_path();
        self.set_tool(tool);
        matches!(
            self.selected_object().map(|o| o.kind),
            Some(Shape::Path { .. })
        )
    }

    /// Shears the selection around `centre` by `shear` without recording undo;
    /// callers own the undo entry (the Skew tool records one per gesture).
    pub fn shear_around(&mut self, centre: Vec2, horizontal: bool, shear: f32) {
        self.with_selected_mut(|obj| {
            if let Shape::Path {
                points, handles, ..
            } = &mut obj.kind
            {
                let transform = |v: Vec2| {
                    if horizontal {
                        Vec2::new(v.x + shear * v.y, v.y)
                    } else {
                        Vec2::new(v.x, v.y + shear * v.x)
                    }
                };
                for point in points.iter_mut() {
                    *point = centre + transform(*point - centre);
                }
                for handle in handles.iter_mut() {
                    handle.incoming = transform(handle.incoming);
                    handle.outgoing = transform(handle.outgoing);
                }
                for hole in &mut obj.path_holes {
                    for point in hole.iter_mut() {
                        *point = centre + transform(*point - centre);
                    }
                }
            }
        });
        self.textures.clear();
    }

    pub fn scale_selected(&mut self, factor: f32) {
        if let Some((lo, hi)) = self.selected_bounds() {
            self.push_undo("Scale");
            let center = (lo + hi) * 0.5;
            let half = (hi - lo) * 0.5 * factor;
            self.set_selected_bounds(center - half, center + half);
            self.status = format!("Scaled selection by {:.0}%", factor * 100.0);
        }
    }

    pub fn flip_horizontal(&mut self) {
        self.mirror_selected(true);
    }

    pub fn flip_vertical(&mut self) {
        self.mirror_selected(false);
    }

    fn mirror_obj_around(obj: &mut Obj, axis: f32, horizontal: bool) {
        let reflect_pt = |p: &mut Vec2| {
            if horizontal {
                p.x = axis - p.x;
            } else {
                p.y = axis - p.y;
            }
        };
        if obj.rotation_rad.abs() > 1e-6 {
            obj.rotation_rad = (-obj.rotation_rad).rem_euclid(std::f32::consts::TAU);
        }
        match &mut obj.kind {
            Shape::Rect { min, max, .. } | Shape::Slice { min, max, .. } => {
                reflect_pt(min);
                reflect_pt(max);
                let nlo = min.min(*max);
                let nhi = min.max(*max);
                *min = nlo;
                *max = nhi;
            }
            Shape::Gradient {
                min, max, from, to, ..
            } => {
                reflect_pt(min);
                reflect_pt(max);
                let nlo = min.min(*max);
                let nhi = min.max(*max);
                *min = nlo;
                *max = nhi;
                std::mem::swap(from, to);
            }
            Shape::Ellipse { center, .. } => reflect_pt(center),
            Shape::Polygon {
                center, angle_rad, ..
            } => {
                reflect_pt(center);
                *angle_rad = if horizontal {
                    -*angle_rad
                } else {
                    std::f32::consts::PI - *angle_rad
                };
            }
            Shape::Line { a, b } => {
                reflect_pt(a);
                reflect_pt(b);
            }
            Shape::Path {
                points, handles, ..
            } => {
                for p in points.iter_mut() {
                    reflect_pt(p);
                }
                for handle in handles {
                    if horizontal {
                        handle.incoming.x = -handle.incoming.x;
                        handle.outgoing.x = -handle.outgoing.x;
                    } else {
                        handle.incoming.y = -handle.incoming.y;
                        handle.outgoing.y = -handle.outgoing.y;
                    }
                }
                for hole in &mut obj.path_holes {
                    for p in hole.iter_mut() {
                        reflect_pt(p);
                    }
                }
            }
            Shape::Bitmap {
                at,
                size,
                pixels,
                pixel_size,
            } => {
                if horizontal {
                    at.x = axis - (at.x + size.x);
                } else {
                    at.y = axis - (at.y + size.y);
                }
                let dimensions = if pixel_size.x >= 1.0 && pixel_size.y >= 1.0 {
                    *pixel_size
                } else {
                    *size
                };
                let w = dimensions.x.max(1.0) as usize;
                let h = dimensions.y.max(1.0) as usize;
                if pixels.len() >= w * h * 4 {
                    if horizontal {
                        for row in 0..h {
                            for col in 0..(w / 2) {
                                let a = (row * w + col) * 4;
                                let b = (row * w + (w - 1 - col)) * 4;
                                for c in 0..4 {
                                    pixels.swap(a + c, b + c);
                                }
                            }
                        }
                    } else {
                        for row in 0..(h / 2) {
                            for col in 0..w {
                                let a = (row * w + col) * 4;
                                let b = ((h - 1 - row) * w + col) * 4;
                                for c in 0..4 {
                                    pixels.swap(a + c, b + c);
                                }
                            }
                        }
                    }
                }
            }
            Shape::Text { .. } | Shape::SymbolInstance { .. } => {
                if let Some((lo, hi)) = obj.bounds() {
                    let size = hi - lo;
                    let new_lo = Vec2::new(
                        if horizontal {
                            axis - (lo.x + size.x)
                        } else {
                            lo.x
                        },
                        if horizontal {
                            lo.y
                        } else {
                            axis - (lo.y + size.y)
                        },
                    );
                    obj.translate(new_lo - lo);
                }
            }
            Shape::Group { children } => {
                for ch in children.iter_mut() {
                    Self::mirror_obj_around(ch, axis, horizontal);
                }
            }
        }
    }

    fn mirror_selected(&mut self, horizontal: bool) {
        let mut indices = self.selected_set.clone();
        if let Some(s) = self.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        indices.sort_unstable();
        indices.dedup();
        if indices.is_empty() {
            return;
        }
        let layer = self.selected_layer;
        let mut lo = Vec2::splat(f32::MAX);
        let mut hi = Vec2::splat(f32::MIN);
        let mut any = false;
        if let Some(l) = self.doc().page().layers.get(layer) {
            for &idx in &indices {
                if let Some((olo, ohi)) = l.objects.get(idx).and_then(|o| o.bounds()) {
                    lo = lo.min(olo);
                    hi = hi.max(ohi);
                    any = true;
                }
            }
        }
        if !any {
            return;
        }
        self.push_undo("Flip");
        let axis = if horizontal { lo.x + hi.x } else { lo.y + hi.y };
        let page = self.doc_mut().page_mut();
        if let Some(l) = page.layers.get_mut(layer) {
            for idx in indices {
                if let Some(obj) = l.objects.get_mut(idx) {
                    Self::mirror_obj_around(obj, axis, horizontal);
                }
            }
        }
        page.sync_state();
        self.textures.clear();
        self.doc_mut().dirty = true;
        self.status = if horizontal {
            "Flipped horizontally".to_string()
        } else {
            "Flipped vertically".to_string()
        };
    }

    /// Rotates the current selection by 180° around its collective center in one undo step.
    pub fn rotate_180(&mut self) {
        let Some((lo, hi)) = self.selected_bounds() else {
            return;
        };
        let centre = (lo + hi) * 0.5;
        let locations = self.selected_object_locations();
        self.push_undo("Rotate 180°");
        let page = self.doc_mut().page_mut();
        for (li, oi) in locations {
            if let Some(obj) = page.layers.get_mut(li).and_then(|l| l.objects.get_mut(oi)) {
                Self::rotate_obj_by_angle(obj, centre, std::f32::consts::PI);
            }
        }
        page.sync_state();
        self.textures.clear();
        self.status = "Rotated 180°".to_string();
    }

    pub fn rotate_90(&mut self) {
        // Web slices should not be rotated
        if self
            .selected_object()
            .is_some_and(|o| matches!(o.kind, Shape::Slice { .. }))
        {
            self.status = "Web slices cannot be rotated".to_string();
            return;
        }
        let Some((lo, hi)) = self.selected_object().and_then(|o| o.bounds()) else {
            return;
        };
        let centre = (lo + hi) * 0.5;
        self.push_undo("Rotate 90°");
        self.with_selected_mut(|obj| Self::rotate_obj_quarter(obj, centre, true));
        self.textures.clear();
        self.status = "Rotated 90°".to_string();
    }

    /// Snapshots an object's gradient axis in document/world coordinates before a
    /// rotation so it can be rotated with the geometry and re-normalized to the
    /// object's post-rotation bounding box.
    fn gradient_world_points(obj: &Obj) -> Option<(Vec2, Vec2, Option<Vec2>)> {
        let g = obj.gradient.as_ref()?;
        let (lo, hi) = obj.bounds()?;
        let size = (hi - lo).max(Vec2::splat(1e-3));
        Some((
            lo + size * g.start_pos,
            lo + size * g.end_pos,
            g.third_pos.map(|tp| lo + size * tp),
        ))
    }

    /// Re-normalizes rotated document-space gradient endpoints back into the
    /// object's updated bounding box.
    fn apply_rotated_gradient_world_points(
        obj: &mut Obj,
        start_world: Vec2,
        end_world: Vec2,
        third_world: Option<Vec2>,
    ) {
        let Some((new_lo, new_hi)) = obj.bounds() else {
            return;
        };
        let new_size = (new_hi - new_lo).max(Vec2::splat(1e-3));
        if let Some(g) = obj.gradient.as_mut() {
            g.start_pos = Vec2::new(
                (start_world.x - new_lo.x) / new_size.x,
                (start_world.y - new_lo.y) / new_size.y,
            );
            g.end_pos = Vec2::new(
                (end_world.x - new_lo.x) / new_size.x,
                (end_world.y - new_lo.y) / new_size.y,
            );
            g.third_pos = third_world.map(|tp| {
                Vec2::new(
                    (tp.x - new_lo.x) / new_size.x,
                    (tp.y - new_lo.y) / new_size.y,
                )
            });
        }
    }

    /// Rotates one object by an arbitrary `delta_rad` around `centre` (Y down).
    /// Converts axis-aligned primitives (`Rect`, `Ellipse`) to closed `Path`s so
    /// arbitrary-angle rotation preserves their outline cleanly.
    pub(crate) fn rotate_obj_by_angle(obj: &mut Obj, centre: Vec2, delta_rad: f32) {
        if delta_rad.abs() <= 1e-6 {
            return;
        }
        let (sin_a, cos_a) = delta_rad.sin_cos();
        let rot_pt = |p: &mut Vec2| {
            let d = *p - centre;
            *p = centre + Vec2::new(d.x * cos_a - d.y * sin_a, d.x * sin_a + d.y * cos_a);
        };
        let rot_vec = |v: Vec2| Vec2::new(v.x * cos_a - v.y * sin_a, v.x * sin_a + v.y * cos_a);

        // Capture world-space gradient endpoints before geometry and bounds change.
        let grad_world = Self::gradient_world_points(obj).map(|(mut s, mut e, mut t)| {
            rot_pt(&mut s);
            rot_pt(&mut e);
            if let Some(tp) = t.as_mut() {
                rot_pt(tp);
            }
            (s, e, t)
        });

        // Convert axis-aligned primitives to closed paths before arbitrary-angle rotation.
        if matches!(obj.kind, Shape::Rect { .. } | Shape::Ellipse { .. }) {
            let (pts, handles) = Self::obj_to_path_with_handles(obj);
            if pts.len() >= 3 {
                obj.kind = Shape::Path {
                    points: pts,
                    closed: true,
                    handles,
                };
                obj.smart_shape = None;
            }
        }

        let unrotated_center = obj.unrotated_bounds().map(|(lo, hi)| (lo + hi) * 0.5);

        match &mut obj.kind {
            Shape::Polygon {
                center, angle_rad, ..
            } => {
                rot_pt(center);
                *angle_rad += delta_rad;
            }
            Shape::Line { a, b } => {
                rot_pt(a);
                rot_pt(b);
            }
            Shape::Path {
                points, handles, ..
            } => {
                for p in points.iter_mut() {
                    rot_pt(p);
                }
                for h in handles.iter_mut() {
                    h.incoming = rot_vec(h.incoming);
                    h.outgoing = rot_vec(h.outgoing);
                }
                for hole in &mut obj.path_holes {
                    for p in hole.iter_mut() {
                        rot_pt(p);
                    }
                }
            }
            Shape::Rect { min, max, .. }
            | Shape::Gradient { min, max, .. }
            | Shape::Slice { min, max, .. } => {
                let old_c = (*min + *max) * 0.5;
                let mut new_c = old_c;
                rot_pt(&mut new_c);
                let shift = new_c - old_c;
                *min += shift;
                *max += shift;
                obj.rotation_rad = (obj.rotation_rad + delta_rad).rem_euclid(std::f32::consts::TAU);
            }
            Shape::Ellipse { center, .. } => {
                rot_pt(center);
            }
            Shape::Text { at, .. }
            | Shape::Bitmap { at, .. }
            | Shape::SymbolInstance { at, .. } => {
                if let Some(old_c) = unrotated_center {
                    let mut new_c = old_c;
                    rot_pt(&mut new_c);
                    *at += new_c - old_c;
                } else {
                    rot_pt(at);
                }
                obj.rotation_rad = (obj.rotation_rad + delta_rad).rem_euclid(std::f32::consts::TAU);
            }
            Shape::Group { children } => {
                for ch in children.iter_mut() {
                    Self::rotate_obj_by_angle(ch, centre, delta_rad);
                }
            }
        }
        if let Some((s, e, t)) = grad_world {
            Self::apply_rotated_gradient_world_points(obj, s, e, t);
        }
    }

    /// Rotates one object's geometry a quarter turn around `centre` in screen
    /// space (Y down). Shared by whole-canvas rotation so every shape kind -
    /// including polygons, text, bitmaps and group children - keeps its geometry.
    pub(crate) fn rotate_obj_quarter(obj: &mut Obj, centre: Vec2, clockwise: bool) {
        let rotate = |p: &mut Vec2| {
            let d = *p - centre;
            *p = centre
                + if clockwise {
                    Vec2::new(-d.y, d.x)
                } else {
                    Vec2::new(d.y, -d.x)
                };
        };
        let rotate_vec = |v: Vec2| {
            if clockwise {
                Vec2::new(-v.y, v.x)
            } else {
                Vec2::new(v.y, -v.x)
            }
        };
        let grad_world = Self::gradient_world_points(obj).map(|(mut s, mut e, mut t)| {
            rotate(&mut s);
            rotate(&mut e);
            if let Some(tp) = t.as_mut() {
                rotate(tp);
            }
            (s, e, t)
        });
        match &mut obj.kind {
            Shape::Rect { min, max, .. }
            | Shape::Gradient { min, max, .. }
            | Shape::Slice { min, max, .. } => {
                rotate(min);
                rotate(max);
            }
            Shape::Ellipse { center, radius, .. } => {
                rotate(center);
                std::mem::swap(&mut radius.x, &mut radius.y);
            }
            Shape::Polygon {
                center, angle_rad, ..
            } => {
                rotate(center);
                *angle_rad += if clockwise {
                    std::f32::consts::FRAC_PI_2
                } else {
                    -std::f32::consts::FRAC_PI_2
                };
            }
            Shape::Line { a, b } => {
                rotate(a);
                rotate(b);
            }
            Shape::Path {
                points, handles, ..
            } => {
                for p in points.iter_mut() {
                    rotate(p);
                }
                for handle in handles {
                    handle.incoming = rotate_vec(handle.incoming);
                    handle.outgoing = rotate_vec(handle.outgoing);
                }
                for hole in &mut obj.path_holes {
                    for p in hole.iter_mut() {
                        rotate(p);
                    }
                }
            }
            Shape::Text { .. } | Shape::Bitmap { .. } | Shape::SymbolInstance { .. } => {
                let delta_q = if clockwise {
                    std::f32::consts::FRAC_PI_2
                } else {
                    -std::f32::consts::FRAC_PI_2
                };
                if let Some((lo, hi)) = obj.unrotated_bounds() {
                    let old_c = (lo + hi) * 0.5;
                    let mut new_c = old_c;
                    rotate(&mut new_c);
                    let shift = new_c - old_c;
                    match &mut obj.kind {
                        Shape::Text { at, .. }
                        | Shape::Bitmap { at, .. }
                        | Shape::SymbolInstance { at, .. } => *at += shift,
                        _ => {}
                    }
                } else if let Shape::Text { at, .. }
                | Shape::Bitmap { at, .. }
                | Shape::SymbolInstance { at, .. } = &mut obj.kind
                {
                    rotate(at);
                }
                obj.rotation_rad = (obj.rotation_rad + delta_q).rem_euclid(std::f32::consts::TAU);
            }
            Shape::Group { children } => {
                for ch in children.iter_mut() {
                    Self::rotate_obj_quarter(ch, centre, clockwise);
                }
            }
        }
        if let Some((s, e, t)) = grad_world {
            Self::apply_rotated_gradient_world_points(obj, s, e, t);
        }
    }

    pub fn reorder_selected(&mut self, to_front: bool) {
        let Some(index) = self.selected else {
            return;
        };
        let layer = self.selected_layer;
        self.push_undo("Reorder");
        let page = self.doc_mut().page_mut();
        let Some(objects) = page.layers.get_mut(layer).map(|l| &mut l.objects) else {
            return;
        };
        if index >= objects.len() {
            return;
        }
        let obj = objects.remove(index);
        let new_index = if to_front {
            objects.push(obj);
            objects.len() - 1
        } else {
            objects.insert(0, obj);
            0
        };
        page.sync_state();
        self.selected = Some(new_index);
        self.status = if to_front {
            "Brought to front".to_string()
        } else {
            "Sent to back".to_string()
        };
    }

    // ---- View & Theme ------------------------------------------------------
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(app: &mut FireCraft, lo: Vec2, hi: Vec2) -> usize {
        app.push_object(Obj::new(
            Shape::Rect {
                min: lo,
                max: hi,
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::WHITE),
            None,
        ))
    }

    fn bounds(app: &FireCraft, index: usize) -> (Vec2, Vec2) {
        app.doc().page().layers[app.selected_layer].objects[index]
            .bounds()
            .expect("test rectangle has bounds")
    }

    fn close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 0.001, "{actual} != {expected}");
    }

    #[test]
    fn align_multiple_objects_uses_selection_bounds_and_undo_restores_positions() {
        let mut app = FireCraft::new(None);
        let first = rect(&mut app, Vec2::new(20.0, 30.0), Vec2::new(60.0, 50.0));
        let second = rect(&mut app, Vec2::new(120.0, 90.0), Vec2::new(180.0, 120.0));
        app.selected_set = vec![first, second];
        app.align_to_canvas = false;

        app.align_selected_to_canvas("right");

        close(bounds(&app, first).0.x, 140.0);
        close(bounds(&app, second).0.x, 120.0);
        assert_eq!(
            app.status,
            "Aligned 2 object(s) (right, Relative to Object)"
        );
        app.undo_action();
        close(bounds(&app, first).0.x, 20.0);
        close(bounds(&app, second).0.x, 120.0);
    }

    #[test]
    fn single_object_alignment_is_relative_to_canvas_and_empty_selection_is_noop() {
        let mut app = FireCraft::new(None);
        app.align_selected_to_canvas("left");
        assert!(app.session().undo.is_empty());
        let index = rect(&mut app, Vec2::new(25.0, 30.0), Vec2::new(75.0, 55.0));
        app.select_single(Some(index));

        app.align_selected_to_canvas("center_x");

        close(
            bounds(&app, index).0.x,
            (app.doc().page().width - 50.0) / 2.0,
        );
        assert!(app.status.contains("Relative to Canvas"));
    }

    #[test]
    fn distribute_sorts_by_axis_and_single_selection_falls_back_to_alignment() {
        let mut app = FireCraft::new(None);
        let a = rect(&mut app, Vec2::new(200.0, 10.0), Vec2::new(220.0, 30.0));
        let b = rect(&mut app, Vec2::new(20.0, 10.0), Vec2::new(40.0, 30.0));
        let c = rect(&mut app, Vec2::new(100.0, 10.0), Vec2::new(120.0, 30.0));
        app.selected_set = vec![a, b, c];
        app.align_to_canvas = false;

        app.distribute_selected("center_h");

        close(bounds(&app, b).0.x, 20.0);
        close(bounds(&app, c).0.x, 110.0);
        close(bounds(&app, a).0.x, 200.0);
        app.select_single(Some(c));
        app.distribute_selected("right");
        close(bounds(&app, c).0.x, app.doc().page().width - 20.0);
    }

    #[test]
    fn match_size_uses_largest_selected_object_and_preserves_unmatched_dimension() {
        let mut app = FireCraft::new(None);
        let a = rect(&mut app, Vec2::new(10.0, 15.0), Vec2::new(30.0, 45.0));
        let b = rect(&mut app, Vec2::new(80.0, 60.0), Vec2::new(130.0, 75.0));
        app.selected_set = vec![a, b];
        app.align_to_canvas = false;

        app.match_canvas_dimension(true, false);

        let (lo, hi) = bounds(&app, a);
        close(hi.x - lo.x, 50.0);
        close(hi.y - lo.y, 30.0);
        assert!(app.status.contains("Largest Object"));
    }

    #[test]
    fn fixed_spacing_repositions_objects_in_order_without_changing_sizes() {
        let mut app = FireCraft::new(None);
        let a = rect(&mut app, Vec2::new(100.0, 20.0), Vec2::new(120.0, 40.0));
        let b = rect(&mut app, Vec2::new(10.0, 30.0), Vec2::new(20.0, 40.0));
        app.selected_set = vec![a, b];
        app.space_mode = "15 px".to_string();

        app.space_selected(true);

        close(bounds(&app, b).0.x, 10.0);
        close(bounds(&app, a).0.x, 35.0);
        close(bounds(&app, a).1.x - bounds(&app, a).0.x, 20.0);
        assert!(app.status.contains("horizontally"));
    }

    #[test]
    fn reorder_commands_respect_stack_boundaries_and_update_selection() {
        let mut app = FireCraft::new(None);
        let a = rect(&mut app, Vec2::ZERO, Vec2::splat(10.0));
        let b = rect(&mut app, Vec2::splat(20.0), Vec2::splat(30.0));
        app.select_single(Some(a));
        app.reorder_selected_step(false);
        assert!(app.session().undo.is_empty());
        app.reorder_selected_step(true);
        assert_eq!(app.selected, Some(1));
        assert_eq!(
            app.doc().page().layers[app.selected_layer].objects[1].name,
            "Rectangle"
        );
        app.undo_action();
        assert_eq!(app.doc().page().layers[app.selected_layer].objects.len(), 2);
        app.select_single(Some(b));
        app.reorder_selected(true);
        assert_eq!(app.selected, Some(1));
        app.reorder_selected(false);
        assert_eq!(app.selected, Some(0));
    }

    #[test]
    fn bitmap_textures_follow_images_when_hotkey_reorders_objects() {
        let mut app = FireCraft::new(None);
        let bitmap = |rgba: [u8; 4]| {
            Obj::new(
                Shape::Bitmap {
                    at: Vec2::ZERO,
                    pixels: rgba.to_vec().into(),
                    size: Vec2::splat(1.0),
                    pixel_size: Vec2::splat(1.0),
                },
                None,
                None,
            )
        };
        app.push_object(bitmap([255, 0, 0, 255]));
        app.push_object(bitmap([0, 0, 255, 255]));
        let (red_before, blue_before) = {
            let ctx = &app.ctx;
            let cache = &mut app.textures;
            let objects =
                &app.sessions[app.active_session].doc.page().layers[app.selected_layer].objects;
            let Shape::Bitmap {
                pixels: red,
                size: red_size,
                ..
            } = &objects[0].kind
            else {
                panic!("first object should be a bitmap")
            };
            let Shape::Bitmap {
                pixels: blue,
                size: blue_size,
                ..
            } = &objects[1].kind
            else {
                panic!("second object should be a bitmap")
            };
            (
                FireCraft::bitmap_texture(ctx, cache, red, *red_size)
                    .unwrap()
                    .id(),
                FireCraft::bitmap_texture(ctx, cache, blue, *blue_size)
                    .unwrap()
                    .id(),
            )
        };
        app.select_single(Some(0));
        app.reorder_selected_step(true);
        {
            let ctx = &app.ctx;
            let cache = &mut app.textures;
            let objects =
                &app.sessions[app.active_session].doc.page().layers[app.selected_layer].objects;
            let Shape::Bitmap {
                pixels: blue,
                size: blue_size,
                ..
            } = &objects[0].kind
            else {
                panic!("blue bitmap should move to index zero")
            };
            let Shape::Bitmap {
                pixels: red,
                size: red_size,
                ..
            } = &objects[1].kind
            else {
                panic!("red bitmap should move to index one")
            };
            assert_eq!(
                FireCraft::bitmap_texture(ctx, cache, blue, *blue_size)
                    .unwrap()
                    .id(),
                blue_before
            );
            assert_eq!(
                FireCraft::bitmap_texture(ctx, cache, red, *red_size)
                    .unwrap()
                    .id(),
                red_before
            );
        }
    }

    #[test]
    fn scale_rotate_and_flip_keep_expected_geometry_and_report_actions() {
        let mut app = FireCraft::new(None);
        let index = rect(&mut app, Vec2::new(10.0, 20.0), Vec2::new(30.0, 60.0));
        app.select_single(Some(index));
        app.scale_selected(2.0);
        let (lo, hi) = bounds(&app, index);
        close(hi.x - lo.x, 40.0);
        close(hi.y - lo.y, 80.0);
        app.rotate_ccw_90();
        let (lo, hi) = bounds(&app, index);
        close(hi.x - lo.x, 80.0);
        close(hi.y - lo.y, 40.0);
        app.flip_horizontal();
        assert_eq!(app.status, "Flipped horizontally");
        app.rotate_90();
        assert_eq!(app.status, "Rotated 90°");
    }

    #[test]
    fn arbitrary_rotation_preserves_rounded_rectangle_curve_handles() {
        let mut object = Obj::new(
            Shape::Rect {
                min: Vec2::new(10.0, 20.0),
                max: Vec2::new(110.0, 70.0),
                corner_radius: 12.0,
                filled: true,
            },
            Some(Color32::WHITE),
            None,
        );

        FireCraft::rotate_obj_by_angle(&mut object, Vec2::new(60.0, 45.0), 0.35);

        let Shape::Path { handles, .. } = object.kind else {
            panic!("rotated rounded rectangle should become an editable path");
        };
        assert_eq!(
            handles.len(),
            8,
            "rounded rectangle should keep eight anchors"
        );
        let expected_control_length = 12.0 * 0.552_284_8;
        let retained_controls = handles
            .iter()
            .flat_map(|handle| [handle.incoming, handle.outgoing])
            .filter(|control| control.length_sq() > 1e-6)
            .map(|control| control.length())
            .collect::<Vec<_>>();
        assert_eq!(retained_controls.len(), 8);
        for control_length in retained_controls {
            assert!((control_length - expected_control_length).abs() < 1e-4);
        }
    }

    #[test]
    fn scale_selected_uses_aggregate_bounds_for_multiple_objects() {
        let mut app = FireCraft::new(None);
        let first = rect(&mut app, Vec2::new(0.0, 0.0), Vec2::new(20.0, 20.0));
        let second = rect(&mut app, Vec2::new(80.0, 0.0), Vec2::new(100.0, 20.0));
        app.select_single(Some(first));
        app.toggle_select(second);

        app.scale_selected(1.25);

        let (first_lo, first_hi) = bounds(&app, first);
        let (second_lo, second_hi) = bounds(&app, second);
        close(first_hi.x - first_lo.x, 25.0);
        close(second_hi.x - second_lo.x, 25.0);
        let (selection_lo, selection_hi) = app.selected_bounds().expect("selection bounds");
        close(selection_hi.x - selection_lo.x, 125.0);
    }

    #[test]
    fn expand_selected_bounds_uses_aggregate_bounds_for_multiple_objects() {
        let mut app = FireCraft::new(None);
        let first = rect(&mut app, Vec2::new(0.0, 0.0), Vec2::new(20.0, 20.0));
        let second = rect(&mut app, Vec2::new(80.0, 0.0), Vec2::new(100.0, 20.0));
        app.select_single(Some(first));
        app.toggle_select(second);

        app.expand_selected_bounds(4.0);

        let (selection_lo, selection_hi) = app.selected_bounds().expect("selection bounds");
        close(selection_lo.x, -4.0);
        close(selection_lo.y, -4.0);
        close(selection_hi.x, 104.0);
        close(selection_hi.y, 24.0);
    }

    #[test]
    fn scaling_bitmap_changes_its_display_bounds_without_resampling_source_pixels() {
        let mut app = FireCraft::new(None);
        let index = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::new(10.0, 20.0),
                pixels: vec![255; 4 * 2 * 4].into(),
                size: Vec2::new(4.0, 2.0),
                pixel_size: Vec2::new(4.0, 2.0),
            },
            None,
            None,
        ));
        app.select_single(Some(index));

        app.scale_selected(2.0);

        let (lo, hi) = bounds(&app, index);
        close(hi.x - lo.x, 8.0);
        close(hi.y - lo.y, 4.0);
        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[app.selected_layer].objects[index].kind
        else {
            panic!("bitmap shape should remain a bitmap");
        };
        assert_eq!(
            pixels.len(),
            4 * 2 * 4,
            "scaling should preserve source resolution"
        );
        app.brush_size = 2.0;
        app.eraser_feather = 0.0;
        app.set_tool(Tool::Eraser);
        app.on_pointer_down(Vec2::new(9.0, 20.0), Vec2::ZERO, false, false, false);
        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[app.selected_layer].objects[index].kind
        else {
            panic!("bitmap shape should remain a bitmap after erasing");
        };
        assert_eq!(
            pixels[3], 0,
            "erasing at the scaled visual center should edit the corresponding source pixel"
        );
    }

    #[test]
    fn erasing_entire_bitmap_removes_empty_object_on_pointer_up() {
        let mut app = FireCraft::new(None);
        let index = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::new(10.0, 10.0),
                size: Vec2::new(4.0, 4.0),
                pixels: vec![
                    255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255,
                ]
                .into(),
                pixel_size: Vec2::new(2.0, 2.0),
            },
            None,
            None,
        ));
        app.select_single(Some(index));
        app.brush_size = 20.0;
        app.eraser_feather = 0.0;
        app.set_tool(Tool::Eraser);

        app.on_pointer_down(Vec2::new(12.0, 12.0), Vec2::ZERO, false, false, false);
        app.on_pointer_up(Vec2::new(12.0, 12.0), false);

        assert!(
            app.doc().page().layers[app.selected_layer]
                .objects
                .is_empty(),
            "fully erased transparent bitmap should be removed instead of leaving a ghost box"
        );
        assert_eq!(app.selected, None);
    }

    #[test]
    fn flipping_bitmap_mirrors_pixel_rows_and_columns() {
        let mut app = FireCraft::new(None);
        let index = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::new(4.0, 8.0),
                size: Vec2::new(2.0, 2.0),
                pixels: vec![1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255].into(),
                pixel_size: Vec2::new(2.0, 2.0),
            },
            None,
            None,
        ));
        app.select_single(Some(index));

        app.flip_horizontal();

        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[app.selected_layer].objects[index].kind
        else {
            panic!("bitmap shape should remain a bitmap");
        };
        assert_eq!(&pixels[..4], &[2, 0, 0, 255]);
        assert_eq!(&pixels[8..12], &[4, 0, 0, 255]);
        app.flip_vertical();
        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[app.selected_layer].objects[index].kind
        else {
            panic!("bitmap shape should remain a bitmap");
        };
        assert_eq!(&pixels[..4], &[4, 0, 0, 255]);
    }

    #[test]
    fn rotating_bitmap_and_text_around_own_center_preserves_center_and_updates_rotation_rad() {
        let mut bmp = Obj::new(
            Shape::Bitmap {
                at: Vec2::new(100.0, 50.0),
                size: Vec2::new(80.0, 40.0),
                pixels: vec![255; 2 * 2 * 4].into(),
                pixel_size: Vec2::new(2.0, 2.0),
            },
            None,
            None,
        );
        let (lo, hi) = bmp.bounds().expect("bitmap bounds");
        let center = (lo + hi) * 0.5;
        FireCraft::rotate_obj_by_angle(&mut bmp, center, std::f32::consts::FRAC_PI_2);
        let (rlo, rhi) = bmp.bounds().expect("rotated bitmap bounds");
        let rcenter = (rlo + rhi) * 0.5;
        close(rcenter.x, center.x);
        close(rcenter.y, center.y);
        close(rhi.x - rlo.x, 40.0);
        close(rhi.y - rlo.y, 80.0);
        close(bmp.rotation_rad, std::f32::consts::FRAC_PI_2);
    }

    #[test]
    fn drag_rotate_across_pi_seam_does_not_jump() {
        let mut app = FireCraft::new(None);
        let idx = rect(&mut app, Vec2::new(100.0, 100.0), Vec2::new(200.0, 160.0));
        app.select_single(Some(idx));
        let (lo, hi) = app.selected_bounds().expect("bounds");
        let center = (lo + hi) * 0.5;
        let sel = eframe::egui::Rect::from_min_max(lo.to_pos2(), hi.to_pos2());
        let knob = crate::canvas::rotate_handle_pos(sel, app.doc().zoom).to_vec2();
        app.on_pointer_down(knob, Vec2::ZERO, false, false, false);
        assert!(
            app.drag
                .as_ref()
                .is_some_and(|d| d.kind == DragKind::Rotate)
        );
        // Drag across the -PI / +PI seam at 9 o'clock (left of center).
        app.on_pointer_drag(center + Vec2::new(-60.0, -5.0), false);
        app.on_pointer_drag(center + Vec2::new(-60.0, 5.0), false);
        app.on_pointer_up(center + Vec2::new(-60.0, 5.0), false);
        let (nlo, nhi) = bounds(&app, idx);
        let ncenter = (nlo + nhi) * 0.5;
        close(ncenter.x, center.x);
        close(ncenter.y, center.y);
    }

    #[test]
    fn image_size_scales_corner_radius_once_when_scale_styles_enabled() {
        let mut app = FireCraft::new(None);
        let (pw, ph) = (app.doc().page().width, app.doc().page().height);
        let idx = app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::new(20.0, 20.0),
                max: Vec2::new(120.0, 80.0),
                corner_radius: 10.0,
                filled: true,
            },
            Some(Color32::BLUE),
            None,
        ));
        app.apply_image_size_advanced(pw * 2.0, ph * 2.0, 72, false, 0, true, true, 0.0);
        let Shape::Rect { corner_radius, .. } =
            app.doc().page().layers[app.selected_layer].objects[idx].kind
        else {
            panic!("expected rect");
        };
        close(corner_radius, 20.0);

        let mut app_no_styles = FireCraft::new(None);
        let idx2 = app_no_styles.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::new(20.0, 20.0),
                max: Vec2::new(120.0, 80.0),
                corner_radius: 10.0,
                filled: true,
            },
            Some(Color32::BLUE),
            None,
        ));
        app_no_styles.apply_image_size_advanced(pw * 2.0, ph * 2.0, 72, false, 0, false, true, 0.0);
        let Shape::Rect {
            corner_radius: r2, ..
        } = app_no_styles.doc().page().layers[app_no_styles.selected_layer].objects[idx2].kind
        else {
            panic!("expected rect");
        };
        close(r2, 10.0);
    }

    #[test]
    fn rotating_object_rotates_gradient_axis() {
        let mut obj = Obj::new(
            Shape::Rect {
                min: Vec2::new(100.0, 100.0),
                max: Vec2::new(200.0, 200.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::BLUE),
            None,
        );
        let mut grad = crate::doc::GradientFill::new(Color32::RED, Color32::BLUE);
        // Top-center (0.5, 0.0) to bottom-center (0.5, 1.0)
        grad.start_pos = Vec2::new(0.5, 0.0);
        grad.end_pos = Vec2::new(0.5, 1.0);
        obj.gradient = Some(grad);

        let centre = Vec2::new(150.0, 150.0);
        // Rotate 90° clockwise (Y-down): top-center -> right-center (1.0, 0.5),
        // bottom-center -> left-center (0.0, 0.5).
        FireCraft::rotate_obj_quarter(&mut obj, centre, true);
        let g = obj.gradient.as_ref().expect("gradient preserved");
        assert!(
            (g.start_pos.x - 1.0).abs() < 1e-3 && (g.start_pos.y - 0.5).abs() < 1e-3,
            "expected start_pos ~(1.0, 0.5), got {:?}",
            g.start_pos
        );
        assert!(
            (g.end_pos.x - 0.0).abs() < 1e-3 && (g.end_pos.y - 0.5).abs() < 1e-3,
            "expected end_pos ~(0.0, 0.5), got {:?}",
            g.end_pos
        );

        // Rotate another 90° via arbitrary-angle rotation: right-center -> bottom-center.
        FireCraft::rotate_obj_by_angle(&mut obj, centre, std::f32::consts::FRAC_PI_2);
        let g2 = obj.gradient.as_ref().expect("gradient preserved");
        assert!(
            (g2.start_pos.x - 0.5).abs() < 1e-2 && (g2.start_pos.y - 1.0).abs() < 1e-2,
            "expected start_pos ~(0.5, 1.0), got {:?}",
            g2.start_pos
        );
    }
}
