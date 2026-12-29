//! File/session commands: open, save, export, close, and quit choreography.
//!
//! This module is the first slice of the architecture review's command-surface
//! recommendation. UI adapters (menus, shortcuts, toolbars, dialogs) call these
//! methods instead of owning dirty-state and save/close sequencing themselves.
//! Document I/O still goes through `formats`, so tests can exercise the same
//! path without a window.

use super::*;
use std::path::Path;

/// The file/session verbs the UI can request. Kept intentionally small; the
/// implementation owns path selection, dirty state, recent files, and shell
/// notifications.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileIntent {
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Open(PathBuf),
    SaveCurrent,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    SaveAs(PathBuf),
    CloseActiveTab,
    Quit,
}

/// What happened after a `FileIntent`, so adapters do not infer state from the
/// status line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOutcome {
    Opened,
    Saved(PathBuf),
    WaitingForPath,
    WaitingForCloseConfirmation,
    WaitingForQuitConfirmation,
    Closed,
    Closing,
    Failed(String),
}

impl FileOutcome {
    /// Adapters that only need success/failure (the file dialog) collapse the richer
    /// outcome here instead of matching every state.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub fn result(self) -> Result<(), String> {
        match self {
            FileOutcome::Failed(err) => Err(err),
            _ => Ok(()),
        }
    }
}

/// The document I/O boundary. The real implementation delegates to `formats`
/// (disk-backed); tests can substitute a fake to drive open/save/export flows
/// without touching the filesystem or egui.
pub trait FileService: std::fmt::Debug {
    fn open(&self, path: &Path) -> Result<Document, String>;
    fn save(&self, doc: &Document, path: &Path) -> Result<(), String>;
    /// Write already-encoded bytes to disk. Used by exports that need a scale or
    /// transparency override; the plain `save` path keeps the original encoding.
    fn save_bytes_to_path(&self, path: &Path, bytes: &[u8]) -> Result<(), String>;
}

#[derive(Debug, Default)]
pub struct FormatFileService;

impl FileService for FormatFileService {
    fn open(&self, path: &Path) -> Result<Document, String> {
        crate::formats::open(path)
    }
    fn save(&self, doc: &Document, path: &Path) -> Result<(), String> {
        crate::formats::save(doc, path)
    }
    fn save_bytes_to_path(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        std::fs::write(path, bytes).map_err(|e| format!("Could not write the file: {e}"))
    }
}

impl FireCraft {
    pub fn run_file_intent(&mut self, intent: FileIntent) -> FileOutcome {
        match intent {
            FileIntent::Open(path) => match self.open_path(&path) {
                Ok(()) => FileOutcome::Opened,
                Err(err) => FileOutcome::Failed(err),
            },
            FileIntent::SaveCurrent => match self.current_path.clone() {
                Some(path) => match self.save_to(&path) {
                    Ok(()) => FileOutcome::Saved(path),
                    Err(err) => FileOutcome::Failed(err),
                },
                None => {
                    self.begin_file_dialog(FileMode::Save);
                    FileOutcome::WaitingForPath
                }
            },
            FileIntent::SaveAs(path) => match self.save_to(&path) {
                Ok(()) => FileOutcome::Saved(path),
                Err(err) => FileOutcome::Failed(err),
            },
            FileIntent::CloseActiveTab => {
                if self.doc().dirty {
                    self.request_close_active_tab();
                    FileOutcome::WaitingForCloseConfirmation
                } else {
                    self.close_document_tab(self.active_session);
                    FileOutcome::Closed
                }
            }
            FileIntent::Quit => {
                if self.has_unsaved_changes() {
                    self.request_quit();
                    FileOutcome::WaitingForQuitConfirmation
                } else {
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    FileOutcome::Closing
                }
            }
        }
    }

    pub fn save_current(&mut self) {
        match self.current_path.clone() {
            Some(path) => {
                if let Err(e) = self.save_to(&path) {
                    self.status = format!("Save failed: {e}");
                }
            }
            None => self.begin_file_dialog(FileMode::Save),
        }
    }

