//! Remaining path and object operations.

use super::*;

impl FireCraft {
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
    /// in the New from Template submenu and shows a clear confirmation notice.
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
        let count = self.user_templates.len();
        self.status =
            format!("Saved template '{name}' ({count} saved) — open via File → New from Template");
        self.ctx.request_repaint();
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
            } else if let Some((lo, _)) = obj.bounds() {
                obj.translate(Vec2::new(lo.x.round() - lo.x, lo.y.round() - lo.y));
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
        let mut locations = self.selected_object_locations();
        if locations.is_empty() {
            return;
        }
        locations.sort_unstable();
        let mut layer = self.selected_layer;
        let has_non_slice;
        let objs: Vec<Obj> = {
            let page = self.doc().page();
            if page.layers.get(layer).is_some_and(|l| l.is_web_layer) {
                if let Some(&(non_web_li, _)) = locations
                    .iter()
                    .find(|&&(li, _)| page.layers.get(li).is_some_and(|l| !l.is_web_layer))
                {
                    layer = non_web_li;
                } else if let Some(first_non_web) = page.layers.iter().position(|l| !l.is_web_layer)
                {
                    layer = first_non_web;
                }
            }
            let collected: Vec<Obj> = locations
                .iter()
                .filter_map(|&(li, oi)| {
                    let l = page.layers.get(li)?;
                    let mut o = l.objects.get(oi)?.clone();
                    o.opacity = (o.opacity * l.opacity).clamp(0.0, 1.0);
                    Some(o)
                })
                .collect();
            has_non_slice = collected
                .iter()
                .any(|o| !matches!(o.kind, Shape::Slice { .. }));
            if has_non_slice && page.layers.get(layer).is_some_and(|l| l.is_web_layer) {
                self.status = "Cannot flatten mixed artwork onto the Web Layer".to_string();
                return;
            }
            collected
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
        let font_bytes = objs.iter().find_map(|o| match &o.kind {
            Shape::Text { font_family, .. } => self.font_catalog.resolve_font_bytes(font_family),
            _ => None,
        });
        let img =
            crate::formats::rasterize_selection(&objs, lo, hi, &self.doc().symbols, font_bytes);
        let (w, h) = (img.width() as f32, img.height() as f32);
        let first_idx = locations
            .iter()
            .filter(|&&(li, _)| li == layer)
            .map(|&(_, oi)| oi)
            .min()
            .unwrap_or(0);
        let (flat_w, flat_h) = {
            let page = self.doc_mut().page_mut();
            for &(li, oi) in locations.iter().rev() {
                if let Some(l) = page.layers.get_mut(li)
                    && oi < l.objects.len()
                {
                    l.objects.remove(oi);
                }
            }
            if let Some(l) = page.layers.get_mut(layer) {
                // Tightly trim fully transparent margins so flattening a full-page
                // Paint Layer alongside shapes does not produce a full-page bbox.
                let (iw, ih) = img.dimensions();
                let mut min_x = iw;
                let mut min_y = ih;
                let mut max_x = 0u32;
                let mut max_y = 0u32;
                let mut has_opaque = false;
                for (px, py, pixel) in img.enumerate_pixels() {
                    if pixel[3] > 0 {
                        has_opaque = true;
                        min_x = min_x.min(px);
                        min_y = min_y.min(py);
                        max_x = max_x.max(px);
                        max_y = max_y.max(py);
                    }
                }
                let (flat_at, flat_w, flat_h, flat_pixels) = if has_opaque {
                    let tw = max_x - min_x + 1;
                    let th = max_y - min_y + 1;
                    let cropped = image::imageops::crop_imm(&img, min_x, min_y, tw, th).to_image();
                    (
                        lo + Vec2::new(min_x as f32, min_y as f32),
                        tw as f32,
                        th as f32,
                        cropped.into_raw(),
                    )
                } else {
                    (lo, w, h, img.into_raw())
                };
                let mut flat = Obj::new(
                    Shape::Bitmap {
                        at: flat_at,
                        pixels: flat_pixels.into(),
                        size: Vec2::new(flat_w, flat_h),
                        pixel_size: Vec2::new(flat_w, flat_h),
                    },
                    None,
                    None,
                );
                flat.name = format!("Flattened Bitmap ({:.0}×{:.0})", flat_w, flat_h);
                let insert_at = first_idx.min(l.objects.len());
                l.objects.insert(insert_at, flat);
                self.select_single(Some(insert_at));
                (flat_w, flat_h)
            } else {
                (w, h)
            }
        };
        self.doc_mut().page_mut().sync_state();
        self.textures.clear();
        self.status = format!(
            "Flattened {} object(s) to Bitmap ({:.0}×{:.0})",
            objs.len(),
            flat_w,
            flat_h
        );
    }

    pub fn copy_selected_css(&mut self) {
        if let Some(obj) = self.selected_object() {
            let css = crate::formats::generate_css_for_object(&obj);
            self.ctx.copy_text(css.clone());
            self.last_copied_css = Some(css);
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
