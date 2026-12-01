//! Dialog types and the import/export plumbing on [`Shell`].

use super::*;

/// Desktop file routing for v1: the open/save path comes from
/// `FIRECRAFT_DOC` (default `untitled.fw.png` in the working
/// directory), messages go to stderr. No dialog library yet — the
/// trait boundary is what matters: the shell asks, the platform
/// answers, and the wasm build swaps this for browser file I/O.
pub struct EnvDialogs {
    /// The document path this build routes through.
    pub path: String,
}

impl Default for EnvDialogs {
    fn default() -> Self {
        Self {
            path: std::env::var("FIRECRAFT_DOC").unwrap_or_else(|_| "untitled.fw.png".to_owned()),
        }
    }
}

impl engine::platform::Dialogs for EnvDialogs {
    fn open_path(&self, _title: &str, _filters: &[(String, Vec<String>)]) -> Option<String> {
        Some(self.path.clone())
    }

    fn save_path(
        &self,
        _title: &str,
        _suggested_name: &str,
        _filters: &[(String, Vec<String>)],
    ) -> Option<String> {
        Some(self.path.clone())
    }

    fn message(&self, title: &str, text: &str) {
        eprintln!("[firecraft] {title}: {text}");
    }

    fn open_url(&self, url: &str) -> bool {
        if url.split("://").next() == Some(url) || url.contains("://") {
            // Best-effort desktop handoff; false when no launcher ran.
            std::process::Command::new("xdg-open")
                .arg(url)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .is_ok()
        } else {
            false
        }
    }
}

/// The export formats the dialog offers, in menu order. The index is
/// the document's `FMTi` export-format id, so new formats append —
/// reordering would re-point every saved document's setting.
pub(crate) const EXPORT_FORMATS: &[&str] = &[
    "png", "jpg", "bmp", "tiff", "wbmp", "svg", "psd", "gif", "webp", "avif", "heic", "ai",
];

/// The web export workflows the dialog offers (the M11 set), in menu
/// order — the same names the CLI's `--workflow` flag takes.
pub(crate) const WEB_WORKFLOWS: &[&str] = &[
    "images only",
    "HTML + images",
    "CSS + images",
    "CSS sprites",
    "CSS properties",
    "pages to files",
    "states to files",
    "layers to files",
    "states to GIF",
];

/// The [`webexport::Workflow`] behind a dialog index — the two lists
/// move together.
pub(crate) fn web_workflow(index: usize) -> Option<webexport::Workflow> {
    if index >= WEB_WORKFLOWS.len() {
        return None;
    }
    Some(match index {
        0 => webexport::Workflow::ImagesOnly,
        1 => webexport::Workflow::HtmlAndImages,
        2 => webexport::Workflow::CssAndImages,
        3 => webexport::Workflow::CssSprites,
        4 => webexport::Workflow::CssProperties,
        5 => webexport::Workflow::PagesToFiles,
        6 => webexport::Workflow::StatesToFiles,
        7 => webexport::Workflow::LayersToFiles,
        _ => webexport::Workflow::StatesToGif,
    })
}

/// HTML export style (File ▸ HTML Setup).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HtmlExportStyle {
    Html5,
    Xhtml1,
    CssGrid,
}

impl Default for HtmlExportStyle {
    fn default() -> Self {
        HtmlExportStyle::Html5
    }
}

/// Paper size for page setup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaperSize {
    Letter,
    A4,
    Legal,
    Tabloid,
}

impl PaperSize {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            PaperSize::Letter => "Letter (8.5×11 in)",
            PaperSize::A4 => "A4 (210×297 mm)",
            PaperSize::Legal => "Legal (8.5×14 in)",
            PaperSize::Tabloid => "Tabloid (11×17 in)",
        }
    }
}

/// The HTML Setup dialog's fields — File ▸ HTML Setup: output style,
/// extension, slice inclusion, and browser centering.
#[derive(Clone, Debug)]
pub(crate) struct HtmlSetupDialog {
    /// HTML output style.
    pub style: HtmlExportStyle,
    /// File extension (.html or .htm).
    pub extension: &'static str,
    /// Include slices and hotspots in the export.
    pub include_slices: bool,
    /// Center the stage in browser.
    pub center_in_browser: bool,
    /// Include responsive viewport meta tag.
    pub include_viewport_meta: bool,
    /// Export document background color.
    pub export_doc_bg: bool,
}

