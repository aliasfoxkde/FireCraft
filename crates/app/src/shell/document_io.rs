//! Shared document lifecycle operations over injected platform services.

use super::*;
use crate::editor::Editor;

impl Shell {
    /// Opens browser bytes using the same document lifecycle as desktop
    /// File → Open. Decode first so invalid input cannot dislodge the
    /// current document, then park the active tab before switching.
    pub(super) fn open_document_bytes(&mut self, bytes: &[u8], name: &str) -> Result<(), String> {
        let editor = match Editor::open(bytes) {
            Ok(editor) => editor,
            Err(document_error) => match self.raster_document_editor(bytes, name) {
                Ok(editor) => editor,
                Err(_) => return Err(document_error.to_string()),
            },
        };
        let opened_name = file_name(name);
        self.park_active_document(editor, name);
        self.doc_name = opened_name.clone();
        self.status = format!("opened {opened_name}");
        Ok(())
    }

    pub(super) fn activate_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        let active = DocTab {
            editor: std::mem::replace(&mut self.editor, Editor::untitled()),
            view: self.view,
            raster: self.raster.take(),
            raster_scale: self.raster_scale,
            doc_name: std::mem::take(&mut self.doc_name),
            doc_path: self.doc_path.take(),
        };
        let parked = std::mem::replace(&mut self.tabs[index], active);
        self.editor = parked.editor;
        self.view = parked.view;
        self.raster = parked.raster;
        self.raster_scale = parked.raster_scale;
        self.doc_name = parked.doc_name;
        self.doc_path = parked.doc_path;
        self.status = format!("switched to {}", self.doc_name);
    }

    pub(super) fn file_info_summary(&self) -> String {
        let document = self.editor.session.document();
        let layers: usize = document
            .pages
            .iter()
            .map(|page| page.layers.layers.len())
            .sum();
        let canvas = &document.pages[self.editor.page].info.canvas;
        format!(
            "{} — {} page(s), {layers} layer(s), {} object(s), canvas {}×{}",
            self.doc_name,
            document.pages.len(),
            document.registry.len(),
            canvas.width,
            canvas.height
        )
    }

    pub(super) fn png_format_summary(&self) -> String {
        let document = self.editor.session.document();
        let canvas = &document.pages[self.editor.page].info.canvas;
        format!(
            "Fireworks PNG — {}×{} px, 32-bit RGBA, {} object(s); e-mail delivery is not available in this build",
            canvas.width,
            canvas.height,
            document.registry.len()
        )
    }

    pub(super) fn open_document(&mut self) {
        #[cfg(target_arch = "wasm32")]
        set_import_picker_mode(false);
        let Some(path) = self.dialogs.open_path(
            "Open document",
            &[(
                "Images".into(),
                vec![
                    "png".into(),
                    "jpg".into(),
                    "jpeg".into(),
                    "gif".into(),
                    "bmp".into(),
                    "tif".into(),
                    "tiff".into(),
                    "webp".into(),
                ],
            )],
        ) else {
            return;
        };
        let bytes = match self.fs.read_file(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.status = format!("open failed: {error}");
                return;
            }
        };
        match Editor::open(&bytes) {
            Ok(editor) => {
                self.park_active_document(editor, &path);
                self.status = format!("opened {path}");
            }
            Err(document_error) => {
                let name = file_name(&path);
                let previous = self.take_active_document();
                match self.open_raster_document(&bytes, &name) {
                    Ok(()) => {
                        self.tabs.push(previous);
                        self.doc_name = name;
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            self.doc_path = Some(path.clone());
                        }
                        self.view = View::default();
                        self.raster = None;
                        self.raster_scale = 1.0;
                        self.status = format!("opened {path} as an image");
                    }
                    Err(_) => {
                        self.restore_active_document(previous);
                        self.status = format!("open failed: {document_error}");
                    }
                }
            }
        }
    }

    pub(super) fn save_document(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = self.doc_path.clone() {
            self.save_document_to(&path);
            return;
        }
        self.save_document_as();
    }

    pub(super) fn save_document_as(&mut self) {
        let suggested = if self.doc_name.is_empty() {
            "untitled.fw.png".to_owned()
        } else if self.doc_name.ends_with(".png") {
            self.doc_name.clone()
        } else {
            format!("{}.fw.png", self.doc_name)
        };
        let Some(path) = self.dialogs.save_path(
            "Save document",
            &suggested,
            &[("FireCraft document".into(), vec!["png".into()])],
        ) else {
            return;
        };
        self.save_document_to(&path);
    }

    fn save_document_to(&mut self, path: &str) {
        let bytes = match self.editor.save() {
            Ok(bytes) => bytes,
            Err(error) => {
                self.status = format!("save failed: {error}");
                return;
            }
        };
        match self.fs.write_file(path, &bytes) {
            Ok(()) => {
                self.editor.session.mark_clean();
                #[cfg(not(target_arch = "wasm32"))]
                self.clear_recovery();
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.doc_path = Some(path.to_owned());
                }
                self.doc_name = file_name(path);
                self.status = format!("saved {path} ({} bytes)", bytes.len());
            }
            Err(error) => self.status = format!("save failed: {error}"),
        }
    }

    pub(super) fn import_raster_dialog(&mut self) {
        #[cfg(target_arch = "wasm32")]
        set_import_picker_mode(true);
        let Some(path) = self.dialogs.open_path(
            "Import image",
            &[(
                "Images".into(),
                vec![
                    "png".into(),
                    "jpg".into(),
                    "jpeg".into(),
                    "gif".into(),
                    "bmp".into(),
                    "tif".into(),
                    "tiff".into(),
                    "webp".into(),
                ],
            )],
        ) else {
            return;
        };
        let bytes = match self.fs.read_file(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.status = format!("import failed: {error}");
                return;
            }
        };
        let name = file_name(&path);
        match self.import_raster(&bytes, &name) {
            Ok(dimensions) => self.status = format!("imported {name} ({dimensions})"),
            Err(error) => self.status = format!("import failed: {error}"),
        }
    }

    pub fn import_raster_bytes(&mut self, bytes: &[u8], name: &str) -> Result<String, String> {
        self.import_raster(bytes, name)
    }

    fn take_active_document(&mut self) -> DocTab {
        DocTab {
            editor: std::mem::replace(&mut self.editor, Editor::untitled()),
            view: self.view,
            raster: self.raster.take(),
            raster_scale: self.raster_scale,
            doc_name: std::mem::take(&mut self.doc_name),
            doc_path: self.doc_path.take(),
        }
    }

    fn restore_active_document(&mut self, previous: DocTab) {
        self.editor = previous.editor;
        self.view = previous.view;
        self.raster = previous.raster;
        self.raster_scale = previous.raster_scale;
        self.doc_name = previous.doc_name;
        self.doc_path = previous.doc_path;
    }

    pub(super) fn park_active_document(&mut self, editor: Editor, path: &str) {
        let previous = self.take_active_document();
        self.editor = editor;
        self.tabs.push(previous);
        self.view = View::default();
        self.raster = None;
        self.raster_scale = 1.0;
        self.doc_name = file_name(path);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.doc_path = Some(path.to_owned());
        }
    }
}

fn file_name(path: &str) -> String {
    std::path::Path::new(path).file_name().map_or_else(
        || path.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static IMPORT_PICKER_MODE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(target_arch = "wasm32")]
fn set_import_picker_mode(import: bool) {
    IMPORT_PICKER_MODE.with(|mode| mode.set(import));
}

#[cfg(target_arch = "wasm32")]
impl Shell {
    pub fn consume_import_picker_mode() -> bool {
        IMPORT_PICKER_MODE.with(|mode| mode.replace(false))
    }
}
