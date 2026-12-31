//! Style manipulation methods.

use super::*;

impl FireCraft {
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

    pub fn set_selected_fill_texture_scale(&mut self, scale_pct: f32) {
        let clamped = scale_pct.clamp(10.0, 400.0);
        self.with_selection_mut(|obj| {
            obj.fill_texture_scale = clamped;
        });
    }

    pub fn set_selected_fill_texture_local(&mut self, local: bool) {
        self.push_undo("Texture Space");
        self.with_selection_mut(|obj| {
            obj.fill_texture_local = local;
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

    pub(crate) fn apply_fill_recursive(obj: &mut Obj, color: Option<Color32>) {
        if let Shape::Group { children } = &mut obj.kind {
            for child in children {
                Self::apply_fill_recursive(child, color);
            }
        } else {
            obj.fill = color;
            obj.gradient = None;
        }
    }

    pub(crate) fn apply_stroke_recursive(obj: &mut Obj, color: Option<Color32>) {
        if let Shape::Group { children } = &mut obj.kind {
            for child in children {
                Self::apply_stroke_recursive(child, color);
            }
        } else {
            obj.stroke = color;
        }
    }
}