impl Default for HtmlSetupDialog {
    fn default() -> Self {
        Self {
            style: HtmlExportStyle::Html5,
            extension: ".html",
            include_slices: true,
            center_in_browser: true,
            include_viewport_meta: true,
            export_doc_bg: true,
        }
    }
}

/// The Page Setup dialog's fields — File ▸ Page Setup: paper,
/// orientation, margins, and print scaling.
#[derive(Clone, Debug)]
pub(crate) struct PageSetupDialog {
    /// Paper size preset.
    pub paper: PaperSize,
    /// Landscape orientation.
    pub landscape: bool,
    /// Margin in inches (0..=3).
    pub margin_in: f64,
    /// Fit artwork to page.
    pub fit_to_page: bool,
    /// Scale percentage (10..=400, used when !fit_to_page).
    pub scale_pct: i32,
    /// Print guides and slice overlays.
    pub print_guides: bool,
}

impl Default for PageSetupDialog {
    fn default() -> Self {
        Self {
            paper: PaperSize::Letter,
            landscape: false,
            margin_in: 0.5,
            fit_to_page: false,
            scale_pct: 100,
            print_guides: false,
        }
    }
}

impl Shell {
    /// The Web Layer panel: the page's slices and hotspots with link
    /// editing (`slice.setLink`) and the foreground/background toggle
    /// (`slice.setType`). Snapshots the web objects first so the edit
    /// fields never borrow the document while commands run.
    pub(super) fn web_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Web Layer");
        let page = self.editor.page;
        let frame = self.editor.frame;
        let rows: Vec<WebRow> = {
            let document = self.editor.document();
            let Some(layer) = document.pages.get(page).and_then(|page| {
                page.layers
                    .layers
                    .iter()
                    .rev()
                    .find(|layer| layer.has_url && layer.is_special)
            }) else {
                return;
            };
            let Some(cell) = layer.cells.get(frame) else {
                return;
            };
            cell.elements
                .iter()
                .filter_map(|id| match document.registry.get(*id) {
                    Some(ObjectData::Slice(slice)) => Some((
                        *id,
                        slice
                            .name
                            .clone()
                            .unwrap_or_else(|| format!("slice {}", id.index())),
                        slice.slice_type.is_some(),
                        slice.link.clone(),
                        slice.alt.clone(),
                        slice.slice_type.unwrap_or(0),
                    )),
                    _ => None,
                })
                .collect()
        };
        if rows.is_empty() {
            ui.label("no slices on this state");
            return;
        }
        for (id, name, is_slice, link, alt, slice_type) in rows {
            ui.horizontal(|ui| {
                ui.strong(&name);
                ui.label(if is_slice { "slice" } else { "hotspot" });
            });
            let mut edited = link.unwrap_or_default();
            let response = ui.add(
                egui::TextEdit::singleline(&mut edited)
                    .hint_text("link URL")
                    .desired_width(f32::INFINITY),
            );
            if response.changed() {
                // An emptied field clears the link (null, not "");
                // re-assert the existing alt so a link edit never
                // clears it.
                let link = (!edited.is_empty()).then_some(edited);
                self.run_command(
                    "slice.setLink",
                    serde_json::json!({ "id": id, "link": link, "alt": alt }),
                );
            }
            if is_slice {
                ui.horizontal(|ui| {
                    ui.label("type");
                    if ui.selectable_label(slice_type == 0, "foreground").clicked() {
                        self.run_command(
                            "slice.setType",
                            serde_json::json!({ "id": id, "slice_type": 0 }),
                        );
                    }
                    if ui.selectable_label(slice_type == 2, "background").clicked() {
                        self.run_command(
                            "slice.setType",
                            serde_json::json!({ "id": id, "slice_type": 2 }),
                        );
                    }
                });
            }
            ui.separator();
        }
    }

    /// The export dialog (File → Export…): format + per-format
    /// controls, a 2-Up preview of the chosen settings against a
    /// lossless PNG pane, and Export through the save dialog.
    pub(super) fn export_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let mut dialog = match self.export_dialog.take() {
            Some(dialog) => dialog,
            None => return,
        };
        egui::Grid::new("export_controls")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                egui::ComboBox::from_label("Web workflow")
                    .selected_text(match dialog.web {
                        Some(index) => WEB_WORKFLOWS[index],
                        None => "—",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut dialog.web, None, "—");
                        for (i, name) in WEB_WORKFLOWS.iter().enumerate() {
                            ui.selectable_value(&mut dialog.web, Some(i), *name);
                        }
                    });
                if dialog.web.is_some() {
                    ui.checkbox(&mut dialog.web_shim, "Shim edges");
                    ui.checkbox(&mut dialog.web_undefined, "Include areas without slices");
                }
                egui::ComboBox::from_label("Format")
                    .selected_text(EXPORT_FORMATS[dialog.format])
                    .show_ui(ui, |ui| {
                        for (i, name) in EXPORT_FORMATS.iter().enumerate() {
                            ui.selectable_value(&mut dialog.format, i, *name);
                        }
                    });
                let format = EXPORT_FORMATS[dialog.format];
                if format == "jpg" {
                    ui.add(egui::Slider::new(&mut dialog.quality, 1..=100).text("Quality"));
                    ui.checkbox(&mut dialog.progressive, "Progressive");
                    ui.horizontal(|ui| {
                        ui.label("Matte");
                        ui.selectable_value(&mut dialog.matte_black, false, "white");
                        ui.selectable_value(&mut dialog.matte_black, true, "black");
                    });
                }
                if format == "gif" {
                    egui::ComboBox::from_label("Loop")
                        .selected_text(match dialog.gif_loop {
                            0 => "infinite",
                            1 => "never",
                            _ => "repeat n times",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut dialog.gif_loop, 0, "infinite");
                            ui.selectable_value(&mut dialog.gif_loop, 1, "never");
                            ui.selectable_value(&mut dialog.gif_loop, 2, "repeat n times");
                        });
                    if dialog.gif_loop == 2 {
                        ui.add(egui::DragValue::new(&mut dialog.gif_times).range(1..=65535));
                    }
                    ui.checkbox(&mut dialog.gif_crop, "Crop frames");
                    ui.checkbox(&mut dialog.gif_diff, "Diff frames");
                    ui.add(egui::Slider::new(&mut dialog.gif_dither, 0..=100).text("Dither %"));
                }
                // Quality slider for all lossy formats: JPEG, WebP, AVIF.
                match EXPORT_FORMATS[dialog.format] {
                    "jpg" | "webp" | "avif" => {
                        ui.add(
                            egui::Slider::new(&mut dialog.export_quality, 10..=100)
                                .text("Export Quality"),
                        );
                    }
                    _ => {}
                }
                // Transparent background for formats that support alpha.
                if matches!(EXPORT_FORMATS[dialog.format], "png" | "webp" | "svg") {
                    ui.checkbox(&mut dialog.transparent_bg, "Transparent BG");
                }
                // HTML export options.
                if matches!(EXPORT_FORMATS[dialog.format], "html" | "htm") {
                    egui::ComboBox::from_label("Style")
                        .selected_text(match dialog.html_style {
                            0 => "HTML5",
                            1 => "XHTML 1.0",
                            _ => "CSS Grid",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut dialog.html_style, 0, "HTML5");
                            ui.selectable_value(&mut dialog.html_style, 1, "XHTML 1.0");
                            ui.selectable_value(&mut dialog.html_style, 2, "CSS Grid");
                        });
                    ui.checkbox(&mut dialog.include_slices, "Include Slices & Hotspots");
                    ui.checkbox(&mut dialog.center_in_browser, "Center Stage in Browser");
                    ui.checkbox(
                        &mut dialog.include_viewport_meta,
                        "Include Responsive Viewport Meta",
                    );
                    ui.checkbox(
                        &mut dialog.export_doc_bg,
                        "Export Document Background Color",
                    );
                }
            });

        // The 2-Up: left pane is the chosen settings, right pane the
        // lossless PNG reference. Regenerates when settings or the
        // document move. Web workflows write many files — no preview.
        let stamp = self.preview_stamp();
        let regenerate = dialog.web.is_none()
            && match &dialog.preview {
                Some((made, _, _, _, _)) => *made != stamp,
                None => true,
            };
        if regenerate {
            let fresh = self.render_preview(ui.ctx());
            dialog.preview = fresh;
        }
        if let Some((_, left, left_label, right, right_label)) = &dialog.preview {
            ui.separator();
            ui.columns(2, |columns| {
                columns[0].label(format!("export ({left_label})"));
                columns[0].add(egui::Image::new((left.id(), Vec2::splat(128.0))));
                columns[1].label(format!("png reference ({right_label})"));
                columns[1].add(egui::Image::new((right.id(), Vec2::splat(128.0))));
            });
        }

        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Export…").clicked() {
                self.export_via_dialog(&dialog);
            }
            if ui.button("Cancel").clicked() {
                self.status = "export cancelled".to_owned();
            }
        });
        self.export_dialog = Some(dialog);
    }

    /// A change stamp over the dialog settings plus the document, so
    /// the preview regenerates exactly when either could have moved.
    pub(super) fn preview_stamp(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let Some(dialog) = &self.export_dialog else {
            return 0;
        };
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (
            (
                dialog.format,
                dialog.quality,
                dialog.progressive,
                dialog.matte_black,
                dialog.gif_loop,
                dialog.gif_times,
                dialog.gif_crop,
                dialog.gif_diff,
                dialog.gif_dither,
                dialog.transparent_bg,
            ),
            (
                dialog.export_quality,
                dialog.include_slices,
                dialog.center_in_browser,
                dialog.include_viewport_meta,
                dialog.export_doc_bg,
                dialog.html_style,
            ),
            self.stamp(),
        )
            .hash(&mut hasher);
        hasher.finish()
    }

    /// The dialog's settings as a model `ExportOptions` (what Export
    /// stamps onto the document; the 2-Up and the file share it).
    pub(super) fn dialog_options(dialog: &ExportDialog) -> doc::ExportOptions {
        let jpg = EXPORT_FORMATS[dialog.format] == "jpg";
        let gif = EXPORT_FORMATS[dialog.format] == "gif";
        doc::ExportOptions {
            format: Some(i64::try_from(dialog.format).unwrap_or(0)),
            jpeg_quality: jpg.then_some(i64::from(dialog.quality)),
            jpeg_progressive: jpg.then_some(dialog.progressive),
            frame_loop: gif.then_some(match dialog.gif_loop {
                0 => 0,
                1 => -1,
                _ => i64::from(dialog.gif_times),
            }),
            anim_crop: gif.then_some(dialog.gif_crop),
            anim_diff: gif.then_some(dialog.gif_diff),
            dither: gif.then_some(i64::from(dialog.gif_dither)),
            ..doc::ExportOptions::default()
        }
    }

    /// The dialog's JPEG flags (the stated-over-recorded side of the
    /// same controls).
    #[cfg(feature = "native")]
    pub(super) fn dialog_flags(dialog: &ExportDialog) -> app_cli::ops::ExportFlags {
        app_cli::ops::ExportFlags {
            quality: match EXPORT_FORMATS[dialog.format] {
                "jpg" => Some(u8::try_from(dialog.quality).unwrap_or(90)),
                "avif" | "webp" => Some(u8::try_from(dialog.export_quality).unwrap_or(90)),
                _ => None,
            },
            progressive: dialog.progressive,
            matte: if dialog.matte_black {
                io::Matte::Black
            } else {
                io::Matte::White
            },
        }
    }

    /// Encodes page 0 / state 0 in `format` with the dialog's settings
    /// stamped onto a cloned document — byte-identical to what Export
    /// writes.
    #[cfg(feature = "native")]
    pub(super) fn encode_with_dialog(
        &self,
        dialog: &ExportDialog,
        format: &str,
    ) -> Result<Vec<u8>, String> {
        let mut document = self.editor.document().clone();
        let export = Self::dialog_options(dialog);
        if let Some(page) = document.pages.first_mut() {
            page.export = Some(export);
        }
        let flags = Self::dialog_flags(dialog);
        let mapped = |result: Result<Vec<u8>, app_cli::CliError>| match result {
            Ok(bytes) => Ok(bytes),
            Err(error) => Err(error.to_string()),
        };
        match format {
            "svg" => mapped(app_cli::ops::export_svg(&document)),
            "psd" => mapped(app_cli::ops::export_psd(&document)),
            "gif" => mapped(app_cli::ops::export_gif(&document)),
            _ => mapped(app_cli::ops::export_raster(
                &document,
                &format!("x.{format}"),
                &flags,
            )),
        }
    }

    /// Renders state 0 once and builds the two 2-Up panes: chosen
    /// settings, and a lossless PNG for comparison. Each pane keeps
    /// its byte size in the label. `ctx` is the live egui context the
    /// textures are loaded onto.
    #[cfg(feature = "native")]
    pub(super) fn render_preview(
        &mut self,
        ctx: &egui::Context,
    ) -> Option<(u64, TextureHandle, String, TextureHandle, String)> {
        let dialog = self.export_dialog.as_ref()?;
        let format = EXPORT_FORMATS[dialog.format];
        let chosen = match self.encode_with_dialog(dialog, format) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.status = format!("preview failed: {error}");
                return None;
            }
        };
        let reference = match self.encode_with_dialog(dialog, "png") {
            Ok(bytes) => bytes,
            Err(error) => {
                self.status = format!("preview failed: {error}");
                return None;
            }
        };
        let to_texture = |bytes: &[u8]| -> Option<(TextureHandle, String)> {
            let decoded = io::raster::decode(bytes).ok()?;
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [decoded.width as usize, decoded.height as usize],
                &decoded.rgba,
            );
            let label = format!("{} bytes", bytes.len());
            Some((
                ctx.load_texture("export-preview", image, TextureOptions::LINEAR),
                label,
            ))
        };
        let ((left, left_size), (right, right_size)) =
            (to_texture(&chosen)?, to_texture(&reference)?);
        let stamp = self.preview_stamp();
        Some((
            stamp,
            left,
            format!("{format}, {left_size}"),
            right,
            format!("png, {right_size}"),
        ))
    }

    /// Export through the save dialog: encode with the dialog's
    /// settings, write through the injected file system. A selected
    /// web workflow routes to [`Self::export_web_via_dialog`] instead.
    #[cfg(feature = "native")]
    pub(super) fn export_via_dialog(&mut self, dialog: &ExportDialog) {
        if let Some(index) = dialog.web {
            self.export_web_via_dialog(dialog, index);
            return;
        }
        let format = EXPORT_FORMATS[dialog.format];
        let encoded = match self.encode_with_dialog(dialog, format) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.status = format!("export failed: {error}");
                return;
            }
        };
        let suggested = format!("export.{format}");
        let Some(path) = self.dialogs.save_path(
            "Export",
            &suggested,
            &[(format.to_owned(), vec![format.to_owned()])],
        ) else {
            return;
        };
        match self.fs.write_file(&path, &encoded) {
            Ok(()) => {
                self.status = format!("exported {path} ({} bytes)", encoded.len());
                self.export_dialog = None;
            }
            Err(error) => self.status = format!("export failed: {error}"),
        }
    }

    /// Web export through the save dialog: the save path names the
    /// primary text artifact (`export.html`, the sprite/properties
    /// CSS); every image file lands beside it under its export name.
    /// The pipeline is [`app_cli::ops::export_web`] — the CLI verb's
    /// exact path, so the dialog cannot drift from the CLI.
    #[cfg(feature = "native")]
    pub(super) fn export_web_via_dialog(&mut self, dialog: &ExportDialog, index: usize) {
        let Some(workflow) = web_workflow(index) else {
            return;
        };
        let options = webexport::WebExportOptions {
            page: self.editor.page,
            state: self.editor.frame,
            doc_name: "export".to_owned(),
            title: "export".to_owned(),
            shim: dialog.web_shim,
            include_undefined: dialog.web_undefined,
            ..webexport::WebExportOptions::default()
        };
        let export = match app_cli::ops::export_web(self.editor.document(), &options, workflow) {
            Ok(export) => export,
            Err(error) => {
                self.status = format!("export failed: {error}");
                return;
            }
        };
        let (suggested, filter) = match workflow {
            webexport::Workflow::CssSprites => ("sprites.css", "css"),
            webexport::Workflow::CssProperties => ("properties.css", "css"),
            webexport::Workflow::StatesToGif => ("export.gif", "gif"),
            _ => ("export.html", "html"),
        };
        let Some(path) = self.dialogs.save_path(
            "Export",
            suggested,
            &[(filter.to_owned(), vec![filter.to_owned()])],
        ) else {
            return;
        };
        let dir = std::path::Path::new(&path)
            .parent()
            .map_or_else(std::path::PathBuf::new, std::path::Path::to_path_buf);
        let mut count = 0usize;
        for file in &export.files {
            let target = dir.join(&file.name);
            match self.fs.write_file(&target.to_string_lossy(), &file.bytes) {
                Ok(()) => count += 1,
                Err(error) => {
                    self.status = format!("export failed: {error}");
                    return;
                }
            }
        }
        if let Some(text) = &export.html {
            if let Err(error) = self.fs.write_file(&path, text.as_bytes()) {
                self.status = format!("export failed: {error}");
                return;
            }
            count += 1;
        }
        self.status = format!("exported {count} files to {}", dir.to_string_lossy());
        self.export_dialog = None;
    }
}

