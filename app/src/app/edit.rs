//! Edit commands: undo history, deletion, duplication, grouping, clipboard and selection sets.

use super::*;

impl FireCraft {
    /// Captures an undo step for `label`.
    ///
    /// While the pointer is held (a slider or handle drag), repeated steps
    /// with the same label fold into the first: one gesture is one undo.
    pub fn push_undo(&mut self, label: &str) {
        let held = self.host.ctx.input(|input| input.pointer.any_down());
        self.session_mut().push_undo_coalesced(label, held);
    }

    pub fn undo_action(&mut self) {
        if let Some(label) = self.session_mut().step_undo() {
            self.canvas.textures.clear();
            self.interaction.bitmap_selection = None;
            let count = self
                .doc()
                .page()
                .layers
                .get(self.selection.layer)
                .map_or(0, |l| l.objects.len());
            self.selection.selected = self.selection.selected.and_then(|idx| {
                if count == 0 {
                    None
                } else {
                    Some(idx.min(count - 1))
                }
            });
            self.selection.set.retain(|&i| i < count);
            if self.selection.set.is_empty()
                && let Some(s) = self.selection.selected
            {
                self.selection.set.push(s);
            }
            self.status = format!("Undo: {label}");
        }
    }

    pub fn redo_action(&mut self) {
        if let Some(label) = self.session_mut().step_redo() {
            self.canvas.textures.clear();
            self.interaction.bitmap_selection = None;
            let count = self
                .doc()
                .page()
                .layers
                .get(self.selection.layer)
                .map_or(0, |l| l.objects.len());
            self.selection.selected = self.selection.selected.and_then(|idx| {
                if count == 0 {
                    None
                } else {
                    Some(idx.min(count - 1))
                }
            });
            self.selection.set.retain(|&i| i < count);
            if self.selection.set.is_empty()
                && let Some(s) = self.selection.selected
            {
                self.selection.set.push(s);
            }
            self.status = format!("Redo: {label}");
        }
    }

    pub fn replay_last_action(&mut self) {
        if self.selection.selected.is_some() {
            self.duplicate_selected();
            if let Some(eff) = self.inspector.last_effect.clone() {
                self.add_live_effect(eff);
            }
            self.status = "Replayed step on selection".to_string();
        } else {
            self.status = "Select an object to replay step".to_string();
        }
    }

    pub fn delete_selected(&mut self) {
        if self.interaction.bitmap_selection.is_some()
            && self.clear_bitmap_selection_pixels("Delete Pixels")
        {
            self.status = "Deleted selected pixels".to_string();
            return;
        }
        let mut indices = self.selection.set.clone();
        if let Some(s) = self.selection.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        if indices.is_empty() && self.selection.extra_layers.is_empty() {
            return;
        }
        self.push_undo("Delete");
        indices.sort_unstable();
        indices.dedup();
        let layer = self.selection.layer;
        let mut removed = 0usize;
        let extra = self.selection.extra_layers.clone();
        let page = self.doc_mut().page_mut();
        if layer < page.layers.len() {
            for &idx in indices.iter().rev() {
                if idx < page.layers[layer].objects.len() {
                    page.layers[layer].objects.remove(idx);
                    removed += 1;
                }
            }
        }
        let mut by_layer: std::collections::BTreeMap<usize, Vec<usize>> =
            std::collections::BTreeMap::new();
        for (li, oi) in extra {
            if li != layer {
                by_layer.entry(li).or_default().push(oi);
            }
        }
        for (li, mut ois) in by_layer {
            ois.sort_unstable();
            ois.dedup();
            if li < page.layers.len() {
                for oi in ois.into_iter().rev() {
                    if oi < page.layers[li].objects.len() {
                        page.layers[li].objects.remove(oi);
                        removed += 1;
                    }
                }
            }
        }
        page.sync_state();
        self.clear_selection();
        self.canvas.textures.clear();
        self.status = format!("Deleted {removed} object(s)");
    }

    pub fn duplicate_selected(&mut self) {
        let mut indices = self.selection.set.clone();
        if let Some(s) = self.selection.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        if indices.is_empty() {
            return;
        }
        self.push_undo("Duplicate");
        indices.sort_unstable();
        indices.dedup();
        let layer = self.selection.layer;
        let page = self.doc_mut().page_mut();
        let mut new_set = Vec::new();
        if layer < page.layers.len() {
            for &idx in &indices {
                if idx < page.layers[layer].objects.len() {
                    let mut copy = page.layers[layer].objects[idx].clone();
                    copy.translate(Vec2::new(14.0, 14.0));
                    page.layers[layer].objects.push(copy);
                    new_set.push(page.layers[layer].objects.len() - 1);
                }
            }
            page.sync_state();
        }
        self.selection.selected = new_set.last().copied();
        self.selection.set = new_set;
        self.status = format!("Duplicated {} object(s)", indices.len());
    }

