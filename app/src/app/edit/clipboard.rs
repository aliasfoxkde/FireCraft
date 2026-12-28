//! Clipboard operations: copy, cut, paste, and bitmap selection handling.

use super::*;

impl FireCraft {
    fn extract_bitmap_selection_obj(&self, sel: &BitmapSelection) -> Option<Obj> {
        let obj = self
            .doc()
            .page()
            .layers
            .get(sel.layer)
            .and_then(|l| l.objects.get(sel.object))?;
        let Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } = &obj.kind
        else {
            return None;
        };
        let pw = (pixel_size.x.round() as usize).max(1);
        let ph = (pixel_size.y.round() as usize).max(1);
        if pw != sel.width || ph != sel.height || pixels.len() < pw * ph * 4 {
            return None;
        }
        let mut min_x = pw;
        let mut min_y = ph;
        let mut max_x = 0usize;
        let mut max_y = 0usize;
        let mut any = false;
        for y in 0..ph {
            for x in 0..pw {
                if sel.mask[y * pw + x] {
                    any = true;
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        if !any {
            return None;
        }
        let cw = max_x - min_x + 1;
        let ch = max_y - min_y + 1;
        let mut out_pixels = vec![0u8; cw * ch * 4];
        for cy in 0..ch {
            let sy = min_y + cy;
            for cx in 0..cw {
                let sx = min_x + cx;
                if sel.mask[sy * pw + sx] {
                    let src_off = (sy * pw + sx) * 4;
                    let dst_off = (cy * cw + cx) * 4;
                    out_pixels[dst_off..dst_off + 4].copy_from_slice(&pixels[src_off..src_off + 4]);
                }
            }
        }
        let px_w = size.x / pw as f32;
        let px_h = size.y / ph as f32;
        let mut cropped = Obj::new(
            Shape::Bitmap {
                at: *at + Vec2::new(min_x as f32 * px_w, min_y as f32 * px_h),
                pixels: out_pixels.into(),
                size: Vec2::new(cw as f32 * px_w, ch as f32 * px_h),
                pixel_size: Vec2::new(cw as f32, ch as f32),
            },
            None,
            None,
        );
        cropped.name = format!("{} (Selection)", obj.name);
        cropped.opacity = obj.opacity;
        cropped.blend_mode = obj.blend_mode;
        Some(cropped)
    }

    pub(crate) fn clear_bitmap_selection_pixels(&mut self, undo_label: &str) -> bool {
        let Some(sel) = self.bitmap_selection.take() else {
            return false;
        };
        let valid = self
            .doc()
            .page()
            .layers
            .get(sel.layer)
            .and_then(|l| l.objects.get(sel.object))
            .is_some_and(|o| matches!(o.kind, Shape::Bitmap { .. }));
        if !valid {
            return false;
        }
        self.push_undo(undo_label);
        let page = self.doc_mut().page_mut();
        if let Some(obj) = page
            .layers
            .get_mut(sel.layer)
            .and_then(|l| l.objects.get_mut(sel.object))
            && let Shape::Bitmap {
                pixels, pixel_size, ..
            } = &mut obj.kind
        {
            let pw = (pixel_size.x.round() as usize).max(1);
            let ph = (pixel_size.y.round() as usize).max(1);
            if pw == sel.width && ph == sel.height && pixels.len() >= pw * ph * 4 {
                for (i, &selected) in sel.mask.iter().enumerate() {
                    if selected {
                        let off = i * 4;
                        pixels[off..off + 4].copy_from_slice(&[0, 0, 0, 0]);
                    }
                }
            }
        }
        page.sync_state();
        self.textures.clear();
        true
    }

    fn fnv1a_rgba_hash(w: u32, h: u32, bytes: &[u8]) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in w
            .to_le_bytes()
            .iter()
            .chain(h.to_le_bytes().iter())
            .chain(bytes.iter())
        {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        hash
    }

    pub fn copied_objects_to_rgba(
        copied: &[Obj],
        symbols: &[crate::doc::SymbolDef],
    ) -> Option<(u32, u32, Vec<u8>)> {
        if copied.len() == 1
            && let Shape::Bitmap {
                pixels, pixel_size, ..
            } = &copied[0].kind
            && copied[0].effects.is_empty()
            && (copied[0].opacity - 1.0).abs() < 0.001
        {
            let w = (pixel_size.x.round() as u32).max(1);
            let h = (pixel_size.y.round() as u32).max(1);
            if pixels.len() >= (w as usize) * (h as usize) * 4 {
                return Some((w, h, pixels[..(w as usize) * (h as usize) * 4].to_vec()));
            }
        }
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = Vec2::splat(f32::NEG_INFINITY);
        for obj in copied {
            if let Some((a, b)) = obj.bounds() {
                lo = lo.min(a);
                hi = hi.max(b);
            }
        }
        if !lo.x.is_finite() || !hi.x.is_finite() {
            return None;
        }
        let img = crate::formats::rasterize_selection(copied, lo, hi, symbols);
        let (w, h) = img.dimensions();
        if w == 0 || h == 0 {
            return None;
        }
        Some((w, h, img.into_raw()))
    }

    fn paste_internal_clipboard_objects(&mut self) {
        if self.clipboard_set.is_empty()
            && let Some(single) = self.clipboard.clone()
        {
            self.clipboard_set.push(single);
        }
        self.push_undo("Paste");
        let mut new_indices = Vec::new();
        let mut updated_clip = Vec::with_capacity(self.clipboard_set.len());
        for mut obj in self.clipboard_set.clone() {
            obj.translate(Vec2::new(16.0, 16.0));
            updated_clip.push(obj.clone());
            let idx = self.push_object(obj);
            new_indices.push(idx);
        }
        self.clipboard_set = updated_clip;
        self.clipboard = self.clipboard_set.last().cloned();
        self.selected = new_indices.last().copied();
        self.selected_set = new_indices;
        self.bitmap_selection = None;
        self.textures.clear();
        self.status = format!(
            "Pasted {} object(s) from clipboard",
            self.selected_set.len()
        );
    }

    pub fn copy_selected(&mut self) {
        let _ = self.copy_selected_with_result();
    }

    fn copy_selected_with_result(&mut self) -> bool {
        use image::ImageEncoder as _;
        let copied: Vec<Obj> = if let Some(sel) = &self.bitmap_selection {
            self.extract_bitmap_selection_obj(sel).into_iter().collect()
        } else {
            let mut indices = self.selected_set.clone();
            if let Some(s) = self.selected
                && !indices.contains(&s)
            {
                indices.push(s);
            }
            indices.sort_unstable();
            indices.dedup();
            let mut locations = indices
                .into_iter()
                .map(|index| (self.selected_layer, index))
                .collect::<Vec<_>>();
            locations.extend(self.selected_extra_layers.iter().copied());
            locations.sort_unstable();
            locations.dedup();
            let page = self.doc().page();
            locations
                .into_iter()
                .filter_map(|(layer, index)| {
                    page.layers
                        .get(layer)
                        .and_then(|item| item.objects.get(index))
                        .cloned()
                })
                .collect()
        };
        if copied.is_empty() {
            self.status = "Select one or more objects first to Copy (Ctrl+C)".to_string();
            return false;
        }
        self.clipboard = copied.last().cloned();
        self.clipboard_set = copied;
        self.clipboard_image_hash = None;

        let external_bitmap_published = if let Some((w, h, rgba)) =
            Self::copied_objects_to_rgba(&self.clipboard_set, &self.doc().symbols)
        {
            self.clipboard_image_hash = Some((w, h, Self::fnv1a_rgba_hash(w, h, &rgba)));
            let mut png_bytes = Vec::new();
            let png_ok = image::codecs::png::PngEncoder::new(&mut png_bytes)
                .write_image(&rgba, w, h, image::ExtendedColorType::Rgba8)
                .is_ok();
            let structured = crate::clipboard::encode(&self.clipboard_set, &self.doc().symbols);
            let svg =
                crate::formats::export_selection_svg(&self.clipboard_set, &self.doc().symbols);
            #[cfg(test)]
            let _ = (&png_ok, &structured, &svg);
            // Tests and headless CI must not open an OS clipboard connection (X11 clipboard
            // ownership can block indefinitely without a display server).
            #[cfg(all(not(target_arch = "wasm32"), not(test)))]
            let external_bitmap_published = png_ok
                && structured.as_ref().is_some_and(|payload| {
                    crate::clipboard::publish_native(payload, &svg, &png_bytes)
                });
            #[cfg(target_arch = "wasm32")]
            let external_bitmap_published = png_ok
                && structured
                    .as_ref()
                    .is_some_and(|payload| crate::copy_browser_formats(payload, &svg, &png_bytes));
            #[cfg(all(not(target_arch = "wasm32"), test))]
            let external_bitmap_published = false;
            external_bitmap_published
        } else {
            false
        };
        self.status =
            Self::clipboard_copy_status(self.clipboard_set.len(), external_bitmap_published);
        external_bitmap_published
    }

    pub fn clipboard_copy_status(object_count: usize, external_bitmap_published: bool) -> String {
        if external_bitmap_published {
            format!("Copied {object_count} object(s) as editable FireCraft data, SVG and PNG")
        } else {
            format!("Copied {object_count} object(s) to FireCraft clipboard")
        }
    }

    pub fn cut_selected(&mut self) {
        let external_bitmap_published = self.copy_selected_with_result();
        #[cfg(target_arch = "wasm32")]
        if external_bitmap_published {
            if let Some(selection) = self.bitmap_selection.clone()
                && let Some(object) = self
                    .doc()
                    .page()
                    .layers
                    .get(selection.layer)
                    .and_then(|layer| layer.objects.get(selection.object))
                    .cloned()
            {
                self.pending_browser_bitmap_cut = Some((selection, object));
                self.status =
                    "Waiting for browser clipboard before cutting selected pixels".to_string();
                return;
            }
            let mut indices = self.selected_set.clone();
            if let Some(selected) = self.selected
                && !indices.contains(&selected)
            {
                indices.push(selected);
            }
            let mut locations = indices
                .into_iter()
                .map(|index| (self.selected_layer, index))
                .collect::<Vec<_>>();
            locations.extend(self.selected_extra_layers.iter().copied());
            locations.sort_unstable();
            locations.dedup();
            self.pending_browser_cut = locations
                .into_iter()
                .filter_map(|(layer_index, index)| {
                    self.doc()
                        .page()
                        .layers
                        .get(layer_index)
                        .and_then(|layer| layer.objects.get(index))
                        .cloned()
                        .map(|object| (layer_index, index, object))
                })
                .collect();
            self.status =
                "Waiting for browser clipboard before cutting selected objects".to_string();
            return;
        }
        #[cfg(not(test))]
        if !external_bitmap_published {
            self.status = "Cut cancelled: could not publish the selection to the system clipboard"
                .to_string();
            return;
        }
        if !self.clipboard_set.is_empty() {
            if self.bitmap_selection.is_some() && self.clear_bitmap_selection_pixels("Cut Pixels") {
                self.status = "Cut selected pixels to clipboard".to_string();
            } else {
                self.delete_selected();
                self.status =
                    Self::clipboard_cut_status(self.clipboard_set.len(), external_bitmap_published);
            }
        }
    }

    pub fn clipboard_cut_status(object_count: usize, external_bitmap_published: bool) -> String {
        if external_bitmap_published {
            format!("Cut {object_count} object(s) as editable FireCraft data with SVG/PNG fallback")
        } else {
            format!("Cut {object_count} object(s) to FireCraft clipboard")
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn browser_clipboard_write_result(&mut self, succeeded: bool) {
        let pending = std::mem::take(&mut self.pending_browser_cut);
        let pending_bitmap = self.pending_browser_bitmap_cut.take();
        if pending.is_empty() && pending_bitmap.is_none() {
            return;
        }
        if !succeeded {
            self.status = "Cut cancelled: browser clipboard write failed".to_string();
            return;
        }
        if let Some((selection, expected_object)) = pending_bitmap {
            let current_object = self
                .doc()
                .page()
                .layers
                .get(selection.layer)
                .and_then(|layer| layer.objects.get(selection.object));
            if current_object != Some(&expected_object) {
                self.status =
                    "Cut cancelled: the bitmap changed while clipboard access was pending"
                        .to_string();
                return;
            }
            self.bitmap_selection = Some(selection);
            let _ = self.clear_bitmap_selection_pixels("Cut Pixels");
            return;
        }
        let matches = pending.iter().all(|(layer, index, object)| {
            self.doc()
                .page()
                .layers
                .get(*layer)
                .and_then(|layer| layer.objects.get(*index))
                == Some(object)
        });
        if !matches {
            self.status = "Cut cancelled: the selection changed while clipboard access was pending"
                .to_string();
            return;
        }
        let count = pending.len();
        self.push_undo("Cut");
        let page = self.doc_mut().page_mut();
        let mut locations = pending
            .into_iter()
            .map(|(layer, index, _)| (layer, index))
            .collect::<Vec<_>>();
        locations.sort_unstable_by(|left, right| right.cmp(left));
        for (layer, index) in locations {
            if let Some(layer) = page.layers.get_mut(layer)
                && index < layer.objects.len()
            {
                layer.objects.remove(index);
            }
        }
        self.selected = None;
        self.selected_set.clear();
        self.selected_extra_layers.clear();
        self.status = format!("Cut {count} object(s) to system clipboard");
    }

    pub fn is_internal_clipboard_image(&self, payload: &str) -> bool {
        if let Some((width, height, pixels)) = decode_browser_clipboard_image(payload) {
            let hash = Self::fnv1a_rgba_hash(width, height, &pixels);
            self.clipboard_image_hash == Some((width, height, hash))
                && (!self.clipboard_set.is_empty() || self.clipboard.is_some())
        } else {
            false
        }
    }

    pub fn paste(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            if crate::request_browser_clipboard_read() {
                return;
            }
        }
        self.paste_with_text(None);
    }

    pub fn paste_with_text(&mut self, event_text: Option<&str>) {
        #[cfg(all(not(target_arch = "wasm32"), not(test)))]
        let (native_private, native_svg) = crate::clipboard::read_native_structured();
        #[cfg(any(target_arch = "wasm32", test))]
        let (native_private, native_svg) = (None, None);
        self.paste_with_sources(event_text, native_private, native_svg);
    }

    pub fn paste_with_sources(
        &mut self,
        event_text: Option<&str>,
        native_private: Option<Vec<u8>>,
        native_svg: Option<String>,
    ) {
        let event_non_empty = event_text.filter(|s| !s.is_empty());

        if let Some((objects, symbols)) =
            native_private.as_deref().and_then(crate::clipboard::decode)
        {
            self.paste_structured_objects(objects, symbols);
            return;
        }
        if let Some(svg) = native_svg.as_deref()
            && self.paste_svg_text(svg)
        {
            return;
        }
        #[cfg(all(not(target_arch = "wasm32"), not(test)))]
        let invalid_native_private = native_private.is_some();

        if let Some(event) = event_non_empty
            && event.starts_with("FIRECRAFT_BUNDLE:")
        {
            let Some((private_payload, svg, png)) = crate::clipboard::decode_browser_bundle(event)
            else {
                self.status = "Could not paste clipboard data: invalid FireCraft clipboard bundle"
                    .to_string();
                return;
            };
            if let Some((objects, symbols)) = private_payload
                .as_deref()
                .and_then(crate::clipboard::decode)
            {
                self.paste_structured_objects(objects, symbols);
                return;
            }
            if let Some(svg) = svg.as_deref()
                && self.paste_svg_text(svg)
            {
                return;
            }
            if let Some(png) = png
                && let Ok(image) = image::load_from_memory(&png)
            {
                let rgba = image.to_rgba8();
                let (width, height) = rgba.dimensions();
                self.paste_bitmap(width as f32, height as f32, rgba.into_raw());
                return;
            }
            self.status =
                "Could not paste clipboard data: no supported representation was valid".to_string();
            return;
        }

        // The WASM clipboard API reports pasted images as binary files. The browser
        // bridge encodes those bytes into a private event payload for this shared path.
        if let Some(event_text) = event_non_empty
            && event_text.starts_with("FIRECRAFT_IMAGE:")
        {
            if let Some((width, height, pixels)) = decode_browser_clipboard_image(event_text) {
                let hash = Self::fnv1a_rgba_hash(width, height, &pixels);
                if self.clipboard_image_hash == Some((width, height, hash))
                    && (!self.clipboard_set.is_empty() || self.clipboard.is_some())
                {
                    self.paste_internal_clipboard_objects();
                } else {
                    self.paste_bitmap(width as f32, height as f32, pixels);
                }
            } else {
                self.status = "Could not paste image: clipboard image data is invalid".to_string();
            }
            return;
        }

        #[cfg_attr(any(target_arch = "wasm32", test), allow(unused_variables))]
        let is_svg_or_marker = event_non_empty.is_some_and(|s| {
            let t = s.trim_start();
            t.starts_with("FIRECRAFT_CLIPBOARD") || t.starts_with("<svg")
        });

        // 1. Check if the OS clipboard holds a bitmap image (e.g. Win+Shift+S screenshot, browser Copy Image).
        // Note: on Windows, Ctrl+V often emits `Event::Paste("")` (or a URL when copying an image from a browser),
        // so we check `cb.get_image()` whenever the event text is not an internal FireCraft marker or SVG payload.
        #[cfg(all(not(target_arch = "wasm32"), not(test)))]
        let native_image = if !is_svg_or_marker
            && let Ok(mut cb) = arboard::Clipboard::new()
            && let Ok(img) = cb.get_image()
            && img.width > 0
            && img.height > 0
        {
            Some((img.width as f32, img.height as f32, img.bytes.into_owned()))
        } else {
            None
        };
        #[cfg(any(target_arch = "wasm32", test))]
        let native_image: Option<(f32, f32, Vec<u8>)> = None;

        // 2. Determine clipboard text (from egui Paste event or OS clipboard)
        #[cfg(all(not(target_arch = "wasm32"), not(test)))]
        let native_text = if event_non_empty.is_none() {
            arboard::Clipboard::new()
                .ok()
                .and_then(|mut cb| cb.get_text().ok())
        } else {
            None
        };
        #[cfg(any(target_arch = "wasm32", test))]
        let native_text: Option<String> = None;

        #[cfg(all(not(target_arch = "wasm32"), not(test)))]
        if should_report_invalid_native_private_payload(
            invalid_native_private,
            native_image.is_some(),
            event_non_empty.is_some(),
            native_text.is_some(),
        ) {
            self.status =
                "Could not paste clipboard data: FireCraft payload is invalid".to_string();
            return;
        }

        self.paste_from_clipboard_sources(event_non_empty, native_image, native_text);
    }

    pub fn paste_from_clipboard_sources(
        &mut self,
        event_non_empty: Option<&str>,
        native_image: Option<(f32, f32, Vec<u8>)>,
        native_text: Option<String>,
    ) {
        if let Some((width, height, pixels)) = native_image {
            let w = width.round().max(1.0) as u32;
            let h = height.round().max(1.0) as u32;
            let hash = Self::fnv1a_rgba_hash(w, h, &pixels);
            if self.clipboard_image_hash == Some((w, h, hash))
                && (!self.clipboard_set.is_empty() || self.clipboard.is_some())
            {
                self.paste_internal_clipboard_objects();
            } else {
                self.paste_bitmap(width, height, pixels);
            }
            return;
        }

        let os_text = event_non_empty.map(str::to_string).or(native_text);
        let is_internal_marker = os_text
            .as_deref()
            .map(|s| s.starts_with("FIRECRAFT_CLIPBOARD"))
            .unwrap_or(false);

        // 3. If we have internal FireCraft objects in `clipboard_set` (or `clipboard`) and either
        // the marker matches or the resolved OS/event clipboard has no text, paste the internal objects.
        if (is_internal_marker || os_text.is_none())
            && (!self.clipboard_set.is_empty() || self.clipboard.is_some())
        {
            self.paste_internal_clipboard_objects();
            return;
        }

        // 4. If external text was pasted (SVG snippet, image file path, or plain text), materialize it on canvas!
        if let Some(raw_text) = os_text {
            let trimmed = raw_text.trim();
            if !trimmed.is_empty() && !trimmed.starts_with("FIRECRAFT_CLIPBOARD") {
                // Import pasted SVG markup as real vector objects instead of raw text.
                if self.paste_svg_text(trimmed) {
                    return;
                }
                // Check if it's a file path on disk
                let unquoted = trimmed.trim_matches('"').trim_matches('\'');
                let candidate_path = std::path::Path::new(unquoted);
                if candidate_path.is_file() && self.import_path(candidate_path).is_ok() {
                    return;
                }
                // Otherwise create a Text object at cursor or canvas center
                let at = self.cursor_doc_pos.unwrap_or_else(|| {
                    Vec2::new(
                        self.doc().page().width * 0.5 - 80.0,
                        self.doc().page().height * 0.5,
                    )
                });
                self.push_undo("Paste Text");
                let mut obj = Obj::new(
                    Shape::Text {
                        at,
                        text: trimmed.chars().take(240).collect(),
                        size: 28.0,
                        bold: false,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(self.fill),
                    None,
                );
                obj.name = "Pasted Text".to_string();
                let idx = self.push_object(obj);
                self.select_single(Some(idx));
                self.status = "Pasted text from system clipboard as Text object".to_string();
                return;
            }
        }

        // 5. Fallback: if internal clipboard has objects even when external text was present, paste them
        if !self.clipboard_set.is_empty() || self.clipboard.is_some() {
            if self.clipboard_set.is_empty()
                && let Some(single) = self.clipboard.clone()
            {
                self.clipboard_set.push(single);
            }
            self.push_undo("Paste");
            let mut new_indices = Vec::new();
            for mut obj in self.clipboard_set.clone() {
                obj.translate(Vec2::new(16.0, 16.0));
                let idx = self.push_object(obj);
                new_indices.push(idx);
            }
            self.selected = new_indices.last().copied();
            self.selected_set = new_indices;
            self.status = format!(
                "Pasted {} object(s) from clipboard",
                self.selected_set.len()
            );
            return;
        }

        self.status =
            "Clipboard is empty — select an object and press Ctrl+C (or copy an image/text) first"
                .to_string();
    }

    fn paste_svg_text(&mut self, text: &str) -> bool {
        let trimmed = text.trim();
        if !(trimmed.starts_with("<svg")
            || (trimmed.starts_with("<?xml") && trimmed.contains("<svg")))
        {
            return false;
        }
        let before = self
            .doc()
            .page()
            .layers
            .iter()
            .map(|layer| layer.objects.len())
            .sum::<usize>();
        if self
            .open_browser_file(
                crate::app::FileMode::Import,
                "clipboard.svg",
                trimmed.as_bytes(),
            )
            .is_ok()
        {
            let after = self
                .doc()
                .page()
                .layers
                .iter()
                .map(|layer| layer.objects.len())
                .sum::<usize>();
            if after <= before {
                return false;
            }
            self.status = if trimmed.contains("FireCraft gradient fallback:") {
                "Pasted SVG vectors; unsupported FireCraft gradient kinds use flat-color fallbacks"
                    .to_string()
            } else {
                "Pasted SVG vector graphics from clipboard".to_string()
            };
            true
        } else {
            false
        }
    }

    fn paste_structured_objects(
        &mut self,
        mut objects: Vec<Obj>,
        symbols: Vec<crate::doc::SymbolDef>,
    ) {
        if objects.is_empty() {
            return;
        }
        crate::clipboard::merge_symbols(&mut self.doc_mut().symbols, &mut objects, symbols);
        self.push_undo("Paste");
        let mut indices = Vec::with_capacity(objects.len());
        for mut object in objects {
            object.translate(Vec2::new(16.0, 16.0));
            indices.push(self.push_object(object));
        }
        self.selected = indices.last().copied();
        self.selected_set = indices;
        self.selected_extra_layers.clear();
        self.bitmap_selection = None;
        self.textures.clear();
        self.status = format!(
            "Pasted {} editable FireCraft object(s)",
            self.selected_set.len()
        );
    }

    pub fn paste_bitmap(&mut self, width: f32, height: f32, pixels: Vec<u8>) {
        if width <= 0.0 || height <= 0.0 || pixels.len() != width as usize * height as usize * 4 {
            self.status = "Could not paste image: clipboard image data is invalid".to_string();
            return;
        }
        let center = Vec2::new(
            self.doc().page().width * 0.5,
            self.doc().page().height * 0.5,
        );
        let at = (center - Vec2::new(width * 0.5, height * 0.5)).max(Vec2::ZERO);
        let mut obj = Obj::new(
            Shape::Bitmap {
                at,
                pixels: pixels.into(),
                size: Vec2::new(width, height),
                pixel_size: Vec2::new(width, height),
            },
            None,
            None,
        );
        obj.name = format!("Pasted Bitmap ({width:.0}×{height:.0})");
        self.push_undo("Paste Image");
        let idx = self.push_object(obj);
        self.select_single(Some(idx));
        self.textures.clear();
        self.show_welcome = false;
        self.status = format!("Pasted bitmap image ({width:.0}×{height:.0} px) from clipboard");
    }
}
