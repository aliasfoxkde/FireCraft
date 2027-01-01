//! Clipboard operations: copy, cut, paste, bitmap selection.

use super::*;

impl FireCraft {
    pub fn nudge_selected(&mut self, delta: Vec2) {
        if self.selected.is_none() && self.selected_set.is_empty() {
            return;
        }
        self.push_undo("Nudge");
        let mut indices = self.selected_set.clone();
        if let Some(s) = self.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        let layer = self.selected_layer;
        let page = self.doc_mut().page_mut();
        for idx in indices {
            if let Some(obj) = page
                .layers
                .get_mut(layer)
                .and_then(|l| l.objects.get_mut(idx))
            {
                obj.translate(delta);
            }
        }
        page.sync_state();
    }

    pub fn check_spelling(&mut self) {
        // Honest state: this build ships no dictionary and the Windows
        // spell-check API would need new native COM interop (forbidden
        // here), so we cannot actually proof text yet. Report the scan
        // result without claiming words were verified.
        let mut text_objects = 0usize;
        let mut words = 0usize;
        for layer in &self.doc().page().layers {
            for obj in &layer.objects {
                if let Shape::Text { text, .. } = &obj.kind {
                    text_objects += 1;
                    words += text.split_whitespace().count();
                }
            }
        }
        self.status = format!(
            "Spell check unavailable (no dictionary in this build): scanned {words} word(s) in {text_objects} text object(s)"
        );
    }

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
            .is_some_and(|o| {
                if let Shape::Bitmap {
                    pixels, pixel_size, ..
                } = &o.kind
                {
                    let pw = (pixel_size.x.round() as usize).max(1);
                    let ph = (pixel_size.y.round() as usize).max(1);
                    pw == sel.width && ph == sel.height && pixels.len() >= pw * ph * 4
                } else {
                    false
                }
            });
        if !valid {
            self.bitmap_selection = Some(sel);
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

    fn copied_objects_to_rgba(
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
        let img = crate::formats::rasterize_selection(copied, lo, hi, symbols, None);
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

    fn clipboard_copy_status(object_count: usize, external_bitmap_published: bool) -> String {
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

    fn clipboard_cut_status(object_count: usize, external_bitmap_published: bool) -> String {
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

    fn paste_with_sources(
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
                && let Some((width, height, pixels)) = decode_bounded_rgba_image(&png)
            {
                self.paste_bitmap(width as f32, height as f32, pixels);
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

    fn paste_from_clipboard_sources(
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
            // Reset blend mode to Normal to avoid isolation path issues on paste.
            object.blend_mode = crate::doc::BlendMode::Normal;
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

    fn paste_bitmap(&mut self, width: f32, height: f32, pixels: Vec<u8>) {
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
        obj.name = "Pasted Bitmap".to_string();
        self.push_undo("Paste Image");
        let idx = self.push_object(obj);
        self.select_single(Some(idx));
        self.textures.clear();
        self.show_welcome = false;
        self.status = format!("Pasted bitmap image ({width:.0}×{height:.0} px) from clipboard");
    }

    /// Snapshots the whole selection (objects, layers, path nodes, bitmap marquee).
    pub fn save_selection(&mut self) {
        self.saved_selection = Some(SavedSelection {
            selected: self.selected,
            selected_set: self.selected_set.clone(),
            selected_layer: self.selected_layer,
            selected_extra_layers: self.selected_extra_layers.clone(),
            selected_path_nodes: self.selected_path_nodes.clone(),
            selected_group_path: self.selected_group_path.clone(),
            bitmap_selection: self.bitmap_selection.clone(),
        });
        self.status = "Selection saved".to_string();
    }

    /// Restores the selection saved by [`Self::save_selection`].
    pub fn restore_selection(&mut self) {
        let Some(saved) = self.saved_selection.clone() else {
            self.status = "No saved selection to restore".to_string();
            return;
        };
        self.selected = saved.selected;
        self.selected_set = saved.selected_set;
        self.selected_layer = saved.selected_layer;
        self.selected_extra_layers = saved.selected_extra_layers;
        self.selected_path_nodes = saved.selected_path_nodes;
        self.selected_group_path = saved.selected_group_path;
        self.bitmap_selection = saved.bitmap_selection;
        self.status = "Selection restored".to_string();
    }

    pub fn select_all(&mut self) {
        self.selected_extra_layers.clear();
        let mut total = 0usize;
        // Prefer keeping current selected_layer if it has selectable objects; otherwise pick first non-empty visible unlocked layer
        let cur_has_objs = self
            .doc()
            .page()
            .layers
            .get(self.selected_layer)
            .is_some_and(|l| {
                l.visible && !l.locked && l.objects.iter().any(|o| o.visible && !o.locked)
            });
        if !cur_has_objs
            && let Some((li, _)) = self.doc().page().layers.iter().enumerate().find(|(_, l)| {
                l.visible && !l.locked && l.objects.iter().any(|o| o.visible && !o.locked)
            })
        {
            self.selected_layer = li;
        }
        let primary_layer = self.selected_layer;
        let mut primary_set = Vec::new();
        let mut extra = Vec::new();
        for (li, l) in self.doc().page().layers.iter().enumerate() {
            if !l.visible || l.locked {
                continue;
            }
            for (oi, obj) in l.objects.iter().enumerate() {
                if !obj.visible || obj.locked {
                    continue;
                }
                total += 1;
                if li == primary_layer {
                    primary_set.push(oi);
                } else {
                    extra.push((li, oi));
                }
            }
        }
        self.selected_extra_layers = extra;
        self.selected_set = primary_set;
        self.selected = self.selected_set.last().copied();
        self.status = format!("Selected {total} object(s) across all visible layers");
    }

    pub fn select_inverse(&mut self) {
        let layer = self.selected_layer;
        let count = self
            .doc()
            .page()
            .layers
            .get(layer)
            .map(|l| l.objects.len())
            .unwrap_or(0);
        let prev = self.selected_set.clone();
        self.selected_set = (0..count).filter(|i| !prev.contains(i)).collect();
        self.selected = self.selected_set.last().copied();
        self.status = format!(
            "Inverted selection ({} object(s) selected)",
            self.selected_set.len()
        );
    }

    pub fn toggle_lock_selection(&mut self) {
        let mut indices = self.selected_set.clone();
        if let Some(s) = self.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        if indices.is_empty() {
            return;
        }
        let layer = self.selected_layer;
        let page = self.doc_mut().page_mut();
        if let Some(l) = page.layers.get_mut(layer) {
            for idx in indices {
                if let Some(o) = l.objects.get_mut(idx) {
                    o.locked = !o.locked;
                }
            }
        }
        page.sync_state();
        self.status = "Toggled lock on selected object(s)".to_string();
    }

    pub fn toggle_full_screen_canvas(&mut self) {
        let any_dock_visible = self.show_tools_dock
            || self.show_right_dock
            || self.show_bottom_inspector
            || self.show_main_toolbar;
        if any_dock_visible && !self.full_screen_canvas {
            self.full_screen_canvas = true;
            self.show_tools_dock = false;
            self.show_right_dock = false;
            self.show_bottom_inspector = false;
            self.show_main_toolbar = false;
            self.status =
                "Full-Screen Canvas Preview Mode enabled (press Tab or F4 to restore panels)"
                    .to_string();
        } else {
            self.full_screen_canvas = false;
            self.show_tools_dock = true;
            self.show_right_dock = true;
            self.show_bottom_inspector = true;
            self.show_main_toolbar = true;
            self.status = "Restored CS6 workspace panels (Tab / F4)".to_string();
        }
    }

    pub fn select_page_step(&mut self, delta: isize) {
        let count = self.doc().pages.len();
        if count <= 1 {
            return;
        }
        let next = (self.doc().current_page as isize + delta).rem_euclid(count as isize) as usize;
        self.doc_mut().current_page = next;
        self.clear_selection();
        self.status = format!("Switched to Page {} of {count}", next + 1);
    }

    pub fn select_state_step(&mut self, delta: isize) {
        let count = self.doc().page().states.len();
        if count <= 1 {
            return;
        }
        let cur = self.doc().page().current_state;
        let next = (cur as isize + delta).rem_euclid(count as isize) as usize;
        self.doc_mut().page_mut().select_state(next);
        self.clear_selection();
        self.status = format!("Switched to Animation State {} of {count}", next + 1);
    }

    pub fn cycle_selection(&mut self, forward: bool) {
        // Walk selectable objects in Layers-panel display order (top layer -> bottom layer,
        // top object -> bottom object) so Ctrl+Left/Right steps predictably through the stack.
        let mut items: Vec<(usize, usize, String)> = Vec::new();
        let page = self.doc().page();
        for li in (0..page.layers.len()).rev() {
            let layer = &page.layers[li];
            if !layer.visible || layer.locked {
                continue;
            }
            for oi in (0..layer.objects.len()).rev() {
                let obj = &layer.objects[oi];
                if obj.visible && !obj.locked {
                    items.push((li, oi, obj.name.clone()));
                }
            }
        }
        if items.is_empty() {
            self.clear_selection();
            return;
        }
        let cur_pos = self.selected.and_then(|oi| {
            items
                .iter()
                .position(|&(li, idx, _)| li == self.selected_layer && idx == oi)
        });
        let next_pos = match cur_pos {
            Some(pos) => {
                if forward {
                    (pos + 1) % items.len()
                } else if pos == 0 {
                    items.len() - 1
                } else {
                    pos - 1
                }
            }
            None => {
                if forward {
                    0
                } else {
                    items.len() - 1
                }
            }
        };
        let (next_layer, next_obj, ref name) = items[next_pos];
        self.selected_layer = next_layer;
        self.select_single(Some(next_obj));
        self.status = format!("Selected {} ({}/{})", name, next_pos + 1, items.len());
    }

    pub fn select_similar(&mut self) {
        let Some(cur) = self.selected_object() else {
            return;
        };
        let target_type = cur.type_label();
        let layer = self.selected_layer;
        if let Some(l) = self.doc().page().layers.get(layer) {
            let indices: Vec<usize> = l
                .objects
                .iter()
                .enumerate()
                .filter(|(_, o)| o.visible && !o.locked && o.type_label() == target_type)
                .map(|(i, _)| i)
                .collect();
            let count = indices.len();
            if count > 0 {
                self.selected_extra_layers.clear();
                self.selected = indices.last().copied();
                self.selected_set = indices;
            }
            self.status = format!("Selected {count} '{target_type}' object(s) on active layer");
        }
    }

    // ---- Geometry transforms -----------------------------------------------

    pub fn paste_attributes(&mut self) {
        let Some(src) = self.clipboard.clone() else {
            self.status = "Copy an object first to Paste Attributes".to_string();
            return;
        };
        if self.selected.is_none() && self.selected_set.is_empty() {
            return;
        }
        self.push_undo("Paste Attributes");
        let mut indices = self.selected_set.clone();
        if let Some(s) = self.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        let layer = self.selected_layer;
        let page = self.doc_mut().page_mut();
        if let Some(l) = page.layers.get_mut(layer) {
            for idx in indices {
                if let Some(obj) = l.objects.get_mut(idx) {
                    obj.fill = src.fill;
                    obj.stroke = src.stroke;
                    obj.width = src.width;
                    obj.opacity = src.opacity;
                    obj.effects = src.effects.clone();
                }
            }
        }
        page.sync_state();
        self.doc_mut().dirty = true;
        self.status = "Pasted Fill, Stroke, Opacity & Live Filters".to_string();
    }

    /// Edit > Copy as Vectors: copies the selection as standalone SVG markup
    /// (the same exporter used for SVG file export, selection only).
    pub fn copy_selected_as_vectors(&mut self) {
        let mut indices = self.selected_set.clone();
        if let Some(s) = self.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        indices.sort_unstable();
        indices.dedup();
        if indices.is_empty() {
            self.status = "Select an object first to Copy as Vectors".to_string();
            return;
        }
        let layer = self.selected_layer;
        let mut temp = self.doc().clone();
        if let Some(l) = temp.page_mut().layers.get_mut(layer) {
            let keep: Vec<usize> = indices.clone();
            let mut objs: Vec<crate::doc::Obj> = Vec::new();
            for (i, o) in l.objects.iter().enumerate() {
                if keep.contains(&i) {
                    objs.push(o.clone());
                }
            }
            l.objects = objs;
        }
        let svg = crate::formats::export_svg(&temp);
        self.ctx.copy_text(svg);
        self.status = format!("Copied {} object(s) as SVG vectors", indices.len());
    }

    /// Edit > Paste Inside / Paste as Mask: pastes the internal clipboard as
    /// a mask group clipped by a copy of the selected object (the mask sits
    /// on top, per MaskGroup semantics), replacing the original selection.
    pub fn paste_clipboard_into_selection(&mut self, as_mask: bool) {
        let mut clip = self.clipboard_set.clone();
        if clip.is_empty()
            && let Some(single) = self.clipboard.clone()
        {
            clip.push(single);
        }
        if clip.is_empty() {
            self.status = "Copy an object first (Ctrl+C), then Paste Inside/Mask".to_string();
            return;
        }
        let Some(sel_idx) = self.selected else {
            self.status = "Select the object to paste inside/mask first".to_string();
            return;
        };
        let layer = self.selected_layer;
        let Some(mask_obj) = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(sel_idx))
            .cloned()
        else {
            return;
        };
        self.push_undo(if as_mask {
            "Paste as Mask"
        } else {
            "Paste Inside"
        });
        let mut children = clip;
        children.push(mask_obj);
        let mut grp = Obj::new(Shape::Group { children }, None, None);
        grp.name = if as_mask {
            "Pasted as Mask".to_string()
        } else {
            "Pasted Inside".to_string()
        };
        grp.effects.push(LiveEffect::MaskGroup {
            enabled: true,
            luminance: false,
            invert: false,
        });
        let page = self.doc_mut().page_mut();
        if let Some(l) = page.layers.get_mut(layer) {
            if sel_idx < l.objects.len() {
                l.objects.remove(sel_idx);
            }
            l.objects.push(grp);
        }
        page.sync_state();
        let new_idx = self
            .doc()
            .page()
            .layers
            .get(layer)
            .map_or(0, |l| l.objects.len().saturating_sub(1));
        self.select_single(Some(new_idx));
        self.doc_mut().dirty = true;
        self.status = if as_mask {
            "Pasted clipboard as mask group".to_string()
        } else {
            "Pasted clipboard inside selection (mask group)".to_string()
        };
    }

    /// Edit > Crop Selected Bitmap: crops the bitmap holding the current
    /// bitmap selection down to the selection bounds.
    pub fn crop_selected_bitmap(&mut self) {
        let Some(sel) = self.bitmap_selection.clone() else {
            self.status = "Make a bitmap selection first (Marquee tool)".to_string();
            return;
        };
        let bounds = match &sel.outline {
            BitmapSelectionOutline::PixelBounds { min, max }
            | BitmapSelectionOutline::Rect { min, max }
            | BitmapSelectionOutline::Oval { min, max } => (*min, *max),
            BitmapSelectionOutline::Lasso(_) => {
                // Lasso: fall back to the mask's tight pixel bounds.
                let (mut lo, mut hi) = (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY));
                let mw = sel.width.max(1);
                for (i, m) in sel.mask.iter().enumerate() {
                    if *m {
                        lo.x = lo.x.min((i % mw) as f32);
                        lo.y = lo.y.min((i / mw) as f32);
                        hi.x = hi.x.max((i % mw) as f32);
                        hi.y = hi.y.max((i / mw) as f32);
                    }
                }
                if !lo.x.is_finite() {
                    self.status = "Bitmap selection is empty".to_string();
                    return;
                }
                // Mask pixels are bitmap pixels; convert via stored outline
                // of the owning bitmap at crop time below using pixel units.
                (lo, hi + Vec2::ONE)
            }
        };
        let layer = sel.layer;
        let Some(obj) = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(sel.object))
            .cloned()
        else {
            self.status = "Bitmap selection target is gone".to_string();
            return;
        };
        let Shape::Bitmap {
            pixels,
            at: min,
            size,
            pixel_size,
            ..
        } = &obj.kind
        else {
            self.status = "Bitmap selection target is not a bitmap".to_string();
            return;
        };
        let is_lasso = matches!(sel.outline, BitmapSelectionOutline::Lasso(_));
        let pw = (pixel_size.x.round() as usize).max(1);
        let ph = (pixel_size.y.round() as usize).max(1);
        if pixels.len() < pw * ph * 4 {
            self.status = "Bitmap pixel data is incomplete".to_string();
            return;
        }
        let scale = Vec2::new(size.x / pw as f32, size.y / ph as f32);
        let (px0, py0, px1, py1) = if is_lasso {
            (
                bounds.0.x as i32,
                bounds.0.y as i32,
                bounds.1.x as i32,
                bounds.1.y as i32,
            )
        } else {
            (
                ((bounds.0.x - min.x) / scale.x.max(f32::EPSILON)).floor() as i32,
                ((bounds.0.y - min.y) / scale.y.max(f32::EPSILON)).floor() as i32,
                ((bounds.1.x - min.x) / scale.x.max(f32::EPSILON)).ceil() as i32,
                ((bounds.1.y - min.y) / scale.y.max(f32::EPSILON)).ceil() as i32,
            )
        };
        let x0 = px0.clamp(0, pw as i32) as usize;
        let y0 = py0.clamp(0, ph as i32) as usize;
        let x1 = px1.clamp(0, pw as i32) as usize;
        let y1 = py1.clamp(0, ph as i32) as usize;
        if x1 <= x0 || y1 <= y0 {
            self.status = "Selection does not intersect the bitmap".to_string();
            return;
        }
        self.push_undo("Crop Selected Bitmap");
        let mut out = vec![0u8; (x1 - x0) * (y1 - y0) * 4];
        for y in y0..y1 {
            let src_off = ((y * pw) + x0) * 4;
            let dst_off = ((y - y0) * (x1 - x0)) * 4;
            out[dst_off..dst_off + (x1 - x0) * 4]
                .copy_from_slice(&pixels[src_off..src_off + (x1 - x0) * 4]);
        }
        if let Some(o) = self
            .doc_mut()
            .page_mut()
            .layers
            .get_mut(layer)
            .and_then(|l| l.objects.get_mut(sel.object))
            && let Shape::Bitmap {
                pixels: p,
                at: mn,
                size: sz,
                pixel_size: ps,
                ..
            } = &mut o.kind
        {
            *p = out.into();
            *mn += Vec2::new(x0 as f32 * scale.x, y0 as f32 * scale.y);
            *sz = Vec2::new((x1 - x0) as f32 * scale.x, (y1 - y0) as f32 * scale.y);
            *ps = Vec2::new((x1 - x0) as f32, (y1 - y0) as f32);
        }
        self.bitmap_selection = None;
        self.doc_mut().page_mut().sync_state();
        self.doc_mut().dirty = true;
        self.status = "Cropped bitmap to selection".to_string();
    }
}

/// Largest decoded image we are willing to materialize as an RGBA bitmap.
///
/// A browser clipboard image can be arbitrarily large (a full-screen screenshot, a
/// multi-megapixel photo). Decoding it without a bound allocates `width * height * 4`
/// bytes on the UI thread, which freezes the PWA for seconds or exhausts memory.
/// These caps reject oversized images *before* the pixel buffer is allocated.
const MAX_CLIPBOARD_IMAGE_BASE64_LEN: usize = 67_000_000;
const MAX_CLIPBOARD_IMAGE_BYTES: usize = 50_000_000;
const MAX_CLIPBOARD_IMAGE_PIXELS: u64 = 25_000_000;

/// Decode an encoded image (PNG/JPEG/etc.) into RGBA bytes with strict size bounds.
///
/// The dimensions are read from the image header *before* the pixel buffer is allocated,
/// so an oversized clipboard image is rejected without ever freezing the UI thread with a
/// multi-hundred-megabyte allocation. Returns `None` when the image is invalid or exceeds
/// any of the [`MAX_CLIPBOARD_IMAGE_*`] caps.
pub fn decode_bounded_rgba_image(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if bytes.is_empty() || bytes.len() > MAX_CLIPBOARD_IMAGE_BYTES {
        return None;
    }

    // Read the dimensions from the image header WITHOUT decoding the pixel data.
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    reader.limits(bounded_image_limits());
    let (width, height) = reader.into_dimensions().ok()?;

    // Reject images whose decoded RGBA buffer would be excessive.
    let total_pixels = (width as u64).saturating_mul(height as u64);
    if width == 0 || height == 0 || total_pixels > MAX_CLIPBOARD_IMAGE_PIXELS {
        return None;
    }

    // Re-open the reader (into_dimensions consumed it) and decode within the same limits.
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    reader.limits(bounded_image_limits());
    let image = reader.decode().ok()?.into_rgba8();
    (width > 0 && height > 0).then(|| (width, height, image.into_raw()))
}

fn bounded_image_limits() -> image::Limits {
    // `Limits` is `#[non_exhaustive]`, so we use the crate default: no per-axis width/height
    // cap (the pixel-count check in `decode_bounded_rgba_image` is the primary guard, and a
    // legitimate 25MP image such as 5000x5000 must not be rejected by an arbitrary axis cap)
    // plus a 512MiB `max_alloc` safety net for the decoder's intermediate allocations, which
    // comfortably exceeds the ~100MiB RGBA output of a 25MP image.
    image::Limits::default()
}

fn decode_browser_clipboard_image(event_text: &str) -> Option<(u32, u32, Vec<u8>)> {
    let payload = event_text.strip_prefix("FIRECRAFT_IMAGE:")?;

    // Reject oversized base64 payloads before decoding (4/3 expansion headroom).
    if payload.len() > MAX_CLIPBOARD_IMAGE_BASE64_LEN {
        return None;
    }

    let bytes = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, payload).ok()?;
    decode_bounded_rgba_image(&bytes)
}