impl Shell {
    /// HTML Setup dialog (File ▸ HTML Setup…).
    pub(super) fn html_setup_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let Some(mut dialog) = self.html_setup_dialog.take() else {
            return;
        };
        ui.set_min_width(320.0);
        egui::Grid::new("html_setup_grid")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.strong("HTML Style:");
                egui::ComboBox::from_id_salt("html_setup_style")
                    .selected_text(match dialog.style {
                        HtmlExportStyle::Html5 => "HTML5 Semantic",
                        HtmlExportStyle::Xhtml1 => "XHTML 1.0 Transitional",
                        HtmlExportStyle::CssGrid => "HTML5 + CSS Grid",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut dialog.style,
                            HtmlExportStyle::Html5,
                            "HTML5 Semantic",
                        );
                        ui.selectable_value(
                            &mut dialog.style,
                            HtmlExportStyle::Xhtml1,
                            "XHTML 1.0 Transitional",
                        );
                        ui.selectable_value(
                            &mut dialog.style,
                            HtmlExportStyle::CssGrid,
                            "HTML5 + CSS Grid",
                        );
                    });
                ui.end_row();
                ui.strong("Extension:");
                egui::ComboBox::from_id_salt("html_setup_ext")
                    .selected_text(dialog.extension)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut dialog.extension, ".html", ".html");
                        ui.selectable_value(&mut dialog.extension, ".htm", ".htm");
                    });
                ui.end_row();
            });
        ui.checkbox(&mut dialog.include_slices, "Include Slices & Hotspots");
        ui.checkbox(&mut dialog.center_in_browser, "Center Stage in Browser");
        ui.checkbox(
            &mut dialog.include_viewport_meta,
            "Include Responsive Viewport Meta",
        );
        ui.checkbox(
            &mut dialog.export_doc_bg,
            "Export Document Background Color",
        );
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Preview in Browser (F12)").clicked() {
                self.status = "preview in browser".to_owned();
            }
            if ui.button("OK").clicked() {
                self.status = "Updated HTML Setup options".to_owned();
            }
            if ui.button("Cancel").clicked() {
                self.status = "html setup cancelled".to_owned();
            }
        });
        self.html_setup_dialog = Some(dialog);
    }

    /// Page Setup dialog (File ▸ Page Setup…).
    pub(super) fn page_setup_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let Some(mut dialog) = self.page_setup_dialog.take() else {
            return;
        };
        ui.set_min_width(320.0);
        egui::Grid::new("page_setup_grid")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.strong("Paper Size:");
                egui::ComboBox::from_id_salt("page_setup_paper")
                    .selected_text(dialog.paper.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut dialog.paper, PaperSize::Letter, "Letter");
                        ui.selectable_value(&mut dialog.paper, PaperSize::A4, "A4");
                        ui.selectable_value(&mut dialog.paper, PaperSize::Legal, "Legal");
                        ui.selectable_value(&mut dialog.paper, PaperSize::Tabloid, "Tabloid");
                    });
                ui.end_row();
                ui.strong("Orientation:");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut dialog.landscape, false, "Portrait");
                    ui.radio_value(&mut dialog.landscape, true, "Landscape");
                });
                ui.end_row();
                ui.strong("Margins:");
                ui.add(
                    egui::DragValue::new(&mut dialog.margin_in)
                        .speed(0.05)
                        .range(0.0..=3.0)
                        .suffix(" in"),
                );
                ui.end_row();
            });
        ui.checkbox(&mut dialog.fit_to_page, "Fit Artwork to Page");
        if !dialog.fit_to_page {
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut dialog.scale_pct)
                        .speed(1.0)
                        .range(10..=400)
                        .suffix("%"),
                );
            });
        }
        ui.checkbox(&mut dialog.print_guides, "Print Guides & Slice Overlays");
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Print…").clicked() {
                self.status = "print document".to_owned();
            }
            if ui.button("OK").clicked() {
                self.status = format!("Page Setup updated ({})", dialog.paper.label());
            }
            if ui.button("Cancel").clicked() {
                self.status = "page setup cancelled".to_owned();
            }
        });
        self.page_setup_dialog = Some(dialog);
    }
}