    pub fn save_to(&mut self, path: &Path) -> Result<(), String> {
        self.file_io.save(self.doc(), path)?;
        // The native chunk cache still describes the source tree. A successful
        // save may have generated a new `mkTS` tree, so it cannot prove the
        // cached chunks match the now-clean document on a later save.
        if let Some(source) = &mut self.doc_mut().native_source {
            source.mkts_marker = None;
        }
        let pb = path.to_path_buf();
        self.current_path = Some(pb.clone());
        self.doc_mut().file_path = Some(pb.clone());
        self.session_mut().mark_clean();
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            self.doc_mut().name = name.to_string();
        }
        if !self.recent_files.contains(&pb) {
            self.recent_files.push(pb);
            #[cfg(windows)]
            crate::shell_windows::update_jump_list(&self.recent_files);
        }
        // A plain .png keeps only the flattened composite; say so instead of
        // implying the layer structure survived.
        let lower = path.to_string_lossy().to_ascii_lowercase();
        let flattened_png = lower.ends_with(".png") && !lower.ends_with(".fw.png");
        let layer_count = self.doc().page().layers.len();
        self.status = if flattened_png && layer_count > 1 {
            format!(
                "Saved {} as a flattened PNG ({layer_count} layers merged); use .fw.png to keep layers",
                path.display()
            )
        } else {
            format!("Saved {}", path.display())
        };
        Ok(())
    }

    pub fn export_file_as_extension(&mut self, ext: &str) {
        self.begin_file_dialog(FileMode::Export);
        let stem = self
            .doc()
            .name
            .trim_end_matches(".fw.png")
            .trim_end_matches(".png");
        let stem = if stem.is_empty() { "animation" } else { stem };
        self.file_dialog_name = format!("{stem}.{ext}");
    }

    pub fn export_to(&mut self, path: &Path) -> Result<(), String> {
        self.export_to_with_options(
            path,
            self.doc().optimize.quality,
            self.doc().page().transparent_bg,
            100,
        )
    }

    pub fn export_to_with_options(
        &mut self,
        path: &Path,
        quality: u8,
        transparent_bg: bool,
        scale_pct: u16,
    ) -> Result<(), String> {
        let format = crate::formats::Format::from_path(path);
        if !format.writeable() {
            let msg = format!(
                "{} export is not supported yet; choose PNG, JPEG, GIF, WebP, TIFF, BMP, ICO, SVG or HTML.",
                format.label()
            );
            self.status = msg.clone();
            return Err(msg);
        }
        let mut export_doc = self.doc().clone();
        export_doc.optimize.quality = quality.clamp(10, 100);
        export_doc.page_mut().transparent_bg = transparent_bg;
        let bytes = crate::formats::save_bytes_with_scale(
            &export_doc,
            path,
            scale_pct.clamp(1, 400),
            Some(&self.html_setup),
        )?;
        self.file_io.save_bytes_to_path(path, &bytes)?;
        self.status = format!("Exported {}", path.display());
        Ok(())
    }

    pub fn open_path(&mut self, path: &Path) -> Result<(), String> {
        match self.file_io.open(path) {
            Ok(mut doc) => {
                doc.file_path = Some(path.to_path_buf());
                let warning = doc.import_warning.take();
                let id = self.allocate_session_id();
                self.sessions
                    .push(crate::session::DocumentSession::new(id, doc));
                self.active_session = self.sessions.len() - 1;
                self.touch_document_tab(self.active_session);
                self.clear_selection();
                self.selected_layer = 0;
                self.textures.clear();
                let pb = path.to_path_buf();
                self.current_path = Some(pb.clone());
                if !self.recent_files.contains(&pb) {
                    self.recent_files.push(pb);
                    #[cfg(windows)]
                    crate::shell_windows::update_jump_list(&self.recent_files);
                }
                self.focus_canvas = true;
                self.status = match warning {
                    Some(w) => format!("Opened {} — {w}", path.display()),
                    None => format!("Opened {}", path.display()),
                };
                Ok(())
            }
            Err(e) => {
                self.status = format!("Could not open: {e}");
                self.queue_detected_issue(
                    "File open failed",
                    format!("Could not open {}: {e}", path.display()),
                );
                Err(e)
            }
        }
    }

    /// Reloads the active document from its saved `current_path` in-place without opening a
    /// duplicate tab.
    pub fn revert_active_document(&mut self) {
        let Some(path) = self.current_path.clone() else {
            self.status = "Document has not been saved yet".to_string();
            return;
        };
        match self.file_io.open(&path) {
            Ok(mut doc) => {
                doc.file_path = Some(path.clone());
                doc.dirty = false;
                if self.active_session < self.sessions.len() {
                    let s = &mut self.sessions[self.active_session];
                    s.doc = doc;
                    s.undo.clear();
                    s.redo.clear();
                    s.mark_clean();
                }
                self.clear_selection();
                self.selected_layer = 0;
                self.textures.clear();
                self.status = format!("Reverted {}", path.display());
            }
            Err(e) => {
                self.status = format!("Could not revert: {e}");
                self.queue_detected_issue(
                    "Document revert failed",
                    format!("Could not revert {}: {e}", path.display()),
                );
            }
        }
    }

    /// Opens or imports bytes supplied by a browser file picker, drag-and-drop event, or clipboard.
    pub fn open_browser_file(
        &mut self,
        mode: FileMode,
        name: &str,
        bytes: &[u8],
    ) -> Result<(), String> {
        if self.shapes_import_pending && mode == FileMode::Import {
            self.shapes_import_pending = false;
            self.show_file_dialog = false;
            return self
                .import_shapes_from_bytes(name, bytes)
                .map(|_| ())
                .inspect_err(|error| self.status = error.clone());
        }
        if self.preview_reference_pending && mode == FileMode::Import {
            self.preview_reference_pending = false;
            self.show_file_dialog = false;
            return self
                .set_preview_reference(bytes)
                .inspect_err(|error| self.status = error.clone());
        }
        let path = Path::new(name);
        let result = crate::formats::open_bytes(path, bytes);
        let mut imported = match result {
            Ok(doc) => doc,
            Err(error) => {
                self.status = format!("Could not open {name}: {error}");
                return Err(error);
            }
        };
        imported.file_path = None;
        imported.name = path
            .file_name()
            .and_then(|part| part.to_str())
            .unwrap_or("Untitled")
            .to_string();
        let warning = imported.import_warning.take();

        match mode {
            FileMode::Open => {
                imported.dirty = false;
                let id = self.allocate_session_id();
                self.sessions
                    .push(crate::session::DocumentSession::new(id, imported));
                self.active_session = self.sessions.len() - 1;
                self.touch_document_tab(self.active_session);
                self.clear_selection();
                self.selected_layer = 0;
                self.textures.clear();
                self.current_path = None;
                self.focus_canvas = true;
                self.show_welcome = false;
                self.status = match warning {
                    Some(w) => format!("Opened {name} — {w}"),
                    None => format!("Opened {name}"),
                };
            }
            FileMode::Import => {
                self.push_undo("Import");
                let mut last_idx = None;
                for layer in imported.page().layers.clone() {
                    if layer.is_web_layer {
                        continue;
                    }
                    for object in layer.objects {
                        let idx = self.push_object(object);
                        last_idx = Some(idx);
                    }
                }
                self.select_single(last_idx);
                self.textures.clear();
                self.show_welcome = false;
                self.status = match warning {
                    Some(w) => format!("Imported {name} — {w}"),
                    None => format!("Imported {name}"),
                };
            }
            FileMode::Save | FileMode::Export => {
                return Err("Browser file input only supports Open and Import".to_string());
            }
        }
        self.show_file_dialog = false;
        Ok(())
    }

    /// Encodes a document and asks the browser to download the bytes.
    #[cfg(target_arch = "wasm32")]
    pub fn save_browser_file(&mut self, path: &Path, mark_clean: bool) -> Result<(), String> {
        let doc = self.doc().clone();
        self.download_browser_document(path, &doc, mark_clean, 100)
    }

    #[cfg(target_arch = "wasm32")]
    pub fn export_browser_file_with_options(
        &mut self,
        path: &Path,
        quality: u8,
        transparent_bg: bool,
        scale_pct: u16,
    ) -> Result<(), String> {
        let mut export_doc = self.doc().clone();
        export_doc.optimize.quality = quality.clamp(10, 100);
        export_doc.page_mut().transparent_bg = transparent_bg;
        self.download_browser_document(path, &export_doc, false, scale_pct)
    }

    #[cfg(target_arch = "wasm32")]
    fn download_browser_document(
        &mut self,
        path: &Path,
        document: &Document,
        mark_clean: bool,
        scale_pct: u16,
    ) -> Result<(), String> {
        let name = path
            .file_name()
            .and_then(|part| part.to_str())
            .ok_or_else(|| "Enter a valid file name".to_string())?;
        let format = crate::formats::Format::from_path(path);
        let bytes = crate::formats::save_bytes_with_scale(
            document,
            path,
            scale_pct.clamp(1, 400),
            Some(&self.html_setup),
        )?;
        let mime = match format {
            crate::formats::Format::Svg => "image/svg+xml",
            crate::formats::Format::Html => "text/html",
            crate::formats::Format::Jpeg => "image/jpeg",
            crate::formats::Format::Gif => "image/gif",
            crate::formats::Format::WebP => "image/webp",
            crate::formats::Format::Tiff => "image/tiff",
            crate::formats::Format::Bmp => "image/bmp",
            crate::formats::Format::Ico => "image/x-icon",
            crate::formats::Format::Mp4 => "video/mp4",
            crate::formats::Format::Webm => "video/webm",
            _ => "image/png",
        };
        // Embedded inside a host (WebOS): iframe downloads are unreliable and the
        // shell owns the save dialog — signal exportPng and let it handle the save.
        if crate::host_parent_window().is_some() && matches!(format, crate::formats::Format::Png) {
            crate::queue_host_notification(crate::host_client::HostNotification::export_png());
            self.status = format!("Exported {name}");
            return Ok(());
        }
        crate::download_browser_file(name, &bytes, mime)?;
        if mark_clean {
            self.doc_mut().name = name.to_string();
            self.doc_mut().file_path = None;
            self.doc_mut().dirty = false;
            self.current_path = None;
            self.status = format!("Downloaded {name}");
        } else {
            self.status = format!("Exported {name}");
        }
        Ok(())
    }

    /// Builds a tight, standalone `Document` containing only the currently selected object(s),
    /// translated to `(pad, pad)` with a transparent background, plus a sanitized filename stem.
    pub fn selection_as_document(&self) -> Option<(Document, String)> {
        let mut selected_objs: Vec<Obj> = Vec::new();
        let page = self.doc().page();
        let mut primary_indices = self.selected_set.clone();
        if let Some(s) = self.selected
            && !primary_indices.contains(&s)
        {
            primary_indices.push(s);
        }
        primary_indices.sort_unstable();
        primary_indices.dedup();
        if let Some(layer) = page.layers.get(self.selected_layer) {
            for idx in primary_indices {
                if let Some(obj) = layer.objects.get(idx) {
                    selected_objs.push(obj.clone());
                }
            }
        }
        for &(li, oi) in &self.selected_extra_layers {
            if let Some(obj) = page.layers.get(li).and_then(|l| l.objects.get(oi)) {
                selected_objs.push(obj.clone());
            }
        }
        if selected_objs.is_empty() {
            return None;
        }
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = Vec2::splat(f32::NEG_INFINITY);
        let mut max_stroke = 0.0_f32;
        for obj in &selected_objs {
            if let Some((a, b)) = obj.bounds() {
                lo = lo.min(a);
                hi = hi.max(b);
            }
            if obj.stroke.is_some() {
                max_stroke = max_stroke.max(obj.width);
            }
        }
        if !lo.x.is_finite() || !hi.x.is_finite() {
            return None;
        }
        let pad = (max_stroke * 0.5).ceil().max(0.0);
        let w = (hi.x - lo.x + pad * 2.0).ceil().max(1.0);
        let h = (hi.y - lo.y + pad * 2.0).ceil().max(1.0);
        let offset = Vec2::new(pad - lo.x, pad - lo.y);
        let raw_stem = if selected_objs.len() == 1 {
            selected_objs[0].name.as_str()
        } else {
            "selection"
        };
        let stem: String = raw_stem
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect::<String>()
            .trim_matches('-')
            .to_string();
        let stem = if stem.is_empty() {
            "selection".to_string()
        } else {
            stem
        };
        let mut doc = Document::new(w, h);
        doc.name = stem.clone();
        doc.symbols = self.doc().symbols.clone();
        doc.dpi = self.doc().dpi;
        let p = doc.page_mut();
        p.transparent_bg = true;
        p.bg_color = self.doc().page().bg_color;
        for mut obj in selected_objs {
            obj.translate(offset);
            p.layers[0].objects.push(obj);
        }
        p.sync_state();
        Some((doc, stem))
    }

    /// Exports only the currently selected object(s) as `svg`, `png`, `webp`, or `jpg`.
    pub fn export_selected_as(&mut self, ext: &str) {
        let Some((mut sel_doc, stem)) = self.selection_as_document() else {
            self.status = "Select an object first to export it".to_string();
            return;
        };
        if ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg") {
            sel_doc.page_mut().transparent_bg = false;
        }
        let filename = format!("{stem}.{ext}");
        #[cfg(target_arch = "wasm32")]
        {
            if let Err(err) =
                self.download_browser_document(Path::new(&filename), &sel_doc, false, 100)
            {
                self.status = format!("Export selection failed: {err}");
            } else {
                self.status = format!("Exported selection as {filename}");
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let target_dir = self
                .current_path
                .as_ref()
                .and_then(|p| p.parent())
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            let out_path = target_dir.join(&filename);
            match crate::formats::save_bytes_with_scale(
                &sel_doc,
                &out_path,
                100,
                Some(&self.html_setup),
            ) {
                Ok(bytes) => match self.file_io.save_bytes_to_path(&out_path, &bytes) {
                    Ok(()) => {
                        self.status = format!("Exported selection to {}", out_path.display());
                    }
                    Err(err) => {
                        self.status = format!("Export selection failed: {err}");
                    }
                },
                Err(err) => {
                    self.status = format!("Export selection failed: {err}");
                }
            }
        }
    }

    /// Copies the currently selected object(s) as standalone SVG markup to the system clipboard.
    pub fn copy_selected_svg(&mut self) {
        let Some((sel_doc, _)) = self.selection_as_document() else {
            self.status = "Select an object first to copy as SVG".to_string();
            return;
        };
        let svg = crate::formats::export_svg(&sel_doc);
        self.ctx.copy_text(svg);
        self.status = "Copied selection as standalone SVG to clipboard".to_string();
    }

    pub fn import_path(&mut self, path: &Path) -> Result<(), String> {
        let imported = self.file_io.open(path)?;
        self.push_undo("Import");
        for layer in imported.page().layers.clone() {
            if layer.is_web_layer {
                continue;
            }
            for obj in layer.objects {
                let idx = self.push_object(obj);
                self.selected = Some(idx);
            }
        }
        self.textures.clear();
        self.show_welcome = false;
        self.status = format!("Imported {}", path.display());
        Ok(())
    }

    /// Saves every dirty document that already has a file path. Untitled documents cannot be
    /// saved without asking for a path, so they are reported rather than silently discarded.
    pub fn save_all_for_quit(&mut self) -> Result<(), String> {
        for session in &mut self.sessions {
            if !session.is_dirty() {
                continue;
            }
            let Some(path) = session.doc.file_path.clone() else {
                return Err(format!(
                    "\"{}\" has no file path yet. Save it before closing.",
                    session.doc.name
                ));
            };
            self.file_io.save(&session.doc, &path)?;
            session.mark_clean();
        }
        self.current_path = self.doc().file_path.clone();
        Ok(())
    }

    pub fn request_quit(&mut self) {
        if self.has_unsaved_changes() {
            self.quit_save_error = None;
            self.show_quit_confirm = true;
            self.allow_close = false;
        } else {
            self.allow_close = true;
            #[cfg(target_arch = "wasm32")]
            self.close_all_tabs_on_web_exit();
            #[cfg(not(target_arch = "wasm32"))]
            self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// On the web build, browsers ignore `ViewportCommand::Close`, so Exit closes
    /// all open document tabs and returns cleanly to a fresh blank document.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    fn close_all_tabs_on_web_exit(&mut self) {
        self.sessions.clear();
        self.active_session = 0;
        let mut fresh = Document::new(800.0, 600.0);
        fresh.name = self.next_untitled_document_name();
        let id = self.allocate_session_id();
        self.sessions
            .push(crate::session::DocumentSession::new(id, fresh));
        self.clear_selection();
        self.current_path = None;
        self.show_welcome = true;
        self.status = "Closed all documents (close the browser tab to exit).".to_string();
    }

    /// Whether a close request must be stopped for the Unsaved Changes prompt. A discard
    /// already answered by the user sets `allow_close`, so re-sending Close does not loop
    /// back into the same prompt just because the discarded documents are still marked dirty.
    pub fn should_intercept_close(&self) -> bool {
        self.has_unsaved_changes() && !self.allow_close
    }

    /// The user chose Discard & Quit. Drop discarded sessions and persist the clean workspace
    /// so reopening the app does not resurrect discarded changes, then arm the close gate.
    pub fn confirm_discard_and_quit(&mut self) {
        self.show_quit_confirm = false;
        self.pending_quit_after_save = false;
        self.quit_save_error = None;
        self.allow_close = true;
        self.close_all_tabs_on_web_exit();
        #[cfg(not(test))]
        {
            let _ = crate::persistence::save(self);
        }
    }

    /// One step of the Save All & Quit flow. Returns `Ok(true)` when a Save As browser was opened
    /// and the caller must wait; `Ok(false)` means every dirty document is saved and the app can
    /// close. Untitled documents are never silently discarded.
    pub fn save_all_and_quit_step(&mut self) -> Result<bool, String> {
        let untitled = self
            .sessions
            .iter()
            .position(|s| s.is_dirty() && s.doc.file_path.is_none());
        if let Some(idx) = untitled {
            if idx != self.active_session {
                self.switch_document_tab(idx);
            }
            self.pending_quit_after_save = true;
            self.begin_file_dialog(FileMode::Save);
            return Ok(true);
        }
        self.save_all_for_quit()?;
        Ok(false)
    }

    pub fn request_close_document_tab(&mut self, idx: usize) {
        let is_dirty = self.sessions.get(idx).is_some_and(|s| s.is_dirty());
        if is_dirty {
            self.pending_close_tab = Some(idx);
        } else {
            self.close_document_tab(idx);
        }
    }

    pub fn request_close_active_tab(&mut self) {
        self.request_close_document_tab(self.active_session);
    }

    /// Close several tabs, one at a time. Clean tabs close immediately; dirty tabs stop the queue
    /// and reuse the normal Save / Don't Save / Cancel dialog so a bulk close never discards work.
    /// Targets are de-duplicated and sorted descending so closing a later tab cannot shift an
    /// earlier target out from under the queue.
    pub fn request_close_document_tabs(&mut self, mut targets: Vec<usize>) {
        targets.retain(|&i| i < self.sessions.len());
        targets.sort_unstable_by(|a, b| b.cmp(a));
        targets.dedup();
        self.pending_close_tabs = targets;
        self.continue_pending_tab_closes();
    }

    /// Advance the bulk-close queue until it is empty or hits a dirty document. The dialog and the
    /// post-save trampoline call this again once the user resolves that document.
    pub fn continue_pending_tab_closes(&mut self) {
        if self.pending_close_tab.is_some() {
            return;
        }
        while !self.pending_close_tabs.is_empty() {
            let idx = self.pending_close_tabs.remove(0);
            if idx >= self.sessions.len() {
                continue;
            }
            let dirty = if idx == self.active_session {
                self.doc().dirty
            } else {
                self.sessions[idx].doc.dirty
            };
            if dirty {
                self.pending_close_tab = Some(idx);
                return;
            }
            self.close_document_tab(idx);
        }
    }

    pub fn close_document_tab(&mut self, idx: usize) {
        if self.sessions.len() <= 1 {
            self.close_document();
            return;
        }
        if idx >= self.sessions.len() {
            return;
        }
        let closing_active = idx == self.active_session;
        let closing_before_active = idx < self.active_session;
        self.sessions.remove(idx);
        self.floating_doc_tabs.retain(|&i| i != idx);
        for i in &mut self.floating_doc_tabs {
            if *i > idx {
                *i -= 1;
            }
        }
        self.doc_tab_history.retain(|&i| i != idx);
        for recent in &mut self.doc_tab_history {
            if *recent > idx {
                *recent -= 1;
            }
        }
        if closing_active {
            self.active_session = self.active_session.min(self.sessions.len() - 1);
        } else if closing_before_active {
            self.active_session = self.active_session.saturating_sub(1);
        }
        self.active_session = self.active_session.min(self.sessions.len() - 1);
        self.touch_document_tab(self.active_session);
        self.current_path = self.doc().file_path.clone();
        self.clear_selection();
        self.selected_layer = 0;
        self.textures.clear();
        self.focus_canvas = true;
        let _ = crate::persistence::save(self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("firecraft-files-{}-{name}", std::process::id()))
    }

    /// In-memory `FileService` so open/save flows run without disk or egui.
    #[derive(Debug)]
    struct FakeFiles {
        docs: std::cell::RefCell<std::collections::HashMap<PathBuf, Document>>,
        saved: std::cell::RefCell<Vec<PathBuf>>,
    }

    impl FakeFiles {
        fn empty() -> Self {
            Self {
                docs: std::cell::RefCell::new(std::collections::HashMap::new()),
                saved: std::cell::RefCell::new(Vec::new()),
            }
        }
    }

    impl FileService for FakeFiles {
        fn open(&self, path: &Path) -> Result<Document, String> {
            self.docs
                .borrow()
                .get(path)
                .cloned()
                .ok_or_else(|| format!("no such file: {}", path.display()))
        }
        fn save(&self, doc: &Document, path: &Path) -> Result<(), String> {
            self.docs
                .borrow_mut()
                .insert(path.to_path_buf(), doc.clone());
            self.saved.borrow_mut().push(path.to_path_buf());
            Ok(())
        }
        fn save_bytes_to_path(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
            self.docs
                .borrow_mut()
                .insert(path.to_path_buf(), Document::new(1.0, 1.0));
            let _ = bytes;
            self.saved.borrow_mut().push(path.to_path_buf());
            Ok(())
        }
    }

    /// Rc wrapper so the test keeps a handle to the fake behind the box.
    #[derive(Debug)]
    struct FakeHandle(std::rc::Rc<FakeFiles>);
    impl FileService for FakeHandle {
        fn open(&self, path: &Path) -> Result<Document, String> {
            self.0.open(path)
        }
        fn save(&self, doc: &Document, path: &Path) -> Result<(), String> {
            self.0.save(doc, path)
        }
        fn save_bytes_to_path(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
            self.0.save_bytes_to_path(path, bytes)
        }
    }

    /// File service whose writes always fail, to pin error reporting.
    #[derive(Debug)]
    struct FailingFiles;

    impl FileService for FailingFiles {
        fn open(&self, _path: &Path) -> Result<Document, String> {
            Err("no such file".to_string())
        }
        fn save(&self, _doc: &Document, _path: &Path) -> Result<(), String> {
            Err("disk full".to_string())
        }
        fn save_bytes_to_path(&self, _path: &Path, _bytes: &[u8]) -> Result<(), String> {
            Err("disk full".to_string())
        }
    }

    #[test]
    fn save_all_reports_write_failures_and_keeps_the_document_dirty() {
        let mut app = FireCraft::new(None);
        app.file_io = Box::new(FailingFiles);
        app.doc_mut().file_path = Some(PathBuf::from("/fake/doc.fire"));
        app.doc_mut().dirty = true;
        app.save_all_documents();
        assert!(
            app.status.contains("disk full"),
            "a failed write must be reported, status was {:?}",
            app.status
        );
        assert!(
            app.doc().dirty,
            "a failed save must not clear the dirty flag"
        );
    }

    #[test]
    fn open_and_save_flows_run_through_an_injected_file_service() {
        let mut app = FireCraft::new(None);
        let fake = std::rc::Rc::new(FakeFiles::empty());
        let stored = Document::new(64.0, 64.0);
        let path = PathBuf::from("/fake/scene.fire");
        fake.docs.borrow_mut().insert(path.clone(), stored);
        app.file_io = Box::new(FakeHandle(fake.clone()));

        assert_eq!(
            app.run_file_intent(FileIntent::Open(path.clone())),
            FileOutcome::Opened
        );
        assert_eq!(app.doc().width, 64.0);
        assert_eq!(app.current_path.as_deref(), Some(path.as_path()));

        app.doc_mut().dirty = true;
        assert_eq!(
            app.run_file_intent(FileIntent::SaveCurrent),
            FileOutcome::Saved(path.clone())
        );
        assert!(!app.doc().dirty);
        assert_eq!(fake.saved.borrow().as_slice(), &[path]);
    }

    #[test]
    fn browser_open_and_import_use_supplied_bytes_without_a_disk_path() {
        let mut app = FireCraft::new(None);
        let svg = br##"<svg width="80" height="60"><rect x="4" y="5" width="30" height="20" fill="#E8A33D"/></svg>"##;

        app.open_browser_file(FileMode::Open, "browser-scene.svg", svg)
            .expect("browser Open should decode the chosen SVG");
        assert_eq!(app.doc().name, "browser-scene.svg");
        assert_eq!(app.doc().page().layers[0].objects.len(), 1);
        assert!(app.current_path.is_none());
        assert!(app.doc().file_path.is_none());
        assert!(!app.doc().dirty);

        app.open_browser_file(FileMode::Import, "browser-shape.svg", svg)
            .expect("browser Import should place the chosen SVG");
        assert_eq!(app.doc().page().layers[0].objects.len(), 2);
        assert!(app.selected.is_some());
        assert!(app.current_path.is_none());
    }

    #[test]
    fn a_failing_file_service_surfaces_errors_without_touching_disk() {
        let mut app = FireCraft::new(None);
        app.file_io = Box::new(FakeFiles::empty());
        match app.run_file_intent(FileIntent::Open(PathBuf::from("/fake/absent.fire"))) {
            FileOutcome::Failed(err) => assert!(err.contains("no such file")),
            other => panic!("expected failure, got {other:?}"),
        }
        assert!(!app.doc().dirty);
    }

    #[test]
    fn save_current_without_a_path_asks_for_one_instead_of_failing() {
        let mut app = FireCraft::new(None);
        app.doc_mut().dirty = true;
        assert_eq!(
            app.run_file_intent(FileIntent::SaveCurrent),
            FileOutcome::WaitingForPath
        );
        assert!(app.doc().dirty, "an unsaved document must stay dirty");
    }

    #[test]
    fn saving_a_multi_layer_document_as_plain_png_says_it_flattened() {
        let mut app = FireCraft::new(None);
        app.add_layer();
        assert!(app.doc().page().layers.len() > 1);
        let path = temp("flattened.png");
        app.doc_mut().dirty = true;
        app.run_file_intent(FileIntent::SaveAs(path.clone()));
        assert!(
            app.status.contains("flattened PNG"),
            "status should warn about flattening, was {:?}",
            app.status
        );
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_as_writes_the_file_and_clears_dirty() {
        let mut app = FireCraft::new(None);
        let path = temp("saved.png");
        app.doc_mut().dirty = true;
        let outcome = app.run_file_intent(FileIntent::SaveAs(path.clone()));
        assert_eq!(outcome, FileOutcome::Saved(path.clone()));
        assert!(!app.doc().dirty);
        assert_eq!(app.current_path.as_deref(), Some(path.as_path()));
        assert!(app.recent_files.contains(&path));
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"\x89PNG"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn export_options_affect_the_export_without_mutating_document_settings() {
        let mut app = FireCraft::new(None);
        let path = temp("options.png");
        app.doc_mut().optimize.quality = 73;
        app.doc_mut().page_mut().transparent_bg = false;
        app.doc_mut().dirty = true;

        app.export_to_with_options(&path, 42, true, 100).unwrap();

        let bytes = std::fs::read(&path).unwrap();
        let exported = image::load_from_memory(&bytes)
            .expect("PNG export should decode")
            .to_rgba8();
        assert_eq!(exported.get_pixel(0, 0).0[3], 0);
        assert_eq!(app.doc().optimize.quality, 73);
        assert!(!app.doc().page().transparent_bg);
        assert!(app.doc().dirty, "export should not mark the document clean");
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn jpeg_export_quality_changes_encoded_output() {
        let mut app = FireCraft::new(None);
        let low_path = temp("quality-low.jpg");
        let high_path = temp("quality-high.jpg");

        app.export_to_with_options(&low_path, 10, false, 100)
            .unwrap();
        app.export_to_with_options(&high_path, 100, false, 100)
            .unwrap();

        let low_quality = std::fs::read(&low_path).unwrap();
        let high_quality = std::fs::read(&high_path).unwrap();
        let low_dqt = low_quality
            .windows(2)
            .position(|pair| pair == [0xff, 0xdb])
            .expect("low-quality JPEG should contain a quantization table");
        let high_dqt = high_quality
            .windows(2)
            .position(|pair| pair == [0xff, 0xdb])
            .expect("high-quality JPEG should contain a quantization table");
        assert_ne!(
            &low_quality[low_dqt..low_dqt + 69],
            &high_quality[high_dqt..high_dqt + 69]
        );
        assert_eq!(
            image::load_from_memory(&low_quality).unwrap().dimensions(),
            (1920, 1080)
        );
        assert_eq!(
            image::load_from_memory(&high_quality).unwrap().dimensions(),
            (1920, 1080)
        );
        assert_eq!(app.doc().optimize.quality, 90);
        std::fs::remove_file(low_path).ok();
        std::fs::remove_file(high_path).ok();
    }

    #[test]
    fn saving_into_a_missing_directory_fails_and_keeps_dirty_state() {
        let mut app = FireCraft::new(None);
        app.doc_mut().dirty = true;
        let outcome = app.run_file_intent(FileIntent::SaveAs(PathBuf::from(
            "/nonexistent-firecraft-dir/out.png",
        )));
        match outcome {
            FileOutcome::Failed(err) => assert!(err.contains("Could not write")),
            other => panic!("expected failure, got {other:?}"),
        }
        assert!(app.doc().dirty);
        assert!(app.current_path.is_none());
    }

    #[test]
    fn opening_a_missing_file_reports_failure() {
        let mut app = FireCraft::new(None);
        let before = app.doc().total_objects_on_page();
        match app.run_file_intent(FileIntent::Open(temp("absent.png"))) {
            FileOutcome::Failed(err) => assert!(!err.is_empty()),
            other => panic!("expected failure, got {other:?}"),
        }
        assert_eq!(app.doc().total_objects_on_page(), before);
    }

    #[test]
    fn closing_a_clean_tab_is_immediate_and_a_dirty_one_asks() {
        let mut app = FireCraft::new(None);
        app.doc_mut().dirty = false;
        assert_eq!(
            app.run_file_intent(FileIntent::CloseActiveTab),
            FileOutcome::Closed
        );

        let mut app = FireCraft::new(None);
        app.doc_mut().dirty = true;
        assert_eq!(
            app.run_file_intent(FileIntent::CloseActiveTab),
            FileOutcome::WaitingForCloseConfirmation
        );
        assert!(
            app.doc().dirty,
            "a dirty document must not be discarded silently"
        );
    }

    #[test]
    fn quit_with_unsaved_changes_asks_first() {
        let mut app = FireCraft::new(None);
        app.doc_mut().dirty = true;
        assert_eq!(
            app.run_file_intent(FileIntent::Quit),
            FileOutcome::WaitingForQuitConfirmation
        );
        assert!(app.show_quit_confirm);
        assert!(!app.allow_close);
    }

    #[test]
    fn save_all_for_quit_refuses_an_untitled_document() {
        let mut app = FireCraft::new(None);
        app.doc_mut().dirty = true;
        assert!(app.doc().file_path.is_none());
        let err = app.save_all_for_quit().unwrap_err();
        assert!(err.contains("has no file path yet"), "{err}");
    }

    #[test]
    fn save_all_and_quit_waits_for_untitled_save_as_then_saves_named_dirty_documents() {
        let mut app = FireCraft::new(None);
        let fake = std::rc::Rc::new(FakeFiles::empty());
        app.file_io = Box::new(FakeHandle(fake.clone()));

        let named_path = PathBuf::from("/fake/named.fire");
        let mut named = Document::new(32.0, 32.0);
        named.name = "named.fire".into();
        named.file_path = Some(named_path.clone());
        named.dirty = true;

        let mut untitled = Document::new(64.0, 64.0);
        untitled.name = "Untitled".into();
        untitled.dirty = true;

        let id1 = app.allocate_session_id();
        let id2 = app.allocate_session_id();
        app.sessions = vec![
            crate::session::DocumentSession::new(id1, named),
            crate::session::DocumentSession::new(id2, untitled.clone()),
        ];
        app.active_session = 0;
        app.current_path = Some(named_path.clone());

        assert_eq!(app.save_all_and_quit_step(), Ok(true));
        assert_eq!(
            app.active_session, 1,
            "Save As should target the untitled tab"
        );
        assert!(app.pending_quit_after_save);
        assert!(app.show_file_dialog);
        assert_eq!(app.file_mode, FileMode::Save);

        app.file_dialog_dir = PathBuf::from("/fake");
        app.file_dialog_name = "untitled.fire".into();
        app.commit_file_dialog();

        let untitled_path = PathBuf::from("/fake/untitled.fire");
        assert!(!app.show_file_dialog);
        assert!(!app.pending_quit_after_save);
        assert!(
            !app.should_intercept_close(),
            "all dirty documents must be saved before quit"
        );
        assert!(app.sessions.iter().all(|s| !s.is_dirty()));
        assert_eq!(app.current_path.as_deref(), Some(untitled_path.as_path()));
        assert_eq!(
            fake.saved.borrow().as_slice(),
            &[untitled_path, named_path],
            "save-as should finish before the existing named document is saved"
        );
    }

    #[test]
    fn export_rejects_an_unwriteable_format_without_touching_the_status() {
        let mut app = FireCraft::new(None);
        let err = app.export_to(Path::new("/tmp/out.psd")).unwrap_err();
        assert!(err.contains("PSD"), "{err}");
        assert!(
            app.status.contains("PSD"),
            "status should explain it: {}",
            app.status
        );
    }

    #[test]
    fn selection_as_document_exports_tight_standalone_svg_and_png() {
        let mut app = FireCraft::new(None);
        let mut rect = Obj::new(
            Shape::Rect {
                min: Vec2::new(200.0, 150.0),
                max: Vec2::new(320.0, 210.0),
                corner_radius: 8.0,
                filled: true,
            },
            Some(Color32::from_rgb(232, 163, 61)),
            Some(Color32::BLACK),
        );
        rect.name = "Hero Card".to_string();
        rect.width = 2.0;
        let idx = app.push_object(rect);
        app.select_single(Some(idx));

        let (sel_doc, stem) = app
            .selection_as_document()
            .expect("selected shape should produce a standalone document");
        assert_eq!(stem, "hero-card");
        assert_eq!(sel_doc.page().width, 122.0);
        assert_eq!(sel_doc.page().height, 62.0);
        assert!(sel_doc.page().transparent_bg);
        assert_eq!(sel_doc.page().layers[0].objects.len(), 1);

        let svg = crate::formats::export_svg(&sel_doc);
        assert!(svg.contains("<svg"));
        assert!(svg.contains("width=\"122\""));
        assert!(svg.contains("height=\"62\""));

        let png_bytes =
            crate::formats::save_bytes_with_scale(&sel_doc, Path::new("hero-card.png"), 100, None)
                .expect("selection PNG should encode");
        assert!(png_bytes.starts_with(&[137, 80, 78, 71]));
    }
}
