//! File-browser dialog state and the Open/Import/Save/Export choreography.
//!
//! Extracted from `app.rs` so the dialog's state and verbs live in one place.
//! The methods stay on `FireCraft` (matching `arrange`/`edit`/`files`) because
//! they drive document I/O, tab close/quit sequencing, and the status line.

use super::*;
use std::path::PathBuf;

/// State for the in-app file browser dialog (Open, Import, Save, Export).
pub struct FileDialogState {
    pub visible: bool,
    pub needs_position: bool,
    pub last_viewport_size: Option<egui::Vec2>,
    pub mode: FileMode,
    pub dir: PathBuf,
    pub entries: Vec<PathBuf>,
    pub name: String,
    pub export_quality: u8,
    pub export_transparent_bg: bool,
    /// Export scale in percent (25-400); 100 = same size as the page.
    pub export_scale: u16,
    pub address: String,
    pub filter: String,
    pub type_filter: usize,
}

impl Default for FileDialogState {
    fn default() -> Self {
        Self {
            visible: false,
            needs_position: true,
            last_viewport_size: None,
            mode: FileMode::Open,
            dir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            entries: Vec::new(),
            name: String::new(),
            export_quality: 90,
            export_transparent_bg: false,
            export_scale: 100,
            address: String::new(),
            filter: String::new(),
            type_filter: 0,
        }
    }
}

impl FireCraft {
    pub fn begin_file_dialog(&mut self, mode: FileMode) {
        self.file_dialog.mode = mode;
        self.file_dialog.export_quality = self.doc().optimize.quality;
        self.file_dialog.export_transparent_bg = self.doc().page().transparent_bg;
        self.file_dialog.export_scale = 100;
        #[cfg(target_arch = "wasm32")]
        if matches!(mode, FileMode::Open | FileMode::Import) {
            self.file_dialog.visible = false;
            let label = if mode == FileMode::Open {
                "open"
            } else {
                "import"
            };
            self.status = format!("Choose a file to {label}");
            if let Err(error) = crate::open_browser_file_picker(mode) {
                self.status = format!("Could not open the browser file picker: {error}");
            }
            return;
        }
        self.file_dialog.name = match mode {
            FileMode::Open | FileMode::Import => String::new(),
            FileMode::Save => self
                .current_path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| {
                    let s = n.to_string_lossy();
                    if s.to_ascii_lowercase().ends_with(".fw.png") {
                        s.to_string()
                    } else {
                        let stem = std::path::Path::new(s.as_ref())
                            .file_stem()
                            .and_then(|st| st.to_str())
                            .filter(|st| !st.is_empty())
                            .unwrap_or("untitled");
                        format!("{stem}.fw.png")
                    }
                })
                .unwrap_or_else(|| self.doc().name.clone()),
            FileMode::Export => self
                .current_path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "export.png".to_string()),
        };
        let dir = self
            .current_path
            .as_ref()
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| self.file_dialog.dir.clone());
        self.set_file_dialog_dir(dir);
        self.file_dialog.needs_position = true;
        self.file_dialog.visible = true;
    }

    pub fn set_file_dialog_dir(&mut self, dir: PathBuf) {
        self.file_dialog.dir = dir.clone();
        self.file_dialog.address = dir.display().to_string();
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.is_dir() || !p.to_string_lossy().ends_with(".exe"))
                    .collect()
            })
            .unwrap_or_default();
        entries.sort_by_key(|p| (!p.is_dir(), p.to_string_lossy().to_lowercase()));
        self.file_dialog.entries = entries;
    }

    pub fn commit_file_dialog(&mut self) {
        if self.file_dialog.name.trim().is_empty() {
            self.status = "No file name given".to_string();
            return;
        }
        if let Some(secondary) = self.pending_browser_secondary.take() {
            let command = self.file_dialog.name.trim().to_string();
            if secondary {
                self.secondary_browser = Some(command.clone());
                self.status = format!("secondary browser: {command}");
            } else {
                self.primary_browser = Some(command.clone());
                self.status = format!("primary browser: {command}");
            }
            self.file_dialog.visible = false;
            return;
        }
        let path = self.file_dialog.dir.join(self.file_dialog.name.trim());
        let export_quality = self.file_dialog.export_quality;
        let export_transparent_bg = self.file_dialog.export_transparent_bg;
        let export_scale = self.file_dialog.export_scale;
        let result = match self.file_dialog.mode {
            #[cfg(target_arch = "wasm32")]
            FileMode::Open | FileMode::Import => {
                Err("Choose a file from the browser file picker".to_string())
            }
            #[cfg(target_arch = "wasm32")]
            FileMode::Save => self.save_browser_file(&path, true),
            #[cfg(target_arch = "wasm32")]
            FileMode::Export => self.export_browser_file_with_options(
                &path,
                export_quality,
                export_transparent_bg,
                export_scale,
            ),
            #[cfg(not(target_arch = "wasm32"))]
            FileMode::Open => self
                .run_file_intent(FileIntent::Open(path.clone()))
                .result(),
            #[cfg(not(target_arch = "wasm32"))]
            FileMode::Save => self
                .run_file_intent(FileIntent::SaveAs(path.clone()))
                .result(),
            #[cfg(not(target_arch = "wasm32"))]
            FileMode::Import => self.import_path(&path),
            #[cfg(not(target_arch = "wasm32"))]
            FileMode::Export => self.export_to_with_options(
                &path,
                export_quality,
                export_transparent_bg,
                export_scale,
            ),
        };
        if result.is_ok() {
            self.file_dialog.visible = false;
            if let Some(idx) = self.pending_close_after_save.take() {
                self.close_document_tab(idx);
                self.continue_pending_tab_closes();
            }
            if self.pending_quit_after_save {
                self.pending_quit_after_save = false;
                match self.save_all_and_quit_step() {
                    Ok(true) => {}
                    Ok(false) => self.ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                    Err(err) => self.status = err,
                }
            }
        }
    }
}
