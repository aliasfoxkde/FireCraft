//! Shape manipulation methods.

use super::*;

impl FireCraft {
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

    pub fn build_auto_shape_obj(&self, kind: AutoShapeKind) -> Obj {
        let params = crate::doc::SmartShapeParams::default_for(kind, Vec2::new(100.0, 100.0));
        let mut obj = Obj::new(params.build_shape(), Some(self.fill), Some(self.stroke));
        obj.name = kind.label().to_string();
        obj.width = 2.0;
        obj.smart_shape = Some(params);
        obj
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

    pub fn add_selected_to_custom_shapes(&mut self) -> bool {
        let Some(mut obj) = self.selected_object() else {
            self.status = "Select an object on the canvas first to add it to Shapes".to_string();
            return false;
        };
        if let Some((lo, hi)) = obj.bounds() {
            let center = (lo + hi) * 0.5;
            obj.translate(-center);
        }
        let id = self.next_custom_shape_id;
        self.next_custom_shape_id = self.next_custom_shape_id.saturating_add(1);
        let name = if obj.name.trim().is_empty() {
            format!("Custom Shape {id}")
        } else {
            obj.name.clone()
        };
        self.custom_shapes.push(crate::app::CustomShapeItem {
            id,
            name: name.clone(),
            object: obj,
        });
        self.status = format!("Saved '{name}' to Shapes panel");
        true
    }

    /// Insert a copy of a custom shape onto the canvas at `center` (or canvas center if `None`),
    /// leaving the custom shape in the Shapes panel untouched.
    pub fn insert_custom_shape_at(&mut self, idx: usize, center: Option<Vec2>) -> bool {
        let Some(item) = self.custom_shapes.get(idx).cloned() else {
            return false;
        };
        let target = center.unwrap_or_else(|| {
            Vec2::new(
                self.doc().page().width * 0.5,
                self.doc().page().height * 0.5,
            )
        });
        let mut obj = item.object;
        if let Some((lo, hi)) = obj.bounds() {
            let cur_center = (lo + hi) * 0.5;
            obj.translate(target - cur_center);
        }
        self.push_undo("Insert Custom Shape");
        let new_idx = self.push_object(obj);
        self.select_single(Some(new_idx));
        self.status = format!("Inserted custom shape: {}", item.name);
        true
    }

    pub fn remove_custom_shape(&mut self, idx: usize) -> bool {
        if idx < self.custom_shapes.len() {
            let removed = self.custom_shapes.remove(idx);
            self.status = format!("Removed '{}' from Shapes panel", removed.name);
            true
        } else {
            false
        }
    }

    pub fn duplicate_custom_shape(&mut self, idx: usize) -> bool {
        let Some(mut item) = self.custom_shapes.get(idx).cloned() else {
            return false;
        };
        let id = self.next_custom_shape_id;
        self.next_custom_shape_id = self.next_custom_shape_id.saturating_add(1);
        item.id = id;
        item.name = format!("{} Copy", item.name);
        self.custom_shapes.insert(idx + 1, item);
        self.status = "Duplicated custom shape".to_string();
        true
    }

    pub fn export_custom_shapes_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(&self.custom_shapes)
            .map_err(|err| format!("Failed to serialize shapes: {err}"))
    }

    pub fn export_custom_shape_json(&self, idx: usize) -> Result<String, String> {
        let Some(item) = self.custom_shapes.get(idx) else {
            return Err("Shape index out of range".to_string());
        };
        serde_json::to_string_pretty(item)
            .map_err(|err| format!("Failed to serialize shape: {err}"))
    }

    /// Import shapes from `.json` (FireCraft shape or shape-library JSON) or `.svg` bytes.
    pub fn import_shapes_from_bytes(&mut self, name: &str, bytes: &[u8]) -> Result<usize, String> {
        let lower = name.to_ascii_lowercase();
        let mut added = 0usize;
        if lower.ends_with(".json") {
            let text = std::str::from_utf8(bytes)
                .map_err(|err| format!("Invalid UTF-8 in shape JSON: {err}"))?;
            if let Ok(items) = serde_json::from_str::<Vec<crate::app::CustomShapeItem>>(text) {
                for mut item in items {
                    item.id = self.next_custom_shape_id;
                    self.next_custom_shape_id = self.next_custom_shape_id.saturating_add(1);
                    self.custom_shapes.push(item);
                    added += 1;
                }
            } else if let Ok(mut single) = serde_json::from_str::<crate::app::CustomShapeItem>(text)
            {
                single.id = self.next_custom_shape_id;
                self.next_custom_shape_id = self.next_custom_shape_id.saturating_add(1);
                self.custom_shapes.push(single);
                added += 1;
            } else {
                return Err("JSON is not a valid FireCraft shape or shape library".to_string());
            }
        } else {
            let doc = crate::formats::open_bytes(std::path::Path::new(name), bytes)?;
            let stem = std::path::Path::new(name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Imported Shape");
            let mut objects: Vec<Obj> = doc
                .pages
                .into_iter()
                .flat_map(|pg| pg.layers.into_iter())
                .flat_map(|l| l.objects.into_iter())
                .collect();
            if objects.is_empty() {
                return Err(format!("No vector shapes found in {name}"));
            }
            let obj = if objects.len() == 1 {
                objects.remove(0)
            } else {
                let mut grp = Obj::new(Shape::Group { children: objects }, None, None);
                grp.name = stem.to_string();
                grp
            };
            let mut normalized = obj;
            if let Some((lo, hi)) = normalized.bounds() {
                normalized.translate(-((lo + hi) * 0.5));
            }
            let id = self.next_custom_shape_id;
            self.next_custom_shape_id = self.next_custom_shape_id.saturating_add(1);
            self.custom_shapes.push(crate::app::CustomShapeItem {
                id,
                name: stem.to_string(),
                object: normalized,
            });
            added += 1;
        }
        self.status = format!("Imported {added} shape(s) into Shapes panel from {name}");
        Ok(added)
    }
}