    pub fn group_selected(&mut self) {
        let mut indices = self.selection.set.clone();
        if let Some(s) = self.selection.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        indices.sort_unstable();
        indices.dedup();
        if indices.len() < 2 {
            self.status = "Select 2 or more objects (Shift-click or Marquee) to Group".to_string();
            return;
        }
        self.push_undo("Group");
        let layer = self.selection.layer;
        let page = self.doc_mut().page_mut();
        let Some(objs) = page.layers.get_mut(layer).map(|l| &mut l.objects) else {
            return;
        };
        let mut children = Vec::new();
        for &idx in &indices {
            if let Some(o) = objs.get(idx) {
                children.push(o.clone());
            }
        }
        for &idx in indices.iter().rev() {
            if idx < objs.len() {
                objs.remove(idx);
            }
        }
        let grp = Obj::new(Shape::Group { children }, None, None);
        objs.push(grp);
        let new_idx = objs.len() - 1;
        page.sync_state();
        self.select_single(Some(new_idx));
        self.status = format!("Grouped {} objects", indices.len());
    }

    pub fn ungroup_selected(&mut self) {
        let Some(index) = self.selection.selected else {
            return;
        };
        let layer = self.selection.layer;
        let Some(children) = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(index))
            .and_then(|o| match &o.kind {
                Shape::Group { children } => Some(children.clone()),
                _ => None,
            })
        else {
            self.status = "Selected object is not a Group".to_string();
            return;
        };
        self.push_undo("Ungroup");
        let page = self.doc_mut().page_mut();
        let objs = &mut page.layers[layer].objects;
        objs.remove(index);
        let mut new_set = Vec::new();
        let count = children.len();
        for ch in children {
            objs.push(ch);
            new_set.push(objs.len() - 1);
        }
        page.sync_state();
        self.selection.selected = new_set.last().copied();
        self.selection.set = new_set;
        self.status = format!("Ungrouped into {count} objects");
    }

    pub fn clone_selected(&mut self) {
        if let Some(index) = self.selection.selected {
            self.push_undo("Clone");
            let layer = self.selection.layer;
            let page = self.doc_mut().page_mut();
            if layer < page.layers.len() && index < page.layers[layer].objects.len() {
                let copy = page.layers[layer].objects[index].clone();
                page.layers[layer].objects.push(copy);
                let new_idx = page.layers[layer].objects.len() - 1;
                page.sync_state();
                self.selection.selected = Some(new_idx);
                self.status = "Cloned object in place".to_string();
            }
        }
    }

    pub fn nudge_selected(&mut self, delta: Vec2) {
        if self.selection.selected.is_none() && self.selection.set.is_empty() {
            return;
        }
        self.push_undo("Nudge");
        let mut indices = self.selection.set.clone();
        if let Some(s) = self.selection.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        let layer = self.selection.layer;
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
        let mut text_objects = 0usize;
        for layer in &self.doc().page().layers {
            for obj in &layer.objects {
                if matches!(obj.kind, Shape::Text { .. }) {
                    text_objects += 1;
                }
            }
        }
        // The spelling engine is not part of this build (the canonical shell
        // reports the same gap); claiming a verification would be false.
        self.status = format!(
            "Check Spelling needs the spelling engine, which this build does not ship \
             ({text_objects} text object(s) on this page)"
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

    fn clear_bitmap_selection_pixels(&mut self, undo_label: &str) -> bool {
        let Some(sel) = self.interaction.bitmap_selection.take() else {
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
        self.canvas.textures.clear();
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

    fn copied_objects_to_rgba(copied: &[Obj]) -> Option<(u32, u32, Vec<u8>)> {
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
        let img = crate::formats::rasterize_selection(copied, lo, hi);
        let (w, h) = img.dimensions();
        if w == 0 || h == 0 {
            return None;
        }
        Some((w, h, img.into_raw()))
    }

    fn paste_internal_clipboard_objects(&mut self) {
        if self.clipboard.set.is_empty()
            && let Some(single) = self.clipboard.object.clone()
        {
            self.clipboard.set.push(single);
        }
        self.push_undo("Paste");
        let mut new_indices = Vec::new();
        let mut updated_clip = Vec::with_capacity(self.clipboard.set.len());
        for mut obj in self.clipboard.set.clone() {
            obj.translate(Vec2::new(16.0, 16.0));
            updated_clip.push(obj.clone());
            let idx = self.push_object(obj);
            new_indices.push(idx);
        }
        self.clipboard.set = updated_clip;
        self.clipboard.object = self.clipboard.set.last().cloned();
        self.selection.selected = new_indices.last().copied();
        self.selection.set = new_indices;
        self.interaction.bitmap_selection = None;
        self.canvas.textures.clear();
        self.status = format!(
            "Pasted {} object(s) from clipboard",
            self.selection.set.len()
        );
    }

    pub fn copy_selected(&mut self) {
        let copied = if let Some(sel) = &self.interaction.bitmap_selection {
            self.extract_bitmap_selection_obj(sel).into_iter().collect()
        } else {
            let mut indices = self.selection.set.clone();
            if let Some(s) = self.selection.selected
                && !indices.contains(&s)
            {
                indices.push(s);
            }
            indices.sort_unstable();
            indices.dedup();
            let layer = self.selection.layer;
            let mut list = Vec::new();
            if let Some(l) = self.doc().page().layers.get(layer) {
                for &idx in &indices {
                    if let Some(obj) = l.objects.get(idx) {
                        list.push(obj.clone());
                    }
                }
            }
            list
        };
        if copied.is_empty() {
            self.status = "Select one or more objects first to Copy (Ctrl+C)".to_string();
            return;
        }
        self.clipboard.object = copied.last().cloned();
        self.clipboard.set = copied;
        self.clipboard.image_hash = None;

        if let Some((w, h, rgba)) = Self::copied_objects_to_rgba(&self.clipboard.set) {
            self.clipboard.image_hash = Some((w, h, Self::fnv1a_rgba_hash(w, h, &rgba)));
            // Tests and headless CI must not open an OS clipboard connection (X11 clipboard
            // ownership can block indefinitely without a display server).
            #[cfg(all(not(target_arch = "wasm32"), not(test)))]
            if let Ok(mut cb) = arboard::Clipboard::new() {
                let _ = cb.set_image(arboard::ImageData {
                    width: w as usize,
                    height: h as usize,
                    bytes: std::borrow::Cow::Owned(rgba),
                });
            }
            #[cfg(target_arch = "wasm32")]
            {
                use image::ImageEncoder as _;
                let mut png_bytes = Vec::new();
                if image::codecs::png::PngEncoder::new(&mut png_bytes)
                    .write_image(&rgba, w, h, image::ExtendedColorType::Rgba8)
                    .is_ok()
                {
                    let _ = crate::copy_browser_png(&png_bytes);
                }
            }
        }
        self.status = format!("Copied {} object(s) to clipboard", self.clipboard.set.len());
    }

    pub fn cut_selected(&mut self) {
        self.copy_selected();
        if !self.clipboard.set.is_empty() {
            if self.interaction.bitmap_selection.is_some()
                && self.clear_bitmap_selection_pixels("Cut Pixels")
            {
                self.status = "Cut selected pixels to clipboard".to_string();
            } else {
                self.delete_selected();
                self.status = format!("Cut {} object(s) to clipboard", self.clipboard.set.len());
            }
        }
    }

    pub fn paste(&mut self) {
        self.paste_with_text(None);
    }

    pub fn paste_with_text(&mut self, event_text: Option<&str>) {
        let event_non_empty = event_text.filter(|s| !s.is_empty());

        // The WASM clipboard API reports pasted images as binary files. The browser
        // bridge encodes those bytes into a private event payload for this shared path.
        if let Some(event_text) = event_non_empty
            && event_text.starts_with("FIRECRAFT_IMAGE:")
        {
            if let Some((width, height, pixels)) = decode_browser_clipboard_image(event_text) {
                let hash = Self::fnv1a_rgba_hash(width, height, &pixels);
                if self.clipboard.image_hash == Some((width, height, hash))
                    && (!self.clipboard.set.is_empty() || self.clipboard.object.is_some())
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
            if self.clipboard.image_hash == Some((w, h, hash))
                && (!self.clipboard.set.is_empty() || self.clipboard.object.is_some())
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
            .is_some_and(|s| s.starts_with("FIRECRAFT_CLIPBOARD"));

        // 3. If we have internal FireCraft objects in `clipboard_set` (or `clipboard`) and either
        // the marker matches or the resolved OS/event clipboard has no text, paste the internal objects.
        if (is_internal_marker || os_text.is_none())
            && (!self.clipboard.set.is_empty() || self.clipboard.object.is_some())
        {
            self.paste_internal_clipboard_objects();
            return;
        }

        // 4. If external text was pasted (SVG snippet, image file path, or plain text), materialize it on canvas!
        if let Some(raw_text) = os_text {
            let trimmed = raw_text.trim();
            if !trimmed.is_empty() && !trimmed.starts_with("FIRECRAFT_CLIPBOARD") {
                // Check if it's a file path on disk
                let unquoted = trimmed.trim_matches('"').trim_matches('\'');
                let candidate_path = std::path::Path::new(unquoted);
                if candidate_path.is_file() && self.import_path(candidate_path).is_ok() {
                    return;
                }
                // Otherwise create a Text object at cursor or canvas center
                let at = self.interaction.cursor_doc_pos.unwrap_or_else(|| {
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
                    Some(self.paint.fill),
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
        if !self.clipboard.set.is_empty() || self.clipboard.object.is_some() {
            if self.clipboard.set.is_empty()
                && let Some(single) = self.clipboard.object.clone()
            {
                self.clipboard.set.push(single);
            }
            self.push_undo("Paste");
            let mut new_indices = Vec::new();
            for mut obj in self.clipboard.set.clone() {
                obj.translate(Vec2::new(16.0, 16.0));
                let idx = self.push_object(obj);
                new_indices.push(idx);
            }
            self.selection.selected = new_indices.last().copied();
            self.selection.set = new_indices;
            self.status = format!(
                "Pasted {} object(s) from clipboard",
                self.selection.set.len()
            );
            return;
        }

        self.status =
            "Clipboard is empty — select an object and press Ctrl+C (or copy an image/text) first"
                .to_string();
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
        obj.name = format!("Pasted Bitmap ({width:.0}×{height:.0})");
        self.push_undo("Paste Image");
        let idx = self.push_object(obj);
        self.select_single(Some(idx));
        self.canvas.textures.clear();
        self.dialogs.show_welcome = false;
        self.status = format!("Pasted bitmap image ({width:.0}×{height:.0} px) from clipboard");
    }

    pub fn select_all(&mut self) {
        self.selection.extra_layers.clear();
        let mut total = 0usize;
        // Prefer keeping current selected_layer if it has selectable objects; otherwise pick first non-empty visible unlocked layer
        let cur_has_objs = self
            .doc()
            .page()
            .layers
            .get(self.selection.layer)
            .is_some_and(|l| {
                l.visible && !l.locked && l.objects.iter().any(|o| o.visible && !o.locked)
            });
        if !cur_has_objs
            && let Some((li, _)) = self.doc().page().layers.iter().enumerate().find(|(_, l)| {
                l.visible && !l.locked && l.objects.iter().any(|o| o.visible && !o.locked)
            })
        {
            self.selection.layer = li;
        }
        let primary_layer = self.selection.layer;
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
        self.selection.extra_layers = extra;
        self.selection.set = primary_set;
        self.selection.selected = self.selection.set.last().copied();
        self.status = format!("Selected {total} object(s) across all visible layers");
    }

    pub fn select_inverse(&mut self) {
        let layer = self.selection.layer;
        let count = self
            .doc()
            .page()
            .layers
            .get(layer)
            .map_or(0, |l| l.objects.len());
        let prev = self.selection.set.clone();
        self.selection.set = (0..count).filter(|i| !prev.contains(i)).collect();
        self.selection.selected = self.selection.set.last().copied();
        self.status = format!(
            "Inverted selection ({} object(s) selected)",
            self.selection.set.len()
        );
    }

    pub fn toggle_lock_selection(&mut self) {
        let mut indices = self.selection.set.clone();
        if let Some(s) = self.selection.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        if indices.is_empty() {
            return;
        }
        let layer = self.selection.layer;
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
        let any_dock_visible = self.workspace.show_tools_dock
            || self.workspace.show_right_dock
            || self.workspace.show_bottom_inspector
            || self.workspace.show_main_toolbar;
        if any_dock_visible && !self.workspace.full_screen_canvas {
            self.workspace.full_screen_canvas = true;
            self.workspace.show_tools_dock = false;
            self.workspace.show_right_dock = false;
            self.workspace.show_bottom_inspector = false;
            self.workspace.show_main_toolbar = false;
            self.status =
                "Full-Screen Canvas Preview Mode enabled (press Tab or F4 to restore panels)"
                    .to_string();
        } else {
            self.workspace.full_screen_canvas = false;
            self.workspace.show_tools_dock = true;
            self.workspace.show_right_dock = true;
            self.workspace.show_bottom_inspector = true;
            self.workspace.show_main_toolbar = true;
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
        let cur_pos = self.selection.selected.and_then(|oi| {
            items
                .iter()
                .position(|&(li, idx, _)| li == self.selection.layer && idx == oi)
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
        self.selection.layer = next_layer;
        self.select_single(Some(next_obj));
        self.status = format!("Selected {} ({}/{})", name, next_pos + 1, items.len());
    }

    pub fn select_similar(&mut self) {
        let Some(cur) = self.selected_object() else {
            return;
        };
        let target_type = cur.type_label();
        let layer = self.selection.layer;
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
                self.selection.extra_layers.clear();
                self.selection.selected = indices.last().copied();
                self.selection.set = indices;
            }
            self.status = format!("Selected {count} '{target_type}' object(s) on active layer");
        }
    }

    // ---- Geometry transforms -----------------------------------------------

    pub fn paste_attributes(&mut self) {
        let Some(src) = self.clipboard.object.clone() else {
            self.status = "Copy an object first to Paste Attributes".to_string();
            return;
        };
        if self.selection.selected.is_none() && self.selection.set.is_empty() {
            return;
        }
        self.push_undo("Paste Attributes");
        let mut indices = self.selection.set.clone();
        if let Some(s) = self.selection.selected
            && !indices.contains(&s)
        {
            indices.push(s);
        }
        let layer = self.selection.layer;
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
}

fn decode_browser_clipboard_image(event_text: &str) -> Option<(u32, u32, Vec<u8>)> {
    let payload = event_text.strip_prefix("FIRECRAFT_IMAGE:")?;
    let bytes = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, payload).ok()?;
    let image = image::load_from_memory(&bytes).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    (width > 0 && height > 0).then(|| (width, height, image.into_raw()))
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod tests {
    use super::*;

    fn rect(x: f32) -> Obj {
        Obj::new(
            Shape::Rect {
                min: Vec2::new(x, 10.0),
                max: Vec2::new(x + 20.0, 30.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::WHITE),
            None,
        )
    }

    fn app_with_rects(count: usize) -> FireCraft {
        let mut app = FireCraft::new(None);
        for index in 0..count {
            app.push_object(rect(index as f32 * 30.0));
        }
        app
    }

    #[test]
    fn undo_and_redo_restore_objects_and_repair_out_of_range_selection() {
        let mut app = app_with_rects(2);
        app.selection.selected = Some(9);
        app.selection.set = vec![0, 8];
        app.push_undo("snapshot");
        app.doc_mut().page_mut().layers[0].objects.clear();
        app.doc_mut().page_mut().sync_state();
        app.selection.selected = Some(7);
        app.selection.set = vec![5];

        app.undo_action();
        assert_eq!(app.doc().page().layers[0].objects.len(), 2);
        assert_eq!(app.selection.selected, Some(1));
        assert_eq!(app.selection.set, vec![1]);
        assert_eq!(app.status, "Undo: snapshot");

        app.redo_action();
        assert!(app.doc().page().layers[0].objects.is_empty());
        assert_eq!(app.selection.selected, None);
        assert!(app.selection.set.is_empty());
        assert_eq!(app.status, "Redo: snapshot");

        app.push_undo("new edit");
        assert!(app.session().redo.is_empty());
    }

    #[test]
    fn delete_handles_primary_and_extra_layers_and_empty_selection() {
        let mut app = app_with_rects(1);
        app.add_layer();
        app.doc_mut().page_mut().layers[1].objects.push(rect(80.0));
        app.selection.layer = 0;
        app.selection.selected = Some(0);
        app.selection.set = vec![0, 0, 99];
        app.selection.extra_layers = vec![(1, 0), (1, 0), (99, 0)];

        app.delete_selected();
        assert!(app.doc().page().layers[0].objects.is_empty());
        assert!(app.doc().page().layers[1].objects.is_empty());
        assert_eq!(app.status, "Deleted 2 object(s)");
        assert!(app.selection.selected.is_none());
        assert!(app.selection.set.is_empty());

        let undo_count = app.session().undo.len();
        app.delete_selected();
        assert_eq!(
            app.session().undo.len(),
            undo_count,
            "empty delete is a no-op"
        );
    }

    #[test]
    fn group_and_ungroup_round_trip_multiple_objects() {
        let mut app = app_with_rects(3);
        app.selection.selected = Some(0);
        app.selection.set = vec![0, 2];

        app.group_selected();
        assert_eq!(app.doc().page().layers[0].objects.len(), 2);
        let group_index = app.selection.selected.expect("group is selected");
        let Shape::Group { children } = &app.doc().page().layers[0].objects[group_index].kind
        else {
            panic!("the selected object is a group");
        };
        assert_eq!(children.len(), 2);
        assert_eq!(app.status, "Grouped 2 objects");

        app.ungroup_selected();
        assert_eq!(app.doc().page().layers[0].objects.len(), 3);
        assert_eq!(app.selection.set.len(), 2);
        assert_eq!(app.status, "Ungrouped into 2 objects");

        app.ungroup_selected();
        assert_eq!(app.status, "Selected object is not a Group");
    }

    #[test]
    fn paste_text_uses_cursor_and_empty_clipboard_reports_status() {
        let mut app = app_with_rects(0);
        app.interaction.cursor_doc_pos = Some(Vec2::new(35.0, 45.0));
        app.paste_with_text(Some("  pasted words  "));

        let object = &app.doc().page().layers[0].objects[0];
        let Shape::Text { at, text, .. } = &object.kind else {
            panic!("external clipboard text becomes a text object");
        };
        assert_eq!(*at, Vec2::new(35.0, 45.0));
        assert_eq!(text, "pasted words");
        assert_eq!(object.name, "Pasted Text");
        assert_eq!(
            app.status,
            "Pasted text from system clipboard as Text object"
        );

        let mut empty = FireCraft::new(None);
        empty.paste_with_text(None);
        assert_eq!(
            empty.status,
            "Clipboard is empty — select an object and press Ctrl+C (or copy an image/text) first"
        );
    }

    #[test]
    fn empty_paste_event_prefers_external_os_text_over_stale_internal_objects() {
        let mut app = app_with_rects(1);
        app.select_all();
        app.copy_selected();

        app.paste_from_clipboard_sources(None, None, Some("External Pasted Headline".to_string()));

        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), 2);
        let Shape::Text { text, .. } = &objects[1].kind else {
            panic!(
                "external OS clipboard text should take precedence over FireCraft's stale object clipboard"
            );
        };
        assert_eq!(text, "External Pasted Headline");
    }

    #[test]
    fn native_bitmap_clipboard_prefers_image_over_stale_internal_objects() {
        let mut app = app_with_rects(1);
        app.select_all();
        app.copy_selected();

        app.paste_from_clipboard_sources(None, Some((2.0, 2.0, vec![255; 16])), None);

        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), 2);
        assert!(matches!(objects[1].kind, Shape::Bitmap { .. }));
    }

    #[test]
    fn paste_bitmap_adds_and_selects_a_valid_image() {
        let mut app = app_with_rects(0);
        app.dialogs.show_welcome = true;
        let pixels = vec![255; 2 * 3 * 4];

        app.paste_bitmap(2.0, 3.0, pixels.clone());

        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), 1);
        let Shape::Bitmap {
            pixels: pasted_pixels,
            size,
            ..
        } = &objects[0].kind
        else {
            panic!("clipboard image becomes a bitmap object");
        };
        assert_eq!(*size, Vec2::new(2.0, 3.0));
        assert_eq!(pasted_pixels, &pixels);
        assert_eq!(app.selection.selected, Some(0));
        assert_eq!(app.selection.set, vec![0]);
        assert!(!app.dialogs.show_welcome);
        assert_eq!(app.status, "Pasted bitmap image (2×3 px) from clipboard");
    }

    #[test]
    fn paste_bitmap_rejects_empty_dimensions_and_malformed_pixels() {
        let mut app = app_with_rects(0);
        app.paste_bitmap(0.0, 2.0, vec![]);
        assert!(app.doc().page().layers[0].objects.is_empty());
        assert_eq!(
            app.status,
            "Could not paste image: clipboard image data is invalid"
        );

        app.paste_bitmap(2.0, 2.0, vec![255; 15]);
        assert!(app.doc().page().layers[0].objects.is_empty());
        assert_eq!(
            app.status,
            "Could not paste image: clipboard image data is invalid"
        );
    }

    #[test]
    fn paste_browser_image_payload_decodes_and_rejects_malformed_data() {
        let source = image::RgbaImage::from_pixel(2, 3, image::Rgba([12, 34, 56, 255]));
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(source.clone())
            .write_to(&mut png, image::ImageFormat::Png)
            .expect("encode clipboard PNG fixture");
        let payload =
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, png.get_ref());
        let event = format!("FIRECRAFT_IMAGE:{payload}");
        let mut app = app_with_rects(0);

        app.paste_with_text(Some(&event));

        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), 1);
        let Shape::Bitmap { pixels, size, .. } = &objects[0].kind else {
            panic!("browser clipboard payload becomes a bitmap object");
        };
        assert_eq!(*size, Vec2::new(2.0, 3.0));
        assert_eq!(pixels, &source.into_raw());

        let mut malformed = app_with_rects(0);
        malformed.paste_with_text(Some("FIRECRAFT_IMAGE:not-base64"));
        assert!(malformed.doc().page().layers[0].objects.is_empty());
        assert_eq!(
            malformed.status,
            "Could not paste image: clipboard image data is invalid"
        );
    }

    #[test]
    fn clone_nudge_spelling_and_copy_cover_selection_edges() {
        let mut app = app_with_rects(1);
        app.copy_selected();
        assert_eq!(
            app.status,
            "Select one or more objects first to Copy (Ctrl+C)"
        );
        app.clone_selected();
        assert_eq!(app.doc().page().layers[0].objects.len(), 1);

        app.select_single(Some(0));
        app.clone_selected();
        assert_eq!(app.doc().page().layers[0].objects.len(), 2);
        assert_eq!(app.selection.selected, Some(1));
        assert_eq!(app.status, "Cloned object in place");

        let before = app.doc().page().layers[0].objects[1]
            .bounds()
            .expect("the cloned rectangle has bounds");
        app.selection.set = vec![0, 1, 90];
        app.nudge_selected(Vec2::new(3.0, -2.0));
        let after = app.doc().page().layers[0].objects[1]
            .bounds()
            .expect("the nudged rectangle has bounds");
        assert_eq!(after.0, before.0 + Vec2::new(3.0, -2.0));

        app.check_spelling();
        assert_eq!(
            app.status,
            "Check Spelling needs the spelling engine, which this build does not ship \
             (0 text object(s) on this page)"
        );
        app.selection.selected = None;
        app.selection.set.clear();
        let undo_count = app.session().undo.len();
        app.nudge_selected(Vec2::splat(1.0));
        assert_eq!(
            app.session().undo.len(),
            undo_count,
            "empty nudge is a no-op"
        );
    }

    #[test]
    fn bench_undo_snapshot_1080p_bitmaps() {
        let mut app = app_with_rects(50);
        let w = 1920.0_f32;
        let h = 1080.0_f32;
        let byte_len = (w as usize) * (h as usize) * 4;
        for i in 0..2 {
            let mut pixels = vec![(i * 64 + 32) as u8; byte_len];
            pixels[0] = 255;
            let obj = Obj::new(
                Shape::Bitmap {
                    at: Vec2::ZERO,
                    pixels: pixels.into(),
                    size: Vec2::new(w, h),
                    pixel_size: Vec2::new(w, h),
                },
                None,
                None,
            );
            app.doc_mut().page_mut().layers[0].objects.push(obj);
        }

        let mut samples_us = Vec::with_capacity(20);
        for i in 0..20 {
            let t0 = std::time::Instant::now();
            app.push_undo(&format!("step-{i}"));
            samples_us.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
        }
        samples_us.sort_by(f64::total_cmp);
        let median_us = samples_us[samples_us.len() / 2];
        let p95_us = samples_us[(samples_us.len() * 95) / 100];

        let mut unique_ptrs = std::collections::HashSet::new();
        for snap in &app.session().undo {
            for layer in &snap.layers {
                for obj in &layer.objects {
                    if let Shape::Bitmap { pixels, .. } = &obj.kind {
                        unique_ptrs.insert(pixels.as_ptr() as usize);
                    }
                }
            }
        }
        let approx_heap_bytes = unique_ptrs.len() * byte_len;
        eprintln!(
            "BENCH_UNDO_1080P: median={median_us:.1}us p95={p95_us:.1}us unique_buffers={} total_bitmap_bytes={approx_heap_bytes}",
            unique_ptrs.len()
        );
    }

    #[test]
    fn marquee_and_wand_cut_and_copy_raster_bitmap_pixels() {
        let mut app = FireCraft::new(None);
        *app.doc_mut() = Document::new(100.0, 100.0);
        // 4x4 bitmap at (0, 0)..(40, 40): top-left 2x2 is red, rest is blue.
        let red = [240u8, 40, 40, 255];
        let blue = [40u8, 80, 240, 255];
        let mut pixels = Vec::with_capacity(4 * 4 * 4);
        for y in 0..4 {
            for x in 0..4 {
                if x < 2 && y < 2 {
                    pixels.extend_from_slice(&red);
                } else {
                    pixels.extend_from_slice(&blue);
                }
            }
        }
        let bmp_idx = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: pixels.into(),
                size: Vec2::new(40.0, 40.0),
                pixel_size: Vec2::new(4.0, 4.0),
            },
            None,
            None,
        ));
        app.select_single(Some(bmp_idx));
        app.tools.current = Tool::Marquee;

        // Marquee select top-left 2x2 quadrant (0..20, 0..20) and cut it.
        app.on_pointer_down(Vec2::new(0.0, 0.0), Vec2::ZERO, false, false, false);
        app.on_pointer_drag(Vec2::new(20.0, 20.0), false);
        app.on_pointer_up(Vec2::new(20.0, 20.0), false);
        assert!(app.interaction.bitmap_selection.is_some());

        app.cut_selected();
        assert!(app.interaction.bitmap_selection.is_none());
        assert_eq!(app.doc().page().layers[0].objects.len(), 1);
        match &app.doc().page().layers[0].objects[bmp_idx].kind {
            Shape::Bitmap { pixels, .. } => {
                // Top-left (0,0) cleared to transparent, bottom-right (3,3) untouched blue.
                assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);
                assert_eq!(&pixels[(3 * 4 + 3) * 4..(3 * 4 + 3) * 4 + 4], &blue);
            }
            _ => panic!("expected source bitmap to remain"),
        }
        assert_eq!(app.clipboard.set.len(), 1);
        match &app.clipboard.set[0].kind {
            Shape::Bitmap {
                pixels, pixel_size, ..
            } => {
                assert_eq!(*pixel_size, Vec2::new(2.0, 2.0));
                assert_eq!(&pixels[0..4], &red);
            }
            _ => panic!("expected cropped bitmap on clipboard"),
        }

        // Magic Wand on a blue pixel at (35, 35) selects the remaining blue L-shape and Delete clears it.
        app.tools.current = Tool::Wand;
        app.on_pointer_down(Vec2::new(35.0, 35.0), Vec2::ZERO, false, false, false);
        let bsel = app
            .interaction
            .bitmap_selection
            .as_ref()
            .expect("wand pixel selection");
        assert_eq!(bsel.mask.iter().filter(|&&b| b).count(), 12);
        app.delete_selected();
        match &app.doc().page().layers[0].objects[bmp_idx].kind {
            Shape::Bitmap { pixels, .. } => {
                assert!(
                    pixels.iter().all(|&b| b == 0),
                    "all pixels should now be cleared"
                );
            }
            _ => panic!("expected bitmap"),
        }
    }

    #[test]
    fn copy_selected_sets_image_hash_and_distinguishes_internal_vs_external_image_paste() {
        let mut app = FireCraft::new(None);
        *app.doc_mut() = Document::new(200.0, 200.0);
        let rect_idx = app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(30.0, 30.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(20, 180, 90)),
            None,
        ));
        app.select_single(Some(rect_idx));
        app.copy_selected();
        assert!(app.clipboard.image_hash.is_some());

        // Matching RGBA clipboard payload restores rich internal vector object instead of rasterizing.
        let (w, h, rgba) = FireCraft::copied_objects_to_rgba(&app.clipboard.set).expect("rgba");
        let matching = image::RgbaImage::from_raw(w, h, rgba).expect("rgba image");
        let mut png_bytes = Vec::new();
        matching
            .write_to(
                &mut std::io::Cursor::new(&mut png_bytes),
                image::ImageFormat::Png,
            )
            .expect("encode matching png");
        let payload = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, png_bytes);
        app.paste_with_text(Some(&format!("FIRECRAFT_IMAGE:{payload}")));
        assert_eq!(app.doc().page().layers[0].objects.len(), 2);
        assert!(matches!(
            app.doc().page().layers[0].objects[1].kind,
            Shape::Rect { .. }
        ));

        // Different external PNG payload pastes as a new Bitmap instead of internal object.
        let ext = image::RgbaImage::from_pixel(3, 3, image::Rgba([255, 0, 255, 255]));
        let mut ext_png = Vec::new();
        ext.write_to(
            &mut std::io::Cursor::new(&mut ext_png),
            image::ImageFormat::Png,
        )
        .expect("encode external png");
        let ext_payload =
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, ext_png);
        app.paste_with_text(Some(&format!("FIRECRAFT_IMAGE:{ext_payload}")));
        assert_eq!(app.doc().page().layers[0].objects.len(), 3);
        assert!(matches!(
            app.doc().page().layers[0].objects[2].kind,
            Shape::Bitmap { .. }
        ));
    }
}
